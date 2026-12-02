use std::collections::{BTreeSet, HashSet};
use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};
use ratatui::Frame;
use scriptui_core::{
    builtin_theme_names, Action, CommandPaletteState, EditorState, IndentStyle, OverlayMode,
    ScriptuiResult,
};

use crate::chrome::sanitize_control_chars;
use crate::layout_tree::rgb_to_color;
use crate::modals::visible_input_spans;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaletteItemKind {
    Action(Action),
    Theme(String),
    Locale(String),
    ToggleIndentStyle,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteEntry {
    pub id: String,
    pub label: String,
    pub kind: PaletteItemKind,
}

pub fn discover_installed_locales(dict_dirs: &[PathBuf]) -> Vec<String> {
    let mut locales = BTreeSet::new();
    locales.insert("en_US".to_string());

    for dir in dict_dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let is_dic = path.extension().and_then(|ext| ext.to_str()) == Some("dic");
            if !is_dic {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if !stem.is_empty() && path.with_extension("aff").is_file() {
                locales.insert(stem.to_string());
            }
        }
    }

    locales.into_iter().collect()
}

pub fn discover_custom_themes(theme_dirs: &[PathBuf]) -> Vec<String> {
    let mut themes = BTreeSet::new();

    for dir in theme_dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let is_toml = path.extension().and_then(|ext| ext.to_str()) == Some("toml");
            if !is_toml {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if !stem.is_empty()
                && stem
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
            {
                themes.insert(stem.to_string());
            }
        }
    }

    themes.into_iter().collect()
}

pub fn build_palette_entries(extra_locales: &[String]) -> Vec<PaletteEntry> {
    build_palette_entries_with_themes(&[], extra_locales)
}

pub fn build_palette_entries_with_themes(
    extra_themes: &[String],
    extra_locales: &[String],
) -> Vec<PaletteEntry> {
    let mut entries: Vec<PaletteEntry> = CommandPaletteState::default_commands()
        .into_iter()
        .map(|cmd| PaletteEntry {
            id: cmd.id.to_string(),
            label: cmd.label.to_string(),
            kind: PaletteItemKind::Action(cmd.action),
        })
        .collect();

    entries.push(PaletteEntry {
        id: "indent.cycle_style".to_string(),
        label: "Indent: Cycle Style (Spaces 4 / Spaces 2 / Tabs)".to_string(),
        kind: PaletteItemKind::ToggleIndentStyle,
    });

    let mut seen_themes = HashSet::new();
    for &name in builtin_theme_names() {
        seen_themes.insert(name.to_string());
        entries.push(PaletteEntry {
            id: format!("theme.{name}"),
            label: format!("Theme: {name}"),
            kind: PaletteItemKind::Theme(name.to_string()),
        });
    }
    for name in extra_themes {
        if !name.is_empty() && seen_themes.insert(name.clone()) {
            entries.push(PaletteEntry {
                id: format!("theme.{name}"),
                label: format!("Theme: {name}"),
                kind: PaletteItemKind::Theme(name.clone()),
            });
        }
    }

    let mut seen_locales = HashSet::new();
    let mut locales = Vec::new();
    if seen_locales.insert("en_US".to_string()) {
        locales.push("en_US".to_string());
    }
    for loc in extra_locales {
        if !loc.is_empty() && seen_locales.insert(loc.clone()) {
            locales.push(loc.clone());
        }
    }

    for loc in locales {
        entries.push(PaletteEntry {
            id: format!("locale.{loc}"),
            label: format!("Spell Locale: {loc}"),
            kind: PaletteItemKind::Locale(loc),
        });
    }

    entries
}

pub fn filter_palette_entries<'a>(
    entries: &'a [PaletteEntry],
    query: &str,
) -> Vec<&'a PaletteEntry> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return entries.iter().collect();
    }

    let needle = trimmed.to_lowercase();
    let mut substring_matches = Vec::new();
    let mut subsequence_matches = Vec::new();

    for entry in entries {
        let label_lower = entry.label.to_lowercase();
        let id_lower = entry.id.to_lowercase();
        if label_lower.contains(&needle) || id_lower.contains(&needle) {
            substring_matches.push(entry);
        } else if is_ordered_subsequence(&needle, &label_lower)
            || is_ordered_subsequence(&needle, &id_lower)
        {
            subsequence_matches.push(entry);
        }
    }

    substring_matches.extend(subsequence_matches);
    substring_matches
}

fn is_ordered_subsequence(needle: &str, haystack: &str) -> bool {
    let mut haystack_chars = haystack.chars();
    for target in needle.chars() {
        if !haystack_chars.any(|ch| ch == target) {
            return false;
        }
    }
    true
}

fn char_to_byte_idx(s: &str, char_idx: usize) -> usize {
    s.char_indices()
        .nth(char_idx)
        .map_or(s.len(), |(byte_idx, _)| byte_idx)
}

pub fn render_command_palette(
    frame: &mut Frame,
    area: Rect,
    state: &EditorState,
    entries: &[PaletteEntry],
) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let width = area.width.clamp(20, 60).min(area.width);
    let height = area.height.clamp(5, 14).min(area.height);
    let x = area.x + area.width.saturating_sub(width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    let modal_area = Rect::new(x, y, width, height);

    frame.render_widget(Clear, modal_area);

    let palette = &state.theme.palette;
    let bg = rgb_to_color(palette.surface);
    let base_style = Style::default().fg(rgb_to_color(palette.foreground)).bg(bg);
    let cursor_style = Style::default()
        .fg(rgb_to_color(palette.cursor_fg))
        .bg(rgb_to_color(palette.cursor_bg));
    let prompt_style = Style::default()
        .fg(rgb_to_color(palette.accent))
        .bg(bg)
        .add_modifier(Modifier::BOLD);
    let selected_style = Style::default()
        .fg(rgb_to_color(palette.background))
        .bg(rgb_to_color(palette.accent))
        .add_modifier(Modifier::BOLD);
    let border_style = Style::default()
        .fg(rgb_to_color(palette.border_focused))
        .bg(bg);

    let block = Block::default()
        .title(" Command Palette ")
        .borders(Borders::ALL)
        .border_style(border_style)
        .style(base_style);
    let inner = block.inner(modal_area);
    frame.render_widget(block, modal_area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let filtered = filter_palette_entries(entries, &state.palette.query);
    let selected = state
        .palette
        .selected_index
        .min(filtered.len().saturating_sub(1));
    let list_height = usize::from(inner.height.saturating_sub(1));
    let scroll_offset = if list_height == 0 || selected < list_height {
        0
    } else {
        selected + 1 - list_height
    };

    let sanitized_query = sanitize_control_chars(&state.palette.query);
    let input_spans = visible_input_spans(
        &sanitized_query,
        state.palette.query_cursor,
        usize::from(inner.width.saturating_sub(2)),
        true,
        base_style,
        cursor_style,
    );

    let mut prompt_spans = Vec::with_capacity(1 + input_spans.len());
    prompt_spans.push(Span::styled("> ", prompt_style));
    prompt_spans.extend(input_spans);

    let mut lines = Vec::with_capacity(usize::from(inner.height));
    lines.push(Line::from(prompt_spans));

    for (idx, entry) in filtered
        .iter()
        .enumerate()
        .skip(scroll_offset)
        .take(list_height)
    {
        let style = if idx == selected {
            selected_style
        } else {
            base_style
        };
        lines.push(Line::from(Span::styled(
            sanitize_control_chars(&entry.label),
            style,
        )));
    }

    let widget = Paragraph::new(lines).style(base_style);
    frame.render_widget(widget, inner);
}

pub fn handle_palette_key(
    key: KeyEvent,
    state: &mut EditorState,
    entries: &[PaletteEntry],
    theme_dirs: &[PathBuf],
    dict_dirs: &[PathBuf],
) -> ScriptuiResult<bool> {
    if state.overlay != OverlayMode::CommandPalette {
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
            state.palette.query.clear();
            state.palette.query_cursor = None;
            state.palette.selected_index = 0;
            Ok(true)
        }
        KeyCode::Up => {
            let filtered_len = filter_palette_entries(entries, &state.palette.query).len();
            if filtered_len == 0 {
                state.palette.selected_index = 0;
            } else {
                let current = state.palette.selected_index.min(filtered_len - 1);
                state.palette.selected_index = current.saturating_sub(1);
            }
            Ok(true)
        }
        KeyCode::Down => {
            let filtered_len = filter_palette_entries(entries, &state.palette.query).len();
            if filtered_len == 0 {
                state.palette.selected_index = 0;
            } else {
                state.palette.selected_index =
                    (state.palette.selected_index + 1).min(filtered_len - 1);
            }
            Ok(true)
        }
        KeyCode::Left if unmodified => {
            let len = state.palette.query.chars().count();
            let pos = state.palette.query_cursor.map_or(len, |idx| idx.min(len));
            let new_pos = pos.saturating_sub(1);
            state.palette.query_cursor = if new_pos == len { None } else { Some(new_pos) };
            Ok(true)
        }
        KeyCode::Right if unmodified => {
            let len = state.palette.query.chars().count();
            let pos = state.palette.query_cursor.map_or(len, |idx| idx.min(len));
            let new_pos = (pos + 1).min(len);
            state.palette.query_cursor = if new_pos == len { None } else { Some(new_pos) };
            Ok(true)
        }
        KeyCode::Home if unmodified => {
            let len = state.palette.query.chars().count();
            state.palette.query_cursor = if len == 0 { None } else { Some(0) };
            Ok(true)
        }
        KeyCode::End if unmodified => {
            state.palette.query_cursor = None;
            Ok(true)
        }
        KeyCode::Backspace if unmodified => {
            let len = state.palette.query.chars().count();
            let pos = state.palette.query_cursor.map_or(len, |idx| idx.min(len));
            if pos > 0 {
                let remove_pos = pos - 1;
                let byte_idx = char_to_byte_idx(&state.palette.query, remove_pos);
                state.palette.query.remove(byte_idx);
                let new_len = len - 1;
                state.palette.query_cursor = if remove_pos == new_len {
                    None
                } else {
                    Some(remove_pos)
                };
            }
            state.palette.selected_index = 0;
            Ok(true)
        }
        KeyCode::Delete if unmodified => {
            let len = state.palette.query.chars().count();
            let pos = state.palette.query_cursor.map_or(len, |idx| idx.min(len));
            if pos < len {
                let byte_idx = char_to_byte_idx(&state.palette.query, pos);
                state.palette.query.remove(byte_idx);
                let new_len = len - 1;
                state.palette.query_cursor = if pos >= new_len { None } else { Some(pos) };
            } else {
                state.palette.query_cursor = None;
            }
            state.palette.selected_index = 0;
            Ok(true)
        }
        KeyCode::Char(c) if unmodified => {
            let len = state.palette.query.chars().count();
            let pos = state.palette.query_cursor.map_or(len, |idx| idx.min(len));
            if pos == len {
                state.palette.query.push(c);
                state.palette.query_cursor = None;
            } else {
                let byte_idx = char_to_byte_idx(&state.palette.query, pos);
                state.palette.query.insert(byte_idx, c);
                state.palette.query_cursor = Some(pos + 1);
            }
            state.palette.selected_index = 0;
            Ok(true)
        }
        KeyCode::Enter => {
            let selected_kind = {
                let filtered = filter_palette_entries(entries, &state.palette.query);
                filtered
                    .get(state.palette.selected_index)
                    .or_else(|| filtered.first())
                    .map(|entry| entry.kind.clone())
            };

            state.overlay = OverlayMode::None;
            state.palette.query.clear();
            state.palette.query_cursor = None;
            state.palette.selected_index = 0;

            if let Some(kind) = selected_kind {
                match kind {
                    PaletteItemKind::Action(action) => {
                        state.dispatch(action)?;
                    }
                    PaletteItemKind::Theme(name) => {
                        state.switch_theme(&name, theme_dirs)?;
                        state.status_message = Some(format!("Theme: {name}"));
                    }
                    PaletteItemKind::Locale(loc) => {
                        let prev_status = state.status_message.take();
                        if let Err(err) = state.switch_spell_locale(&loc, dict_dirs) {
                            state.status_message = prev_status;
                            return Err(err);
                        }
                        if state.status_message.is_none() {
                            state.status_message = Some(format!("Spell locale: {loc}"));
                        }
                    }
                    PaletteItemKind::ToggleIndentStyle => {
                        state.toggle_indent_style();
                        let label = match state.config.indent.style {
                            IndentStyle::Spaces(n) => format!("Spaces ({n})"),
                            IndentStyle::Tabs => "Tabs".to_string(),
                        };
                        state.status_message = Some(format!("Indent style: {label}"));
                    }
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
    use scriptui_core::{AppConfig, EditorState, OverlayMode};

    use super::*;

    #[test]
    fn command_palette_fuzzy_filters_and_switches_theme_and_renders() {
        let mut state = EditorState::new(AppConfig::default()).unwrap();
        let entries = build_palette_entries(&[]);
        state.overlay = OverlayMode::CommandPalette;

        for ch in ['p', 'h', 'g', 'r'] {
            let handled = handle_palette_key(
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE),
                &mut state,
                &entries,
                &[],
                &[],
            )
            .unwrap();
            assert!(handled);
        }

        let filtered = filter_palette_entries(&entries, &state.palette.query);
        assert!(!filtered.is_empty());
        assert_eq!(filtered[0].label, "Theme: phosphor_green");

        let backend = TestBackend::new(80, 20);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                render_command_palette(frame, Rect::new(0, 0, 80, 20), &state, &entries);
            })
            .unwrap();

        let buf = terminal.backend().buffer();
        let screen: String = (0..20)
            .map(|y| (0..80).map(|x| buf[(x, y)].symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            screen.contains("Command Palette"),
            "screen did not contain title:\n{screen}"
        );
        assert!(
            screen.contains("phosphor_green"),
            "screen did not contain phosphor_green:\n{screen}"
        );

        let handled = handle_palette_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut state,
            &entries,
            &[],
            &[],
        )
        .unwrap();
        assert!(handled);
        assert_eq!(state.theme.name, "phosphor_green");
        assert_eq!(state.overlay, OverlayMode::None);
    }

    #[test]
    fn discover_custom_themes_and_palette_entries_include_custom_toml() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("solarized.toml"), "name = \"solarized\"\n").unwrap();
        std::fs::write(dir.path().join("bad name.toml"), "name = \"bad\"\n").unwrap();
        std::fs::write(dir.path().join("notes.txt"), "ignored\n").unwrap();

        let discovered = discover_custom_themes(&[dir.path().to_path_buf()]);
        assert_eq!(discovered, vec!["solarized".to_string()]);

        let entries = build_palette_entries_with_themes(&discovered, &[]);
        assert!(entries.iter().any(|entry| {
            entry.id == "theme.solarized"
                && entry.label == "Theme: solarized"
                && entry.kind == PaletteItemKind::Theme("solarized".to_string())
        }));
    }

    #[test]
    fn palette_ignores_super_hyper_meta_char_input() {
        let mut state = EditorState::new(AppConfig::default()).unwrap();
        let entries = build_palette_entries(&[]);
        state.overlay = OverlayMode::CommandPalette;
        state.palette.query.clear();

        for key in [
            KeyEvent::new(KeyCode::Char('s'), KeyModifiers::SUPER),
            KeyEvent::new(KeyCode::Char('x'), KeyModifiers::HYPER),
            KeyEvent::new(KeyCode::Char('z'), KeyModifiers::META),
        ] {
            let handled = handle_palette_key(key, &mut state, &entries, &[], &[]).unwrap();
            assert!(!handled, "expected {key:?} to be ignored by palette");
            assert!(state.palette.query.is_empty());
        }

        let handled = handle_palette_key(
            KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE),
            &mut state,
            &entries,
            &[],
            &[],
        )
        .unwrap();
        assert!(handled);
        assert_eq!(state.palette.query, "t");
    }

    #[test]
    fn palette_sanitizes_control_chars_in_query_and_labels_at_standard_and_narrow_widths() {
        let query = "theme\x1b\u{9b}";
        let label = "theme\x1b\u{9b}\t\x07_long_theme_label_name_for_narrow_clip";

        let mut state = EditorState::new(AppConfig::default()).unwrap();
        state.overlay = OverlayMode::CommandPalette;
        state.palette.query = query.to_string();

        let entries = vec![PaletteEntry {
            id: "theme.custom".to_string(),
            label: label.to_string(),
            kind: PaletteItemKind::Theme("custom".to_string()),
        }];

        for (width, height) in [(60, 10), (24, 6)] {
            let backend = TestBackend::new(width, height);
            let mut terminal = Terminal::new(backend).unwrap();
            terminal
                .draw(|frame| {
                    render_command_palette(frame, Rect::new(0, 0, width, height), &state, &entries);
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

            if width == 60 {
                let screen: String = (0..height)
                    .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect::<String>())
                    .collect::<Vec<_>>()
                    .join("\n");
                assert!(
                    screen.contains("> theme??"),
                    "screen did not contain sanitized query:\n{screen}"
                );
                assert!(
                    screen.contains("theme?? ?_long_theme_label_name_for_narrow_clip"),
                    "screen did not contain sanitized label:\n{screen}"
                );
            }
        }

        assert_eq!(state.palette.query, query);
        assert_eq!(entries[0].label, label);
    }

    #[test]
    fn palette_locale_switch_preserves_personal_dict_load_warning_and_sets_status_on_clean_switch()
    {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("personal.dic"), [0xFF, 0xFE, 0x00]).unwrap();
        let dict_dirs = vec![dir.path().to_path_buf()];

        let config = AppConfig {
            spell_enabled: false,
            ..AppConfig::default()
        };
        let mut state = EditorState::new_with_dirs(config, &[], &dict_dirs).unwrap();
        state.overlay = OverlayMode::CommandPalette;
        let entries = vec![PaletteEntry {
            id: "spell.locale.en_US".to_string(),
            label: "Spell Locale: en_US".to_string(),
            kind: PaletteItemKind::Locale("en_US".to_string()),
        }];

        let handled = handle_palette_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut state,
            &entries,
            &[],
            &dict_dirs,
        )
        .unwrap();
        assert!(handled);
        assert_eq!(state.config.spell_locale, "en_US");
        let status = state
            .status_message
            .as_deref()
            .expect("expected personal.dic load warning status message");
        assert!(
            status.contains("Personal dictionary") && status.contains("could not be loaded"),
            "unexpected status message: {status:?}"
        );

        let mut clean_state = EditorState::new(AppConfig::default()).unwrap();
        clean_state.overlay = OverlayMode::CommandPalette;
        clean_state.status_message = Some("Saved".to_string());
        let handled = handle_palette_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut clean_state,
            &entries,
            &[],
            &[],
        )
        .unwrap();
        assert!(handled);
        assert_eq!(
            clean_state.status_message.as_deref(),
            Some("Spell locale: en_US")
        );

        let bad_entries = vec![PaletteEntry {
            id: "spell.locale.missing".to_string(),
            label: "Spell Locale: missing".to_string(),
            kind: PaletteItemKind::Locale("zz_ZZ".to_string()),
        }];
        clean_state.overlay = OverlayMode::CommandPalette;
        clean_state.status_message = Some("Prior status".to_string());
        let err = handle_palette_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut clean_state,
            &bad_entries,
            &[],
            &[],
        );
        assert!(err.is_err());
        assert_eq!(clean_state.status_message.as_deref(), Some("Prior status"));
    }

    #[test]
    fn palette_supports_cursor_editing_and_horizontal_scroll() {
        let mut state = EditorState::new(AppConfig::default()).expect("default editor state");
        let entries = build_palette_entries(&[]);
        state.overlay = OverlayMode::CommandPalette;
        state.palette.query.clear();
        state.palette.query_cursor = None;

        for ch in ['t', 'h', 'e', 'm'] {
            assert!(handle_palette_key(
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE),
                &mut state,
                &entries,
                &[],
                &[],
            )
            .expect("type query"));
        }
        assert!(handle_palette_key(
            KeyEvent::new(KeyCode::Home, KeyModifiers::NONE),
            &mut state,
            &entries,
            &[],
            &[],
        )
        .expect("home"));
        assert!(handle_palette_key(
            KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE),
            &mut state,
            &entries,
            &[],
            &[],
        )
        .expect("insert x"));
        assert_eq!(state.palette.query, "xthem");

        assert!(handle_palette_key(
            KeyEvent::new(KeyCode::Left, KeyModifiers::NONE),
            &mut state,
            &entries,
            &[],
            &[],
        )
        .expect("left"));
        assert!(handle_palette_key(
            KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE),
            &mut state,
            &entries,
            &[],
            &[],
        )
        .expect("delete"));
        assert_eq!(state.palette.query, "them");

        assert!(handle_palette_key(
            KeyEvent::new(KeyCode::End, KeyModifiers::NONE),
            &mut state,
            &entries,
            &[],
            &[],
        )
        .expect("end"));
        assert!(handle_palette_key(
            KeyEvent::new(KeyCode::Char('e'), KeyModifiers::NONE),
            &mut state,
            &entries,
            &[],
            &[],
        )
        .expect("append e"));
        assert_eq!(state.palette.query, "theme");

        state.palette.query.clear();
        state.palette.query_cursor = None;
        let long_query = format!("{}omega", "alpha_beta_".repeat(6));
        assert!(long_query.chars().count() >= 70);
        for ch in long_query.chars() {
            assert!(handle_palette_key(
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE),
                &mut state,
                &entries,
                &[],
                &[],
            )
            .expect("type long query"));
        }

        let mut terminal = Terminal::new(TestBackend::new(20, 6)).expect("narrow terminal");
        terminal
            .draw(|frame| {
                render_command_palette(frame, Rect::new(0, 0, 20, 6), &state, &entries);
            })
            .expect("render narrow palette");
        let buf = terminal.backend().buffer();
        let prompt_row: String = (0..20).map(|x| buf[(x, 1)].symbol()).collect();
        assert!(
            prompt_row.contains("omega"),
            "expected palette prompt row to scroll and show 'omega': {prompt_row:?}"
        );

        state.palette.query = "café_日本語_omega".to_string();
        state.palette.query_cursor = Some(5);
        for (width, height) in [(0u16, 0u16), (20u16, 5u16)] {
            let mut narrow =
                Terminal::new(TestBackend::new(width.max(1), height.max(1))).expect("narrow");
            narrow
                .draw(|frame| {
                    render_command_palette(frame, Rect::new(0, 0, width, height), &state, &entries);
                })
                .expect("narrow UTF-8 palette render");
        }
    }

    #[test]
    fn palette_display_width_scroll_and_cursor_highlight() {
        let mut state = EditorState::new(AppConfig::default()).expect("default editor state");
        let entries = build_palette_entries(&[]);
        state.overlay = OverlayMode::CommandPalette;
        let cursor_fg = rgb_to_color(state.theme.palette.cursor_fg);
        let cursor_bg = rgb_to_color(state.theme.palette.cursor_bg);
        let surface_bg = rgb_to_color(state.theme.palette.surface);

        let cjk_query = format!("{}終", "日".repeat(13));
        assert_eq!(cjk_query.chars().count(), 14);
        state.palette.query = cjk_query;
        state.palette.query_cursor = None;

        let mut terminal = Terminal::new(TestBackend::new(20, 6)).expect("20x6 terminal");
        terminal
            .draw(|frame| {
                render_command_palette(frame, Rect::new(0, 0, 20, 6), &state, &entries);
            })
            .expect("render CJK palette");
        let buf = terminal.backend().buffer();
        let prompt_y = 1u16;
        let end_char_x = (3u16..19u16)
            .find(|&x| buf[(x, prompt_y)].symbol() == "終")
            .expect("expected '終' to be visible on palette prompt row");
        let cursor_x = end_char_x + 2;
        assert!(
            cursor_x < 19,
            "expected trailing cursor cell inside palette prompt row, got x={cursor_x}"
        );
        assert_eq!(buf[(cursor_x, prompt_y)].bg, cursor_bg);
        assert_eq!(buf[(cursor_x, prompt_y)].fg, cursor_fg);
        assert_eq!(buf[(19, prompt_y)].symbol(), "│");

        state.palette.query = "theme".to_string();
        state.palette.query_cursor = Some(2);
        terminal
            .draw(|frame| {
                render_command_palette(frame, Rect::new(0, 0, 20, 6), &state, &entries);
            })
            .expect("render mid-string cursor palette");
        let buf = terminal.backend().buffer();
        assert_eq!(buf[(4, prompt_y)].symbol(), "h");
        assert_eq!(buf[(4, prompt_y)].bg, surface_bg);
        assert_eq!(buf[(5, prompt_y)].symbol(), "e");
        assert_eq!(buf[(5, prompt_y)].bg, cursor_bg);
        assert_eq!(buf[(5, prompt_y)].fg, cursor_fg);
        assert_eq!(buf[(6, prompt_y)].symbol(), "m");
        assert_eq!(buf[(6, prompt_y)].bg, surface_bg);

        state.palette.query = format!("{}終", "日".repeat(13));
        for cursor in [None, Some(0), Some(13)] {
            state.palette.query_cursor = cursor;
            for (width, height) in [(0u16, 0u16), (3u16, 3u16), (20u16, 5u16)] {
                let mut narrow = Terminal::new(TestBackend::new(width.max(1), height.max(1)))
                    .expect("narrow CJK palette terminal");
                narrow
                    .draw(|frame| {
                        render_command_palette(
                            frame,
                            Rect::new(0, 0, width, height),
                            &state,
                            &entries,
                        );
                    })
                    .expect("render narrow CJK palette");
            }
        }
    }

    #[test]
    fn palette_handles_combining_marks_and_vs16_emoji() {
        let mut state = EditorState::new(AppConfig::default()).expect("default editor state");
        let entries = build_palette_entries(&[]);
        state.overlay = OverlayMode::CommandPalette;
        let cursor_fg = rgb_to_color(state.theme.palette.cursor_fg);
        let cursor_bg = rgb_to_color(state.theme.palette.cursor_bg);
        let prompt_y = 1u16;

        // 1. NFD combining mark stays intact under cursor
        state.palette.query = "e\u{0301}x".to_string();
        state.palette.query_cursor = Some(1);
        let mut terminal = Terminal::new(TestBackend::new(20, 6)).expect("20x6 terminal");
        terminal
            .draw(|frame| {
                render_command_palette(frame, Rect::new(0, 0, 20, 6), &state, &entries);
            })
            .expect("render NFD palette");
        let buf = terminal.backend().buffer();
        let cluster_x = (3u16..19u16)
            .find(|&x| buf[(x, prompt_y)].symbol() == "e\u{0301}")
            .expect("expected combining cluster 'e\\u{0301}' on palette prompt row");
        assert_eq!(buf[(cluster_x, prompt_y)].bg, cursor_bg);
        assert_eq!(buf[(cluster_x, prompt_y)].fg, cursor_fg);

        // 2. 10 VS16 heart clusters + "Z" scrolls without clipping right border
        state.palette.query = format!("{}Z", "\u{2764}\u{FE0F}".repeat(10));
        state.palette.query_cursor = None;
        terminal
            .draw(|frame| {
                render_command_palette(frame, Rect::new(0, 0, 20, 6), &state, &entries);
            })
            .expect("render VS16 heart palette");
        let buf = terminal.backend().buffer();
        let z_x = (3u16..19u16)
            .find(|&x| buf[(x, prompt_y)].symbol() == "Z")
            .expect("expected 'Z' on palette prompt row");
        let cursor_x = z_x + 1;
        assert!(
            cursor_x < 19,
            "expected trailing cursor cell inside palette prompt row, got x={cursor_x}"
        );
        assert_eq!(buf[(cursor_x, prompt_y)].bg, cursor_bg);
        assert_eq!(buf[(cursor_x, prompt_y)].fg, cursor_fg);
        assert_eq!(buf[(19, prompt_y)].symbol(), "│");
    }
}
