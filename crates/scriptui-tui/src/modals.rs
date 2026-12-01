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

    let max_item_len = items
        .iter()
        .map(|item| item.chars().count())
        .max()
        .unwrap_or(0)
        .max(title.chars().count());
    let desired_width = u16::try_from(max_item_len)
        .unwrap_or(u16::MAX)
        .saturating_add(4)
        .max(40);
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

    let desired_width = u16::try_from(body.chars().count().max(title.chars().count()))
        .unwrap_or(u16::MAX)
        .saturating_add(4);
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

fn char_display_width(ch: char) -> usize {
    let mut buf = [0u8; 4];
    let ch_str: &str = ch.encode_utf8(&mut buf);
    Span::raw(ch_str).width()
}

pub(crate) fn visible_input_spans(
    sanitized: &str,
    cursor: Option<usize>,
    max_cols: usize,
    base_style: Style,
    cursor_style: Style,
) -> Vec<Span<'static>> {
    if max_cols == 0 {
        return Vec::new();
    }

    let chars: Vec<char> = sanitized.chars().collect();
    let widths: Vec<usize> = chars.iter().map(|&ch| char_display_width(ch)).collect();
    let len = chars.len();
    let cursor_pos = cursor.map_or(len, |idx| idx.min(len));

    if cursor_pos == len {
        let text_budget = max_cols - 1;
        let mut start = len;
        let mut used = 0usize;
        while start > 0 {
            let w = widths[start - 1];
            if used.saturating_add(w) > text_budget {
                break;
            }
            start -= 1;
            used = used.saturating_add(w);
        }

        let mut spans = Vec::with_capacity(2);
        if start < len {
            let prefix: String = chars[start..len].iter().collect();
            spans.push(Span::styled(prefix, base_style));
        }
        spans.push(Span::styled(" ", cursor_style));
        return spans;
    }

    if widths[cursor_pos] > max_cols {
        return Vec::new();
    }

    let mut start = cursor_pos;
    let mut end = cursor_pos + 1;
    let mut used = widths[cursor_pos];

    while start > 0 {
        let w = widths[start - 1];
        if used.saturating_add(w) > max_cols {
            break;
        }
        start -= 1;
        used = used.saturating_add(w);
    }

    while end < len {
        let w = widths[end];
        if used.saturating_add(w) > max_cols {
            break;
        }
        end += 1;
        used = used.saturating_add(w);
    }

    let mut spans = Vec::with_capacity(3);
    if start < cursor_pos {
        let prefix: String = chars[start..cursor_pos].iter().collect();
        spans.push(Span::styled(prefix, base_style));
    }
    spans.push(Span::styled(chars[cursor_pos].to_string(), cursor_style));
    if cursor_pos + 1 < end {
        let suffix: String = chars[cursor_pos + 1..end].iter().collect();
        spans.push(Span::styled(suffix, base_style));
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
}
