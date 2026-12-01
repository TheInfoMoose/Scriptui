use std::io::{self, Write};
use std::path::PathBuf;
use std::time::Duration;

use crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent,
    MouseEventKind,
};
use ratatui::backend::Backend;
use ratatui::layout::Rect;
use ratatui::{Frame, Terminal};
use scriptui_core::{
    Action, AppConfig, EditorState, IndentStyle, OverlayMode, ScriptuiError, ScriptuiResult,
    WrappedLayout,
};

use crate::chrome::{
    render_preview_edge_tab, render_split_divider, render_status_bar, render_tab_bar, TabHitbox,
};
use crate::cli::Cli;
use crate::find_bar::{handle_find_bar_key, render_find_bar, FindBarState, FindFocus};
use crate::layout_tree::{compute_screen_regions, ScreenRegions};
use crate::modals::{
    handle_confirm_modal_key, handle_file_prompt_key, handle_spell_quick_fix_key,
    render_confirm_modal, render_file_prompt, render_spell_quick_fix,
};
use crate::mouse::{is_over_preview, MouseContext, MouseRouter};
use crate::palette::{
    build_palette_entries_with_themes, discover_custom_themes, discover_installed_locales,
    handle_palette_key, render_command_palette, PaletteEntry,
};
use crate::preview_pane::{render_preview_pane, PreviewPaneState};
use crate::terminal::{crossterm_key_to_chord, write_osc52_clipboard, TerminalGuard};
use crate::viewport::{render_editor_viewport, ViewportMetrics};

fn is_blocking_modal(overlay: OverlayMode) -> bool {
    matches!(
        overlay,
        OverlayMode::CommandPalette
            | OverlayMode::SpellQuickFix
            | OverlayMode::ConfirmQuit
            | OverlayMode::ConfirmCloseBuffer
            | OverlayMode::OpenFilePrompt
            | OverlayMode::SaveAsPrompt
    )
}

fn char_to_byte_idx(s: &str, char_idx: usize) -> usize {
    s.char_indices()
        .nth(char_idx)
        .map_or(s.len(), |(byte_idx, _)| byte_idx)
}

fn insert_at_overlay_cursor(target: &mut String, cursor: &mut Option<usize>, text: &str) {
    let char_len = target.chars().count();
    let pos = cursor.map_or(char_len, |idx| idx.min(char_len));
    let added = text.chars().count();
    if added > 0 {
        let byte_idx = char_to_byte_idx(target, pos);
        target.insert_str(byte_idx, text);
    }
    let new_len = char_len + added;
    let new_pos = pos + added;
    *cursor = if new_pos >= new_len {
        None
    } else {
        Some(new_pos)
    };
}

fn poll_and_read_event<P, R>(poll_fn: P, read_fn: R) -> io::Result<Option<Event>>
where
    P: FnOnce() -> io::Result<bool>,
    R: FnOnce() -> io::Result<Event>,
{
    match poll_fn() {
        Ok(true) => match read_fn() {
            Ok(ev) => Ok(Some(ev)),
            Err(err) if err.kind() == io::ErrorKind::Interrupted => Ok(None),
            Err(err) => Err(err),
        },
        Ok(false) => Ok(None),
        Err(err) if err.kind() == io::ErrorKind::Interrupted => Ok(None),
        Err(err) => Err(err),
    }
}

#[derive(Debug, Clone)]
pub struct FrameState {
    pub regions: ScreenRegions,
    pub tab_hitboxes: Vec<TabHitbox>,
    pub viewport: Option<ViewportMetrics>,
    pub wrapped_layout: Option<WrappedLayout>,
    pub total_area: Rect,
}

pub struct TuiApp {
    pub state: EditorState,
    pub mouse: MouseRouter,
    pub last_frame: Option<FrameState>,
    pub follow_cursor: bool,
    pub preview_pane: PreviewPaneState,
    pub find_bar: FindBarState,
    pub palette_entries: Vec<PaletteEntry>,
}

impl TuiApp {
    pub fn from_cli(cli: &Cli) -> ScriptuiResult<Self> {
        let config_dir = AppConfig::default_config_dir();
        let theme_dirs = [config_dir.join("themes")];
        let dict_dirs = [config_dir.join("dicts")];
        let config_path = config_dir.join("config.toml");
        let (mut config, config_warning) = match AppConfig::load_or_default(&config_path) {
            Ok(cfg) => (cfg, None),
            Err(err) => (
                AppConfig::default(),
                Some(format!("Config error ({}): {err}", config_path.display())),
            ),
        };
        if let Some(theme) = &cli.theme {
            config.theme = theme.clone();
        }
        if let Some(locale) = &cli.locale {
            config.spell_locale = locale.clone();
        }

        let mut state = EditorState::new_with_dirs(config, &theme_dirs, &dict_dirs)?;
        if let Some(warning) = config_warning {
            state.status_message = Some(match state.status_message.take() {
                Some(existing) if !existing.is_empty() => format!("{warning}; {existing}"),
                _ => warning,
            });
        }
        for path in &cli.files {
            state.buffers.open_or_create_file(path)?;
        }

        Ok(Self {
            state,
            mouse: MouseRouter::default(),
            last_frame: None,
            follow_cursor: true,
            preview_pane: PreviewPaneState::default(),
            find_bar: FindBarState::default(),
            palette_entries: Vec::new(),
        })
    }

    pub fn refresh_palette_entries(&mut self) {
        let config_dir = AppConfig::default_config_dir();
        let theme_dirs = [config_dir.join("themes")];
        let dict_dirs = [config_dir.join("dicts")];
        let custom_themes = discover_custom_themes(&theme_dirs);
        let locales = discover_installed_locales(&dict_dirs);
        self.palette_entries = build_palette_entries_with_themes(&custom_themes, &locales);
    }

    pub fn render_frame(&mut self, frame: &mut Frame) {
        let total_area = frame.area();
        let regions =
            compute_screen_regions(total_area, self.state.preview_mode, self.state.overlay);
        let tab_hitboxes = render_tab_bar(frame, regions.tab_bar, &self.state);

        let last_editor_width = self.last_frame.as_ref().and_then(|f| {
            f.viewport
                .map(|v| v.text_area.width as usize)
                .or_else(|| f.wrapped_layout.as_ref().map(|wl| wl.viewport_width))
        });

        let (viewport, mut wrapped_layout) = if let Some(editor_rect) = regions.editor {
            let (metrics, layout) =
                render_editor_viewport(frame, editor_rect, &mut self.state, self.follow_cursor);
            (Some(metrics), Some(layout))
        } else {
            (None, None)
        };

        if let Some(edge_rect) = regions.preview_edge_tab {
            render_preview_edge_tab(frame, edge_rect, &self.state.theme);
        }

        if let Some(div_rect) = regions.split_divider {
            render_split_divider(frame, div_rect, &self.state.theme);
        }

        let editor_top_source_line = if let Some(wl) = wrapped_layout.as_ref() {
            wl.visual_lines
                .get(self.state.buffers.active().scroll_line)
                .map_or(0, |vl| vl.logical_line)
        } else if let Some(preview_rect) = regions.preview {
            let fallback_width = last_editor_width
                .unwrap_or_else(|| preview_rect.width.max(1) as usize)
                .max(1);
            let tab_width = match self.state.config.indent.style {
                IndentStyle::Spaces(w) => w.max(1) as usize,
                IndentStyle::Tabs => 4,
            };
            let soft_wrap = self.state.config.soft_wrap;
            let layout = self
                .state
                .active_wrapped_layout(fallback_width, soft_wrap, tab_width)
                .clone();
            let scroll_line = self.state.buffers.active().scroll_line;
            let top_line = layout
                .visual_lines
                .get(scroll_line)
                .or_else(|| layout.visual_lines.last())
                .map_or(0, |vl| vl.logical_line);
            wrapped_layout = Some(layout);
            top_line
        } else {
            self.state.buffers.active().scroll_line
        };

        if let Some(preview_rect) = regions.preview {
            render_preview_pane(
                frame,
                preview_rect,
                &self.state,
                &mut self.preview_pane,
                editor_top_source_line,
            );
        }

        if let Some(find_rect) = regions.find_bar {
            render_find_bar(frame, find_rect, &self.state, self.find_bar);
        }

        render_status_bar(frame, regions.status_bar, &self.state);

        match self.state.overlay {
            OverlayMode::CommandPalette => {
                if self.palette_entries.is_empty() {
                    self.refresh_palette_entries();
                }
                render_command_palette(frame, total_area, &self.state, &self.palette_entries);
            }
            OverlayMode::SpellQuickFix => {
                render_spell_quick_fix(frame, total_area, &self.state);
            }
            OverlayMode::ConfirmQuit | OverlayMode::ConfirmCloseBuffer => {
                render_confirm_modal(frame, total_area, &self.state);
            }
            OverlayMode::OpenFilePrompt | OverlayMode::SaveAsPrompt => {
                render_file_prompt(frame, total_area, &self.state);
            }
            OverlayMode::None | OverlayMode::Find | OverlayMode::Replace => {}
        }

        self.last_frame = Some(FrameState {
            regions,
            tab_hitboxes,
            viewport,
            wrapped_layout,
            total_area,
        });
    }

    fn reset_find_bar_state(&mut self) {
        self.find_bar.focus = FindFocus::Query;
        self.find_bar.query_cursor = None;
        self.find_bar.replacement_cursor = None;
    }

    fn sync_find_bar_state(&mut self, prev_overlay: OverlayMode, prev_buffer_id: usize) {
        let buffer_changed = self.state.buffers.active().id != prev_buffer_id;
        let overlay_changed = self.state.overlay != prev_overlay;
        let involves_find_overlay =
            matches!(prev_overlay, OverlayMode::Find | OverlayMode::Replace)
                || matches!(self.state.overlay, OverlayMode::Find | OverlayMode::Replace);

        if buffer_changed {
            self.state.find_replace.matches.clear();
            self.state.find_replace.active_match = None;
            if involves_find_overlay {
                self.reset_find_bar_state();
            }
        }

        if overlay_changed && involves_find_overlay {
            self.reset_find_bar_state();
        }
    }

    pub fn handle_key_event<W: Write>(
        &mut self,
        key: KeyEvent,
        clipboard_out: &mut W,
    ) -> ScriptuiResult<()> {
        if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
            return Ok(());
        }
        self.follow_cursor = true;
        let prev_overlay = self.state.overlay;
        let prev_buffer_id = self.state.buffers.active().id;

        match self.state.overlay {
            OverlayMode::Find | OverlayMode::Replace => {
                if handle_find_bar_key(key, &mut self.state, &mut self.find_bar)? {
                    self.sync_find_bar_state(prev_overlay, prev_buffer_id);
                    return Ok(());
                }
            }
            OverlayMode::CommandPalette => {
                if self.palette_entries.is_empty() {
                    self.refresh_palette_entries();
                }
                let config_dir = AppConfig::default_config_dir();
                let theme_dirs = [config_dir.join("themes")];
                let dict_dirs = [config_dir.join("dicts")];
                let _ = handle_palette_key(
                    key,
                    &mut self.state,
                    &self.palette_entries,
                    &theme_dirs,
                    &dict_dirs,
                )?;
                self.sync_find_bar_state(prev_overlay, prev_buffer_id);
                return Ok(());
            }
            OverlayMode::SpellQuickFix => {
                let _ = handle_spell_quick_fix_key(key, &mut self.state)?;
                return Ok(());
            }
            OverlayMode::ConfirmQuit | OverlayMode::ConfirmCloseBuffer => {
                let _ = handle_confirm_modal_key(key, &mut self.state);
                self.sync_find_bar_state(prev_overlay, prev_buffer_id);
                return Ok(());
            }
            OverlayMode::OpenFilePrompt | OverlayMode::SaveAsPrompt => {
                let _ = handle_file_prompt_key(key, &mut self.state)?;
                self.sync_find_bar_state(prev_overlay, prev_buffer_id);
                return Ok(());
            }
            OverlayMode::None => {}
        }

        if let Some(action) = crossterm_key_to_chord(key).and_then(|c| self.state.keymap.lookup(c))
        {
            match action {
                Action::Copy => {
                    let selected = self.state.selected_text();
                    if !selected.is_empty() {
                        write_osc52_clipboard(clipboard_out, &selected).map_err(|source| {
                            ScriptuiError::Io {
                                path: PathBuf::from("clipboard"),
                                source,
                            }
                        })?;
                    }
                    self.state.dispatch(Action::Copy)?;
                }
                Action::Cut => {
                    let selected = self.state.selected_text();
                    if !selected.is_empty() {
                        write_osc52_clipboard(clipboard_out, &selected).map_err(|source| {
                            ScriptuiError::Io {
                                path: PathBuf::from("clipboard"),
                                source,
                            }
                        })?;
                    }
                    self.state.dispatch(Action::Cut)?;
                }
                Action::TogglePreview | Action::ExpandPreview => {
                    self.preview_pane.sync_enabled = true;
                    self.state.dispatch(action)?;
                }
                Action::OpenCommandPalette => {
                    self.refresh_palette_entries();
                    self.state.dispatch(Action::OpenCommandPalette)?;
                }
                Action::OpenFind | Action::OpenReplace => {
                    self.reset_find_bar_state();
                    self.state.dispatch(action)?;
                }
                Action::NextBuffer
                | Action::PrevBuffer
                | Action::CloseBuffer
                | Action::NewBuffer => {
                    self.state.dispatch(action)?;
                    self.state.find_replace.matches.clear();
                    self.state.find_replace.active_match = None;
                    if matches!(prev_overlay, OverlayMode::Find | OverlayMode::Replace)
                        || matches!(self.state.overlay, OverlayMode::Find | OverlayMode::Replace)
                    {
                        self.reset_find_bar_state();
                    }
                }
                other => {
                    self.state.dispatch(other)?;
                }
            }
        } else if let KeyCode::Char(c) = key.code {
            if !key.modifiers.intersects(
                KeyModifiers::CONTROL
                    | KeyModifiers::ALT
                    | KeyModifiers::SUPER
                    | KeyModifiers::HYPER
                    | KeyModifiers::META,
            ) {
                let s = c.to_string();
                self.state.insert_text(&s);
            }
        }

        self.sync_find_bar_state(prev_overlay, prev_buffer_id);
        Ok(())
    }

    pub fn handle_mouse_event(&mut self, mouse: MouseEvent) -> ScriptuiResult<bool> {
        if is_blocking_modal(self.state.overlay) {
            return Ok(false);
        }

        let Some(frame) = self.last_frame.as_ref() else {
            return Ok(false);
        };

        if matches!(
            mouse.kind,
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown
        ) && is_over_preview(frame.regions, mouse.column, mouse.row)
        {
            self.preview_pane.sync_enabled = false;
            let max_scroll = self
                .preview_pane
                .total_lines
                .saturating_sub(self.preview_pane.viewport_height.max(1));
            self.preview_pane.scroll_line = match mouse.kind {
                MouseEventKind::ScrollUp => self
                    .preview_pane
                    .scroll_line
                    .saturating_sub(3)
                    .min(max_scroll),
                MouseEventKind::ScrollDown => self
                    .preview_pane
                    .scroll_line
                    .saturating_add(3)
                    .min(max_scroll),
                _ => self.preview_pane.scroll_line,
            };
            return Ok(true);
        }

        match mouse.kind {
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
                self.follow_cursor = false;
            }
            MouseEventKind::Down(MouseButton::Left | MouseButton::Right) => {
                self.follow_cursor = true;
            }
            _ => {}
        }

        let ctx = MouseContext {
            regions: frame.regions,
            tab_hitboxes: &frame.tab_hitboxes,
            viewport: frame.viewport,
            wrapped_layout: frame.wrapped_layout.as_ref(),
            total_area: frame.total_area,
        };

        let prev_overlay = self.state.overlay;
        let prev_buffer_id = self.state.buffers.active().id;
        let handled = self.mouse.handle_mouse(mouse, &mut self.state, &ctx)?;
        self.sync_find_bar_state(prev_overlay, prev_buffer_id);
        Ok(handled)
    }

    pub fn handle_paste_event(&mut self, text: &str) -> ScriptuiResult<()> {
        let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
        let single_line = normalized.replace('\n', " ");

        match self.state.overlay {
            OverlayMode::None => {
                self.state.insert_text(&normalized);
                self.follow_cursor = true;
            }
            OverlayMode::Find => {
                insert_at_overlay_cursor(
                    &mut self.state.find_replace.query.pattern,
                    &mut self.find_bar.query_cursor,
                    &single_line,
                );
                match self.state.update_find_matches() {
                    Ok(_) => {}
                    Err(ScriptuiError::InvalidRegex { pattern, source }) => {
                        self.state.find_replace.matches.clear();
                        self.state.find_replace.active_match = None;
                        self.state.status_message =
                            Some(format!("Invalid regex '{pattern}': {source}"));
                    }
                    Err(err) => return Err(err),
                }
            }
            OverlayMode::Replace => {
                if self.find_bar.focus == FindFocus::Replacement {
                    insert_at_overlay_cursor(
                        &mut self.state.find_replace.replacement,
                        &mut self.find_bar.replacement_cursor,
                        &single_line,
                    );
                } else {
                    insert_at_overlay_cursor(
                        &mut self.state.find_replace.query.pattern,
                        &mut self.find_bar.query_cursor,
                        &single_line,
                    );
                    match self.state.update_find_matches() {
                        Ok(_) => {}
                        Err(ScriptuiError::InvalidRegex { pattern, source }) => {
                            self.state.find_replace.matches.clear();
                            self.state.find_replace.active_match = None;
                            self.state.status_message =
                                Some(format!("Invalid regex '{pattern}': {source}"));
                        }
                        Err(err) => return Err(err),
                    }
                }
            }
            OverlayMode::CommandPalette => {
                insert_at_overlay_cursor(
                    &mut self.state.palette.query,
                    &mut self.state.palette.query_cursor,
                    &single_line,
                );
                self.state.palette.selected_index = 0;
            }
            OverlayMode::OpenFilePrompt | OverlayMode::SaveAsPrompt => {
                insert_at_overlay_cursor(
                    &mut self.state.file_prompt_input,
                    &mut self.state.file_prompt_cursor,
                    &single_line,
                );
            }
            OverlayMode::SpellQuickFix
            | OverlayMode::ConfirmQuit
            | OverlayMode::ConfirmCloseBuffer => {}
        }

        Ok(())
    }

    pub fn run_event_loop(&mut self, guard: &mut TerminalGuard) -> io::Result<()> {
        let (terminal, should_terminate, handle_suspend) = guard.split_for_event_loop();
        let mut stdout = io::stdout();
        self.run_event_loop_with(
            terminal,
            should_terminate,
            handle_suspend,
            || event::poll(Duration::from_millis(50)),
            event::read,
            &mut stdout,
        )
    }

    fn run_event_loop_with<B, FT, FS, FP, FR, W>(
        &mut self,
        terminal: &mut Terminal<B>,
        mut should_terminate: FT,
        mut handle_suspend: FS,
        mut poll_fn: FP,
        mut read_fn: FR,
        clipboard_out: &mut W,
    ) -> io::Result<()>
    where
        B: Backend,
        FT: FnMut() -> bool,
        FS: FnMut(&mut Terminal<B>) -> io::Result<bool>,
        FP: FnMut() -> io::Result<bool>,
        FR: FnMut() -> io::Result<Event>,
        W: Write,
    {
        let mut needs_redraw = true;
        while !self.state.should_quit {
            if should_terminate() {
                self.state.should_quit = true;
                break;
            }
            if handle_suspend(terminal)? {
                needs_redraw = true;
            }

            if needs_redraw {
                terminal.draw(|f| self.render_frame(f))?;
                needs_redraw = false;
            }

            if let Some(ev) = poll_and_read_event(&mut poll_fn, &mut read_fn)? {
                match ev {
                    Event::Key(key) => {
                        if let Err(err) = self.handle_key_event(key, clipboard_out) {
                            self.state.status_message = Some(err.to_string());
                        }
                        needs_redraw = true;
                    }
                    Event::Mouse(mouse) => {
                        if let Err(err) = self.handle_mouse_event(mouse) {
                            self.state.status_message = Some(err.to_string());
                        }
                        needs_redraw = true;
                    }
                    Event::Paste(text) => {
                        if let Err(err) = self.handle_paste_event(&text) {
                            self.state.status_message = Some(err.to_string());
                        }
                        needs_redraw = true;
                    }
                    Event::Resize(_, _) => {
                        needs_redraw = true;
                    }
                    _ => {}
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    use super::*;

    #[test]
    fn tui_app_renders_full_shell_and_handles_typing_and_osc52_copy() {
        let cli = Cli {
            command: None,
            theme: Some("crt_amber".to_string()),
            locale: None,
            files: Vec::new(),
        };
        let mut app = TuiApp::from_cli(&cli).expect("TuiApp should initialize from CLI");

        let mut clipboard_buf = Vec::new();
        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('H'), KeyModifiers::SHIFT),
            &mut clipboard_buf,
        )
        .expect("typing H should succeed");
        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('i'), KeyModifiers::NONE),
            &mut clipboard_buf,
        )
        .expect("typing i should succeed");
        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('a'), KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .expect("Ctrl+A should succeed");
        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .expect("Ctrl+C should succeed");

        let clipboard_str =
            String::from_utf8(clipboard_buf).expect("OSC 52 output should be valid UTF-8");
        assert!(
            clipboard_str.contains("SGk="),
            "expected OSC 52 buffer to contain base64 'SGk=', got {clipboard_str:?}"
        );

        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).expect("test terminal should initialize");
        terminal
            .draw(|frame| app.render_frame(frame))
            .expect("render_frame should succeed");

        assert!(app.last_frame.is_some());

        let buffer = terminal.backend().buffer();
        let mut rendered = String::new();
        for y in 0..buffer.area.height {
            for x in 0..buffer.area.width {
                rendered.push_str(buffer[(x, y)].symbol());
            }
            rendered.push('\n');
        }

        assert!(
            rendered.contains("Hi"),
            "expected rendered buffer to contain 'Hi', got:\n{rendered}"
        );
        assert!(
            rendered.contains("crt_amber"),
            "expected rendered buffer to contain 'crt_amber', got:\n{rendered}"
        );
    }

    #[test]
    fn mouse_wheel_scroll_not_snapped_back_on_next_render() {
        let cli = Cli {
            command: None,
            theme: None,
            locale: None,
            files: Vec::new(),
        };
        let mut app = TuiApp::from_cli(&cli).expect("TuiApp should initialize from CLI");
        let content = (1..=20)
            .map(|i| format!("line {i}"))
            .collect::<Vec<_>>()
            .join("\n");
        app.state.buffers.active_mut().document =
            scriptui_core::DocumentBuffer::from_str_content(&content);

        let backend = TestBackend::new(80, 10);
        let mut terminal = Terminal::new(backend).expect("test terminal should initialize");
        terminal
            .draw(|frame| app.render_frame(frame))
            .expect("initial render_frame should succeed");

        app.handle_mouse_event(MouseEvent {
            kind: MouseEventKind::ScrollDown,
            column: 10,
            row: 2,
            modifiers: KeyModifiers::NONE,
        })
        .expect("ScrollDown should succeed");
        assert!(!app.follow_cursor);
        assert_eq!(app.state.buffers.active().scroll_line, 3);

        terminal
            .draw(|frame| app.render_frame(frame))
            .expect("second render_frame should succeed");
        assert_eq!(app.state.buffers.active().scroll_line, 3);

        let mut clipboard_buf = Vec::new();
        app.handle_key_event(
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
            &mut clipboard_buf,
        )
        .expect("Right key should succeed");
        assert!(app.follow_cursor);

        terminal
            .draw(|frame| app.render_frame(frame))
            .expect("third render_frame should succeed");
        assert_eq!(app.state.buffers.active().scroll_line, 0);
    }

    fn render_to_string(terminal: &mut Terminal<TestBackend>, app: &mut TuiApp) -> String {
        terminal
            .draw(|frame| app.render_frame(frame))
            .expect("render_frame should succeed");
        let buffer = terminal.backend().buffer();
        let mut rendered = String::new();
        for y in 0..buffer.area.height {
            for x in 0..buffer.area.width {
                rendered.push_str(buffer[(x, y)].symbol());
            }
            rendered.push('\n');
        }
        rendered
    }

    #[test]
    fn tui_app_overlays_and_styled_preview_integration() {
        let cli = Cli {
            command: None,
            theme: Some("crt_amber".to_string()),
            locale: None,
            files: Vec::new(),
        };
        let mut app = TuiApp::from_cli(&cli).expect("TuiApp should initialize from CLI");
        app.state
            .insert_text("# Heading\n\n- [x] Done\n\nfoo bar foo");

        let backend = TestBackend::new(100, 24);
        let mut terminal = Terminal::new(backend).expect("test terminal should initialize");
        let mut clipboard_buf = Vec::new();

        // 1. Open split preview (Ctrl+Shift+P), render, assert styled preview title and heading
        app.handle_key_event(
            KeyEvent::new(
                KeyCode::Char('P'),
                KeyModifiers::CONTROL | KeyModifiers::SHIFT,
            ),
            &mut clipboard_buf,
        )
        .expect("Ctrl+Shift+P should toggle preview");
        let rendered = render_to_string(&mut terminal, &mut app);
        assert!(
            rendered.contains("Preview [SYNC]"),
            "expected rendered buffer to contain 'Preview [SYNC]', got:\n{rendered}"
        );
        assert!(
            rendered.contains("Heading"),
            "expected rendered buffer to contain 'Heading', got:\n{rendered}"
        );

        // 2. Open Command Palette (Ctrl+P), type "ice_cyan", Enter -> theme switches
        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .expect("Ctrl+P should open command palette");
        assert_eq!(app.state.overlay, OverlayMode::CommandPalette);
        for ch in "ice_cyan".chars() {
            app.handle_key_event(
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE),
                &mut clipboard_buf,
            )
            .expect("typing palette query should succeed");
        }
        app.handle_key_event(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut clipboard_buf,
        )
        .expect("Enter in command palette should succeed");
        assert_eq!(app.state.theme.name, "ice_cyan");

        // 3. Open Find bar (Ctrl+F), type "foo", render, assert "1/2", Alt+Enter -> 2 selections
        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .expect("Ctrl+F should open find bar");
        assert_eq!(app.state.overlay, OverlayMode::Find);
        for ch in "foo".chars() {
            app.handle_key_event(
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE),
                &mut clipboard_buf,
            )
            .expect("typing find query should succeed");
        }
        let rendered = render_to_string(&mut terminal, &mut app);
        assert!(
            rendered.contains("1/2"),
            "expected find bar to show '1/2', got:\n{rendered}"
        );
        app.handle_key_event(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::ALT),
            &mut clipboard_buf,
        )
        .expect("Alt+Enter should select all occurrences");
        assert_eq!(app.state.buffers.active().document.selection().len(), 2);
        assert_eq!(app.state.overlay, OverlayMode::None);

        // 4. Ctrl+Q on dirty buffer -> ConfirmQuit modal -> 'y' sets should_quit
        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .expect("Ctrl+Q should prompt on dirty buffer");
        assert_eq!(app.state.overlay, OverlayMode::ConfirmQuit);
        let rendered = render_to_string(&mut terminal, &mut app);
        assert!(
            rendered.contains("Quit?"),
            "expected confirm modal to render, got:\n{rendered}"
        );
        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE),
            &mut clipboard_buf,
        )
        .expect("'y' should confirm quit");
        assert!(app.state.should_quit);
    }

    #[test]
    fn blocking_modals_trap_unhandled_keys_and_ignore_mouse() {
        let cli = Cli {
            command: None,
            theme: None,
            locale: None,
            files: Vec::new(),
        };
        let mut app = TuiApp::from_cli(&cli).expect("TuiApp should initialize from CLI");
        app.state.insert_text("hello");

        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).expect("test terminal should initialize");
        terminal
            .draw(|frame| app.render_frame(frame))
            .expect("render_frame should succeed");

        let mut clipboard_buf = Vec::new();
        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .expect("Ctrl+Q should open ConfirmQuit");
        assert_eq!(app.state.overlay, OverlayMode::ConfirmQuit);

        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE),
            &mut clipboard_buf,
        )
        .expect("'x' should be trapped");
        app.handle_key_event(
            KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE),
            &mut clipboard_buf,
        )
        .expect("Backspace should be trapped");

        let mouse_handled = app
            .handle_mouse_event(MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: 10,
                row: 2,
                modifiers: KeyModifiers::NONE,
            })
            .expect("mouse event should not error");
        assert!(!mouse_handled);

        assert_eq!(app.state.buffers.active().document.text(), "hello");
        assert_eq!(app.state.overlay, OverlayMode::ConfirmQuit);
    }

    #[test]
    fn alt_enter_resets_find_focus_and_palette_entries_cached() {
        use crate::find_bar::FindFocus;

        let cli = Cli {
            command: None,
            theme: None,
            locale: None,
            files: Vec::new(),
        };
        let mut app = TuiApp::from_cli(&cli).expect("TuiApp should initialize from CLI");
        app.state.insert_text("foo bar foo");
        assert!(app.palette_entries.is_empty());

        let mut clipboard_buf = Vec::new();
        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('h'), KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .expect("Ctrl+H should open Replace");
        assert_eq!(app.state.overlay, OverlayMode::Replace);

        for ch in "foo".chars() {
            app.handle_key_event(
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE),
                &mut clipboard_buf,
            )
            .expect("typing find query should succeed");
        }
        app.handle_key_event(
            KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE),
            &mut clipboard_buf,
        )
        .expect("Tab should switch focus to Replacement");
        assert_eq!(app.find_bar.focus, FindFocus::Replacement);

        app.handle_key_event(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::ALT),
            &mut clipboard_buf,
        )
        .expect("Alt+Enter should select all occurrences");
        assert_eq!(app.state.overlay, OverlayMode::None);
        assert_eq!(app.find_bar.focus, FindFocus::Query);

        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .expect("Ctrl+P should open CommandPalette");
        assert_eq!(app.state.overlay, OverlayMode::CommandPalette);
        assert!(!app.palette_entries.is_empty());
        let cached_len = app.palette_entries.len();

        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).expect("test terminal should initialize");
        terminal
            .draw(|frame| app.render_frame(frame))
            .expect("render_frame should succeed");
        assert_eq!(app.palette_entries.len(), cached_len);
    }

    #[test]
    fn bracketed_paste_routes_to_editor_find_bar_and_ignores_confirm_modal() {
        let cli = Cli {
            command: None,
            theme: None,
            locale: None,
            files: Vec::new(),
        };
        let mut app = TuiApp::from_cli(&cli).expect("TuiApp should initialize from CLI");

        app.handle_paste_event("line1\r\nline2")
            .expect("paste in editor should succeed");
        assert_eq!(app.state.buffers.active().document.text(), "line1\nline2");

        app.state.overlay = OverlayMode::Find;
        app.handle_paste_event("line2")
            .expect("paste in find bar should succeed");
        assert_eq!(app.state.find_replace.query.pattern, "line2");
        assert_eq!(app.state.find_replace.matches.len(), 1);

        app.state.overlay = OverlayMode::ConfirmQuit;
        app.handle_paste_event("ignored")
            .expect("paste in confirm modal should be ignored");
        assert_eq!(app.state.buffers.active().document.text(), "line1\nline2");
    }

    #[test]
    fn tui_app_handles_repeat_keys_ctrl_c_v_and_nonexistent_cli_file() {
        let dir = tempfile::tempdir().expect("tempdir should succeed");
        let missing_path = dir.path().join("fresh.md");

        let cli = Cli {
            command: None,
            theme: None,
            locale: None,
            files: vec![missing_path.clone()],
        };
        let mut app = TuiApp::from_cli(&cli).expect("TuiApp should open missing file as clean");
        assert!(!app.state.buffers.active().is_dirty());
        assert_eq!(
            app.state.buffers.active().document.path(),
            Some(missing_path.as_path())
        );

        let mut clipboard_buf = Vec::new();
        app.handle_key_event(
            KeyEvent::new_with_kind(KeyCode::Char('a'), KeyModifiers::NONE, KeyEventKind::Repeat),
            &mut clipboard_buf,
        )
        .expect("repeat key should insert char");
        app.handle_key_event(
            KeyEvent::new_with_kind(
                KeyCode::Char('b'),
                KeyModifiers::NONE,
                KeyEventKind::Release,
            ),
            &mut clipboard_buf,
        )
        .expect("release key should be ignored");
        assert_eq!(app.state.buffers.active().document.text(), "a");

        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('a'), KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .expect("Ctrl+A should select all");
        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .expect("Ctrl+C should copy");
        app.handle_key_event(
            KeyEvent::new(KeyCode::End, KeyModifiers::NONE),
            &mut clipboard_buf,
        )
        .expect("End should move cursor to end");
        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('v'), KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .expect("Ctrl+V should paste");

        assert_eq!(app.state.buffers.active().document.text(), "aa");
        let clipboard_str =
            String::from_utf8(clipboard_buf).expect("OSC 52 output should be valid UTF-8");
        assert!(
            clipboard_str.contains("YQ=="),
            "expected OSC 52 buffer to contain base64 'YQ==', got {clipboard_str:?}"
        );
    }

    #[test]
    fn super_modifier_key_does_not_insert_text() {
        let cli = Cli {
            command: None,
            theme: None,
            locale: None,
            files: Vec::new(),
        };
        let mut app = TuiApp::from_cli(&cli).expect("TuiApp should initialize from CLI");
        let mut clipboard_buf = Vec::new();

        for modifier in [KeyModifiers::SUPER, KeyModifiers::HYPER, KeyModifiers::META] {
            app.handle_key_event(
                KeyEvent::new(KeyCode::Char('s'), modifier),
                &mut clipboard_buf,
            )
            .expect("modified key event should succeed");
        }

        assert!(app.state.buffers.active().document.text().is_empty());
    }

    #[test]
    fn eintr_retry_continues_on_interrupted() {
        let poll_interrupted = poll_and_read_event(
            || Err(io::Error::new(io::ErrorKind::Interrupted, "signal")),
            || unreachable!("read_fn should not be called when poll fails"),
        )
        .expect("Interrupted on poll should return Ok(None)");
        assert!(poll_interrupted.is_none());

        let read_interrupted = poll_and_read_event(
            || Ok(true),
            || Err(io::Error::new(io::ErrorKind::Interrupted, "signal")),
        )
        .expect("Interrupted on read should return Ok(None)");
        assert!(read_interrupted.is_none());

        let poll_broken_pipe = poll_and_read_event(
            || Err(io::Error::new(io::ErrorKind::BrokenPipe, "pipe")),
            || unreachable!("read_fn should not be called when poll fails"),
        )
        .expect_err("BrokenPipe on poll should propagate");
        assert_eq!(poll_broken_pipe.kind(), io::ErrorKind::BrokenPipe);

        let read_broken_pipe = poll_and_read_event(
            || Ok(true),
            || Err(io::Error::new(io::ErrorKind::BrokenPipe, "pipe")),
        )
        .expect_err("BrokenPipe on read should propagate");
        assert_eq!(read_broken_pipe.kind(), io::ErrorKind::BrokenPipe);
    }

    #[test]
    fn find_bar_focus_and_matches_reset_across_buffer_switch() {
        let cli = Cli {
            command: None,
            theme: None,
            locale: None,
            files: Vec::new(),
        };
        let mut app = TuiApp::from_cli(&cli).expect("TuiApp should initialize from CLI");
        app.state.insert_text("foo bar foo");
        app.state.buffers.new_buffer();
        app.state.insert_text("baz qux");
        app.state.buffers.switch_to(0);

        let mut clipboard_buf = Vec::new();
        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('h'), KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .expect("Ctrl+H should open Replace");
        assert_eq!(app.state.overlay, OverlayMode::Replace);
        assert_eq!(app.find_bar.focus, FindFocus::Query);

        for ch in "foo".chars() {
            app.handle_key_event(
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE),
                &mut clipboard_buf,
            )
            .expect("typing find query should succeed");
        }
        assert_eq!(app.state.find_replace.matches.len(), 2);
        assert_eq!(app.state.find_replace.active_match, Some(0));

        app.handle_key_event(
            KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE),
            &mut clipboard_buf,
        )
        .expect("Tab should focus Replacement");
        assert_eq!(app.find_bar.focus, FindFocus::Replacement);

        // Close Replace, switch to buffer 1 via NextBuffer (Ctrl+PageDown), and reopen Replace
        app.handle_key_event(
            KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
            &mut clipboard_buf,
        )
        .expect("Esc should close Replace");
        app.handle_key_event(
            KeyEvent::new(KeyCode::PageDown, KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .expect("Ctrl+PageDown should switch to buffer 1");
        assert_eq!(app.state.buffers.active_index(), 1);
        assert!(app.state.find_replace.matches.is_empty());
        assert_eq!(app.state.find_replace.active_match, None);

        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('h'), KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .expect("Ctrl+H should reopen Replace");
        assert_eq!(app.state.overlay, OverlayMode::Replace);
        assert!(app.state.find_replace.matches.is_empty());
        assert_eq!(app.state.find_replace.active_match, None);
        assert_eq!(app.find_bar.focus, FindFocus::Query);

        // Also verify mouse tab click while Replace is open resets matches and focus
        app.state.buffers.switch_to(0);
        app.state
            .update_find_matches()
            .expect("update_find_matches should succeed");
        assert_eq!(app.state.find_replace.matches.len(), 2);
        app.handle_key_event(
            KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE),
            &mut clipboard_buf,
        )
        .expect("Tab should focus Replacement");
        assert_eq!(app.find_bar.focus, FindFocus::Replacement);

        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).expect("test terminal should initialize");
        terminal
            .draw(|frame| app.render_frame(frame))
            .expect("render_frame should succeed");
        let second_tab = app
            .last_frame
            .as_ref()
            .expect("last_frame should be populated")
            .tab_hitboxes[1]
            .rect;
        app.handle_mouse_event(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: second_tab.x,
            row: second_tab.y,
            modifiers: KeyModifiers::NONE,
        })
        .expect("tab click should succeed");
        assert_eq!(app.state.buffers.active_index(), 1);
        assert!(app.state.find_replace.matches.is_empty());
        assert_eq!(app.state.find_replace.active_match, None);
        assert_eq!(app.find_bar.focus, FindFocus::Query);
    }

    #[test]
    fn expanded_preview_scroll_sync_maps_visual_scroll_to_logical_line() {
        use scriptui_core::PreviewMode;

        let cli = Cli {
            command: None,
            theme: None,
            locale: None,
            files: Vec::new(),
        };
        let mut app = TuiApp::from_cli(&cli).expect("TuiApp should initialize from CLI");

        // Line 0: long wrapped paragraph; Line 1: heading; followed by enough lines to scroll.
        let long_para = "word ".repeat(60);
        let mut content = format!("{long_para}\n# Heading On Line One\n");
        for idx in 0..20 {
            content.push_str(&format!("\nParagraph line {idx}\n"));
        }
        app.state.insert_text(&content);
        app.state.config.soft_wrap = true;
        app.state.preview_mode = PreviewMode::Expanded;
        app.state.buffers.active_mut().scroll_line = 2;

        let backend = TestBackend::new(60, 12);
        let mut terminal = Terminal::new(backend).expect("test terminal should initialize");
        terminal
            .draw(|frame| app.render_frame(frame))
            .expect("render_frame should succeed");

        assert_eq!(
            app.preview_pane.scroll_line, 0,
            "scroll_line=2 inside wrapped paragraph on logical line 0 should map to source line 0"
        );
    }

    struct CountingBackend {
        inner: TestBackend,
        draws: std::rc::Rc<std::cell::Cell<usize>>,
    }

    impl Backend for CountingBackend {
        fn draw<'a, I>(&mut self, content: I) -> io::Result<()>
        where
            I: Iterator<Item = (u16, u16, &'a ratatui::buffer::Cell)>,
        {
            self.inner.draw(content)
        }

        fn hide_cursor(&mut self) -> io::Result<()> {
            self.inner.hide_cursor()
        }

        fn show_cursor(&mut self) -> io::Result<()> {
            self.inner.show_cursor()
        }

        fn get_cursor_position(&mut self) -> io::Result<ratatui::layout::Position> {
            self.inner.get_cursor_position()
        }

        fn set_cursor_position<P: Into<ratatui::layout::Position>>(
            &mut self,
            position: P,
        ) -> io::Result<()> {
            self.inner.set_cursor_position(position)
        }

        fn clear(&mut self) -> io::Result<()> {
            self.inner.clear()
        }

        fn size(&self) -> io::Result<ratatui::layout::Size> {
            self.inner.size()
        }

        fn window_size(&mut self) -> io::Result<ratatui::backend::WindowSize> {
            self.inner.window_size()
        }

        fn flush(&mut self) -> io::Result<()> {
            self.draws.set(self.draws.get() + 1);
            self.inner.flush()
        }
    }

    struct FailingWriter;

    impl Write for FailingWriter {
        fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
            Err(io::Error::other("clipboard sink failed"))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn run_event_loop_dispatches_events_handles_suspend_and_exits_on_terminate() {
        use std::cell::{Cell, RefCell};
        use std::collections::VecDeque;
        use std::rc::Rc;

        let cli = Cli {
            command: None,
            theme: None,
            locale: None,
            files: Vec::new(),
        };
        let mut app = TuiApp::from_cli(&cli).expect("TuiApp should initialize from CLI");

        let draws = Rc::new(Cell::new(0usize));
        let backend = CountingBackend {
            inner: TestBackend::new(80, 24),
            draws: Rc::clone(&draws),
        };
        let mut terminal = Terminal::new(backend).expect("counting terminal should initialize");

        // Scripted loop iterations:
        // iter 0: initial draw (1), poll -> None (no redraw)
        // iter 1: no draw (1), poll -> Key('H') (sets needs_redraw)
        // iter 2: draw (2), poll -> Paste("ello") (sets needs_redraw)
        // iter 3: draw (3), poll -> Resize(80, 24) (sets needs_redraw)
        // iter 4: draw (4), poll -> None (no redraw)
        // iter 5: suspend -> Ok(true) forces draw (5), poll -> Mouse(Moved) (sets needs_redraw)
        // iter 6: draw (6), poll -> Key(Ctrl+A) (sets needs_redraw)
        // iter 7: draw (7), poll -> Key(Ctrl+C) (OSC 52 writer fails -> captured in status_message, loop continues)
        // iter 8: draw (8), poll -> None
        // iter 9: should_terminate -> true -> exits immediately without drawing or polling (draws stays 8)
        let iter_index = Cell::new(0usize);
        let mut scripted_events: VecDeque<Option<Event>> = VecDeque::from([
            None,
            Some(Event::Key(KeyEvent::new(
                KeyCode::Char('H'),
                KeyModifiers::SHIFT,
            ))),
            Some(Event::Paste("ello".to_string())),
            Some(Event::Resize(80, 24)),
            None,
            Some(Event::Mouse(MouseEvent {
                kind: MouseEventKind::Moved,
                column: 5,
                row: 5,
                modifiers: KeyModifiers::NONE,
            })),
            Some(Event::Key(KeyEvent::new(
                KeyCode::Char('a'),
                KeyModifiers::CONTROL,
            ))),
            Some(Event::Key(KeyEvent::new(
                KeyCode::Char('c'),
                KeyModifiers::CONTROL,
            ))),
            None,
        ]);

        let pending_event: RefCell<Option<Event>> = RefCell::new(None);
        let mut draws_at_poll = Vec::new();
        let mut clipboard_out = FailingWriter;

        app.run_event_loop_with(
            &mut terminal,
            || {
                let current = iter_index.get();
                let terminate = current == 9;
                if !terminate {
                    iter_index.set(current + 1);
                }
                terminate
            },
            |_term| Ok(iter_index.get() == 6),
            || {
                draws_at_poll.push(draws.get());
                let next = scripted_events
                    .pop_front()
                    .expect("poll_fn should not be called after terminate");
                let has_event = next.is_some();
                *pending_event.borrow_mut() = next;
                Ok(has_event)
            },
            || {
                Ok(pending_event
                    .borrow_mut()
                    .take()
                    .expect("read_fn should only be called when poll returned true"))
            },
            &mut clipboard_out,
        )
        .expect("run_event_loop_with should exit cleanly on terminate");

        assert!(app.state.should_quit);
        assert_eq!(app.state.buffers.active().document.text(), "Hello");
        assert_eq!(
            draws_at_poll,
            vec![1, 1, 2, 3, 4, 5, 6, 7, 8],
            "initial draw, Event::Key/Paste/Resize/Mouse, and suspend should redraw; None poll ticks must not"
        );
        assert_eq!(
            draws.get(),
            8,
            "should_terminate must exit without an extra draw"
        );
        assert!(
            app.state
                .status_message
                .as_deref()
                .is_some_and(|msg| msg.contains("clipboard sink failed")),
            "expected handler error to be captured in status_message, got {:?}",
            app.state.status_message
        );
    }

    #[test]
    fn paste_inserts_at_overlay_cursor_and_advances_cursor() {
        let cli = Cli {
            command: None,
            theme: None,
            locale: None,
            files: Vec::new(),
        };
        let mut app = TuiApp::from_cli(&cli).expect("TuiApp should initialize from CLI");

        // Find overlay: insert at char index 2
        app.state.overlay = OverlayMode::Find;
        app.state.find_replace.query.pattern = "abcd".to_string();
        app.find_bar.query_cursor = Some(2);
        app.handle_paste_event("XY")
            .expect("paste in Find should succeed");
        assert_eq!(app.state.find_replace.query.pattern, "abXYcd");
        assert_eq!(app.find_bar.query_cursor, Some(4));

        // Replace overlay with Replacement focus: multi-byte char + CRLF flattening
        app.state.overlay = OverlayMode::Replace;
        app.find_bar.focus = FindFocus::Replacement;
        app.state.find_replace.replacement = "café".to_string();
        app.find_bar.replacement_cursor = Some(2);
        app.handle_paste_event("1\r\n2")
            .expect("paste in Replace replacement should succeed");
        assert_eq!(app.state.find_replace.replacement, "ca1 2fé");
        assert_eq!(app.find_bar.replacement_cursor, Some(5));

        // Command Palette overlay: insert at char index 1 and reset selected_index
        app.state.overlay = OverlayMode::CommandPalette;
        app.state.palette.query = "abcd".to_string();
        app.state.palette.query_cursor = Some(1);
        app.state.palette.selected_index = 3;
        app.handle_paste_event("Z")
            .expect("paste in CommandPalette should succeed");
        assert_eq!(app.state.palette.query, "aZbcd");
        assert_eq!(app.state.palette.query_cursor, Some(2));
        assert_eq!(app.state.palette.selected_index, 0);

        // OpenFilePrompt overlay: insert at char index 2
        app.state.overlay = OverlayMode::OpenFilePrompt;
        app.state.file_prompt_input = "abcd".to_string();
        app.state.file_prompt_cursor = Some(2);
        app.handle_paste_event("XY")
            .expect("paste in OpenFilePrompt should succeed");
        assert_eq!(app.state.file_prompt_input, "abXYcd");
        assert_eq!(app.state.file_prompt_cursor, Some(4));

        // Pasting with cursor None appends at end and keeps cursor None
        app.state.file_prompt_cursor = None;
        app.handle_paste_event("!")
            .expect("paste at end should succeed");
        assert_eq!(app.state.file_prompt_input, "abXYcd!");
        assert_eq!(app.state.file_prompt_cursor, None);

        // Empty paste leaves string unchanged and normalizes out-of-bounds cursor to None
        app.state.file_prompt_cursor = Some(99);
        app.handle_paste_event("")
            .expect("empty paste should succeed");
        assert_eq!(app.state.file_prompt_input, "abXYcd!");
        assert_eq!(app.state.file_prompt_cursor, None);
    }

    #[test]
    fn find_bar_cursors_reset_on_passthrough_overlay_and_buffer_switch() {
        let cli = Cli {
            command: None,
            theme: None,
            locale: None,
            files: Vec::new(),
        };
        let mut app = TuiApp::from_cli(&cli).expect("TuiApp should initialize from CLI");
        let mut clipboard_buf = Vec::new();

        // 1. Pass-through Ctrl+P (OpenCommandPalette) from Replace resets both cursors
        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('h'), KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .expect("Ctrl+H should open Replace");
        assert_eq!(app.state.overlay, OverlayMode::Replace);
        app.state.find_replace.query.pattern = "abc".to_string();
        app.state.find_replace.replacement = "xyz".to_string();
        app.find_bar.query_cursor = Some(1);
        app.find_bar.replacement_cursor = Some(1);

        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .expect("Ctrl+P pass-through should open CommandPalette");
        assert_eq!(app.state.overlay, OverlayMode::CommandPalette);
        assert_eq!(app.find_bar.query_cursor, None);
        assert_eq!(app.find_bar.replacement_cursor, None);

        app.handle_key_event(
            KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
            &mut clipboard_buf,
        )
        .expect("Esc should close CommandPalette");
        assert_eq!(app.state.overlay, OverlayMode::None);

        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .expect("Ctrl+F should open Find");
        assert_eq!(app.state.overlay, OverlayMode::Find);
        assert_eq!(app.find_bar.query_cursor, None);
        assert_eq!(app.find_bar.replacement_cursor, None);

        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE),
            &mut clipboard_buf,
        )
        .expect("typing in Find should append to end");
        assert_eq!(app.state.find_replace.query.pattern, "abcd");

        // 2. Pass-through Ctrl+O (OpenFilePrompt) from Replace resets both cursors
        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('h'), KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .expect("Ctrl+H should open Replace");
        assert_eq!(app.state.overlay, OverlayMode::Replace);
        app.find_bar.query_cursor = Some(1);
        app.find_bar.replacement_cursor = Some(1);

        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('o'), KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .expect("Ctrl+O pass-through should open OpenFilePrompt");
        assert_eq!(app.state.overlay, OverlayMode::OpenFilePrompt);
        assert_eq!(app.find_bar.query_cursor, None);
        assert_eq!(app.find_bar.replacement_cursor, None);

        app.handle_key_event(
            KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
            &mut clipboard_buf,
        )
        .expect("Esc should close OpenFilePrompt");
        assert_eq!(app.state.overlay, OverlayMode::None);

        // 3. Buffer switch via Ctrl+PageDown (NextBuffer) resets both cursors
        app.state
            .dispatch(Action::NewBuffer)
            .expect("NewBuffer should create a second buffer");
        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('h'), KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .expect("Ctrl+H should open Replace");
        assert_eq!(app.state.overlay, OverlayMode::Replace);
        app.find_bar.query_cursor = Some(1);
        app.find_bar.replacement_cursor = Some(1);

        app.handle_key_event(
            KeyEvent::new(KeyCode::PageDown, KeyModifiers::CONTROL),
            &mut clipboard_buf,
        )
        .expect("Ctrl+PageDown should switch to next buffer");
        assert_eq!(app.find_bar.query_cursor, None);
        assert_eq!(app.find_bar.replacement_cursor, None);
    }
}
