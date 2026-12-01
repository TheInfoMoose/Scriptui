use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;
use scriptui_core::{Action, EditorState, OverlayMode, ScriptuiError, ScriptuiResult};

use crate::chrome::sanitize_control_chars;
use crate::layout_tree::rgb_to_color;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FindFocus {
    #[default]
    Query,
    Replacement,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct FindBarState {
    pub focus: FindFocus,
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

    let row0 = Line::from(vec![
        Span::styled(" Find: ", muted_style),
        Span::styled(
            sanitize_control_chars(&state.find_replace.query.pattern),
            query_style,
        ),
        Span::styled(format!("  {counter} "), base_style),
        Span::styled("[Aa]", case_style),
        Span::styled(" ", base_style),
        Span::styled("[W]", word_style),
        Span::styled(" ", base_style),
        Span::styled("[.*]", regex_style),
        Span::styled(" ", base_style),
        Span::styled("[Alt+Enter: All]", muted_style),
    ]);

    let mut lines = vec![row0];

    if state.overlay == OverlayMode::Replace && area.height >= 2 {
        let replace_style = if bar_state.focus == FindFocus::Replacement {
            accent_style
        } else {
            base_style
        };
        let row1 = Line::from(vec![
            Span::styled(" Replace: ", muted_style),
            Span::styled(
                sanitize_control_chars(&state.find_replace.replacement),
                replace_style,
            ),
            Span::styled(" [Enter: Replace] [Ctrl+Enter: All]", muted_style),
        ]);
        lines.push(row1);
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

    match key.code {
        KeyCode::Esc => {
            state.overlay = OverlayMode::None;
            bar_state.focus = FindFocus::Query;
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
        KeyCode::Backspace => {
            let editing_replacement =
                state.overlay == OverlayMode::Replace && bar_state.focus == FindFocus::Replacement;
            if editing_replacement {
                state.find_replace.replacement.pop();
            } else {
                state.find_replace.query.pattern.pop();
                refresh_find_matches(state)?;
            }
            Ok(true)
        }
        KeyCode::Delete
        | KeyCode::Left
        | KeyCode::Right
        | KeyCode::Up
        | KeyCode::Down
        | KeyCode::Home
        | KeyCode::End
        | KeyCode::PageUp
        | KeyCode::PageDown
            if !key.modifiers.intersects(
                KeyModifiers::CONTROL
                    | KeyModifiers::ALT
                    | KeyModifiers::SUPER
                    | KeyModifiers::HYPER
                    | KeyModifiers::META,
            ) =>
        {
            Ok(true)
        }
        KeyCode::Char(c)
            if !key.modifiers.intersects(
                KeyModifiers::CONTROL
                    | KeyModifiers::ALT
                    | KeyModifiers::SUPER
                    | KeyModifiers::HYPER
                    | KeyModifiers::META,
            ) =>
        {
            let editing_replacement =
                state.overlay == OverlayMode::Replace && bar_state.focus == FindFocus::Replacement;
            if editing_replacement {
                state.find_replace.replacement.push(c);
            } else {
                state.find_replace.query.pattern.push(c);
                refresh_find_matches(state)?;
            }
            Ok(true)
        }
        _ => Ok(!should_pass_through(key, state)),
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
}
