use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;
use scriptui_core::{EditorState, IndentStyle, Theme};

use crate::layout_tree::rgb_to_color;

pub(crate) fn sanitize_control_chars(input: &str) -> String {
    input
        .chars()
        .map(|ch| {
            if ch == '\t' {
                ' '
            } else if ch.is_control() {
                '?'
            } else {
                ch
            }
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TabHitbox {
    pub rect: Rect,
    pub buffer_index: usize,
}

fn indicator_flags(avail_width: usize, has_left: bool, has_right: bool) -> (bool, bool) {
    if avail_width <= 1 {
        (false, false)
    } else if avail_width == 2 {
        if has_left {
            (true, false)
        } else if has_right {
            (false, true)
        } else {
            (false, false)
        }
    } else {
        (has_left, has_right)
    }
}

fn truncate_to_width(text: &str, max_width: usize) -> (String, usize) {
    if max_width == 0 {
        return (String::new(), 0);
    }

    let mut out = String::new();
    let mut width = 0usize;
    for grapheme in Span::raw(text).styled_graphemes(Style::default()) {
        let cluster_width = Span::raw(grapheme.symbol).width();
        if width.saturating_add(cluster_width) > max_width {
            break;
        }
        out.push_str(grapheme.symbol);
        width = width.saturating_add(cluster_width);
    }
    (out, width)
}

fn compute_visible_tab_window(
    widths: &[usize],
    active_idx: usize,
    avail_width: usize,
) -> (usize, usize, bool, bool) {
    let total_width: usize = widths.iter().copied().sum();
    if total_width <= avail_width {
        return (0, widths.len(), false, false);
    }

    let mut start = active_idx;
    let mut end = active_idx + 1;
    let mut used = widths[active_idx];
    let mut expand_right_next = true;

    loop {
        let mut progressed = false;
        for _ in 0..2 {
            if expand_right_next && end < widths.len() {
                let candidate_end = end + 1;
                let candidate_used = used.saturating_add(widths[end]);
                let (sl, sr) =
                    indicator_flags(avail_width, start > 0, candidate_end < widths.len());
                let budget = avail_width.saturating_sub(usize::from(sl) + usize::from(sr));
                if candidate_used <= budget {
                    end = candidate_end;
                    used = candidate_used;
                    progressed = true;
                }
            } else if !expand_right_next && start > 0 {
                let candidate_start = start - 1;
                let candidate_used = used.saturating_add(widths[candidate_start]);
                let (sl, sr) =
                    indicator_flags(avail_width, candidate_start > 0, end < widths.len());
                let budget = avail_width.saturating_sub(usize::from(sl) + usize::from(sr));
                if candidate_used <= budget {
                    start = candidate_start;
                    used = candidate_used;
                    progressed = true;
                }
            }
            expand_right_next = !expand_right_next;
        }
        if !progressed {
            break;
        }
    }

    let (show_left, show_right) = indicator_flags(avail_width, start > 0, end < widths.len());
    (start, end, show_left, show_right)
}

pub fn render_tab_bar(frame: &mut Frame, area: Rect, state: &EditorState) -> Vec<TabHitbox> {
    if area.width == 0 || area.height == 0 {
        return Vec::new();
    }

    let palette = &state.theme.palette;
    let bar_style = Style::default()
        .fg(rgb_to_color(palette.foreground))
        .bg(rgb_to_color(palette.surface));
    let active_style = Style::default()
        .fg(rgb_to_color(palette.background))
        .bg(rgb_to_color(palette.accent))
        .add_modifier(Modifier::BOLD);
    let inactive_style = Style::default()
        .fg(rgb_to_color(palette.foreground))
        .bg(rgb_to_color(palette.surface));
    let indicator_style = Style::default()
        .fg(rgb_to_color(palette.accent))
        .bg(rgb_to_color(palette.surface))
        .add_modifier(Modifier::BOLD);

    let buffers = state.buffers.buffers();
    if buffers.is_empty() {
        let widget = Paragraph::new(Line::default()).style(bar_style);
        frame.render_widget(widget, area);
        return Vec::new();
    }

    let active_idx = state.buffers.active_index().min(buffers.len() - 1);
    let tabs: Vec<(String, usize)> = buffers
        .iter()
        .map(|buf| {
            let dirty_marker = if buf.is_dirty() { "*" } else { "" };
            let sanitized_name = sanitize_control_chars(&buf.display_name());
            let full_label = format!(" {sanitized_name}{dirty_marker} ");
            let width = Span::raw(&full_label).width();
            (full_label, width)
        })
        .collect();
    let widths: Vec<usize> = tabs.iter().map(|(_, w)| *w).collect();

    let (start, end, show_left, show_right) =
        compute_visible_tab_window(&widths, active_idx, area.width as usize);

    let mut spans = Vec::new();
    let mut hitboxes = Vec::new();
    let mut cursor_x = area.x;
    let area_right = area.right();
    let inner_end_x = area_right.saturating_sub(u16::from(show_right));

    if show_left && cursor_x < area_right {
        spans.push(Span::styled("‹", indicator_style));
        cursor_x = cursor_x.saturating_add(1);
    }

    for (idx, (full_label, full_width)) in tabs.iter().enumerate().take(end).skip(start) {
        if cursor_x >= inner_end_x {
            break;
        }

        let remaining = inner_end_x.saturating_sub(cursor_x) as usize;
        let (visible_label, rendered_width) = if *full_width <= remaining {
            (full_label.clone(), *full_width)
        } else {
            truncate_to_width(full_label, remaining)
        };
        let tab_width = rendered_width.min(u16::MAX as usize) as u16;
        if tab_width == 0 {
            break;
        }

        let style = if idx == active_idx {
            active_style
        } else {
            inactive_style
        };
        spans.push(Span::styled(visible_label, style));
        hitboxes.push(TabHitbox {
            rect: Rect::new(cursor_x, area.y, tab_width, 1),
            buffer_index: idx,
        });
        cursor_x = cursor_x.saturating_add(tab_width);
    }

    if show_right && inner_end_x < area_right {
        let pad = inner_end_x.saturating_sub(cursor_x) as usize;
        if pad > 0 {
            spans.push(Span::styled(" ".repeat(pad), bar_style));
        }
        spans.push(Span::styled("›", indicator_style));
    }

    let widget = Paragraph::new(Line::from(spans)).style(bar_style);
    frame.render_widget(widget, area);

    hitboxes
}

pub fn render_preview_edge_tab(frame: &mut Frame, area: Rect, theme: &Theme) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let palette = &theme.palette;
    let surface_bg = rgb_to_color(palette.surface);
    let base_style = Style::default()
        .fg(rgb_to_color(palette.accent))
        .bg(surface_bg);
    let border_style = Style::default()
        .fg(rgb_to_color(palette.border_default))
        .bg(surface_bg);
    let arrow_style = Style::default()
        .fg(rgb_to_color(palette.accent))
        .bg(surface_bg)
        .add_modifier(Modifier::BOLD);
    let label_style = Style::default()
        .fg(rgb_to_color(palette.accent))
        .bg(surface_bg);

    let glyphs = ['◀', 'P', 'R', 'E', 'V', 'I', 'E', 'W'];
    let height = area.height as usize;
    let top_pad = height.saturating_sub(glyphs.len()) / 2;

    let mut lines = Vec::with_capacity(height);
    for row in 0..height {
        let glyph = row
            .checked_sub(top_pad)
            .and_then(|idx| glyphs.get(idx).copied());

        let line = if area.width >= 3 {
            match glyph {
                Some('◀') => Line::from(vec![
                    Span::styled("│", border_style),
                    Span::styled("◀", arrow_style),
                    Span::styled(" ", base_style),
                ]),
                Some(ch) => Line::from(vec![
                    Span::styled("│", border_style),
                    Span::styled(ch.to_string(), label_style),
                    Span::styled(" ", base_style),
                ]),
                None => Line::from(vec![
                    Span::styled("│", border_style),
                    Span::styled("  ", base_style),
                ]),
            }
        } else if area.width == 2 {
            match glyph {
                Some('◀') => Line::from(vec![
                    Span::styled("│", border_style),
                    Span::styled("◀", arrow_style),
                ]),
                Some(ch) => Line::from(vec![
                    Span::styled("│", border_style),
                    Span::styled(ch.to_string(), label_style),
                ]),
                None => Line::from(vec![
                    Span::styled("│", border_style),
                    Span::styled(" ", base_style),
                ]),
            }
        } else {
            match glyph {
                Some('◀') => Line::from(Span::styled("◀", arrow_style)),
                Some(ch) => Line::from(Span::styled(ch.to_string(), label_style)),
                None => Line::from(Span::styled(" ", base_style)),
            }
        };
        lines.push(line);
    }

    let widget = Paragraph::new(lines).style(base_style);
    frame.render_widget(widget, area);
}

pub fn render_split_divider(frame: &mut Frame, area: Rect, theme: &Theme) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let palette = &theme.palette;
    let divider_style = Style::default()
        .fg(rgb_to_color(palette.border_focused))
        .bg(rgb_to_color(palette.background));

    let lines: Vec<Line<'static>> = (0..area.height)
        .map(|_| Line::from(Span::styled("│", divider_style)))
        .collect();

    let widget = Paragraph::new(lines).style(divider_style);
    frame.render_widget(widget, area);
}

pub fn render_status_bar(frame: &mut Frame, area: Rect, state: &EditorState) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let palette = &state.theme.palette;
    let bg = rgb_to_color(palette.surface);
    let fg_style = Style::default().fg(rgb_to_color(palette.foreground)).bg(bg);
    let accent_style = Style::default()
        .fg(rgb_to_color(palette.accent))
        .bg(bg)
        .add_modifier(Modifier::BOLD);
    let muted_style = Style::default().fg(rgb_to_color(palette.muted)).bg(bg);

    let active = state.buffers.active();
    let dirty_marker = if active.is_dirty() { "*" } else { "" };
    let left_name = format!(
        " {}{}",
        sanitize_control_chars(&active.display_name()),
        dirty_marker
    );

    let status_msg = state
        .status_message
        .as_deref()
        .filter(|msg| !msg.is_empty())
        .map(|msg| format!(" │ {}", sanitize_control_chars(msg)))
        .unwrap_or_default();

    let selection = active.document.selection();
    let pos = active.document.char_to_position(selection.primary().head);
    let cursor_str = format!("Ln {}, Col {}", pos.line + 1, pos.col + 1);
    let multi_cursor_str = if selection.len() > 1 {
        format!(" │ {} cursors", selection.len())
    } else {
        String::new()
    };
    let wrap_str = if state.config.soft_wrap {
        "WRAP"
    } else {
        "NOWRAP"
    };
    let indent_str = match state.config.indent.style {
        IndentStyle::Spaces(w) => format!("SPC {}", w.max(1)),
        IndentStyle::Tabs => "TAB 4".to_string(),
    };
    let locale_str = sanitize_control_chars(state.config.spell_locale.as_str());
    let theme_str = sanitize_control_chars(state.theme.name.as_str());

    let right_text = format!(
        "{cursor_str}{multi_cursor_str} │ {wrap_str} │ {indent_str} │ {locale_str} │ {theme_str} "
    );

    let total_width = area.width as usize;
    let right_width = Span::raw(&right_text).width();
    let left_full_width = Span::raw(&left_name)
        .width()
        .saturating_add(Span::raw(&status_msg).width());

    let mut spans = Vec::new();
    if left_full_width
        .saturating_add(1)
        .saturating_add(right_width)
        <= total_width
    {
        spans.push(Span::styled(left_name, accent_style));
        if !status_msg.is_empty() {
            spans.push(Span::styled(status_msg, fg_style));
        }
        let pad = total_width.saturating_sub(left_full_width.saturating_add(right_width));
        spans.push(Span::styled(" ".repeat(pad), muted_style));
        spans.push(Span::styled(cursor_str, accent_style));
        if !multi_cursor_str.is_empty() {
            spans.push(Span::styled(multi_cursor_str, fg_style));
        }
        spans.push(Span::styled(" │ ", muted_style));
        spans.push(Span::styled(wrap_str, fg_style));
        spans.push(Span::styled(" │ ", muted_style));
        spans.push(Span::styled(indent_str, fg_style));
        spans.push(Span::styled(" │ ", muted_style));
        spans.push(Span::styled(locale_str, muted_style));
        spans.push(Span::styled(" │ ", muted_style));
        spans.push(Span::styled(format!("{theme_str} "), accent_style));
    } else if right_width <= total_width {
        let left_budget = total_width.saturating_sub(right_width.saturating_add(1));
        let left_combined = format!("{left_name}{status_msg}");
        let (truncated_left, left_used) = truncate_to_width(&left_combined, left_budget);
        if !truncated_left.is_empty() {
            spans.push(Span::styled(truncated_left, accent_style));
        }
        let pad = total_width.saturating_sub(left_used.saturating_add(right_width));
        spans.push(Span::styled(" ".repeat(pad), muted_style));
        spans.push(Span::styled(right_text, fg_style));
    } else {
        let (truncated_right, _right_used) = truncate_to_width(&right_text, total_width);
        if !truncated_right.is_empty() {
            spans.push(Span::styled(truncated_right, fg_style));
        }
    }

    let widget = Paragraph::new(Line::from(spans)).style(fg_style);
    frame.render_widget(widget, area);
}

#[cfg(test)]
mod tests {
    use ratatui::backend::TestBackend;
    use ratatui::layout::Rect;
    use ratatui::Terminal;
    use scriptui_core::{AppConfig, EditorState, OverlayMode, PreviewMode};

    use super::*;
    use crate::layout_tree::compute_screen_regions;

    #[test]
    fn screen_regions_match_all_three_preview_modes_and_find_bar() {
        let area = Rect::new(0, 0, 100, 30);

        let collapsed = compute_screen_regions(area, PreviewMode::Collapsed, OverlayMode::None);
        assert_eq!(collapsed.tab_bar.height, 1);
        assert_eq!(collapsed.status_bar.height, 1);
        assert!(collapsed.editor.is_some());
        assert_eq!(collapsed.preview_edge_tab.map(|r| r.width), Some(3));
        assert!(collapsed.split_divider.is_none());
        assert!(collapsed.preview.is_none());
        assert!(collapsed.find_bar.is_none());

        let split = compute_screen_regions(area, PreviewMode::Split(50), OverlayMode::None);
        assert!(split.editor.is_some());
        assert_eq!(split.split_divider.map(|r| r.width), Some(1));
        assert!(split.preview.is_some());
        assert!(split.preview_edge_tab.is_none());

        let expanded = compute_screen_regions(area, PreviewMode::Expanded, OverlayMode::None);
        assert!(expanded.editor.is_none());
        assert!(expanded.preview_edge_tab.is_none());
        assert!(expanded.split_divider.is_none());
        assert!(expanded.preview.is_some());

        let replace = compute_screen_regions(area, PreviewMode::Collapsed, OverlayMode::Replace);
        assert_eq!(replace.find_bar.map(|r| r.height), Some(2));
    }

    #[test]
    fn chrome_renders_tabs_edge_handle_and_telemetry_status_bar() {
        let mut state = EditorState::new(AppConfig::default()).expect("default editor state");
        state.buffers.new_buffer();

        let backend = TestBackend::new(80, 10);
        let mut terminal = Terminal::new(backend).expect("test terminal");
        let mut hitboxes = Vec::new();

        terminal
            .draw(|frame| {
                let regions =
                    compute_screen_regions(frame.area(), state.preview_mode, state.overlay);
                hitboxes = render_tab_bar(frame, regions.tab_bar, &state);
                if let Some(edge) = regions.preview_edge_tab {
                    render_preview_edge_tab(frame, edge, &state.theme);
                }
                render_status_bar(frame, regions.status_bar, &state);
            })
            .expect("draw chrome");

        assert_eq!(hitboxes.len(), state.buffers.len());

        let buffer = terminal.backend().buffer();
        let mut all_text = String::new();
        for y in 0..buffer.area.height {
            for x in 0..buffer.area.width {
                all_text.push_str(buffer[(x, y)].symbol());
            }
            all_text.push('\n');
        }

        assert!(all_text.contains('◀'));
        assert!(all_text.contains("Ln 1, Col 1"));
        assert!(all_text.contains("crt_amber"));
    }

    #[test]
    fn chrome_sanitizes_control_chars_in_tabs_and_status_bar() {
        let mut state = EditorState::new(AppConfig::default()).expect("default editor state");
        state.buffers.active_mut().document = scriptui_core::DocumentBuffer::empty_with_path(
            std::path::PathBuf::from("\x1b[31mred\x07\r.md"),
        );
        state.status_message = Some("warn\x1b[2J\x08\u{9b}!".to_string());

        for width in [80u16, 20u16] {
            let mut tab_terminal =
                Terminal::new(TestBackend::new(width, 1)).expect("tab test terminal");
            tab_terminal
                .draw(|frame| {
                    render_tab_bar(frame, Rect::new(0, 0, width, 1), &state);
                })
                .expect("draw tab bar");

            let tab_buf = tab_terminal.backend().buffer();
            let mut tab_text = String::new();
            for x in 0..width {
                let sym = tab_buf[(x, 0)].symbol();
                assert!(
                    !sym.chars().any(char::is_control),
                    "tab bar cell ({x}, 0) at width {width} contained control char: {sym:?}"
                );
                tab_text.push_str(sym);
            }
            assert!(
                tab_text.contains("red"),
                "expected 'red' in tab bar at width {width}, got: {tab_text:?}"
            );

            let mut status_terminal =
                Terminal::new(TestBackend::new(width, 1)).expect("status test terminal");
            status_terminal
                .draw(|frame| {
                    render_status_bar(frame, Rect::new(0, 0, width, 1), &state);
                })
                .expect("draw status bar");

            let status_buf = status_terminal.backend().buffer();
            let mut status_text = String::new();
            for x in 0..width {
                let sym = status_buf[(x, 0)].symbol();
                assert!(
                    !sym.chars().any(char::is_control),
                    "status bar cell ({x}, 0) at width {width} contained control char: {sym:?}"
                );
                status_text.push_str(sym);
            }
            if width == 80 {
                assert!(
                    status_text.contains("red"),
                    "expected 'red' in status bar at width {width}, got: {status_text:?}"
                );
                assert!(
                    status_text.contains("warn"),
                    "expected 'warn' in status bar at width {width}, got: {status_text:?}"
                );
            }
        }
    }

    #[test]
    fn tab_bar_scrolls_to_active_tab_with_overflow_indicators_and_valid_hitboxes() {
        let mut state = EditorState::new(AppConfig::default()).expect("default editor state");
        let names = [
            "alpha.md",
            "beta.md",
            "gamma.md",
            "delta.md",
            "epsilon.md",
            "zeta.md",
        ];
        state.buffers.active_mut().document =
            scriptui_core::DocumentBuffer::empty_with_path(std::path::PathBuf::from(names[0]));
        for name in &names[1..] {
            state.buffers.new_buffer();
            state.buffers.active_mut().document =
                scriptui_core::DocumentBuffer::empty_with_path(std::path::PathBuf::from(name));
        }

        let render_at = |state: &EditorState, area: Rect| -> (String, Vec<TabHitbox>) {
            let mut terminal =
                Terminal::new(TestBackend::new(area.right().max(1), area.bottom().max(1)))
                    .expect("tab bar test terminal");
            let mut hitboxes = Vec::new();
            terminal
                .draw(|frame| {
                    hitboxes = render_tab_bar(frame, area, state);
                })
                .expect("draw tab bar");
            let buf = terminal.backend().buffer();
            let mut row = String::new();
            for x in area.x..area.right() {
                row.push_str(buf[(x, area.y)].symbol());
            }
            (row, hitboxes)
        };

        let assert_valid_hitboxes = |hitboxes: &[TabHitbox], area: Rect, row: &str| {
            let mut prev_right = area.x;
            for hb in hitboxes {
                assert!(hb.rect.x >= area.x);
                assert!(hb.rect.right() <= area.right());
                assert_eq!(hb.rect.y, area.y);
                assert_eq!(hb.rect.height, 1);
                assert!(hb.rect.width > 0);
                assert!(
                    hb.rect.x >= prev_right,
                    "overlapping hitboxes: {hitboxes:?}"
                );
                prev_right = hb.rect.right();
            }
            // Overflow indicators must never be covered by any hitbox.
            if let Some(left_pos) = row.chars().position(|c| c == '‹') {
                let left_x = area.x + left_pos as u16;
                assert!(
                    hitboxes
                        .iter()
                        .all(|hb| left_x < hb.rect.x || left_x >= hb.rect.right()),
                    "left overflow indicator overlapped hitbox"
                );
            }
            if let Some(right_pos) = row.chars().position(|c| c == '›') {
                let right_x = area.x + right_pos as u16;
                assert!(
                    hitboxes
                        .iter()
                        .all(|hb| right_x < hb.rect.x || right_x >= hb.rect.right()),
                    "right overflow indicator overlapped hitbox"
                );
            }
        };

        let area = Rect::new(0, 0, 24, 1);

        // Active index 0: no `‹`, has `›`, "alpha.md" visible and in hitboxes.
        assert!(state.buffers.switch_to(0));
        let (row0, hb0) = render_at(&state, area);
        assert!(!row0.contains('‹'), "unexpected left indicator: {row0:?}");
        assert!(row0.contains('›'), "expected right indicator: {row0:?}");
        assert!(row0.contains("alpha.md"), "expected alpha.md in {row0:?}");
        assert!(hb0.iter().any(|hb| hb.buffer_index == 0));
        assert_valid_hitboxes(&hb0, area, &row0);

        // Active index 3: has both `‹` and `›`, "delta.md" visible and in hitboxes.
        assert!(state.buffers.switch_to(3));
        let (row3, hb3) = render_at(&state, area);
        assert!(row3.contains('‹'), "expected left indicator: {row3:?}");
        assert!(row3.contains('›'), "expected right indicator: {row3:?}");
        assert!(row3.contains("delta.md"), "expected delta.md in {row3:?}");
        assert!(hb3.iter().any(|hb| hb.buffer_index == 3));
        assert_valid_hitboxes(&hb3, area, &row3);

        // Active index 5: has `‹`, no `›`, "zeta.md" visible and in hitboxes.
        assert!(state.buffers.switch_to(5));
        let (row5, hb5) = render_at(&state, area);
        assert!(row5.contains('‹'), "expected left indicator: {row5:?}");
        assert!(!row5.contains('›'), "unexpected right indicator: {row5:?}");
        assert!(row5.contains("zeta.md"), "expected zeta.md in {row5:?}");
        assert!(hb5.iter().any(|hb| hb.buffer_index == 5));
        assert_valid_hitboxes(&hb5, area, &row5);

        // Ultra-narrow widths (0, 1, 2, 3) with a long multi-byte active filename: no panic,
        // and width 3 returns an active-tab hitbox within 0..3.
        assert!(state.buffers.switch_to(3));
        state.buffers.active_mut().document = scriptui_core::DocumentBuffer::empty_with_path(
            std::path::PathBuf::from("very_long_résumé_日本語_filename.md"),
        );

        let (_row_zero, hb_zero) = render_at(&state, Rect::new(0, 0, 0, 1));
        assert!(hb_zero.is_empty());

        for width in [1u16, 2u16, 3u16] {
            let narrow = Rect::new(0, 0, width, 1);
            let (row_narrow, hb_narrow) = render_at(&state, narrow);
            assert!(
                hb_narrow.iter().any(|hb| hb.buffer_index == 3),
                "expected active hitbox at width {width}, got {hb_narrow:?}"
            );
            assert_valid_hitboxes(&hb_narrow, narrow, &row_narrow);
        }
    }

    #[test]
    fn tab_bar_truncates_vs16_emoji_and_combining_marks_by_grapheme_width() {
        // 1. Direct truncate_to_width checks.
        let (out, width) =
            truncate_to_width(" \u{2764}\u{FE0F}\u{2764}\u{FE0F}\u{2764}\u{FE0F} ", 5);
        assert_eq!(out, " \u{2764}\u{FE0F}\u{2764}\u{FE0F}");
        assert_eq!(width, 5);
        assert_eq!(Span::raw(&out).width(), 5);

        let (out, width) = truncate_to_width(" \u{2764}\u{FE0F}\u{2764}\u{FE0F} ", 4);
        assert_eq!(out, " \u{2764}\u{FE0F}");
        assert_eq!(width, 3);
        assert_eq!(Span::raw(&out).width(), 3);

        let (out, width) = truncate_to_width("\u{2764}\u{FE0F}a", 1);
        assert_eq!(out, "");
        assert_eq!(width, 0);

        let (out, width) = truncate_to_width("\u{2764}\u{FE0F}a", 0);
        assert_eq!(out, "");
        assert_eq!(width, 0);

        let (out, width) = truncate_to_width("e\u{0301}e\u{0301}x", 2);
        assert_eq!(out, "e\u{0301}e\u{0301}");
        assert_eq!(width, 2);
        assert_eq!(Span::raw(&out).width(), 2);

        let (out, width) = truncate_to_width("\u{0301}a", 0);
        assert_eq!(out, "");
        assert_eq!(width, 0);

        let (out, width) = truncate_to_width("\u{1F1FA}\u{1F1F8}x", 1);
        assert_eq!(out, "");
        assert_eq!(width, 0);

        let (out, width) = truncate_to_width("\u{1F1FA}\u{1F1F8}\u{1F1FA}\u{1F1F8}", 3);
        assert_eq!(out, "\u{1F1FA}\u{1F1F8}");
        assert_eq!(width, 2);
        assert_eq!(Span::raw(&out).width(), 2);

        // Helper to render tab bar and return cell symbols + hitboxes.
        let render_cells = |state: &EditorState, area: Rect| -> (Vec<String>, Vec<TabHitbox>) {
            let mut terminal =
                Terminal::new(TestBackend::new(area.right().max(1), area.bottom().max(1)))
                    .expect("tab bar test terminal");
            let mut hitboxes = Vec::new();
            terminal
                .draw(|frame| {
                    hitboxes = render_tab_bar(frame, area, state);
                })
                .expect("draw tab bar");
            let buf = terminal.backend().buffer();
            let cells = (area.x..area.right())
                .map(|x| buf[(x, area.y)].symbol().to_string())
                .collect();
            (cells, hitboxes)
        };

        // 2. Real render_tab_bar with VS16 emoji active filename + second buffer.
        let mut emoji_state = EditorState::new(AppConfig::default()).expect("default editor state");
        let emoji_name = format!("{}.md", "\u{2764}\u{FE0F}".repeat(6));
        emoji_state.buffers.active_mut().document =
            scriptui_core::DocumentBuffer::empty_with_path(std::path::PathBuf::from(emoji_name));
        emoji_state.buffers.new_buffer();
        emoji_state.buffers.active_mut().document =
            scriptui_core::DocumentBuffer::empty_with_path(std::path::PathBuf::from("next.md"));
        assert!(emoji_state.buffers.switch_to(0));

        let (cells_12, hb_12) = render_cells(&emoji_state, Rect::new(0, 0, 12, 1));
        assert_eq!(cells_12[11], "›");
        assert_eq!(
            hb_12,
            vec![TabHitbox {
                rect: Rect::new(0, 0, 11, 1),
                buffer_index: 0,
            }]
        );

        let (cells_11, hb_11) = render_cells(&emoji_state, Rect::new(0, 0, 11, 1));
        assert_eq!(cells_11[9], " ");
        assert_eq!(cells_11[10], "›");
        assert_eq!(
            hb_11,
            vec![TabHitbox {
                rect: Rect::new(0, 0, 9, 1),
                buffer_index: 0,
            }]
        );

        // 3. Real render_tab_bar with NFD combining-mark active filename + second buffer.
        let mut nfd_state = EditorState::new(AppConfig::default()).expect("default editor state");
        let nfd_name = format!("{}.md", "e\u{0301}".repeat(8));
        nfd_state.buffers.active_mut().document =
            scriptui_core::DocumentBuffer::empty_with_path(std::path::PathBuf::from(nfd_name));
        nfd_state.buffers.new_buffer();
        nfd_state.buffers.active_mut().document =
            scriptui_core::DocumentBuffer::empty_with_path(std::path::PathBuf::from("b.md"));
        assert!(nfd_state.buffers.switch_to(0));

        let (cells_10, hb_10) = render_cells(&nfd_state, Rect::new(0, 0, 10, 1));
        assert_eq!(cells_10[9], "›");
        assert_eq!(hb_10.len(), 1);
        assert_eq!(hb_10[0].buffer_index, 0);
        assert!(hb_10[0].rect.x == 0 && hb_10[0].rect.right() <= 9);
        assert!(
            cells_10[1..9].iter().any(|sym| sym == "e\u{0301}"),
            "expected 'e\\u{{0301}}' in cells 1..9, got {:?}",
            &cells_10[1..9]
        );
        assert!(
            cells_10[1..9].iter().all(|sym| sym != "\u{0301}"),
            "found orphaned combining mark in cells 1..9: {:?}",
            &cells_10[1..9]
        );

        // 4. Real render_tab_bar with regional indicator flag active filename + second buffer.
        let mut flag_state = EditorState::new(AppConfig::default()).expect("default editor state");
        let flag_name = format!("{}.md", "\u{1F1FA}\u{1F1F8}".repeat(6));
        flag_state.buffers.active_mut().document =
            scriptui_core::DocumentBuffer::empty_with_path(std::path::PathBuf::from(flag_name));
        flag_state.buffers.new_buffer();
        flag_state.buffers.active_mut().document =
            scriptui_core::DocumentBuffer::empty_with_path(std::path::PathBuf::from("next.md"));
        assert!(flag_state.buffers.switch_to(0));

        let (flag_cells_11, flag_hb_11) = render_cells(&flag_state, Rect::new(0, 0, 11, 1));
        assert_eq!(flag_cells_11[10], "›");
        assert_eq!(flag_cells_11[9], " ");
        assert_eq!(
            flag_hb_11,
            vec![TabHitbox {
                rect: Rect::new(0, 0, 9, 1),
                buffer_index: 0,
            }]
        );
        assert!(
            flag_cells_11[0..10]
                .iter()
                .all(|sym| sym != "\u{1F1FA}" && sym != "\u{1F1F8}"),
            "found isolated half-flag in cells 0..10: {:?}",
            &flag_cells_11[0..10]
        );

        // 5. Narrow widths 0, 1, 2, 3 with both VS16 emoji and NFD combining-mark active filenames.
        for state in [&emoji_state, &nfd_state] {
            for width in [0u16, 1u16, 2u16, 3u16] {
                let (cells, hitboxes) = render_cells(state, Rect::new(0, 0, width, 1));
                if width >= 2 {
                    assert_eq!(
                        cells[(width - 1) as usize],
                        "›",
                        "expected right overflow indicator at width {width}, got {cells:?}"
                    );
                    for hb in &hitboxes {
                        assert!(
                            hb.rect.right() < width,
                            "hitbox {hb:?} overlaps overflow indicator at width {width}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn status_bar_measures_and_truncates_wide_and_grapheme_text() {
        let render_status_cells = |state: &EditorState, area: Rect| -> Vec<String> {
            let mut terminal =
                Terminal::new(TestBackend::new(area.right().max(1), area.bottom().max(1)))
                    .expect("status bar test terminal");
            terminal
                .draw(|frame| {
                    render_status_bar(frame, area, state);
                })
                .expect("draw status bar");
            let buf = terminal.backend().buffer();
            (area.x..area.right())
                .map(|x| buf[(x, area.y)].symbol().to_string())
                .collect()
        };

        let expected_right = "Ln 1, Col 1 │ WRAP │ SPC 4 │ en_US │ crt_amber ";

        // 1. Full-fit wide CJK + emoji status bar.
        let mut cjk_state = EditorState::new(AppConfig::default()).expect("default editor state");
        cjk_state.buffers.active_mut().document =
            scriptui_core::DocumentBuffer::empty_with_path(std::path::PathBuf::from("日本語.md"));
        cjk_state.status_message = Some("保存🔥".to_string());
        let cjk_cells = render_status_cells(&cjk_state, Rect::new(0, 0, 68, 1));
        assert_eq!(cjk_cells[21..68].concat(), expected_right);
        for expected in ["日", "本", "語", "保", "存", "🔥"] {
            assert!(
                cjk_cells[0..21].iter().any(|sym| sym == expected),
                "expected {expected:?} in cells 0..21, got {:?}",
                &cjk_cells[0..21]
            );
        }

        // 2. Left-truncation with VS16 emoji + regional indicator flags.
        let mut emoji_flag_state =
            EditorState::new(AppConfig::default()).expect("default editor state");
        let emoji_flag_name = format!("{}.md", "\u{2764}\u{FE0F}\u{1F1FA}\u{1F1F8}".repeat(4));
        emoji_flag_state.buffers.active_mut().document =
            scriptui_core::DocumentBuffer::empty_with_path(std::path::PathBuf::from(
                emoji_flag_name,
            ));
        emoji_flag_state.status_message = None;
        let emoji_flag_cells = render_status_cells(&emoji_flag_state, Rect::new(0, 0, 56, 1));
        assert_eq!(emoji_flag_cells[9..56].concat(), expected_right);
        assert!(
            emoji_flag_cells[0..9]
                .iter()
                .any(|sym| sym == "\u{2764}\u{FE0F}"),
            "expected VS16 heart in cells 0..9, got {:?}",
            &emoji_flag_cells[0..9]
        );
        assert!(
            emoji_flag_cells[0..9]
                .iter()
                .any(|sym| sym == "\u{1F1FA}\u{1F1F8}"),
            "expected flag in cells 0..9, got {:?}",
            &emoji_flag_cells[0..9]
        );
        for forbidden in ["\u{1F1FA}", "\u{1F1F8}", "\u{2764}", "\u{FE0F}"] {
            assert!(
                emoji_flag_cells.iter().all(|sym| sym != forbidden),
                "found split grapheme {forbidden:?} in cells: {emoji_flag_cells:?}"
            );
        }

        // 3. Left-truncation with NFD combining marks.
        let mut nfd_state = EditorState::new(AppConfig::default()).expect("default editor state");
        let nfd_name = format!("{}.md", "e\u{0301}".repeat(10));
        nfd_state.buffers.active_mut().document =
            scriptui_core::DocumentBuffer::empty_with_path(std::path::PathBuf::from(nfd_name));
        nfd_state.status_message = None;
        let nfd_cells = render_status_cells(&nfd_state, Rect::new(0, 0, 54, 1));
        assert_eq!(nfd_cells[7..54].concat(), expected_right);
        assert!(
            nfd_cells[0..7].iter().any(|sym| sym == "e\u{0301}"),
            "expected 'e\\u{{0301}}' in cells 0..7, got {:?}",
            &nfd_cells[0..7]
        );
        assert!(
            nfd_cells.iter().all(|sym| sym != "\u{0301}"),
            "found orphaned combining mark in cells: {nfd_cells:?}"
        );

        // 4. Narrow right-truncation and ultra-narrow widths.
        let mut narrow_state =
            EditorState::new(AppConfig::default()).expect("default editor state");
        narrow_state.theme.name = "\u{1F1FA}\u{1F1F8}\u{2764}\u{FE0F}テーマ".to_string();
        let expected_prefix = "Ln 1, Col 1 │ WRAP │ SPC 4 │ en_US │ ";
        let assert_no_split_graphemes = |cells: &[String], width: u16| {
            for forbidden in ["\u{1F1FA}", "\u{1F1F8}", "\u{2764}", "\u{FE0F}"] {
                assert!(
                    cells.iter().all(|sym| sym != forbidden),
                    "found split grapheme {forbidden:?} at width {width}: {cells:?}"
                );
            }
        };

        let cells_38 = render_status_cells(&narrow_state, Rect::new(0, 0, 38, 1));
        assert_eq!(cells_38[0..37].concat(), expected_prefix);
        assert_eq!(cells_38[37], " ");
        assert_no_split_graphemes(&cells_38, 38);

        let cells_40 = render_status_cells(&narrow_state, Rect::new(0, 0, 40, 1));
        assert_eq!(cells_40[0..37].concat(), expected_prefix);
        assert_eq!(cells_40[37], "\u{1F1FA}\u{1F1F8}");
        assert_eq!(cells_40[39], " ");
        assert_no_split_graphemes(&cells_40, 40);

        let cells_41 = render_status_cells(&narrow_state, Rect::new(0, 0, 41, 1));
        assert_eq!(cells_41[0..37].concat(), expected_prefix);
        assert_eq!(cells_41[37], "\u{1F1FA}\u{1F1F8}");
        assert_eq!(cells_41[39], "\u{2764}\u{FE0F}");
        assert_no_split_graphemes(&cells_41, 41);

        assert!(render_status_cells(&narrow_state, Rect::new(0, 0, 0, 1)).is_empty());
        assert_eq!(
            render_status_cells(&narrow_state, Rect::new(0, 0, 1, 1)),
            vec!["L"]
        );
        assert_eq!(
            render_status_cells(&narrow_state, Rect::new(0, 0, 2, 1)).concat(),
            "Ln"
        );
        assert_eq!(
            render_status_cells(&narrow_state, Rect::new(0, 0, 3, 1)).concat(),
            "Ln "
        );
    }
}
