use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};
use ratatui::Frame;
use scriptui_core::{EditorState, OverlayMode, ScriptuiResult};

use crate::chrome::sanitize_control_chars;
use crate::layout_tree::rgb_to_color;

pub fn centered_rect(area: Rect, max_width: u16, max_height: u16) -> Rect {
    let width = max_width.min(area.width);
    let height = max_height.min(area.height);
    let x = area.x + area.width.saturating_sub(width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    Rect::new(x, y, width, height)
}

fn modal_desired_width<I, S>(title: &str, lines: I, min_width: u16) -> u16
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let max_width = lines
        .into_iter()
        .map(|line| Span::raw(line.as_ref()).width())
        .max()
        .unwrap_or(0)
        .max(Span::raw(title).width());
    u16::try_from(max_width)
        .unwrap_or(u16::MAX)
        .saturating_add(4)
        .max(min_width)
}

pub fn render_spell_quick_fix(frame: &mut Frame, area: Rect, state: &EditorState) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let Some(popup) = &state.spell_popup else {
        return;
    };

    let word = sanitize_control_chars(&popup.diagnostic.word);
    let title = format!(" Spellcheck: {word} ");
    let mut items: Vec<String> = popup
        .suggestions
        .iter()
        .map(|s| sanitize_control_chars(s))
        .collect();
    items.push(format!("Add '{word}' to Personal Dictionary"));
    items.push(format!("Ignore '{word}' (Session)"));

    let desired_width = modal_desired_width(&title, &items, 40);
    let desired_height = u16::try_from(items.len())
        .unwrap_or(u16::MAX)
        .saturating_add(2);
    let modal_area = centered_rect(area, desired_width, desired_height);

    frame.render_widget(Clear, modal_area);

    let palette = &state.theme.palette;
    let bg = rgb_to_color(palette.surface);
    let base_style = Style::default().fg(rgb_to_color(palette.foreground)).bg(bg);
    let selected_style = Style::default()
        .fg(rgb_to_color(palette.background))
        .bg(rgb_to_color(palette.accent))
        .add_modifier(Modifier::BOLD);
    let border_style = Style::default()
        .fg(rgb_to_color(palette.border_focused))
        .bg(bg);

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(border_style)
        .style(base_style);
    let inner = block.inner(modal_area);
    frame.render_widget(block, modal_area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let selected = popup.selected_index.min(items.len().saturating_sub(1));
    let visible_rows = usize::from(inner.height);
    let scroll_offset = if selected < visible_rows {
        0
    } else {
        selected + 1 - visible_rows
    };

    let lines: Vec<Line> = items
        .iter()
        .enumerate()
        .skip(scroll_offset)
        .take(visible_rows)
        .map(|(idx, text)| {
            let style = if idx == selected {
                selected_style
            } else {
                base_style
            };
            Line::from(Span::styled(text.clone(), style))
        })
        .collect();

    let widget = Paragraph::new(lines).style(base_style);
    frame.render_widget(widget, inner);
}

pub fn handle_spell_quick_fix_key(key: KeyEvent, state: &mut EditorState) -> ScriptuiResult<bool> {
    if state.overlay != OverlayMode::SpellQuickFix {
        return Ok(false);
    }

    match key.code {
        KeyCode::Esc => {
            state.spell_popup = None;
            state.overlay = OverlayMode::None;
            Ok(true)
        }
        KeyCode::Up => {
            if let Some(popup) = &mut state.spell_popup {
                let total = popup.suggestions.len() + 2;
                let current = popup.selected_index.min(total - 1);
                popup.selected_index = current.saturating_sub(1);
            }
            Ok(true)
        }
        KeyCode::Down => {
            if let Some(popup) = &mut state.spell_popup {
                let total = popup.suggestions.len() + 2;
                popup.selected_index = (popup.selected_index + 1).min(total - 1);
            }
            Ok(true)
        }
        KeyCode::Enter => {
            let Some((selected, suggestion_count)) = state
                .spell_popup
                .as_ref()
                .map(|popup| (popup.selected_index, popup.suggestions.len()))
            else {
                state.overlay = OverlayMode::None;
                return Ok(true);
            };

            if selected < suggestion_count {
                state.apply_selected_spell_fix()?;
            } else if selected == suggestion_count {
                state.add_spell_popup_word_to_personal_dict();
            } else {
                state.ignore_spell_popup_word();
            }
            Ok(true)
        }
        _ => Ok(false),
    }
}

pub fn render_confirm_modal(frame: &mut Frame, area: Rect, state: &EditorState) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let (title, body) = match state.overlay {
        OverlayMode::ConfirmQuit => (
            " Unsaved Changes — Quit? ",
            "Discard unsaved changes and quit? [Y]es / [N]o",
        ),
        OverlayMode::ConfirmCloseBuffer => (
            " Unsaved Changes — Close Buffer? ",
            "Discard unsaved changes and close? [Y]es / [N]o",
        ),
        _ => return,
    };

    let desired_width = modal_desired_width(title, [body], 0);
    let modal_area = centered_rect(area, desired_width, 3);
    frame.render_widget(Clear, modal_area);

    let palette = &state.theme.palette;
    let bg = rgb_to_color(palette.surface);
    let base_style = Style::default().fg(rgb_to_color(palette.foreground)).bg(bg);
    let border_style = Style::default()
        .fg(rgb_to_color(palette.border_focused))
        .bg(bg);

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(border_style)
        .style(base_style);
    let inner = block.inner(modal_area);
    frame.render_widget(block, modal_area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let widget = Paragraph::new(Line::from(Span::styled(body, base_style))).style(base_style);
    frame.render_widget(widget, inner);
}

pub fn handle_confirm_modal_key(key: KeyEvent, state: &mut EditorState) -> bool {
    if !matches!(
        state.overlay,
        OverlayMode::ConfirmQuit | OverlayMode::ConfirmCloseBuffer
    ) {
        return false;
    }

    let disallowed_char_mods = KeyModifiers::CONTROL
        | KeyModifiers::ALT
        | KeyModifiers::SUPER
        | KeyModifiers::HYPER
        | KeyModifiers::META;

    match key.code {
        KeyCode::Char('y' | 'Y') if !key.modifiers.intersects(disallowed_char_mods) => {
            state.confirm_dirty_action(true);
            true
        }
        KeyCode::Enter if key.modifiers.is_empty() => {
            state.confirm_dirty_action(true);
            true
        }
        KeyCode::Char('n' | 'N') if !key.modifiers.intersects(disallowed_char_mods) => {
            state.confirm_dirty_action(false);
            true
        }
        KeyCode::Esc if key.modifiers.is_empty() => {
            state.confirm_dirty_action(false);
            true
        }
        _ => false,
    }
}

fn char_to_byte_idx(s: &str, char_idx: usize) -> usize {
    s.char_indices()
        .nth(char_idx)
        .map_or(s.len(), |(byte_idx, _)| byte_idx)
}

struct GraphemeCluster<'a> {
    symbol: &'a str,
    char_start: usize,
    char_end: usize,
    width: usize,
}

pub(crate) fn visible_input_spans(
    sanitized: &str,
    cursor: Option<usize>,
    max_cols: usize,
    focused: bool,
    text_style: Style,
    cursor_style: Style,
) -> Vec<Span<'static>> {
    if max_cols == 0 {
        return Vec::new();
    }

    let raw_span = Span::raw(sanitized);
    let mut clusters = Vec::new();
    let mut char_len = 0usize;
    for grapheme in raw_span.styled_graphemes(Style::default()) {
        let char_count = grapheme.symbol.chars().count();
        let char_start = char_len;
        let char_end = char_len + char_count;
        let width = Span::raw(grapheme.symbol).width();
        clusters.push(GraphemeCluster {
            symbol: grapheme.symbol,
            char_start,
            char_end,
            width,
        });
        char_len = char_end;
    }

    let cursor_pos = cursor.map_or(char_len, |idx| idx.min(char_len));

    if cursor_pos == char_len {
        if focused {
            let text_budget = max_cols - 1;
            let mut start = clusters.len();
            let mut used = 0usize;
            while start > 0 {
                let w = clusters[start - 1].width;
                if used.saturating_add(w) > text_budget {
                    break;
                }
                start -= 1;
                used = used.saturating_add(w);
            }

            let mut spans = Vec::with_capacity(2);
            if start < clusters.len() {
                let prefix: String = clusters[start..].iter().map(|c| c.symbol).collect();
                spans.push(Span::styled(prefix, text_style));
            }
            spans.push(Span::styled(" ", cursor_style));
            return spans;
        }

        let mut start = clusters.len();
        let mut used = 0usize;
        while start > 0 {
            let w = clusters[start - 1].width;
            if used.saturating_add(w) > max_cols {
                break;
            }
            start -= 1;
            used = used.saturating_add(w);
        }
        if start < clusters.len() {
            let slice: String = clusters[start..].iter().map(|c| c.symbol).collect();
            return vec![Span::styled(slice, text_style)];
        }
        return Vec::new();
    }

    let Some(cursor_cluster) = clusters
        .iter()
        .position(|c| cursor_pos >= c.char_start && cursor_pos < c.char_end)
    else {
        return Vec::new();
    };

    let cursor_width = clusters[cursor_cluster].width;
    if cursor_width > max_cols {
        return Vec::new();
    }

    let mut start = cursor_cluster;
    let mut end = cursor_cluster + 1;
    let mut used = cursor_width;

    while start > 0 {
        let w = clusters[start - 1].width;
        if used.saturating_add(w) > max_cols {
            break;
        }
        start -= 1;
        used = used.saturating_add(w);
    }

    while end < clusters.len() {
        let w = clusters[end].width;
        if used.saturating_add(w) > max_cols {
            break;
        }
        end += 1;
        used = used.saturating_add(w);
    }

    if !focused {
        let slice: String = clusters[start..end].iter().map(|c| c.symbol).collect();
        return vec![Span::styled(slice, text_style)];
    }

    let mut spans = Vec::with_capacity(3);
    if start < cursor_cluster {
        let prefix: String = clusters[start..cursor_cluster]
            .iter()
            .map(|c| c.symbol)
            .collect();
        spans.push(Span::styled(prefix, text_style));
    }
    spans.push(Span::styled(
        clusters[cursor_cluster].symbol.to_string(),
        cursor_style,
    ));
    if cursor_cluster + 1 < end {
        let suffix: String = clusters[cursor_cluster + 1..end]
            .iter()
            .map(|c| c.symbol)
            .collect();
        spans.push(Span::styled(suffix, text_style));
    }
    spans
}

pub fn render_file_prompt(frame: &mut Frame, area: Rect, state: &EditorState) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let title = match state.overlay {
        OverlayMode::OpenFilePrompt => " Open File ",
        OverlayMode::SaveAsPrompt => " Save As ",
        _ => return,
    };

    let modal_area = centered_rect(area, 60, 3);
    frame.render_widget(Clear, modal_area);

    let palette = &state.theme.palette;
    let bg = rgb_to_color(palette.surface);
    let base_style = Style::default().fg(rgb_to_color(palette.foreground)).bg(bg);
    let cursor_style = Style::default()
        .fg(rgb_to_color(palette.cursor_fg))
        .bg(rgb_to_color(palette.cursor_bg));
    let border_style = Style::default()
        .fg(rgb_to_color(palette.border_focused))
        .bg(bg);

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(border_style)
        .style(base_style);
    let inner = block.inner(modal_area);
    frame.render_widget(block, modal_area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let sanitized_input = sanitize_control_chars(&state.file_prompt_input);
    let spans = visible_input_spans(
        &sanitized_input,
        state.file_prompt_cursor,
        usize::from(inner.width),
        true,
        base_style,
        cursor_style,
    );
    let widget = Paragraph::new(Line::from(spans)).style(base_style);
    frame.render_widget(widget, inner);
}

pub fn handle_file_prompt_key(key: KeyEvent, state: &mut EditorState) -> ScriptuiResult<bool> {
    if !matches!(
        state.overlay,
        OverlayMode::OpenFilePrompt | OverlayMode::SaveAsPrompt
    ) {
        return Ok(false);
    }

    let disallowed_mods = KeyModifiers::CONTROL
        | KeyModifiers::ALT
        | KeyModifiers::SUPER
        | KeyModifiers::HYPER
        | KeyModifiers::META;
    let unmodified = !key.modifiers.intersects(disallowed_mods);

    match key.code {
        KeyCode::Esc => {
            state.overlay = OverlayMode::None;
            state.file_prompt_cursor = None;
            Ok(true)
        }
        KeyCode::Left if unmodified => {
            let len = state.file_prompt_input.chars().count();
            let pos = state.file_prompt_cursor.map_or(len, |idx| idx.min(len));
            let new_pos = pos.saturating_sub(1);
            state.file_prompt_cursor = if new_pos == len { None } else { Some(new_pos) };
            Ok(true)
        }
        KeyCode::Right if unmodified => {
            let len = state.file_prompt_input.chars().count();
            let pos = state.file_prompt_cursor.map_or(len, |idx| idx.min(len));
            let new_pos = (pos + 1).min(len);
            state.file_prompt_cursor = if new_pos == len { None } else { Some(new_pos) };
            Ok(true)
        }
        KeyCode::Home if unmodified => {
            let len = state.file_prompt_input.chars().count();
            state.file_prompt_cursor = if len == 0 { None } else { Some(0) };
            Ok(true)
        }
        KeyCode::End if unmodified => {
            state.file_prompt_cursor = None;
            Ok(true)
        }
        KeyCode::Backspace if unmodified => {
            let len = state.file_prompt_input.chars().count();
            let pos = state.file_prompt_cursor.map_or(len, |idx| idx.min(len));
            if pos > 0 {
                let remove_pos = pos - 1;
                let byte_idx = char_to_byte_idx(&state.file_prompt_input, remove_pos);
                state.file_prompt_input.remove(byte_idx);
                let new_len = len - 1;
                state.file_prompt_cursor = if remove_pos == new_len {
                    None
                } else {
                    Some(remove_pos)
                };
            }
            Ok(true)
        }
        KeyCode::Delete if unmodified => {
            let len = state.file_prompt_input.chars().count();
            let pos = state.file_prompt_cursor.map_or(len, |idx| idx.min(len));
            if pos < len {
                let byte_idx = char_to_byte_idx(&state.file_prompt_input, pos);
                state.file_prompt_input.remove(byte_idx);
                let new_len = len - 1;
                state.file_prompt_cursor = if pos >= new_len { None } else { Some(pos) };
            } else {
                state.file_prompt_cursor = None;
            }
            Ok(true)
        }
        KeyCode::Char(c) if unmodified => {
            let len = state.file_prompt_input.chars().count();
            let pos = state.file_prompt_cursor.map_or(len, |idx| idx.min(len));
            if pos == len {
                state.file_prompt_input.push(c);
                state.file_prompt_cursor = None;
            } else {
                let byte_idx = char_to_byte_idx(&state.file_prompt_input, pos);
                state.file_prompt_input.insert(byte_idx, c);
                state.file_prompt_cursor = Some(pos + 1);
            }
            Ok(true)
        }
        KeyCode::Enter => {
            let path = state.file_prompt_input.trim().to_string();
            if !path.is_empty() {
                match state.overlay {
                    OverlayMode::OpenFilePrompt => {
                        state.open_file(&PathBuf::from(&path))?;
                        state.status_message = Some(format!("Opened {path}"));
                        state.overlay = OverlayMode::None;
                        state.file_prompt_cursor = None;
                    }
                    OverlayMode::SaveAsPrompt => {
                        let active = state.buffers.active_mut();
                        active.document.save_as_atomic(PathBuf::from(&path))?;
                        active.history.mark_saved();
                        state.status_message = Some(format!("Saved {path}"));
                        state.overlay = OverlayMode::None;
                        state.file_prompt_cursor = None;
                    }
                    _ => {}
                }
            }
            Ok(true)
        }
        _ => Ok(false),
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use ratatui::backend::TestBackend;
    use ratatui::layout::Rect;
    use ratatui::Terminal;
    use scriptui_core::{Action, AppConfig, EditorState, OverlayMode};
    use tempfile::tempdir;

    use super::*;

    fn buffer_to_string(terminal: &Terminal<TestBackend>, width: u16, height: u16) -> String {
        let buf = terminal.backend().buffer();
        (0..height)
            .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn spell_popup_confirm_modal_and_save_as_prompt_roundtrip() {
        let mut state = EditorState::new(AppConfig::default()).unwrap();
        state.insert_text("hello wrld");
        assert!(state.open_spell_quick_fix_at_cursor());
        assert_eq!(state.overlay, OverlayMode::SpellQuickFix);

        let backend = TestBackend::new(70, 16);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                render_spell_quick_fix(frame, Rect::new(0, 0, 70, 16), &state);
            })
            .unwrap();
        let screen = buffer_to_string(&terminal, 70, 16);
        assert!(
            screen.contains("Add 'wrld' to Personal Dictionary"),
            "spell popup screen did not contain expected action:\n{screen}"
        );

        let suggestions_len = state.spell_popup.as_ref().unwrap().suggestions.len();
        for _ in 0..=suggestions_len {
            let handled = handle_spell_quick_fix_key(
                KeyEvent::new(KeyCode::Down, KeyModifiers::NONE),
                &mut state,
            )
            .unwrap();
            assert!(handled);
        }
        let handled = handle_spell_quick_fix_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut state,
        )
        .unwrap();
        assert!(handled);
        assert_eq!(state.overlay, OverlayMode::None);
        assert!(state.spell_popup.is_none());
        let remaining_diags = state
            .spell_engine
            .as_ref()
            .unwrap()
            .check_document("hello wrld", &[]);
        assert!(
            remaining_diags.is_empty(),
            "expected 'wrld' to be ignored, got: {remaining_diags:?}"
        );

        assert!(state.buffers.active().document.is_dirty());
        state.dispatch(Action::Quit).unwrap();
        assert_eq!(state.overlay, OverlayMode::ConfirmQuit);
        assert!(!state.should_quit);

        terminal
            .draw(|frame| {
                render_confirm_modal(frame, Rect::new(0, 0, 70, 16), &state);
            })
            .unwrap();
        let confirm_screen = buffer_to_string(&terminal, 70, 16);
        assert!(
            confirm_screen.contains("Unsaved Changes"),
            "confirm modal screen did not contain title:\n{confirm_screen}"
        );

        assert!(handle_confirm_modal_key(
            KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE),
            &mut state
        ));
        assert!(state.should_quit);
        assert_eq!(state.overlay, OverlayMode::None);

        let dir = tempdir().unwrap();
        let target_path = dir.path().join("saved_note.md");
        let target_str = target_path.to_string_lossy().to_string();

        state.overlay = OverlayMode::SaveAsPrompt;
        state.file_prompt_input.clear();
        for ch in target_str.chars() {
            let handled = handle_file_prompt_key(
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE),
                &mut state,
            )
            .unwrap();
            assert!(handled);
        }

        terminal
            .draw(|frame| {
                render_file_prompt(frame, Rect::new(0, 0, 70, 16), &state);
            })
            .unwrap();
        let prompt_screen = buffer_to_string(&terminal, 70, 16);
        assert!(
            prompt_screen.contains("Save As"),
            "file prompt screen did not contain title:\n{prompt_screen}"
        );

        let handled = handle_file_prompt_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut state,
        )
        .unwrap();
        assert!(handled);
        assert_eq!(state.overlay, OverlayMode::None);
        assert!(target_path.exists());
        let saved = std::fs::read_to_string(&target_path).unwrap();
        assert_eq!(saved, "hello wrld");
    }

    #[test]
    fn modals_ignore_super_hyper_meta_and_modified_confirm_keys() {
        let mut state = EditorState::new(AppConfig::default()).unwrap();
        state.overlay = OverlayMode::OpenFilePrompt;
        state.file_prompt_input.clear();

        for key in [
            KeyEvent::new(KeyCode::Char('s'), KeyModifiers::SUPER),
            KeyEvent::new(KeyCode::Char('a'), KeyModifiers::HYPER),
            KeyEvent::new(KeyCode::Char('b'), KeyModifiers::META),
        ] {
            let handled = handle_file_prompt_key(key, &mut state).unwrap();
            assert!(!handled, "expected {key:?} to be ignored by file prompt");
            assert!(state.file_prompt_input.is_empty());
        }

        let handled = handle_file_prompt_key(
            KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE),
            &mut state,
        )
        .unwrap();
        assert!(handled);
        assert_eq!(state.file_prompt_input, "a");

        state.overlay = OverlayMode::ConfirmQuit;
        for key in [
            KeyEvent::new(KeyCode::Char('y'), KeyModifiers::CONTROL),
            KeyEvent::new(KeyCode::Char('y'), KeyModifiers::SUPER),
            KeyEvent::new(KeyCode::Char('n'), KeyModifiers::ALT),
            KeyEvent::new(KeyCode::Enter, KeyModifiers::CONTROL),
        ] {
            assert!(
                !handle_confirm_modal_key(key, &mut state),
                "expected {key:?} to be ignored by confirm modal"
            );
            assert_eq!(state.overlay, OverlayMode::ConfirmQuit);
        }

        assert!(handle_confirm_modal_key(
            KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE),
            &mut state,
        ));
        assert_eq!(state.overlay, OverlayMode::None);
    }

    #[test]
    fn modals_sanitize_control_chars_in_spell_and_file_prompts() {
        let mut state = EditorState::new(AppConfig::default()).expect("default editor state");
        state.overlay = OverlayMode::SpellQuickFix;
        state.spell_popup = Some(scriptui_core::SpellQuickFixState {
            diagnostic: scriptui_core::SpellDiagnostic {
                line: 0,
                col_start: 0,
                col_end: 8,
                byte_start: 0,
                byte_end: 8,
                word: "\x1b[31mwrld".to_string(),
            },
            suggestions: vec!["\x1b[31mworld\x07".to_string()],
            selected_index: 0,
        });

        for (width, height) in [(60u16, 10u16), (24u16, 6u16)] {
            let mut terminal =
                Terminal::new(TestBackend::new(width, height)).expect("spell test terminal");
            terminal
                .draw(|frame| {
                    render_spell_quick_fix(frame, Rect::new(0, 0, width, height), &state);
                })
                .expect("draw spell modal");

            let buf = terminal.backend().buffer();
            let mut screen = String::new();
            for y in 0..height {
                for x in 0..width {
                    let sym = buf[(x, y)].symbol();
                    assert!(
                        !sym.chars().any(char::is_control),
                        "spell modal cell ({x}, {y}) at {width}x{height} contained control char: {sym:?}"
                    );
                    screen.push_str(sym);
                }
                screen.push('\n');
            }
            if width == 60 {
                assert!(
                    screen.contains("world"),
                    "expected 'world' in spell modal at {width}x{height}:\n{screen}"
                );
            }
        }

        state.overlay = OverlayMode::OpenFilePrompt;
        state.file_prompt_input = "/tmp/a\x1b[2J\x07b.md".to_string();

        for (width, height) in [(60u16, 10u16), (24u16, 6u16)] {
            let mut terminal =
                Terminal::new(TestBackend::new(width, height)).expect("file prompt test terminal");
            terminal
                .draw(|frame| {
                    render_file_prompt(frame, Rect::new(0, 0, width, height), &state);
                })
                .expect("draw file prompt modal");

            let buf = terminal.backend().buffer();
            let mut screen = String::new();
            for y in 0..height {
                for x in 0..width {
                    let sym = buf[(x, y)].symbol();
                    assert!(
                        !sym.chars().any(char::is_control),
                        "file prompt cell ({x}, {y}) at {width}x{height} contained control char: {sym:?}"
                    );
                    screen.push_str(sym);
                }
                screen.push('\n');
            }
            if width == 60 {
                assert!(
                    screen.contains("b.md"),
                    "expected 'b.md' in file prompt at {width}x{height}:\n{screen}"
                );
            }
        }
    }

    #[test]
    fn file_prompt_supports_cursor_editing_and_horizontal_scroll() {
        let mut state = EditorState::new(AppConfig::default()).expect("default editor state");
        state.overlay = OverlayMode::SaveAsPrompt;
        state.file_prompt_input.clear();
        state.file_prompt_cursor = None;

        for ch in ['a', 'b', 'c', 'd'] {
            assert!(handle_file_prompt_key(
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE),
                &mut state,
            )
            .expect("char input"));
        }
        for key in [
            KeyEvent::new(KeyCode::Left, KeyModifiers::NONE),
            KeyEvent::new(KeyCode::Left, KeyModifiers::NONE),
            KeyEvent::new(KeyCode::Char('X'), KeyModifiers::SHIFT),
        ] {
            assert!(handle_file_prompt_key(key, &mut state).expect("mid-string insert"));
        }
        assert_eq!(state.file_prompt_input, "abXcd");

        assert!(handle_file_prompt_key(
            KeyEvent::new(KeyCode::Home, KeyModifiers::NONE),
            &mut state,
        )
        .expect("home"));
        assert!(handle_file_prompt_key(
            KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE),
            &mut state,
        )
        .expect("delete"));
        assert_eq!(state.file_prompt_input, "bXcd");

        assert!(handle_file_prompt_key(
            KeyEvent::new(KeyCode::End, KeyModifiers::NONE),
            &mut state,
        )
        .expect("end"));
        assert!(handle_file_prompt_key(
            KeyEvent::new(KeyCode::Char('Z'), KeyModifiers::SHIFT),
            &mut state,
        )
        .expect("append Z"));
        assert_eq!(state.file_prompt_input, "bXcdZ");

        state.file_prompt_input.clear();
        state.file_prompt_cursor = None;
        let long_path = format!("{}/tail.md", "/dir/sub".repeat(8));
        assert!(long_path.chars().count() >= 70);
        for ch in long_path.chars() {
            assert!(handle_file_prompt_key(
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE),
                &mut state,
            )
            .expect("type long path"));
        }

        let mut terminal = Terminal::new(TestBackend::new(20, 5)).expect("narrow terminal");
        terminal
            .draw(|frame| {
                render_file_prompt(frame, Rect::new(0, 0, 20, 5), &state);
            })
            .expect("render narrow file prompt");
        let screen = buffer_to_string(&terminal, 20, 5);
        assert!(
            screen.contains("tail.md"),
            "expected narrow file prompt to scroll and show 'tail.md':\n{screen}"
        );

        state.file_prompt_input = "/tmp/café/日本語/tail.md".to_string();
        state.file_prompt_cursor = Some(6);
        for (width, height) in [(0u16, 0u16), (1u16, 1u16), (20u16, 5u16)] {
            let mut narrow =
                Terminal::new(TestBackend::new(width.max(1), height.max(1))).expect("narrow");
            narrow
                .draw(|frame| {
                    render_file_prompt(frame, Rect::new(0, 0, width, height), &state);
                })
                .expect("narrow UTF-8 render");
        }
    }

    #[test]
    fn file_prompt_display_width_scroll_and_cursor_highlight() {
        let mut state = EditorState::new(AppConfig::default()).expect("default editor state");
        state.overlay = OverlayMode::OpenFilePrompt;
        let cursor_fg = rgb_to_color(state.theme.palette.cursor_fg);
        let cursor_bg = rgb_to_color(state.theme.palette.cursor_bg);
        let surface_bg = rgb_to_color(state.theme.palette.surface);

        let cjk_input = format!("{}終", "日".repeat(13));
        assert_eq!(cjk_input.chars().count(), 14);
        state.file_prompt_input = cjk_input;
        state.file_prompt_cursor = None;

        let mut terminal = Terminal::new(TestBackend::new(20, 5)).expect("20x5 terminal");
        terminal
            .draw(|frame| {
                render_file_prompt(frame, Rect::new(0, 0, 20, 5), &state);
            })
            .expect("render CJK file prompt");
        let buf = terminal.backend().buffer();
        let inner_y = 2u16;
        let end_char_x = (1u16..19u16)
            .find(|&x| buf[(x, inner_y)].symbol() == "終")
            .expect("expected '終' to be visible inside inner row");
        let cursor_x = end_char_x + 2;
        assert!(
            cursor_x < 19,
            "expected trailing cursor cell inside inner width, got x={cursor_x}"
        );
        assert_eq!(buf[(cursor_x, inner_y)].bg, cursor_bg);
        assert_eq!(buf[(cursor_x, inner_y)].fg, cursor_fg);
        assert_eq!(buf[(19, inner_y)].symbol(), "│");

        state.file_prompt_input = "abcde".to_string();
        state.file_prompt_cursor = Some(2);
        terminal
            .draw(|frame| {
                render_file_prompt(frame, Rect::new(0, 0, 20, 5), &state);
            })
            .expect("render mid-string cursor file prompt");
        let buf = terminal.backend().buffer();
        let b_x = (1u16..19u16)
            .find(|&x| buf[(x, inner_y)].symbol() == "b")
            .expect("expected 'b' in inner row");
        let c_x = (1u16..19u16)
            .find(|&x| buf[(x, inner_y)].symbol() == "c")
            .expect("expected 'c' in inner row");
        let d_x = (1u16..19u16)
            .find(|&x| buf[(x, inner_y)].symbol() == "d")
            .expect("expected 'd' in inner row");
        assert_eq!(buf[(c_x, inner_y)].bg, cursor_bg);
        assert_eq!(buf[(c_x, inner_y)].fg, cursor_fg);
        assert_eq!(buf[(b_x, inner_y)].bg, surface_bg);
        assert_eq!(buf[(d_x, inner_y)].bg, surface_bg);

        state.file_prompt_input = format!("{}終", "日".repeat(13));
        for cursor in [None, Some(0), Some(13)] {
            state.file_prompt_cursor = cursor;
            for (width, height) in [(0u16, 0u16), (1u16, 1u16), (3u16, 3u16)] {
                let mut narrow = Terminal::new(TestBackend::new(width.max(1), height.max(1)))
                    .expect("narrow CJK terminal");
                narrow
                    .draw(|frame| {
                        render_file_prompt(frame, Rect::new(0, 0, width, height), &state);
                    })
                    .expect("render narrow CJK file prompt");
            }
        }
    }

    #[test]
    fn visible_input_spans_handles_combining_marks_and_vs16_emoji() {
        let mut state = EditorState::new(AppConfig::default()).expect("default editor state");
        state.overlay = OverlayMode::OpenFilePrompt;
        let cursor_fg = rgb_to_color(state.theme.palette.cursor_fg);
        let cursor_bg = rgb_to_color(state.theme.palette.cursor_bg);
        let surface_bg = rgb_to_color(state.theme.palette.surface);
        let base_style = Style::default()
            .fg(rgb_to_color(state.theme.palette.foreground))
            .bg(surface_bg);
        let cursor_style = Style::default().fg(cursor_fg).bg(cursor_bg);
        let inner_y = 2u16;

        // 1. NFD combining mark stays intact under cursor for both Some(0) and Some(1)
        state.file_prompt_input = "e\u{0301}x".to_string();
        let mut terminal = Terminal::new(TestBackend::new(20, 5)).expect("20x5 terminal");
        for cursor in [Some(0), Some(1)] {
            state.file_prompt_cursor = cursor;
            terminal
                .draw(|frame| {
                    render_file_prompt(frame, Rect::new(0, 0, 20, 5), &state);
                })
                .expect("render NFD file prompt");
            let buf = terminal.backend().buffer();
            let cluster_x = (1u16..19u16)
                .find(|&x| buf[(x, inner_y)].symbol() == "e\u{0301}")
                .expect("expected combining cluster 'e\\u{0301}' inside inner row");
            assert_eq!(buf[(cluster_x, inner_y)].bg, cursor_bg);
            assert_eq!(buf[(cluster_x, inner_y)].fg, cursor_fg);
            assert_eq!(buf[(cluster_x + 1, inner_y)].symbol(), "x");
            assert_eq!(buf[(cluster_x + 1, inner_y)].bg, surface_bg);
        }

        // 2. 10 VS16 heart clusters + "Z" (21 display cols) scrolls without clipping border
        state.file_prompt_input = format!("{}Z", "\u{2764}\u{FE0F}".repeat(10));
        state.file_prompt_cursor = None;
        terminal
            .draw(|frame| {
                render_file_prompt(frame, Rect::new(0, 0, 20, 5), &state);
            })
            .expect("render VS16 heart file prompt");
        let buf = terminal.backend().buffer();
        let z_x = (1u16..19u16)
            .find(|&x| buf[(x, inner_y)].symbol() == "Z")
            .expect("expected 'Z' inside inner row");
        let cursor_x = z_x + 1;
        assert!(
            cursor_x < 19,
            "expected trailing cursor cell inside inner width, got x={cursor_x}"
        );
        assert_eq!(buf[(cursor_x, inner_y)].bg, cursor_bg);
        assert_eq!(buf[(cursor_x, inner_y)].fg, cursor_fg);
        assert_eq!(buf[(19, inner_y)].symbol(), "│");

        // 3. Direct helper calls never orphan combining marks during narrow clipping
        let unfocused = visible_input_spans("a\u{0301}b", None, 1, false, base_style, cursor_style);
        let unfocused_text: String = unfocused.iter().map(|s| s.content.as_ref()).collect();
        assert!(
            unfocused_text.contains('b'),
            "expected 'b' in unfocused spans: {unfocused_text:?}"
        );
        assert!(
            !unfocused_text.contains('\u{0301}'),
            "unexpected orphaned combining mark in unfocused spans: {unfocused_text:?}"
        );

        let focused = visible_input_spans("a\u{0301}b", None, 2, true, base_style, cursor_style);
        let focused_text: String = focused.iter().map(|s| s.content.as_ref()).collect();
        assert!(
            focused_text.contains('b'),
            "expected 'b' in focused spans: {focused_text:?}"
        );
        assert!(
            !focused_text.contains('\u{0301}'),
            "unexpected orphaned combining mark in focused spans: {focused_text:?}"
        );

        // 4. Narrow and zero-sized renders never panic
        for sample in ["e\u{0301}x", "\u{2764}\u{FE0F}"] {
            state.file_prompt_input = sample.to_string();
            for cursor in [None, Some(0), Some(1)] {
                state.file_prompt_cursor = cursor;
                for (width, height) in [(0u16, 0u16), (1u16, 1u16), (3u16, 3u16)] {
                    let mut narrow = Terminal::new(TestBackend::new(width.max(1), height.max(1)))
                        .expect("narrow terminal");
                    narrow
                        .draw(|frame| {
                            render_file_prompt(frame, Rect::new(0, 0, width, height), &state);
                        })
                        .expect("render narrow grapheme file prompt");
                }
            }
        }
    }

    #[test]
    fn spell_popup_and_confirm_modal_size_by_unicode_display_width() {
        // 1. Direct modal_desired_width checks
        let wide_cjk_line = "日".repeat(25);
        assert_eq!(
            modal_desired_width(" Spellcheck: test ", [wide_cjk_line.as_str()], 40),
            54
        );

        let wide_emoji_title = format!("{} ", " 🔥".repeat(12));
        assert_eq!(modal_desired_width(&wide_emoji_title, ["ok"], 0), 41);

        let nfd_combining_line = "e\u{0301}".repeat(30);
        assert_eq!(
            modal_desired_width(" T ", [nfd_combining_line.as_str()], 0),
            34
        );

        let find_modal_bounds = |buf: &ratatui::buffer::Buffer,
                                 width: u16,
                                 height: u16|
         -> (u16, u16, u16, u16) {
            let top_y = (0..height)
                .find(|&y| {
                    (0..width).any(|x| buf[(x, y)].symbol() == "┌")
                        && (0..width).any(|x| buf[(x, y)].symbol() == "┐")
                })
                .expect("expected modal top border row with '┌' and '┐'");
            let left_x = (0..width)
                .find(|&x| buf[(x, top_y)].symbol() == "┌")
                .expect("expected '┌'");
            let right_x = (0..width)
                .rfind(|&x| buf[(x, top_y)].symbol() == "┐")
                .expect("expected '┐'");
            let bottom_y = (top_y..height)
                .find(|&y| buf[(left_x, y)].symbol() == "└" && buf[(right_x, y)].symbol() == "┘")
                .expect("expected modal bottom border row with '└' and '┘'");
            (left_x, right_x, top_y, bottom_y)
        };

        let inner_row_text =
            |buf: &ratatui::buffer::Buffer, left_x: u16, right_x: u16, y: u16| -> String {
                assert_eq!(buf[(left_x, y)].symbol(), "│");
                assert_eq!(buf[(right_x, y)].symbol(), "│");
                let mut text = String::new();
                let mut x = left_x + 1;
                while x < right_x {
                    let sym = buf[(x, y)].symbol();
                    let cell_width = Span::raw(sym).width().max(1);
                    text.push_str(sym);
                    x = x.saturating_add(u16::try_from(cell_width).unwrap_or(1));
                }
                text
            };

        // 2. Real render_spell_quick_fix via TestBackend (80x16)
        let mut state = EditorState::new(AppConfig::default()).expect("default editor state");
        let wide_word = "日本語テスト漢字単語文字列";
        let wide_suggestion = "提案候補".repeat(7);
        state.overlay = OverlayMode::SpellQuickFix;
        state.spell_popup = Some(scriptui_core::SpellQuickFixState {
            diagnostic: scriptui_core::SpellDiagnostic {
                line: 0,
                col_start: 0,
                col_end: wide_word.chars().count(),
                byte_start: 0,
                byte_end: wide_word.len(),
                word: wide_word.to_string(),
            },
            suggestions: vec![wide_suggestion.clone()],
            selected_index: 0,
        });

        let mut spell_terminal =
            Terminal::new(TestBackend::new(80, 16)).expect("spell test terminal");
        spell_terminal
            .draw(|frame| {
                render_spell_quick_fix(frame, Rect::new(0, 0, 80, 16), &state);
            })
            .expect("render spell quick fix");
        let spell_buf = spell_terminal.backend().buffer();
        let (left_x, right_x, top_y, bottom_y) = find_modal_bounds(spell_buf, 80, 16);
        assert_eq!(
            right_x - left_x + 1,
            60,
            "expected spell popup modal width 60 (56 + 4)"
        );
        let inner_rows: Vec<String> = ((top_y + 1)..bottom_y)
            .map(|y| inner_row_text(spell_buf, left_x, right_x, y))
            .collect();
        let expected_add_action = format!("Add '{wide_word}' to Personal Dictionary");
        assert!(
            inner_rows.iter().any(|row| row.contains(&wide_suggestion)),
            "expected full wide suggestion in inner rows: {inner_rows:?}"
        );
        assert!(
            inner_rows
                .iter()
                .any(|row| row.contains(&expected_add_action)),
            "expected full add-to-dictionary action in inner rows: {inner_rows:?}"
        );

        // 3. Real render_confirm_modal via TestBackend (70x16)
        let mut confirm_terminal =
            Terminal::new(TestBackend::new(70, 16)).expect("confirm test terminal");
        for (mode, expected_width, expected_body) in [
            (
                OverlayMode::ConfirmQuit,
                50u16,
                "Discard unsaved changes and quit? [Y]es / [N]o",
            ),
            (
                OverlayMode::ConfirmCloseBuffer,
                51u16,
                "Discard unsaved changes and close? [Y]es / [N]o",
            ),
        ] {
            state.overlay = mode;
            confirm_terminal
                .draw(|frame| {
                    render_confirm_modal(frame, Rect::new(0, 0, 70, 16), &state);
                })
                .expect("render confirm modal");
            let buf = confirm_terminal.backend().buffer();
            let (c_left, c_right, c_top, c_bottom) = find_modal_bounds(buf, 70, 16);
            assert_eq!(
                c_right - c_left + 1,
                expected_width,
                "unexpected confirm modal width for {mode:?}"
            );
            let body_row = inner_row_text(buf, c_left, c_right, c_top + 1);
            assert_eq!(c_bottom, c_top + 2);
            assert!(
                body_row.contains(expected_body),
                "expected full confirm body '{expected_body}' in '{body_row}'"
            );
        }

        // 4. Narrow and zero-sized renders never panic and clamp borders at (12, 5)
        for (width, height) in [(0u16, 0u16), (1u16, 1u16), (3u16, 3u16), (12u16, 5u16)] {
            state.overlay = OverlayMode::SpellQuickFix;
            let mut narrow_spell =
                Terminal::new(TestBackend::new(width.max(1), height.max(1))).expect("narrow spell");
            narrow_spell
                .draw(|frame| {
                    render_spell_quick_fix(frame, Rect::new(0, 0, width, height), &state);
                })
                .expect("render narrow spell modal");
            if (width, height) == (12, 5) {
                let buf = narrow_spell.backend().buffer();
                let (n_left, n_right, n_top, n_bottom) = find_modal_bounds(buf, width, height);
                assert_eq!(buf[(n_left, n_top)].symbol(), "┌");
                assert_eq!(buf[(n_right, n_top)].symbol(), "┐");
                assert_eq!(buf[(n_left, n_bottom)].symbol(), "└");
                assert_eq!(buf[(n_right, n_bottom)].symbol(), "┘");
            }

            state.overlay = OverlayMode::ConfirmQuit;
            let mut narrow_confirm = Terminal::new(TestBackend::new(width.max(1), height.max(1)))
                .expect("narrow confirm");
            narrow_confirm
                .draw(|frame| {
                    render_confirm_modal(frame, Rect::new(0, 0, width, height), &state);
                })
                .expect("render narrow confirm modal");
            if (width, height) == (12, 5) {
                let buf = narrow_confirm.backend().buffer();
                let (n_left, n_right, n_top, n_bottom) = find_modal_bounds(buf, width, height);
                assert_eq!(buf[(n_left, n_top)].symbol(), "┌");
                assert_eq!(buf[(n_right, n_top)].symbol(), "┐");
                assert_eq!(buf[(n_left, n_bottom)].symbol(), "└");
                assert_eq!(buf[(n_right, n_bottom)].symbol(), "┘");
            }
        }
    }
}
