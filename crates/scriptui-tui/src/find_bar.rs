use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;
use scriptui_core::{Action, EditorState, OverlayMode, ScriptuiError, ScriptuiResult};

use crate::chrome::sanitize_control_chars;
use crate::layout_tree::rgb_to_color;
use crate::modals::visible_input_spans;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FindFocus {
    #[default]
    Query,
    Replacement,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct FindBarState {
    pub focus: FindFocus,
    pub query_cursor: Option<usize>,
    pub replacement_cursor: Option<usize>,
}

const MIN_INPUT_WIDTH: usize = 12;

fn char_to_byte_idx(s: &str, char_idx: usize) -> usize {
    s.char_indices()
        .nth(char_idx)
        .map_or(s.len(), |(byte_idx, _)| byte_idx)
}

fn available_input_width(total_width: usize, prefix_width: usize, suffix_width: usize) -> usize {
    let after_prefix = total_width.saturating_sub(prefix_width);
    after_prefix
        .saturating_sub(suffix_width)
        .max(after_prefix.min(MIN_INPUT_WIDTH))
}

pub fn render_find_bar(
    frame: &mut Frame,
    area: Rect,
    state: &EditorState,
    bar_state: FindBarState,
) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let palette = &state.theme.palette;
    let bg = rgb_to_color(palette.surface);
    let base_style = Style::default().fg(rgb_to_color(palette.foreground)).bg(bg);
    let muted_style = Style::default().fg(rgb_to_color(palette.muted)).bg(bg);
    let accent_style = Style::default()
        .fg(rgb_to_color(palette.accent))
        .bg(bg)
        .add_modifier(Modifier::BOLD);
    let cursor_style = Style::default()
        .fg(rgb_to_color(palette.cursor_fg))
        .bg(rgb_to_color(palette.cursor_bg));

    let counter = if state.find_replace.matches.is_empty() {
        "0/0".to_string()
    } else {
        format!(
            "{}/{}",
            state.find_replace.active_match.unwrap_or(0) + 1,
            state.find_replace.matches.len()
        )
    };

    let query_focused = state.overlay == OverlayMode::Find || bar_state.focus == FindFocus::Query;
    let query_style = if query_focused {
        accent_style
    } else {
        base_style
    };

    let case_style = if state.find_replace.query.case_sensitive {
        accent_style
    } else {
        muted_style
    };
    let word_style = if state.find_replace.query.whole_word {
        accent_style
    } else {
        muted_style
    };
    let regex_style = if state.find_replace.query.use_regex {
        accent_style
    } else {
        muted_style
    };

    let total_width = usize::from(area.width);
    let query_prefix = " Find: ";
    let counter_span = format!("  {counter} ");
    let query_suffix_width =
        counter_span.chars().count() + "[Aa] [W] [.*] [Alt+Enter: All]".chars().count();
    let query_input_width = available_input_width(
        total_width,
        query_prefix.chars().count(),
        query_suffix_width,
    );
    let sanitized_query = sanitize_control_chars(&state.find_replace.query.pattern);
    let mut row0_spans = vec![Span::styled(query_prefix, muted_style)];
    row0_spans.extend(visible_input_spans(
        &sanitized_query,
        bar_state.query_cursor,
        query_input_width,
        query_focused,
        query_style,
        cursor_style,
    ));
    row0_spans.extend([
        Span::styled(counter_span, base_style),
        Span::styled("[Aa]", case_style),
        Span::styled(" ", base_style),
        Span::styled("[W]", word_style),
        Span::styled(" ", base_style),
        Span::styled("[.*]", regex_style),
        Span::styled(" ", base_style),
        Span::styled("[Alt+Enter: All]", muted_style),
    ]);
    let row0 = Line::from(row0_spans);

    let mut lines = vec![row0];

    if state.overlay == OverlayMode::Replace && area.height >= 2 {
        let replace_focused =
            state.overlay == OverlayMode::Replace && bar_state.focus == FindFocus::Replacement;
        let replace_style = if replace_focused {
            accent_style
        } else {
            base_style
        };
        let replace_prefix = " Replace: ";
        let replace_suffix = " [Enter: Replace] [Ctrl+Enter: All]";
        let replace_input_width = available_input_width(
            total_width,
            replace_prefix.chars().count(),
            replace_suffix.chars().count(),
        );
        let sanitized_replacement = sanitize_control_chars(&state.find_replace.replacement);
        let mut row1_spans = vec![Span::styled(replace_prefix, muted_style)];
        row1_spans.extend(visible_input_spans(
            &sanitized_replacement,
            bar_state.replacement_cursor,
            replace_input_width,
            replace_focused,
            replace_style,
            cursor_style,
        ));
        row1_spans.push(Span::styled(replace_suffix, muted_style));
        lines.push(Line::from(row1_spans));
    }

    let widget = Paragraph::new(lines).style(base_style);
    frame.render_widget(widget, area);
}

pub fn handle_find_bar_key(
    key: KeyEvent,
    state: &mut EditorState,
    bar_state: &mut FindBarState,
) -> ScriptuiResult<bool> {
    if !matches!(state.overlay, OverlayMode::Find | OverlayMode::Replace) {
        return Ok(false);
    }

    let disallowed_mods = KeyModifiers::CONTROL
        | KeyModifiers::ALT
        | KeyModifiers::SUPER
        | KeyModifiers::HYPER
        | KeyModifiers::META;
    let unmodified = !key.modifiers.intersects(disallowed_mods);
    let editing_replacement =
        state.overlay == OverlayMode::Replace && bar_state.focus == FindFocus::Replacement;

    match key.code {
        KeyCode::Esc => {
            state.overlay = OverlayMode::None;
            bar_state.focus = FindFocus::Query;
            bar_state.query_cursor = None;
            bar_state.replacement_cursor = None;
            Ok(true)
        }
        KeyCode::Tab | KeyCode::BackTab => {
            if state.overlay == OverlayMode::Replace {
                bar_state.focus = match bar_state.focus {
                    FindFocus::Query => FindFocus::Replacement,
                    FindFocus::Replacement => FindFocus::Query,
                };
            }
            Ok(true)
        }
        KeyCode::Enter => {
            if key.modifiers.contains(KeyModifiers::ALT) {
                state.dispatch(Action::SelectAllOccurrences)?;
                state.overlay = OverlayMode::None;
                bar_state.focus = FindFocus::Query;
                bar_state.query_cursor = None;
                bar_state.replacement_cursor = None;
                Ok(true)
            } else if key.modifiers.contains(KeyModifiers::CONTROL)
                && state.overlay == OverlayMode::Replace
            {
                let count = state.replace_all_matches()?;
                state.status_message = Some(format!("Replaced {count} occurrence(s)"));
                Ok(true)
            } else if key.modifiers.contains(KeyModifiers::SHIFT) {
                state.dispatch(Action::FindPrev)?;
                Ok(true)
            } else if key.modifiers.is_empty() {
                if state.overlay == OverlayMode::Replace
                    && bar_state.focus == FindFocus::Replacement
                {
                    state.replace_active_match()?;
                } else {
                    state.dispatch(Action::FindNext)?;
                }
                Ok(true)
            } else {
                Ok(true)
            }
        }
        KeyCode::Char(c)
            if key.modifiers.contains(KeyModifiers::ALT)
                && !key.modifiers.intersects(
                    KeyModifiers::CONTROL
                        | KeyModifiers::SUPER
                        | KeyModifiers::HYPER
                        | KeyModifiers::META,
                ) =>
        {
            match c.to_ascii_lowercase() {
                'c' => {
                    state.find_replace.query.case_sensitive =
                        !state.find_replace.query.case_sensitive;
                    refresh_find_matches(state)?;
                    Ok(true)
                }
                'w' => {
                    state.find_replace.query.whole_word = !state.find_replace.query.whole_word;
                    refresh_find_matches(state)?;
                    Ok(true)
                }
                'r' => {
                    state.find_replace.query.use_regex = !state.find_replace.query.use_regex;
                    refresh_find_matches(state)?;
                    Ok(true)
                }
                _ => Ok(!should_pass_through(key, state)),
            }
        }
        KeyCode::Left if unmodified => {
            let (input, cursor) = active_input_mut(state, bar_state, editing_replacement);
            let len = input.chars().count();
            let pos = cursor.map_or(len, |idx| idx.min(len));
            let new_pos = pos.saturating_sub(1);
            *cursor = if new_pos == len { None } else { Some(new_pos) };
            Ok(true)
        }
        KeyCode::Right if unmodified => {
            let (input, cursor) = active_input_mut(state, bar_state, editing_replacement);
            let len = input.chars().count();
            let pos = cursor.map_or(len, |idx| idx.min(len));
            let new_pos = (pos + 1).min(len);
            *cursor = if new_pos == len { None } else { Some(new_pos) };
            Ok(true)
        }
        KeyCode::Home if unmodified => {
            let (input, cursor) = active_input_mut(state, bar_state, editing_replacement);
            let len = input.chars().count();
            *cursor = if len == 0 { None } else { Some(0) };
            Ok(true)
        }
        KeyCode::End if unmodified => {
            let (_, cursor) = active_input_mut(state, bar_state, editing_replacement);
            *cursor = None;
            Ok(true)
        }
        KeyCode::Backspace if unmodified => {
            let (input, cursor) = active_input_mut(state, bar_state, editing_replacement);
            let len = input.chars().count();
            let pos = cursor.map_or(len, |idx| idx.min(len));
            if pos > 0 {
                let remove_pos = pos - 1;
                let byte_idx = char_to_byte_idx(input, remove_pos);
                input.remove(byte_idx);
                let new_len = len - 1;
                *cursor = if remove_pos == new_len {
                    None
                } else {
                    Some(remove_pos)
                };
            } else if len == 0 {
                *cursor = None;
            }
            if !editing_replacement {
                refresh_find_matches(state)?;
            }
            Ok(true)
        }
        KeyCode::Delete if unmodified => {
            let (input, cursor) = active_input_mut(state, bar_state, editing_replacement);
            let len = input.chars().count();
            let pos = cursor.map_or(len, |idx| idx.min(len));
            if pos < len {
                let byte_idx = char_to_byte_idx(input, pos);
                input.remove(byte_idx);
                let new_len = len - 1;
                *cursor = if pos >= new_len { None } else { Some(pos) };
            } else {
                *cursor = None;
            }
            if !editing_replacement {
                refresh_find_matches(state)?;
            }
            Ok(true)
        }
        KeyCode::Char(c) if unmodified => {
            let (input, cursor) = active_input_mut(state, bar_state, editing_replacement);
            let len = input.chars().count();
            let pos = cursor.map_or(len, |idx| idx.min(len));
            if pos == len {
                input.push(c);
                *cursor = None;
            } else {
                let byte_idx = char_to_byte_idx(input, pos);
                input.insert(byte_idx, c);
                *cursor = Some(pos + 1);
            }
            if !editing_replacement {
                refresh_find_matches(state)?;
            }
            Ok(true)
        }
        KeyCode::Up | KeyCode::Down | KeyCode::PageUp | KeyCode::PageDown if unmodified => Ok(true),
        _ => Ok(!should_pass_through(key, state)),
    }
}

fn active_input_mut<'a>(
    state: &'a mut EditorState,
    bar_state: &'a mut FindBarState,
    editing_replacement: bool,
) -> (&'a mut String, &'a mut Option<usize>) {
    if editing_replacement {
        (
            &mut state.find_replace.replacement,
            &mut bar_state.replacement_cursor,
        )
    } else {
        (
            &mut state.find_replace.query.pattern,
            &mut bar_state.query_cursor,
        )
    }
}

fn is_find_bar_passthrough_action(action: Action) -> bool {
    matches!(
        action,
        Action::Save
            | Action::SaveAs
            | Action::OpenFile
            | Action::NewBuffer
            | Action::CloseBuffer
            | Action::NextBuffer
            | Action::PrevBuffer
            | Action::Quit
            | Action::OpenFind
            | Action::OpenReplace
            | Action::FindNext
            | Action::FindPrev
            | Action::OpenCommandPalette
            | Action::TogglePreview
            | Action::ExpandPreview
            | Action::ToggleSoftWrap
            | Action::ToggleLineNumbers
    )
}

fn should_pass_through(key: KeyEvent, state: &EditorState) -> bool {
    crate::terminal::crossterm_key_to_chord(key)
        .and_then(|chord| state.keymap.lookup(chord))
        .is_some_and(is_find_bar_passthrough_action)
}

fn refresh_find_matches(state: &mut EditorState) -> ScriptuiResult<()> {
    match state.update_find_matches() {
        Ok(_) => Ok(()),
        Err(ScriptuiError::InvalidRegex { pattern, source }) => {
            state.find_replace.matches.clear();
            state.find_replace.active_match = None;
            state.status_message = Some(format!("Invalid regex '{pattern}': {source}"));
            Ok(())
        }
        Err(err) => Err(err),
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use ratatui::backend::TestBackend;
    use ratatui::layout::Rect;
    use ratatui::Terminal;
    use scriptui_core::{AppConfig, EditorState, OverlayMode};

    use super::*;

    #[test]
    fn find_bar_typing_toggles_replace_and_alt_enter_multicursor() {
        let mut state = EditorState::new(AppConfig::default()).unwrap();
        state.insert_text("foo bar foo");
        state.overlay = OverlayMode::Replace;
        let mut bar_state = FindBarState::default();

        for ch in ['f', 'o', 'o'] {
            let handled = handle_find_bar_key(
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE),
                &mut state,
                &mut bar_state,
            )
            .unwrap();
            assert!(handled);
        }

        let backend = TestBackend::new(90, 2);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                render_find_bar(frame, Rect::new(0, 0, 90, 2), &state, bar_state);
            })
            .unwrap();

        let buf = terminal.backend().buffer();
        let row0: String = (0..90).map(|x| buf[(x, 0)].symbol()).collect();
        let row1: String = (0..90).map(|x| buf[(x, 1)].symbol()).collect();
        assert!(row0.contains("1/2"), "row0 was: {row0}");
        assert!(row0.contains("[Aa]"), "row0 was: {row0}");
        assert!(row1.contains("Replace:"), "row1 was: {row1}");

        assert!(!state.find_replace.query.case_sensitive);
        let handled = handle_find_bar_key(
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::ALT),
            &mut state,
            &mut bar_state,
        )
        .unwrap();
        assert!(handled);
        assert!(state.find_replace.query.case_sensitive);

        let handled = handle_find_bar_key(
            KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE),
            &mut state,
            &mut bar_state,
        )
        .unwrap();
        assert!(handled);
        assert_eq!(bar_state.focus, FindFocus::Replacement);

        for ch in ['b', 'a', 'z'] {
            let handled = handle_find_bar_key(
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE),
                &mut state,
                &mut bar_state,
            )
            .unwrap();
            assert!(handled);
        }
        assert_eq!(state.find_replace.replacement, "baz");

        let handled = handle_find_bar_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::ALT),
            &mut state,
            &mut bar_state,
        )
        .unwrap();
        assert!(handled);
        assert_eq!(state.overlay, OverlayMode::None);
        assert_eq!(state.buffers.active().document.selection().len(), 2);
    }

    #[test]
    fn find_bar_consumes_navigation_and_delete_keys() {
        use crate::app::TuiApp;
        use crate::cli::Cli;

        let mut state = EditorState::new(AppConfig::default()).unwrap();
        state.insert_text("alpha beta\ngamma delta");
        state.overlay = OverlayMode::Find;
        let mut bar_state = FindBarState::default();

        let consumed_keys = [
            KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE),
            KeyEvent::new(KeyCode::Left, KeyModifiers::NONE),
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
            KeyEvent::new(KeyCode::Up, KeyModifiers::NONE),
            KeyEvent::new(KeyCode::Down, KeyModifiers::NONE),
            KeyEvent::new(KeyCode::Home, KeyModifiers::NONE),
            KeyEvent::new(KeyCode::End, KeyModifiers::NONE),
            KeyEvent::new(KeyCode::PageUp, KeyModifiers::NONE),
            KeyEvent::new(KeyCode::PageDown, KeyModifiers::NONE),
        ];

        for key in consumed_keys {
            let handled = handle_find_bar_key(key, &mut state, &mut bar_state).unwrap();
            assert!(handled, "expected {key:?} to be consumed by find bar");
        }

        let passthrough_keys = [
            KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL),
            KeyEvent::new(KeyCode::Char('h'), KeyModifiers::CONTROL),
            KeyEvent::new(KeyCode::F(3), KeyModifiers::NONE),
            KeyEvent::new(KeyCode::F(3), KeyModifiers::SHIFT),
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
            KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL),
        ];
        for key in passthrough_keys {
            let handled = handle_find_bar_key(key, &mut state, &mut bar_state).unwrap();
            assert!(!handled, "expected {key:?} to pass through to app");
        }

        let cli = Cli {
            command: None,
            theme: None,
            locale: None,
            files: Vec::new(),
        };
        let mut app = TuiApp::from_cli(&cli).unwrap();
        app.state.insert_text("alpha beta\ngamma delta");
        let mut clipboard_buf = Vec::new();
        app.handle_key_event(
            KeyEvent::new(KeyCode::Left, KeyModifiers::NONE),
            &mut clipboard_buf,
        )
        .unwrap();
        let initial_text = app.state.buffers.active().document.text();
        let initial_selection = app.state.buffers.active().document.selection().clone();

        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .unwrap();
        assert_eq!(app.state.overlay, OverlayMode::Find);

        for key in consumed_keys {
            app.handle_key_event(key, &mut clipboard_buf).unwrap();
            assert_eq!(app.state.buffers.active().document.text(), initial_text);
            assert_eq!(
                app.state.buffers.active().document.selection(),
                &initial_selection
            );
        }
    }

    #[test]
    fn find_bar_passes_through_global_shortcuts_and_resets_on_ctrl_pagedown() {
        use crate::app::TuiApp;
        use crate::cli::Cli;

        let mut state = EditorState::new(AppConfig::default()).unwrap();
        state.overlay = OverlayMode::Find;
        let mut bar_state = FindBarState::default();

        let passthrough_keys = [
            KeyEvent::new(KeyCode::PageDown, KeyModifiers::CONTROL),
            KeyEvent::new(KeyCode::PageUp, KeyModifiers::CONTROL),
            KeyEvent::new(KeyCode::Char('w'), KeyModifiers::CONTROL),
            KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL),
            KeyEvent::new(KeyCode::Char('o'), KeyModifiers::CONTROL),
            KeyEvent::new(
                KeyCode::Char('s'),
                KeyModifiers::CONTROL | KeyModifiers::SHIFT,
            ),
            KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL),
            KeyEvent::new(
                KeyCode::Char('p'),
                KeyModifiers::CONTROL | KeyModifiers::SHIFT,
            ),
            KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE),
            KeyEvent::new(KeyCode::Char('p'), KeyModifiers::ALT),
            KeyEvent::new(KeyCode::Char('z'), KeyModifiers::ALT),
        ];

        for key in passthrough_keys {
            let handled = handle_find_bar_key(key, &mut state, &mut bar_state).unwrap();
            assert!(!handled, "expected {key:?} to pass through find bar");
        }

        let cli = Cli {
            command: None,
            theme: None,
            locale: None,
            files: Vec::new(),
        };
        let mut app = TuiApp::from_cli(&cli).unwrap();
        app.state.insert_text("foo bar foo");
        app.state.dispatch(Action::NewBuffer).unwrap();
        app.state.insert_text("foo baz foo");
        app.state.find_replace.query.pattern = "foo".to_string();
        app.state.update_find_matches().unwrap();
        assert!(!app.state.find_replace.matches.is_empty());
        assert!(app.state.find_replace.active_match.is_some());

        app.state.overlay = OverlayMode::Replace;
        app.find_bar.focus = FindFocus::Replacement;
        let prev_buffer_id = app.state.buffers.active().id;

        let mut clipboard_buf = Vec::new();
        app.handle_key_event(
            KeyEvent::new(KeyCode::PageDown, KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .unwrap();

        assert_ne!(app.state.buffers.active().id, prev_buffer_id);
        assert!(app.state.find_replace.matches.is_empty());
        assert!(app.state.find_replace.active_match.is_none());
        assert_eq!(app.find_bar.focus, FindFocus::Query);
    }

    #[test]
    fn find_bar_traps_document_editing_shortcuts_end_to_end() {
        use crate::app::TuiApp;
        use crate::cli::Cli;

        let trapped_keys = [
            KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL),
            KeyEvent::new(KeyCode::Char('y'), KeyModifiers::CONTROL),
            KeyEvent::new(
                KeyCode::Char('z'),
                KeyModifiers::CONTROL | KeyModifiers::SHIFT,
            ),
            KeyEvent::new(KeyCode::Char('a'), KeyModifiers::CONTROL),
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
            KeyEvent::new(KeyCode::Char('x'), KeyModifiers::CONTROL),
            KeyEvent::new(KeyCode::Char('v'), KeyModifiers::CONTROL),
            KeyEvent::new(
                KeyCode::Char('l'),
                KeyModifiers::CONTROL | KeyModifiers::SHIFT,
            ),
            KeyEvent::new(KeyCode::Char('.'), KeyModifiers::CONTROL),
            KeyEvent::new(KeyCode::Char('x'), KeyModifiers::ALT),
        ];

        for (open_key, expected_overlay) in [
            (
                KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL),
                OverlayMode::Find,
            ),
            (
                KeyEvent::new(KeyCode::Char('h'), KeyModifiers::CONTROL),
                OverlayMode::Replace,
            ),
        ] {
            let cli = Cli {
                command: None,
                theme: None,
                locale: None,
                files: Vec::new(),
            };
            let mut app = TuiApp::from_cli(&cli).unwrap();
            app.state.insert_text("alpha beta");
            app.state.insert_text(" gamma");

            let mut clipboard_buf = Vec::new();
            for _ in 0..5 {
                app.handle_key_event(
                    KeyEvent::new(KeyCode::Left, KeyModifiers::SHIFT),
                    &mut clipboard_buf,
                )
                .unwrap();
            }
            app.handle_key_event(
                KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
                &mut clipboard_buf,
            )
            .unwrap();
            clipboard_buf.clear();

            app.handle_key_event(open_key, &mut clipboard_buf).unwrap();
            assert_eq!(app.state.overlay, expected_overlay);

            let initial_text = app.state.buffers.active().document.text();
            let initial_selection = app.state.buffers.active().document.selection().clone();

            for key in trapped_keys {
                let mut bar_state = app.find_bar;
                let handled = handle_find_bar_key(key, &mut app.state, &mut bar_state).unwrap();
                assert!(
                    handled,
                    "expected {key:?} to be trapped by handle_find_bar_key in {expected_overlay:?}"
                );
                assert_eq!(app.state.buffers.active().document.text(), initial_text);
                assert_eq!(
                    app.state.buffers.active().document.selection(),
                    &initial_selection
                );
                assert_eq!(app.state.overlay, expected_overlay);

                app.handle_key_event(key, &mut clipboard_buf).unwrap();
                assert_eq!(
                    app.state.buffers.active().document.text(),
                    initial_text,
                    "document mutated on {key:?} in {expected_overlay:?}"
                );
                assert_eq!(
                    app.state.buffers.active().document.selection(),
                    &initial_selection,
                    "selection mutated on {key:?} in {expected_overlay:?}"
                );
                assert!(
                    clipboard_buf.is_empty(),
                    "OSC 52 clipboard output mutated on {key:?} in {expected_overlay:?}"
                );
                assert_eq!(
                    app.state.overlay, expected_overlay,
                    "overlay changed on {key:?} in {expected_overlay:?}"
                );
            }
        }
    }

    #[test]
    fn find_bar_sanitizes_control_chars_at_standard_and_narrow_widths() {
        let pattern = "a\x1b[31m\t\u{9b}long_query_text_here";
        let replacement = "r\x07\x1b_long_replacement_text";

        let mut state = EditorState::new(AppConfig::default()).unwrap();
        state.overlay = OverlayMode::Replace;
        state.find_replace.query.pattern = pattern.to_string();
        state.find_replace.replacement = replacement.to_string();
        let bar_state = FindBarState::default();

        for (width, height) in [(80, 2), (20, 2)] {
            let backend = TestBackend::new(width, height);
            let mut terminal = Terminal::new(backend).unwrap();
            terminal
                .draw(|frame| {
                    render_find_bar(frame, Rect::new(0, 0, width, height), &state, bar_state);
                })
                .unwrap();

            let buf = terminal.backend().buffer();
            for y in 0..height {
                for x in 0..width {
                    let sym = buf[(x, y)].symbol();
                    assert!(
                        sym.chars().all(|ch| !ch.is_control()),
                        "control char leaked at ({x}, {y}) in {width}x{height}: {sym:?}"
                    );
                }
            }

            if width == 80 {
                let row0: String = (0..width).map(|x| buf[(x, 0)].symbol()).collect();
                let row1: String = (0..width).map(|x| buf[(x, 1)].symbol()).collect();
                assert!(
                    row0.contains("a?[31m ?long_query_text_here"),
                    "row0 did not contain sanitized pattern: {row0:?}"
                );
                assert!(
                    row1.contains("r??_long_replacement_text"),
                    "row1 did not contain sanitized replacement: {row1:?}"
                );
            }
        }

        assert_eq!(state.find_replace.query.pattern, pattern);
        assert_eq!(state.find_replace.replacement, replacement);
    }

    #[test]
    fn find_bar_supports_cursor_editing_and_horizontal_scroll() {
        let mut state = EditorState::new(AppConfig::default()).unwrap();
        state.insert_text("fxo alpha xo beta xoz");
        state.overlay = OverlayMode::Replace;
        let mut bar_state = FindBarState::default();

        let send = |code: KeyCode,
                    modifiers: KeyModifiers,
                    state: &mut EditorState,
                    bar_state: &mut FindBarState| {
            let handled =
                handle_find_bar_key(KeyEvent::new(code, modifiers), state, bar_state).unwrap();
            assert!(handled);
        };

        for ch in ['f', 'o'] {
            send(
                KeyCode::Char(ch),
                KeyModifiers::NONE,
                &mut state,
                &mut bar_state,
            );
        }
        assert_eq!(state.find_replace.query.pattern, "fo");
        assert_eq!(bar_state.query_cursor, None);
        assert_eq!(state.find_replace.matches.len(), 0);

        send(
            KeyCode::Left,
            KeyModifiers::NONE,
            &mut state,
            &mut bar_state,
        );
        assert_eq!(bar_state.query_cursor, Some(1));
        send(
            KeyCode::Char('x'),
            KeyModifiers::NONE,
            &mut state,
            &mut bar_state,
        );
        assert_eq!(state.find_replace.query.pattern, "fxo");
        assert_eq!(bar_state.query_cursor, Some(2));
        assert_eq!(state.find_replace.matches.len(), 1);

        send(
            KeyCode::Home,
            KeyModifiers::NONE,
            &mut state,
            &mut bar_state,
        );
        assert_eq!(bar_state.query_cursor, Some(0));
        send(
            KeyCode::Delete,
            KeyModifiers::NONE,
            &mut state,
            &mut bar_state,
        );
        assert_eq!(state.find_replace.query.pattern, "xo");
        assert_eq!(bar_state.query_cursor, Some(0));
        assert_eq!(state.find_replace.matches.len(), 3);

        send(KeyCode::End, KeyModifiers::NONE, &mut state, &mut bar_state);
        assert_eq!(bar_state.query_cursor, None);
        send(
            KeyCode::Char('z'),
            KeyModifiers::NONE,
            &mut state,
            &mut bar_state,
        );
        assert_eq!(state.find_replace.query.pattern, "xoz");
        assert_eq!(bar_state.query_cursor, None);
        assert_eq!(state.find_replace.matches.len(), 1);

        send(KeyCode::Tab, KeyModifiers::NONE, &mut state, &mut bar_state);
        assert_eq!(bar_state.focus, FindFocus::Replacement);
        for ch in ['a', 'b'] {
            send(
                KeyCode::Char(ch),
                KeyModifiers::NONE,
                &mut state,
                &mut bar_state,
            );
        }
        send(
            KeyCode::Left,
            KeyModifiers::NONE,
            &mut state,
            &mut bar_state,
        );
        send(
            KeyCode::Char('1'),
            KeyModifiers::NONE,
            &mut state,
            &mut bar_state,
        );
        assert_eq!(state.find_replace.replacement, "a1b");
        assert_eq!(bar_state.replacement_cursor, Some(2));

        // Horizontal scroll with a 60-char query ending in "needle"
        state.find_replace.query.pattern = format!("{}needle", "a".repeat(54));
        assert_eq!(state.find_replace.query.pattern.chars().count(), 60);
        bar_state.query_cursor = None;

        let backend = TestBackend::new(30, 2);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                render_find_bar(frame, Rect::new(0, 0, 30, 2), &state, bar_state);
            })
            .unwrap();
        let buf = terminal.backend().buffer();
        let row0: String = (0..30).map(|x| buf[(x, 0)].symbol()).collect();
        assert!(row0.contains("needle"), "row0 was: {row0:?}");

        // Narrow widths and multi-byte UTF-8 must never panic
        state.find_replace.query.pattern = "αβγδεζηθικλμνξοπρστυφχψω".to_string();
        state.find_replace.replacement = "日本語テスト文字列".to_string();
        bar_state.query_cursor = Some(99);
        bar_state.replacement_cursor = Some(99);
        for (width, height) in [(20, 2), (1, 1), (0, 0)] {
            let backend = TestBackend::new(width.max(1), height.max(1));
            let mut terminal = Terminal::new(backend).unwrap();
            terminal
                .draw(|frame| {
                    render_find_bar(frame, Rect::new(0, 0, width, height), &state, bar_state);
                })
                .unwrap();
        }

        // Esc resets focus and both cursors
        send(KeyCode::Esc, KeyModifiers::NONE, &mut state, &mut bar_state);
        assert_eq!(state.overlay, OverlayMode::None);
        assert_eq!(bar_state.focus, FindFocus::Query);
        assert_eq!(bar_state.query_cursor, None);
        assert_eq!(bar_state.replacement_cursor, None);
    }

    #[test]
    fn find_bar_display_width_scroll_preserves_badges_and_highlights_focused_cursor() {
        let mut state = EditorState::new(AppConfig::default()).unwrap();
        let cursor_fg = rgb_to_color(state.theme.palette.cursor_fg);
        let cursor_bg = rgb_to_color(state.theme.palette.cursor_bg);

        // 1. 18 double-width CJK chars ending in '終' (36 display cols) in 70x2 Find overlay
        let cjk_query = format!("{}終", "漢".repeat(17));
        assert_eq!(cjk_query.chars().count(), 18);
        state.overlay = OverlayMode::Find;
        state.find_replace.query.pattern = cjk_query;
        let bar_state = FindBarState {
            focus: FindFocus::Query,
            query_cursor: None,
            replacement_cursor: None,
        };

        let backend = TestBackend::new(70, 2);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                render_find_bar(frame, Rect::new(0, 0, 70, 2), &state, bar_state);
            })
            .unwrap();
        let buf = terminal.backend().buffer();
        let row0: String = (0..70u16).map(|x| buf[(x, 0)].symbol()).collect();
        assert!(row0.contains('終'), "row0 missing '終': {row0:?}");
        assert!(row0.contains("0/0"), "row0 missing '0/0': {row0:?}");
        assert!(row0.contains("[Aa]"), "row0 missing '[Aa]': {row0:?}");
        assert!(row0.contains("[W]"), "row0 missing '[W]': {row0:?}");
        assert!(row0.contains("[.*]"), "row0 missing '[.*]': {row0:?}");
        assert!(
            row0.contains("[Alt+Enter: All]"),
            "row0 missing '[Alt+Enter: All]': {row0:?}"
        );

        let end_x = (0..70u16)
            .find(|&x| buf[(x, 0)].symbol() == "終")
            .expect("expected '終' cell on row 0");
        let cursor_cell = &buf[(end_x + 2, 0)];
        assert_eq!(cursor_cell.symbol(), " ");
        assert_eq!(cursor_cell.bg, cursor_bg);
        assert_eq!(cursor_cell.fg, cursor_fg);

        // 2. Replace overlay focused on Query highlights 'c' on row 0, none on row 1
        state.overlay = OverlayMode::Replace;
        state.find_replace.query.pattern = "abcde".to_string();
        state.find_replace.replacement = "vwxyz".to_string();
        let mut bar_state = FindBarState {
            focus: FindFocus::Query,
            query_cursor: Some(2),
            replacement_cursor: Some(1),
        };

        let backend = TestBackend::new(70, 2);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                render_find_bar(frame, Rect::new(0, 0, 70, 2), &state, bar_state);
            })
            .unwrap();
        let buf = terminal.backend().buffer();
        let c_x = " Find: ".len() as u16 + 2;
        assert_eq!(buf[(c_x, 0)].symbol(), "c");
        assert_eq!(buf[(c_x, 0)].bg, cursor_bg);
        assert_eq!(buf[(c_x, 0)].fg, cursor_fg);
        assert!(
            (0..70u16).all(|x| buf[(x, 1)].bg != cursor_bg),
            "unfocused replacement row should have no cursor_bg"
        );

        // 3. Switch focus to Replacement: highlights 'w' on row 1, none on row 0
        bar_state.focus = FindFocus::Replacement;
        let backend = TestBackend::new(70, 2);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                render_find_bar(frame, Rect::new(0, 0, 70, 2), &state, bar_state);
            })
            .unwrap();
        let buf = terminal.backend().buffer();
        let w_x = " Replace: ".len() as u16 + 1;
        assert_eq!(buf[(w_x, 1)].symbol(), "w");
        assert_eq!(buf[(w_x, 1)].bg, cursor_bg);
        assert_eq!(buf[(w_x, 1)].fg, cursor_fg);
        assert!(
            (0..70u16).all(|x| buf[(x, 0)].bg != cursor_bg),
            "unfocused query row should have no cursor_bg"
        );

        // 4. Narrow and zero-sized renders with CJK query and replacement must not panic
        state.find_replace.query.pattern = "日本語検索テスト".to_string();
        state.find_replace.replacement = "置換テキスト文字列".to_string();
        for (query_cursor, replacement_cursor) in [(None, None), (Some(0), Some(2))] {
            bar_state.query_cursor = query_cursor;
            bar_state.replacement_cursor = replacement_cursor;
            for (width, height) in [(0, 0), (1, 1), (8, 2), (20, 2)] {
                let backend = TestBackend::new(width.max(1), height.max(1));
                let mut terminal = Terminal::new(backend).unwrap();
                terminal
                    .draw(|frame| {
                        render_find_bar(frame, Rect::new(0, 0, width, height), &state, bar_state);
                    })
                    .unwrap();
            }
        }
    }

    #[test]
    fn find_bar_handles_combining_marks_and_vs16_emoji() {
        let mut state = EditorState::new(AppConfig::default()).unwrap();
        let cursor_fg = rgb_to_color(state.theme.palette.cursor_fg);
        let cursor_bg = rgb_to_color(state.theme.palette.cursor_bg);

        // 1. 16 VS16 heart clusters + "Z" (33 display cols) in 70x2 Find overlay preserves badges
        state.overlay = OverlayMode::Find;
        state.find_replace.query.pattern = format!("{}Z", "\u{2764}\u{FE0F}".repeat(16));
        let mut bar_state = FindBarState {
            focus: FindFocus::Query,
            query_cursor: None,
            replacement_cursor: None,
        };
        let mut terminal = Terminal::new(TestBackend::new(70, 2)).unwrap();
        terminal
            .draw(|frame| {
                render_find_bar(frame, Rect::new(0, 0, 70, 2), &state, bar_state);
            })
            .unwrap();
        let buf = terminal.backend().buffer();
        let row0: String = (0..70u16).map(|x| buf[(x, 0)].symbol()).collect();
        assert!(row0.contains('Z'), "row0 missing 'Z': {row0:?}");
        assert!(row0.contains("0/0"), "row0 missing '0/0': {row0:?}");
        assert!(row0.contains("[Aa]"), "row0 missing '[Aa]': {row0:?}");
        assert!(row0.contains("[W]"), "row0 missing '[W]': {row0:?}");
        assert!(row0.contains("[.*]"), "row0 missing '[.*]': {row0:?}");
        assert!(
            row0.contains("[Alt+Enter: All]"),
            "row0 missing '[Alt+Enter: All]': {row0:?}"
        );
        let z_x = (0..70u16)
            .find(|&x| buf[(x, 0)].symbol() == "Z")
            .expect("expected 'Z' cell on row 0");
        let cursor_cell = &buf[(z_x + 1, 0)];
        assert_eq!(cursor_cell.bg, cursor_bg);
        assert_eq!(cursor_cell.fg, cursor_fg);

        // 2. Replace overlay with NFD query focused highlights intact cluster on row 0 only
        state.overlay = OverlayMode::Replace;
        state.find_replace.query.pattern = "e\u{0301}x".to_string();
        state.find_replace.replacement = "rep".to_string();
        bar_state.focus = FindFocus::Query;
        bar_state.query_cursor = Some(1);
        bar_state.replacement_cursor = Some(0);
        terminal
            .draw(|frame| {
                render_find_bar(frame, Rect::new(0, 0, 70, 2), &state, bar_state);
            })
            .unwrap();
        let buf = terminal.backend().buffer();
        let cluster_x = (0..70u16)
            .find(|&x| buf[(x, 0)].symbol() == "e\u{0301}")
            .expect("expected combining cluster 'e\\u{0301}' on row 0");
        assert_eq!(buf[(cluster_x, 0)].bg, cursor_bg);
        assert_eq!(buf[(cluster_x, 0)].fg, cursor_fg);
        assert!(
            (0..70u16).all(|x| buf[(x, 1)].bg != cursor_bg),
            "unfocused replacement row should have no cursor_bg"
        );

        // 3. Narrow and zero-sized renders with combining marks and VS16 emoji never panic
        for sample in ["e\u{0301}x", "\u{2764}\u{FE0F}"] {
            state.find_replace.query.pattern = sample.to_string();
            state.find_replace.replacement = sample.to_string();
            for (width, height) in [(0, 0), (1, 1), (8, 2)] {
                let mut narrow =
                    Terminal::new(TestBackend::new(width.max(1), height.max(1))).unwrap();
                narrow
                    .draw(|frame| {
                        render_find_bar(frame, Rect::new(0, 0, width, height), &state, bar_state);
                    })
                    .unwrap();
            }
        }
    }
}
