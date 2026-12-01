use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::buffer::BufferEdit;
use crate::buffers::{BufferManager, CloseResult};
use crate::config::AppConfig;
use crate::error::{ScriptuiError, ScriptuiResult};
use crate::history::EditTransaction;
use crate::indent::{compute_enter_indent, dedent_lines, indent_lines, EnterOutcome, IndentStyle};
use crate::keymap::{Action, Keymap};
use crate::layout::{compute_wrapped_layout, WrappedLayout};
use crate::markdown::{parse_gfm, GfmDocument};
use crate::preview::{build_preview, PreviewDocument};
use crate::search::{
    find_all, next_match, prev_match, select_all_occurrences, SearchMatch, SearchQuery,
};
use crate::selection::{Position, Selection, SelectionSet};
use crate::spell::{PersonalDictionary, SpellDiagnostic, SpellEngine};
use crate::theme::{default_theme, resolve_theme, Theme};

const PAGE_MOVE_LINES: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CursorMove {
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewMode {
    Collapsed,
    Split(u16),
    Expanded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayMode {
    None,
    Find,
    Replace,
    CommandPalette,
    SpellQuickFix,
    ConfirmQuit,
    ConfirmCloseBuffer,
    OpenFilePrompt,
    SaveAsPrompt,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindReplaceState {
    pub query: SearchQuery,
    pub replacement: String,
    pub matches: Vec<SearchMatch>,
    pub active_match: Option<usize>,
}

impl Default for FindReplaceState {
    fn default() -> Self {
        Self {
            query: SearchQuery::plain(""),
            replacement: String::new(),
            matches: Vec::new(),
            active_match: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandEntry {
    pub id: &'static str,
    pub label: &'static str,
    pub action: Action,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandPaletteState {
    pub query: String,
    pub query_cursor: Option<usize>,
    pub selected_index: usize,
    pub commands: Vec<CommandEntry>,
}

impl CommandPaletteState {
    pub fn default_commands() -> Vec<CommandEntry> {
        vec![
            CommandEntry {
                id: "file.save",
                label: "Save",
                action: Action::Save,
            },
            CommandEntry {
                id: "buffer.new",
                label: "New Buffer",
                action: Action::NewBuffer,
            },
            CommandEntry {
                id: "buffer.close",
                label: "Close Buffer",
                action: Action::CloseBuffer,
            },
            CommandEntry {
                id: "search.find",
                label: "Find",
                action: Action::OpenFind,
            },
            CommandEntry {
                id: "search.replace",
                label: "Replace",
                action: Action::OpenReplace,
            },
            CommandEntry {
                id: "search.select_all_occurrences",
                label: "Select All Occurrences",
                action: Action::SelectAllOccurrences,
            },
            CommandEntry {
                id: "edit.undo",
                label: "Undo",
                action: Action::Undo,
            },
            CommandEntry {
                id: "edit.redo",
                label: "Redo",
                action: Action::Redo,
            },
            CommandEntry {
                id: "view.toggle_preview",
                label: "Toggle Preview",
                action: Action::TogglePreview,
            },
            CommandEntry {
                id: "view.expand_preview",
                label: "Expand Preview",
                action: Action::ExpandPreview,
            },
            CommandEntry {
                id: "view.toggle_soft_wrap",
                label: "Toggle Soft Wrap",
                action: Action::ToggleSoftWrap,
            },
            CommandEntry {
                id: "view.toggle_line_numbers",
                label: "Toggle Line Numbers",
                action: Action::ToggleLineNumbers,
            },
            CommandEntry {
                id: "spell.quick_fix",
                label: "Spellcheck Quick Fix",
                action: Action::OpenSpellQuickFix,
            },
            CommandEntry {
                id: "app.quit",
                label: "Quit",
                action: Action::Quit,
            },
        ]
    }

    pub fn filtered(&self) -> Vec<&CommandEntry> {
        let trimmed = self.query.trim();
        if trimmed.is_empty() {
            return self.commands.iter().collect();
        }

        let needle = trimmed.to_lowercase();
        let mut substring_matches = Vec::new();
        let mut subsequence_matches = Vec::new();

        for entry in &self.commands {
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
}

impl Default for CommandPaletteState {
    fn default() -> Self {
        Self {
            query: String::new(),
            query_cursor: None,
            selected_index: 0,
            commands: Self::default_commands(),
        }
    }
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpellQuickFixState {
    pub diagnostic: SpellDiagnostic,
    pub suggestions: Vec<String>,
    pub selected_index: usize,
}

#[derive(Debug, Clone)]
struct AnalysisCache {
    doc_id: u64,
    buffer_index: usize,
    doc_revision: u64,
    spell_revision: u64,
    gfm: GfmDocument,
    spell_diagnostics: Vec<SpellDiagnostic>,
}

#[derive(Debug, Clone)]
struct WrappedLayoutCache {
    doc_id: u64,
    buffer_index: usize,
    doc_revision: u64,
    viewport_width: usize,
    soft_wrap: bool,
    tab_width: usize,
    layout: WrappedLayout,
}

pub struct EditorState {
    pub config: AppConfig,
    pub theme: Theme,
    pub keymap: Keymap,
    pub buffers: BufferManager,
    pub preview_mode: PreviewMode,
    pub overlay: OverlayMode,
    pub find_replace: FindReplaceState,
    pub palette: CommandPaletteState,
    pub spell_popup: Option<SpellQuickFixState>,
    pub spell_engine: Option<SpellEngine>,
    personal_dict_path: Option<PathBuf>,
    pub file_prompt_input: String,
    pub file_prompt_cursor: Option<usize>,
    pub status_message: Option<String>,
    pub should_quit: bool,
    clipboard: String,
    spell_revision: u64,
    analysis_cache: Option<AnalysisCache>,
    analysis_recomputes: u64,
    layout_cache: Option<WrappedLayoutCache>,
    layout_recomputes: u64,
}

impl EditorState {
    pub fn new(config: AppConfig) -> ScriptuiResult<Self> {
        Self::new_with_dirs(config, &[], &[])
    }

    pub fn new_with_dirs(
        config: AppConfig,
        theme_dirs: &[PathBuf],
        dict_dirs: &[PathBuf],
    ) -> ScriptuiResult<Self> {
        let mut warnings = Vec::new();
        let theme = match resolve_theme(&config.theme, theme_dirs) {
            Ok(theme) => theme,
            Err(_) => {
                warnings.push(format!(
                    "Theme '{}' unavailable; using default theme",
                    config.theme
                ));
                default_theme()?
            }
        };
        let personal_dict_path = dict_dirs.first().map(|dir| dir.join("personal.dic"));
        let mut spell_engine = if config.spell_enabled {
            if config.spell_locale.is_empty() || config.spell_locale == "en_US" {
                SpellEngine::default_en_us().ok()
            } else {
                match SpellEngine::load_locale(&config.spell_locale, dict_dirs) {
                    Ok(engine) => Some(engine),
                    Err(_) => {
                        warnings.push(format!(
                            "Spell locale '{}' unavailable; using en_US",
                            config.spell_locale
                        ));
                        SpellEngine::default_en_us().ok()
                    }
                }
            }
        } else {
            None
        };
        if let (Some(engine), Some(path)) = (&mut spell_engine, &personal_dict_path) {
            if path.is_file() {
                match PersonalDictionary::load_from_file(path) {
                    Ok(personal) => engine.set_personal(personal),
                    Err(err) => warnings.push(format!(
                        "Personal dictionary '{}' could not be loaded: {err}",
                        path.display()
                    )),
                }
            }
        }
        let status_message = if warnings.is_empty() {
            None
        } else {
            Some(warnings.join("; "))
        };

        Ok(Self {
            config,
            theme,
            keymap: Keymap::default_cua(),
            buffers: BufferManager::new(),
            preview_mode: PreviewMode::Collapsed,
            overlay: OverlayMode::None,
            find_replace: FindReplaceState::default(),
            palette: CommandPaletteState::default(),
            spell_popup: None,
            spell_engine,
            personal_dict_path,
            file_prompt_input: String::new(),
            file_prompt_cursor: None,
            status_message,
            should_quit: false,
            clipboard: String::new(),
            spell_revision: 0,
            analysis_cache: None,
            analysis_recomputes: 0,
            layout_cache: None,
            layout_recomputes: 0,
        })
    }

    pub fn clipboard(&self) -> &str {
        &self.clipboard
    }

    pub fn set_clipboard(&mut self, text: impl Into<String>) {
        self.clipboard = text.into();
    }

    pub fn active_analysis(&mut self) -> (&GfmDocument, &[SpellDiagnostic]) {
        let doc_id = self.buffers.active().document.doc_id();
        let buffer_index = self.buffers.active_index();
        let doc_revision = self.buffers.active().document.revision();
        let spell_revision = self.spell_revision;

        let is_fresh = self.analysis_cache.as_ref().is_some_and(|cache| {
            cache.doc_id == doc_id
                && cache.buffer_index == buffer_index
                && cache.doc_revision == doc_revision
                && cache.spell_revision == spell_revision
        });

        if !is_fresh {
            self.analysis_cache = None;
        }

        let cache = self.analysis_cache.get_or_insert_with(|| {
            let text = self.buffers.active().document.text();
            let gfm = parse_gfm(&text);
            let spell_diagnostics = self
                .spell_engine
                .as_ref()
                .map(|e| e.check_document(&text, &gfm.spell_skip_byte_ranges))
                .unwrap_or_default();
            self.analysis_recomputes += 1;
            AnalysisCache {
                doc_id,
                buffer_index,
                doc_revision,
                spell_revision,
                gfm,
                spell_diagnostics,
            }
        });

        (&cache.gfm, &cache.spell_diagnostics)
    }

    pub fn cached_active_analysis(&self) -> Option<(&GfmDocument, &[SpellDiagnostic])> {
        let doc_id = self.buffers.active().document.doc_id();
        let buffer_index = self.buffers.active_index();
        let doc_revision = self.buffers.active().document.revision();
        let spell_revision = self.spell_revision;

        self.analysis_cache
            .as_ref()
            .filter(|cache| {
                cache.doc_id == doc_id
                    && cache.buffer_index == buffer_index
                    && cache.doc_revision == doc_revision
                    && cache.spell_revision == spell_revision
            })
            .map(|cache| (&cache.gfm, cache.spell_diagnostics.as_slice()))
    }

    pub fn active_wrapped_layout(
        &mut self,
        viewport_width: usize,
        soft_wrap: bool,
        tab_width: usize,
    ) -> &WrappedLayout {
        let doc_id = self.buffers.active().document.doc_id();
        let buffer_index = self.buffers.active_index();
        let doc_revision = self.buffers.active().document.revision();

        let is_fresh = self.layout_cache.as_ref().is_some_and(|cache| {
            cache.doc_id == doc_id
                && cache.buffer_index == buffer_index
                && cache.doc_revision == doc_revision
                && cache.viewport_width == viewport_width
                && cache.soft_wrap == soft_wrap
                && cache.tab_width == tab_width
        });

        if !is_fresh {
            self.layout_cache = None;
        }

        let cache = self.layout_cache.get_or_insert_with(|| {
            let layout = compute_wrapped_layout(
                &self.buffers.active().document,
                viewport_width,
                soft_wrap,
                tab_width,
            );
            self.layout_recomputes += 1;
            WrappedLayoutCache {
                doc_id,
                buffer_index,
                doc_revision,
                viewport_width,
                soft_wrap,
                tab_width,
                layout,
            }
        });

        &cache.layout
    }

    pub fn cached_wrapped_layout(&self) -> Option<&WrappedLayout> {
        let doc_id = self.buffers.active().document.doc_id();
        let buffer_index = self.buffers.active_index();
        let doc_revision = self.buffers.active().document.revision();

        self.layout_cache
            .as_ref()
            .filter(|cache| {
                cache.doc_id == doc_id
                    && cache.buffer_index == buffer_index
                    && cache.doc_revision == doc_revision
            })
            .map(|cache| &cache.layout)
    }

    pub fn layout_recompute_count(&self) -> u64 {
        self.layout_recomputes
    }

    pub fn invalidate_analysis_cache(&mut self) {
        self.analysis_cache = None;
    }

    pub fn open_file(&mut self, path: &Path) -> ScriptuiResult<crate::buffers::BufferId> {
        let id = self.buffers.open_file(path)?;
        self.find_replace.matches.clear();
        self.find_replace.active_match = None;
        self.analysis_cache = None;
        self.layout_cache = None;
        Ok(id)
    }

    pub fn analysis_recompute_count(&self) -> u64 {
        self.analysis_recomputes
    }

    pub fn insert_text(&mut self, text: &str) {
        let active = self.buffers.active_mut();
        let selection_before = active.document.selection().clone();
        let edits = active.document.apply_insert(text);
        let selection_after = active.document.selection().clone();
        active.history.record(EditTransaction {
            edits,
            selection_before,
            selection_after,
        });
    }

    pub fn update_find_matches(&mut self) -> ScriptuiResult<usize> {
        let matches = find_all(&self.buffers.active().document, &self.find_replace.query)?;
        let count = matches.len();
        self.find_replace.active_match = if matches.is_empty() { None } else { Some(0) };
        self.find_replace.matches = matches;
        Ok(count)
    }

    pub fn open_spell_quick_fix_at_cursor(&mut self) -> bool {
        if self.spell_engine.is_none() {
            return false;
        }

        let pos = {
            let doc_buf = &self.buffers.active().document;
            doc_buf.char_to_position(doc_buf.selection().primary().head)
        };
        let found = {
            let (_, diagnostics) = self.active_analysis();
            diagnostics
                .iter()
                .find(|diag| {
                    diag.line == pos.line && pos.col >= diag.col_start && pos.col <= diag.col_end
                })
                .cloned()
        };

        if let (Some(diag), Some(engine)) = (found, &self.spell_engine) {
            let suggestions = engine.suggest(&diag.word, 5);
            self.spell_popup = Some(SpellQuickFixState {
                diagnostic: diag,
                suggestions,
                selected_index: 0,
            });
            self.overlay = OverlayMode::SpellQuickFix;
            true
        } else {
            false
        }
    }

    pub fn apply_selected_spell_fix(&mut self) -> ScriptuiResult<bool> {
        let Some(popup) = &self.spell_popup else {
            return Ok(false);
        };
        let Some(replacement) = popup.suggestions.get(popup.selected_index).cloned() else {
            return Ok(false);
        };
        let diagnostic = popup.diagnostic.clone();

        let active = self.buffers.active_mut();
        let selection_before = active.document.selection().clone();
        let start = active.document.position_to_char(Position {
            line: diagnostic.line,
            col: diagnostic.col_start,
        });
        let end = active.document.position_to_char(Position {
            line: diagnostic.line,
            col: diagnostic.col_end,
        });
        let edit = active.document.apply_raw_edit(start, end, &replacement)?;
        let new_caret = start + replacement.chars().count();
        active
            .document
            .set_selection(SelectionSet::point(new_caret));
        let selection_after = active.document.selection().clone();
        active.history.record(EditTransaction {
            edits: vec![edit],
            selection_before,
            selection_after,
        });

        self.spell_popup = None;
        self.overlay = OverlayMode::None;
        Ok(true)
    }

    pub fn switch_theme(&mut self, name: &str, search_dirs: &[PathBuf]) -> ScriptuiResult<()> {
        let theme = resolve_theme(name, search_dirs)?;
        self.theme = theme;
        self.config.theme = name.to_string();
        Ok(())
    }

    pub fn switch_spell_locale(
        &mut self,
        locale: &str,
        search_dirs: &[PathBuf],
    ) -> ScriptuiResult<()> {
        let mut engine = SpellEngine::load_locale(locale, search_dirs)?;
        if let Some(ref prev) = self.spell_engine {
            engine.copy_user_words_from(prev);
        } else if let Some(ref path) = self.personal_dict_path {
            if path.is_file() {
                match PersonalDictionary::load_from_file(path) {
                    Ok(personal) => engine.set_personal(personal),
                    Err(err) => {
                        self.status_message = Some(format!(
                            "Personal dictionary '{}' could not be loaded: {err}",
                            path.display()
                        ));
                    }
                }
            }
        }
        self.spell_engine = Some(engine);
        self.config.spell_locale = locale.to_string();
        self.spell_revision = self.spell_revision.wrapping_add(1);
        Ok(())
    }

    pub fn add_spell_popup_word_to_personal_dict(&mut self) -> bool {
        let (Some(popup), Some(engine)) = (&self.spell_popup, &mut self.spell_engine) else {
            return false;
        };
        engine.personal_mut().add(&popup.diagnostic.word);
        if let Some(path) = &self.personal_dict_path {
            if let Err(err) = engine.personal().save_to_file(path) {
                self.status_message = Some(format!(
                    "Added word to session dictionary, but failed to save '{}': {err}",
                    path.display()
                ));
            }
        }
        self.spell_popup = None;
        self.overlay = OverlayMode::None;
        self.spell_revision = self.spell_revision.wrapping_add(1);
        true
    }

    pub fn ignore_spell_popup_word(&mut self) -> bool {
        let (Some(popup), Some(engine)) = (&self.spell_popup, &mut self.spell_engine) else {
            return false;
        };
        engine.ignore_word(&popup.diagnostic.word);
        self.spell_popup = None;
        self.overlay = OverlayMode::None;
        self.spell_revision = self.spell_revision.wrapping_add(1);
        true
    }

    pub fn replace_active_match(&mut self) -> ScriptuiResult<bool> {
        if self.find_replace.query.pattern.is_empty() {
            return Ok(false);
        }
        let needs_refresh = match self.find_replace.active_match {
            Some(idx) => idx >= self.find_replace.matches.len(),
            None => true,
        };
        if needs_refresh {
            self.update_find_matches()?;
        }
        let Some(idx) = self.find_replace.active_match else {
            return Ok(false);
        };
        let Some(m) = self.find_replace.matches.get(idx).copied() else {
            return Ok(false);
        };

        let replacement = self.find_replace.replacement.clone();
        let active = self.buffers.active_mut();
        let selection_before = active.document.selection().clone();
        let edit = active
            .document
            .apply_raw_edit(m.start, m.end, &replacement)?;
        let new_caret = m.start + replacement.chars().count();
        active
            .document
            .set_selection(SelectionSet::point(new_caret));
        let selection_after = active.document.selection().clone();
        active.history.record(EditTransaction {
            edits: vec![edit],
            selection_before,
            selection_after,
        });

        self.update_find_matches()?;
        if !self.find_replace.matches.is_empty() {
            self.find_replace.active_match = self
                .find_replace
                .matches
                .iter()
                .position(|next| next.start >= new_caret)
                .or(Some(0));
        }
        Ok(true)
    }

    pub fn replace_all_matches(&mut self) -> ScriptuiResult<usize> {
        let query = self.find_replace.query.clone();
        let replacement = self.find_replace.replacement.clone();
        let count = {
            let active = self.buffers.active_mut();
            let selection_before = active.document.selection().clone();
            let edits = crate::search::replace_all(&mut active.document, &query, &replacement)?;
            let count = edits.len();
            if !edits.is_empty() {
                let selection_after = active.document.selection().clone();
                active.history.record(EditTransaction {
                    edits,
                    selection_before,
                    selection_after,
                });
            }
            count
        };
        if count > 0 {
            self.update_find_matches()?;
        }
        Ok(count)
    }

    pub fn toggle_indent_style(&mut self) {
        self.config.indent.style = match self.config.indent.style {
            IndentStyle::Spaces(4) => IndentStyle::Spaces(2),
            IndentStyle::Spaces(2) => IndentStyle::Tabs,
            _ => IndentStyle::Spaces(4),
        };
    }

    pub fn confirm_dirty_action(&mut self, force: bool) {
        if !force {
            self.overlay = OverlayMode::None;
            return;
        }
        match self.overlay {
            OverlayMode::ConfirmQuit => {
                self.should_quit = true;
                self.overlay = OverlayMode::None;
            }
            OverlayMode::ConfirmCloseBuffer => {
                let _ = self.buffers.close_active(true);
                self.find_replace.matches.clear();
                self.find_replace.active_match = None;
                self.analysis_cache = None;
                self.layout_cache = None;
                self.overlay = OverlayMode::None;
            }
            _ => {}
        }
    }

    pub fn build_active_preview(&self, width: usize) -> PreviewDocument {
        build_preview(&self.buffers.active().document.text(), &self.theme, width)
    }

    pub fn selected_text(&self) -> String {
        let doc = &self.buffers.active().document;
        let text = doc.text();
        doc.selection()
            .ranges()
            .iter()
            .filter(|s| !s.is_empty())
            .map(|s| {
                text.chars()
                    .skip(s.start())
                    .take(s.end() - s.start())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn dispatch(&mut self, action: Action) -> ScriptuiResult<()> {
        match action {
            Action::NewBuffer => {
                self.buffers.new_buffer();
                self.find_replace.matches.clear();
                self.find_replace.active_match = None;
                self.analysis_cache = None;
                self.layout_cache = None;
            }
            Action::CloseBuffer => match self.buffers.close_active(false) {
                CloseResult::Closed => {
                    self.find_replace.matches.clear();
                    self.find_replace.active_match = None;
                    self.analysis_cache = None;
                    self.layout_cache = None;
                }
                CloseResult::NeedsConfirmation => {
                    self.overlay = OverlayMode::ConfirmCloseBuffer;
                }
            },
            Action::NextBuffer => {
                self.buffers.next_buffer();
                self.find_replace.matches.clear();
                self.find_replace.active_match = None;
                self.analysis_cache = None;
                self.layout_cache = None;
            }
            Action::PrevBuffer => {
                self.buffers.prev_buffer();
                self.find_replace.matches.clear();
                self.find_replace.active_match = None;
                self.analysis_cache = None;
                self.layout_cache = None;
            }
            Action::Quit => {
                if self.buffers.has_dirty_buffers() {
                    self.overlay = OverlayMode::ConfirmQuit;
                } else {
                    self.should_quit = true;
                }
            }
            Action::Save => {
                if self.buffers.active().document.path().is_none() {
                    self.file_prompt_input.clear();
                    self.file_prompt_cursor = None;
                    self.overlay = OverlayMode::SaveAsPrompt;
                } else {
                    let active = self.buffers.active_mut();
                    active.document.save_atomic()?;
                    active.history.mark_saved();
                    self.status_message = Some("Saved".to_string());
                }
            }
            Action::SaveAs => {
                self.file_prompt_input = self
                    .buffers
                    .active()
                    .document
                    .path()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default();
                self.file_prompt_cursor = None;
                self.overlay = OverlayMode::SaveAsPrompt;
            }
            Action::OpenFile => {
                self.file_prompt_input.clear();
                self.file_prompt_cursor = None;
                self.overlay = OverlayMode::OpenFilePrompt;
            }
            Action::Undo => {
                let active = self.buffers.active_mut();
                active.history.undo(&mut active.document)?;
            }
            Action::Redo => {
                let active = self.buffers.active_mut();
                active.history.redo(&mut active.document)?;
            }
            Action::OpenFind => {
                self.overlay = OverlayMode::Find;
            }
            Action::OpenReplace => {
                self.overlay = OverlayMode::Replace;
            }
            Action::FindNext => {
                self.jump_to_match(true)?;
            }
            Action::FindPrev => {
                self.jump_to_match(false)?;
            }
            Action::SelectAllOccurrences => {
                self.handle_select_all_occurrences()?;
            }
            Action::OpenCommandPalette => {
                self.palette.query.clear();
                self.palette.query_cursor = None;
                self.palette.selected_index = 0;
                self.overlay = OverlayMode::CommandPalette;
            }
            Action::OpenSpellQuickFix => {
                self.open_spell_quick_fix_at_cursor();
            }
            Action::TogglePreview => {
                let split = self.config.preview_split_percent.clamp(20, 80);
                self.preview_mode = match self.preview_mode {
                    PreviewMode::Collapsed => PreviewMode::Split(split),
                    PreviewMode::Split(_) | PreviewMode::Expanded => PreviewMode::Collapsed,
                };
            }
            Action::ExpandPreview => {
                let split = self.config.preview_split_percent.clamp(20, 80);
                self.preview_mode = match self.preview_mode {
                    PreviewMode::Expanded => PreviewMode::Split(split),
                    PreviewMode::Collapsed | PreviewMode::Split(_) => PreviewMode::Expanded,
                };
            }
            Action::ToggleSoftWrap => {
                self.config.soft_wrap = !self.config.soft_wrap;
            }
            Action::ToggleLineNumbers => {
                self.config.line_numbers = !self.config.line_numbers;
            }
            Action::InsertNewline => {
                self.handle_insert_newline()?;
            }
            Action::Backspace => {
                self.handle_delete(true);
            }
            Action::Delete => {
                self.handle_delete(false);
            }
            Action::Indent => {
                self.handle_indent(true)?;
            }
            Action::Dedent => {
                self.handle_indent(false)?;
            }
            Action::SelectAll => {
                let doc = &mut self.buffers.active_mut().document;
                let len_chars = doc.len_chars();
                let sel = if len_chars == 0 {
                    SelectionSet::point(0)
                } else {
                    SelectionSet::from_ranges(vec![Selection::new(0, len_chars)])
                };
                doc.set_selection(sel);
            }
            Action::Cut => {
                let selected = self.selected_text();
                if !selected.is_empty() {
                    self.clipboard = selected;
                    self.handle_delete(true);
                }
            }
            Action::Copy => {
                let selected = self.selected_text();
                if !selected.is_empty() {
                    self.clipboard = selected;
                }
            }
            Action::Paste => {
                if !self.clipboard.is_empty() {
                    let text = self.clipboard.clone();
                    self.insert_text(&text);
                }
            }
            Action::MoveLeft => self.move_primary_selection(CursorMove::Left, false),
            Action::MoveRight => self.move_primary_selection(CursorMove::Right, false),
            Action::MoveUp => self.move_primary_selection(CursorMove::Up, false),
            Action::MoveDown => self.move_primary_selection(CursorMove::Down, false),
            Action::MoveHome => self.move_primary_selection(CursorMove::Home, false),
            Action::MoveEnd => self.move_primary_selection(CursorMove::End, false),
            Action::PageUp => self.move_primary_selection(CursorMove::PageUp, false),
            Action::PageDown => self.move_primary_selection(CursorMove::PageDown, false),
            Action::SelectLeft => self.move_primary_selection(CursorMove::Left, true),
            Action::SelectRight => self.move_primary_selection(CursorMove::Right, true),
            Action::SelectUp => self.move_primary_selection(CursorMove::Up, true),
            Action::SelectDown => self.move_primary_selection(CursorMove::Down, true),
            Action::SelectHome => self.move_primary_selection(CursorMove::Home, true),
            Action::SelectEnd => self.move_primary_selection(CursorMove::End, true),
            Action::Escape => {
                if self.overlay != OverlayMode::None {
                    self.overlay = OverlayMode::None;
                    self.spell_popup = None;
                } else {
                    let mut sel = self.buffers.active().document.selection().clone();
                    sel.collapse_to_primary();
                    self.buffers.active_mut().document.set_selection(sel);
                }
            }
        }
        Ok(())
    }

    fn jump_to_match(&mut self, forward: bool) -> ScriptuiResult<()> {
        if self.find_replace.query.pattern.is_empty() {
            self.find_replace.matches.clear();
            self.find_replace.active_match = None;
            return Ok(());
        } else {
            self.update_find_matches()?;
        }

        let primary = self.buffers.active().document.selection().primary();
        let found = if forward {
            next_match(&self.find_replace.matches, primary.end())
        } else {
            prev_match(&self.find_replace.matches, primary.start())
        };

        if let Some(m) = found {
            self.find_replace.active_match = self
                .find_replace
                .matches
                .iter()
                .position(|candidate| *candidate == m);
            self.buffers
                .active_mut()
                .document
                .set_selection(SelectionSet::from_ranges(vec![Selection::new(
                    m.start, m.end,
                )]));
        }
        Ok(())
    }

    fn handle_insert_newline(&mut self) -> ScriptuiResult<()> {
        enum CursorEnterPlan {
            ClearLine { line_start: usize },
            Insert { start: usize, inserted_chars: usize },
        }

        let (selection_before, plans, mut planned_edits) = {
            let doc = &self.buffers.active().document;
            let selection_before = doc.selection().clone();
            let text = doc.text();
            let len_chars = doc.len_chars();
            let gfm = parse_gfm(&text);

            let mut plans = Vec::with_capacity(selection_before.len());
            let mut planned_edits: Vec<(usize, usize, String)> =
                Vec::with_capacity(selection_before.len());
            let mut cleared_lines = HashSet::new();

            for (idx, sel) in selection_before.ranges().iter().enumerate() {
                let sel_start = sel.start().min(len_chars);
                let sel_end = sel.end().min(len_chars);
                let line = doc.char_to_position(sel.head.min(len_chars)).line;
                let line_in_code = gfm.is_line_in_code_block(line).is_some();
                let line_text = doc.line_text(line).ok_or(ScriptuiError::OutOfBounds {
                    offset: line,
                    len: doc.len_lines(),
                })?;

                match compute_enter_indent(&line_text, line_in_code, self.config.indent) {
                    EnterOutcome::ClearCurrentLine => {
                        let line_start = doc.position_to_char(Position { line, col: 0 });
                        let line_end = line_start + line_text.chars().count();
                        let overlapped_by_other = selection_before.ranges().iter().enumerate().any(
                            |(other_idx, other)| {
                                if other_idx == idx || other.is_empty() {
                                    return false;
                                }
                                let other_start = other.start().min(len_chars);
                                let other_end = other.end().min(len_chars);
                                other_start < line_end && other_end > line_start
                            },
                        );
                        if sel.is_empty() && !overlapped_by_other {
                            if cleared_lines.insert(line) {
                                planned_edits.push((line_start, line_end, String::new()));
                            }
                            plans.push(CursorEnterPlan::ClearLine { line_start });
                        } else {
                            planned_edits.push((sel_start, sel_end, "\n".to_string()));
                            plans.push(CursorEnterPlan::Insert {
                                start: sel_start,
                                inserted_chars: 1,
                            });
                        }
                    }
                    EnterOutcome::Insert(insert_text) => {
                        let inserted_chars = insert_text.chars().count();
                        planned_edits.push((sel_start, sel_end, insert_text));
                        plans.push(CursorEnterPlan::Insert {
                            start: sel_start,
                            inserted_chars,
                        });
                    }
                }
            }

            (selection_before, plans, planned_edits)
        };

        planned_edits.sort_by_key(|(start, end, _)| (*start, *end));

        let active = self.buffers.active_mut();
        let len_chars = active.document.len_chars();
        let mut prev_end = 0usize;
        for (idx, (start, end, _)) in planned_edits.iter().enumerate() {
            if *start > *end || *end > len_chars {
                return Err(ScriptuiError::OutOfBounds {
                    offset: (*start).max(*end),
                    len: len_chars,
                });
            }
            if idx > 0 && prev_end > *start {
                return Err(ScriptuiError::OutOfBounds {
                    offset: *start,
                    len: len_chars,
                });
            }
            prev_end = *end;
        }

        let mut edits = Vec::with_capacity(planned_edits.len());
        for (start, end, replacement) in planned_edits.into_iter().rev() {
            let edit = active.document.apply_raw_edit(start, end, &replacement)?;
            edits.push(edit);
        }

        let new_ranges: Vec<Selection> = plans
            .into_iter()
            .map(|plan| {
                let (base_start, inserted_chars) = match plan {
                    CursorEnterPlan::ClearLine { line_start } => (line_start, 0),
                    CursorEnterPlan::Insert {
                        start,
                        inserted_chars,
                    } => (start, inserted_chars),
                };
                let delta: isize = edits
                    .iter()
                    .filter(|edit| edit.start < base_start)
                    .map(|edit| {
                        edit.inserted.chars().count() as isize - (edit.end - edit.start) as isize
                    })
                    .sum();
                let shifted_start = (base_start as isize + delta).max(0) as usize;
                Selection::point(shifted_start + inserted_chars)
            })
            .collect();

        let mut next_selection =
            SelectionSet::from_ranges_with_primary(new_ranges, selection_before.primary_index());
        next_selection.clamp(active.document.len_chars());
        active.document.set_selection(next_selection);

        let selection_after = active.document.selection().clone();
        active.history.record(EditTransaction {
            edits,
            selection_before,
            selection_after,
        });
        Ok(())
    }

    fn handle_delete(&mut self, backward: bool) {
        let active = self.buffers.active_mut();
        let selection_before = active.document.selection().clone();
        let edits = active.document.apply_delete(backward);
        let selection_after = active.document.selection().clone();
        active.history.record(EditTransaction {
            edits,
            selection_before,
            selection_after,
        });
    }

    fn handle_indent(&mut self, indent: bool) -> ScriptuiResult<()> {
        let indent_cfg = self.config.indent;
        let active = self.buffers.active_mut();
        let selection_before = active.document.selection().clone();

        let mut line_ranges: Vec<(usize, usize)> = selection_before
            .ranges()
            .iter()
            .map(|sel| {
                let start_pos = active.document.char_to_position(sel.start());
                let end_pos = active.document.char_to_position(sel.end());
                let start_line = start_pos.line;
                let end_line = if !sel.is_empty() && end_pos.col == 0 && end_pos.line > start_line {
                    end_pos.line - 1
                } else {
                    end_pos.line
                };
                (start_line, end_line)
            })
            .collect();
        line_ranges.sort_unstable();

        let mut merged_ranges: Vec<(usize, usize)> = Vec::with_capacity(line_ranges.len());
        for (start, end) in line_ranges {
            if let Some((_, last_end)) = merged_ranges.last_mut() {
                if start <= *last_end + 1 {
                    *last_end = (*last_end).max(end);
                    continue;
                }
            }
            merged_ranges.push((start, end));
        }

        let mut edits = Vec::new();
        for (start_line, end_line) in merged_ranges.into_iter().rev() {
            let range_edits = if indent {
                indent_lines(&mut active.document, start_line, end_line, indent_cfg)?
            } else {
                dedent_lines(&mut active.document, start_line, end_line, indent_cfg)?
            };
            edits.extend(range_edits);
        }

        let next_selection =
            shift_selection_set(&selection_before, &edits, active.document.len_chars());
        active.document.set_selection(next_selection);

        let selection_after = active.document.selection().clone();
        active.history.record(EditTransaction {
            edits,
            selection_before,
            selection_after,
        });
        Ok(())
    }

    fn handle_select_all_occurrences(&mut self) -> ScriptuiResult<()> {
        if self.find_replace.query.pattern.is_empty() {
            let seeded = {
                let doc = &self.buffers.active().document;
                let primary = doc.selection().primary();
                let chars: Vec<char> = doc.text().chars().collect();
                if !primary.is_empty() {
                    let start = primary.start().min(chars.len());
                    let end = primary.end().min(chars.len());
                    let selected: String = chars[start..end].iter().collect();
                    if selected.is_empty() {
                        None
                    } else {
                        Some((selected, false))
                    }
                } else {
                    extract_word_at_caret(&chars, primary.head).map(|word| (word, true))
                }
            };

            let Some((pattern, whole_word)) = seeded else {
                return Ok(());
            };

            self.find_replace.query.pattern = pattern;
            self.find_replace.query.use_regex = false;
            self.find_replace.query.whole_word = whole_word;
            self.update_find_matches()?;
        }

        let query = self.find_replace.query.clone();
        select_all_occurrences(&mut self.buffers.active_mut().document, &query)?;
        Ok(())
    }

    fn move_primary_selection(&mut self, motion: CursorMove, extend: bool) {
        let doc = &mut self.buffers.active_mut().document;
        let selection_before = doc.selection().clone();
        let len_chars = doc.len_chars();
        let len_lines = doc.len_lines();

        let next_ranges: Vec<Selection> = selection_before
            .ranges()
            .iter()
            .map(|sel| {
                let head_pos = doc.char_to_position(sel.head);
                let new_head = match motion {
                    CursorMove::Left => sel.head.saturating_sub(1),
                    CursorMove::Right => (sel.head + 1).min(len_chars),
                    CursorMove::Up => {
                        if head_pos.line > 0 {
                            doc.position_to_char(Position {
                                line: head_pos.line - 1,
                                col: head_pos.col,
                            })
                        } else {
                            0
                        }
                    }
                    CursorMove::Down => {
                        if head_pos.line + 1 < len_lines {
                            doc.position_to_char(Position {
                                line: head_pos.line + 1,
                                col: head_pos.col,
                            })
                        } else {
                            len_chars
                        }
                    }
                    CursorMove::Home => doc.position_to_char(Position {
                        line: head_pos.line,
                        col: 0,
                    }),
                    CursorMove::End => {
                        let line_len = doc
                            .line_text(head_pos.line)
                            .map_or(0, |line| line.chars().count());
                        doc.position_to_char(Position {
                            line: head_pos.line,
                            col: line_len,
                        })
                    }
                    CursorMove::PageUp => {
                        let target_line = head_pos.line.saturating_sub(PAGE_MOVE_LINES);
                        doc.position_to_char(Position {
                            line: target_line,
                            col: head_pos.col,
                        })
                    }
                    CursorMove::PageDown => {
                        let target_line =
                            (head_pos.line + PAGE_MOVE_LINES).min(len_lines.saturating_sub(1));
                        doc.position_to_char(Position {
                            line: target_line,
                            col: head_pos.col,
                        })
                    }
                };

                if extend {
                    Selection::new(sel.anchor, new_head)
                } else {
                    Selection::point(new_head)
                }
            })
            .collect();

        doc.set_selection(SelectionSet::from_ranges_with_primary(
            next_ranges,
            selection_before.primary_index(),
        ));
    }
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

fn extract_word_at_caret(chars: &[char], caret: usize) -> Option<String> {
    let caret = caret.min(chars.len());
    let anchor = if caret < chars.len() && is_word_char(chars[caret]) {
        caret
    } else if caret > 0 && is_word_char(chars[caret - 1]) {
        caret - 1
    } else {
        return None;
    };

    let mut start = anchor;
    while start > 0 && is_word_char(chars[start - 1]) {
        start -= 1;
    }

    let mut end = anchor + 1;
    while end < chars.len() && is_word_char(chars[end]) {
        end += 1;
    }

    let word: String = chars[start..end].iter().collect();
    if word.is_empty() {
        None
    } else {
        Some(word)
    }
}

fn shift_selection_set(
    selection_before: &SelectionSet,
    edits: &[BufferEdit],
    max_len: usize,
) -> SelectionSet {
    let max_len = max_len as isize;
    let shift_offset = |offset: usize| -> usize {
        let delta: isize = edits
            .iter()
            .filter(|edit| edit.start <= offset)
            .map(|edit| {
                let inserted_len = edit.inserted.chars().count() as isize;
                let deleted_len = (edit.end - edit.start) as isize;
                if offset < edit.end {
                    inserted_len - (offset - edit.start) as isize
                } else {
                    inserted_len - deleted_len
                }
            })
            .sum();
        (offset as isize + delta).clamp(0, max_len) as usize
    };

    let new_ranges: Vec<Selection> = selection_before
        .ranges()
        .iter()
        .map(|sel| Selection::new(shift_offset(sel.anchor), shift_offset(sel.head)))
        .collect();
    SelectionSet::from_ranges_with_primary(new_ranges, selection_before.primary_index())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_state_dispatch_edit_undo_redo_and_smart_enter() {
        let mut editor = EditorState::new(AppConfig::default()).unwrap();
        editor.insert_text("- item");
        editor.dispatch(Action::InsertNewline).unwrap();
        assert_eq!(editor.buffers.active().document.text(), "- item\n- ");

        editor.dispatch(Action::Undo).unwrap();
        assert_eq!(editor.buffers.active().document.text(), "- item");

        editor.dispatch(Action::Redo).unwrap();
        assert_eq!(editor.buffers.active().document.text(), "- item\n- ");
    }

    #[test]
    fn editor_state_find_select_all_and_command_palette_fuzzy_filter() {
        let mut editor = EditorState::new(AppConfig::default()).unwrap();
        editor.insert_text("foo bar foo");
        editor.find_replace.query = SearchQuery::plain("foo");

        editor.dispatch(Action::SelectAllOccurrences).unwrap();
        assert_eq!(editor.buffers.active().document.selection().len(), 2);

        editor.palette.query = "prv".to_string();
        let labels: Vec<&str> = editor
            .palette
            .filtered()
            .into_iter()
            .map(|entry| entry.label)
            .collect();
        assert!(labels.contains(&"Toggle Preview"));
        assert!(labels.contains(&"Expand Preview"));
    }

    #[test]
    fn editor_state_preview_toggle_dirty_quit_guard_and_spell_quick_fix() {
        let mut editor = EditorState::new(AppConfig::default()).unwrap();
        assert_eq!(editor.preview_mode, PreviewMode::Collapsed);

        editor.dispatch(Action::TogglePreview).unwrap();
        assert_eq!(editor.preview_mode, PreviewMode::Split(50));

        editor.dispatch(Action::TogglePreview).unwrap();
        assert_eq!(editor.preview_mode, PreviewMode::Collapsed);

        editor.dispatch(Action::ExpandPreview).unwrap();
        assert_eq!(editor.preview_mode, PreviewMode::Expanded);

        editor.insert_text("hello wrld");
        editor.dispatch(Action::Quit).unwrap();
        assert_eq!(editor.overlay, OverlayMode::ConfirmQuit);
        assert!(!editor.should_quit);

        let caret = editor
            .buffers
            .active()
            .document
            .position_to_char(Position { line: 0, col: 7 });
        editor
            .buffers
            .active_mut()
            .document
            .set_selection(SelectionSet::point(caret));

        assert!(editor.open_spell_quick_fix_at_cursor());
        assert_eq!(editor.overlay, OverlayMode::SpellQuickFix);
        let suggestion = editor
            .spell_popup
            .as_ref()
            .and_then(|popup| popup.suggestions.first())
            .cloned()
            .expect("spell engine should provide a suggestion for 'wrld'");

        assert!(editor.apply_selected_spell_fix().unwrap());
        assert_eq!(editor.overlay, OverlayMode::None);
        assert!(editor.spell_popup.is_none());
        assert_eq!(
            editor.buffers.active().document.text(),
            format!("hello {suggestion}")
        );
    }

    #[test]
    fn find_next_refreshes_stale_matches_after_edit_and_buffer_switch() {
        let mut editor = EditorState::new(AppConfig::default()).unwrap();
        editor.insert_text("alpha beta");
        editor.find_replace.query = SearchQuery::plain("alpha");
        assert_eq!(editor.update_find_matches().unwrap(), 1);

        // Prepend text so the original match offset (0..5) becomes stale.
        editor
            .buffers
            .active_mut()
            .document
            .set_selection(SelectionSet::point(0));
        editor.insert_text("prefix ");
        editor
            .buffers
            .active_mut()
            .document
            .set_selection(SelectionSet::point(0));

        editor.dispatch(Action::FindNext).unwrap();
        assert_eq!(editor.selected_text(), "alpha");
        let sel = editor.buffers.active().document.selection().primary();
        assert_eq!((sel.start(), sel.end()), (7, 12));

        // Switch to a second buffer containing "alpha" at a different offset.
        editor.dispatch(Action::NewBuffer).unwrap();
        assert!(editor.find_replace.matches.is_empty());
        assert_eq!(editor.find_replace.active_match, None);

        editor.insert_text("zz alpha");
        editor
            .buffers
            .active_mut()
            .document
            .set_selection(SelectionSet::point(0));

        editor.dispatch(Action::FindNext).unwrap();
        assert_eq!(editor.selected_text(), "alpha");
        let sel2 = editor.buffers.active().document.selection().primary();
        assert_eq!((sel2.start(), sel2.end()), (3, 8));
    }

    #[test]
    fn indent_shifts_selection_and_excludes_trailing_col_zero_line() {
        let mut editor = EditorState::new(AppConfig::default()).unwrap();
        editor.insert_text("one\ntwo\nthree");

        let start = editor
            .buffers
            .active()
            .document
            .position_to_char(Position { line: 0, col: 1 });
        let end = editor
            .buffers
            .active()
            .document
            .position_to_char(Position { line: 2, col: 0 });
        editor
            .buffers
            .active_mut()
            .document
            .set_selection(SelectionSet::from_ranges(vec![Selection::new(start, end)]));

        editor.dispatch(Action::Indent).unwrap();

        assert_eq!(
            editor.buffers.active().document.text(),
            "    one\n    two\nthree"
        );
        let primary = editor.buffers.active().document.selection().primary();
        assert_eq!(primary.anchor, start + 4);
        assert_eq!(primary.head, end + 8);

        editor.dispatch(Action::SelectAll).unwrap();
        assert_eq!(editor.selected_text(), "    one\n    two\nthree");
    }

    #[test]
    fn dedent_inside_leading_whitespace_clamps_caret_to_line_start() {
        let mut editor = EditorState::new(AppConfig::default()).unwrap();
        editor.insert_text("one\n    two");

        let offset = editor
            .buffers
            .active()
            .document
            .position_to_char(Position { line: 1, col: 2 });
        assert_eq!(offset, 6);
        editor
            .buffers
            .active_mut()
            .document
            .set_selection(SelectionSet::point(offset));

        editor.dispatch(Action::Dedent).unwrap();

        assert_eq!(editor.buffers.active().document.text(), "one\ntwo");
        let new_offset = editor.buffers.active().document.selection().primary().head;
        assert_eq!(new_offset, 4);
        assert_eq!(
            editor
                .buffers
                .active()
                .document
                .char_to_position(new_offset),
            Position { line: 1, col: 0 }
        );
    }

    #[test]
    fn replace_active_and_all_and_spell_dict_helpers() {
        let mut editor = EditorState::new(AppConfig::default()).unwrap();
        editor.insert_text("foo bar foo baz foo");
        editor.find_replace.query = SearchQuery::plain("foo");
        editor.find_replace.replacement = "qux".to_string();

        assert!(editor.replace_active_match().unwrap());
        assert_eq!(
            editor.buffers.active().document.text(),
            "qux bar foo baz foo"
        );
        assert_eq!(
            editor.buffers.active().document.selection().primary().head,
            3
        );

        let replaced = editor.replace_all_matches().unwrap();
        assert_eq!(replaced, 2);
        assert_eq!(
            editor.buffers.active().document.text(),
            "qux bar qux baz qux"
        );

        // Undo reverts replace_all_matches as a single transaction.
        editor.dispatch(Action::Undo).unwrap();
        assert_eq!(
            editor.buffers.active().document.text(),
            "qux bar foo baz foo"
        );

        // Spell personal dict and ignore helpers.
        editor.dispatch(Action::NewBuffer).unwrap();
        editor.insert_text("hello wrld zzxxqq");
        let pos_wrld = editor
            .buffers
            .active()
            .document
            .position_to_char(Position { line: 0, col: 7 });
        editor
            .buffers
            .active_mut()
            .document
            .set_selection(SelectionSet::point(pos_wrld));
        assert!(editor.open_spell_quick_fix_at_cursor());
        assert!(editor.add_spell_popup_word_to_personal_dict());
        assert_eq!(editor.overlay, OverlayMode::None);
        assert!(editor.spell_popup.is_none());
        assert!(!editor.open_spell_quick_fix_at_cursor());

        let pos_zz = editor
            .buffers
            .active()
            .document
            .position_to_char(Position { line: 0, col: 12 });
        editor
            .buffers
            .active_mut()
            .document
            .set_selection(SelectionSet::point(pos_zz));
        assert!(editor.open_spell_quick_fix_at_cursor());
        assert!(editor.ignore_spell_popup_word());
        assert_eq!(editor.overlay, OverlayMode::None);
        assert!(editor.spell_popup.is_none());
        assert!(!editor.open_spell_quick_fix_at_cursor());

        // Indent style cycling: Spaces(4) -> Spaces(2) -> Tabs -> Spaces(4).
        assert_eq!(editor.config.indent.style, IndentStyle::Spaces(4));
        editor.toggle_indent_style();
        assert_eq!(editor.config.indent.style, IndentStyle::Spaces(2));
        editor.toggle_indent_style();
        assert_eq!(editor.config.indent.style, IndentStyle::Tabs);
        editor.toggle_indent_style();
        assert_eq!(editor.config.indent.style, IndentStyle::Spaces(4));

        // Confirm dirty actions (cancel, close buffer, quit).
        let buf_count = editor.buffers.len();
        editor.dispatch(Action::CloseBuffer).unwrap();
        assert_eq!(editor.overlay, OverlayMode::ConfirmCloseBuffer);
        editor.confirm_dirty_action(false);
        assert_eq!(editor.overlay, OverlayMode::None);
        assert_eq!(editor.buffers.len(), buf_count);

        editor.dispatch(Action::CloseBuffer).unwrap();
        assert_eq!(editor.overlay, OverlayMode::ConfirmCloseBuffer);
        editor.confirm_dirty_action(true);
        assert_eq!(editor.overlay, OverlayMode::None);
        assert_eq!(editor.buffers.len(), buf_count - 1);

        editor.dispatch(Action::Quit).unwrap();
        assert_eq!(editor.overlay, OverlayMode::ConfirmQuit);
        assert!(!editor.should_quit);
        editor.confirm_dirty_action(true);
        assert_eq!(editor.overlay, OverlayMode::None);
        assert!(editor.should_quit);
    }

    #[test]
    fn replace_active_match_advances_past_overlapping_replacement() {
        let mut editor = EditorState::new(AppConfig::default()).unwrap();
        editor.insert_text("foo bar foo baz foo");
        editor.find_replace.query = SearchQuery::plain("foo");
        editor.find_replace.replacement = "foobar".to_string();

        assert!(editor.replace_active_match().unwrap());
        assert_eq!(
            editor.buffers.active().document.text(),
            "foobar bar foo baz foo"
        );
        assert_eq!(editor.find_replace.active_match, Some(1));
        assert_eq!(
            editor.find_replace.matches[1],
            SearchMatch { start: 11, end: 14 }
        );

        assert!(editor.replace_active_match().unwrap());
        assert_eq!(
            editor.buffers.active().document.text(),
            "foobar bar foobar baz foo"
        );
        assert_eq!(editor.find_replace.active_match, Some(2));
        assert_eq!(
            editor.find_replace.matches[2],
            SearchMatch { start: 22, end: 25 }
        );
    }

    #[test]
    fn active_analysis_caches_across_unchanged_revisions_and_invalidates_on_edit_or_spell_change() {
        let mut editor = EditorState::new(AppConfig::default()).unwrap();
        editor.insert_text("hello wrld");

        let (_, diags_first) = editor.active_analysis();
        assert_eq!(diags_first.len(), 1);
        assert_eq!(editor.analysis_recompute_count(), 1);

        let (_, diags_second) = editor.active_analysis();
        assert_eq!(diags_second.len(), 1);
        assert_eq!(editor.analysis_recompute_count(), 1);

        editor.insert_text(" more");
        let _ = editor.active_analysis();
        assert_eq!(editor.analysis_recompute_count(), 2);

        let caret = editor
            .buffers
            .active()
            .document
            .position_to_char(Position { line: 0, col: 7 });
        editor
            .buffers
            .active_mut()
            .document
            .set_selection(SelectionSet::point(caret));
        assert!(editor.open_spell_quick_fix_at_cursor());
        assert_eq!(editor.analysis_recompute_count(), 2);

        assert!(editor.ignore_spell_popup_word());
        let (_, diags_after_ignore) = editor.active_analysis();
        assert!(diags_after_ignore.is_empty());
        assert_eq!(editor.analysis_recompute_count(), 3);
    }

    #[test]
    fn active_analysis_recomputes_when_open_file_replaces_initial_empty_buffer() {
        let mut editor = EditorState::new(AppConfig::default()).unwrap();

        let (_, initial_diags) = editor.active_analysis();
        assert!(initial_diags.is_empty());
        assert_eq!(editor.analysis_recompute_count(), 1);

        let dir = tempfile::tempdir().unwrap();
        let temp_path = dir.path().join("note.md");
        std::fs::write(&temp_path, "# Heading\nhello wrld\n").unwrap();

        editor.open_file(&temp_path).unwrap();
        assert_eq!(editor.buffers.active_index(), 0);
        assert_eq!(editor.buffers.active().document.revision(), 0);

        let (gfm, diags_after_open) = editor.active_analysis();
        assert!(!gfm.spans.is_empty());
        assert!(diags_after_open.iter().any(|diag| diag.word == "wrld"));
        assert_eq!(editor.analysis_recompute_count(), 2);

        std::fs::write(&temp_path, "clean text\n").unwrap();
        assert!(editor.buffers.reload_active_from_disk().unwrap());

        let (_, diags_after_reload) = editor.active_analysis();
        assert!(diags_after_reload.is_empty());
        assert_eq!(editor.analysis_recompute_count(), 3);
    }

    #[test]
    fn editor_copy_cut_and_paste_roundtrip_via_internal_clipboard() {
        let mut editor = EditorState::new(AppConfig::default()).unwrap();
        editor.insert_text("hello world");

        // Select "hello", copy, move to end, paste -> "hello worldhello".
        editor
            .buffers
            .active_mut()
            .document
            .set_selection(SelectionSet::from_ranges(vec![Selection::new(0, 5)]));
        editor.dispatch(Action::Copy).unwrap();
        assert_eq!(editor.clipboard(), "hello");

        let end = editor.buffers.active().document.len_chars();
        editor
            .buffers
            .active_mut()
            .document
            .set_selection(SelectionSet::point(end));
        editor.dispatch(Action::Paste).unwrap();
        assert_eq!(editor.buffers.active().document.text(), "hello worldhello");

        // Select "world" (6..11), cut, then paste to restore and verify undoable transactions.
        editor
            .buffers
            .active_mut()
            .document
            .set_selection(SelectionSet::from_ranges(vec![Selection::new(6, 11)]));
        editor.dispatch(Action::Cut).unwrap();
        assert_eq!(editor.clipboard(), "world");
        assert_eq!(editor.buffers.active().document.text(), "hello hello");

        editor.dispatch(Action::Paste).unwrap();
        assert_eq!(editor.buffers.active().document.text(), "hello worldhello");

        editor.dispatch(Action::Undo).unwrap();
        assert_eq!(editor.buffers.active().document.text(), "hello hello");
        editor.dispatch(Action::Undo).unwrap();
        assert_eq!(editor.buffers.active().document.text(), "hello worldhello");
    }

    #[test]
    fn editor_new_with_dirs_loads_custom_theme_and_locale_or_warns() {
        let theme_dir = tempfile::tempdir().unwrap();
        let dict_dir = tempfile::tempdir().unwrap();

        let mut custom_theme = default_theme().unwrap();
        custom_theme.name = "custom_retro".to_string();
        let theme_toml = toml::to_string(&custom_theme).unwrap();
        std::fs::write(theme_dir.path().join("custom_retro.toml"), theme_toml).unwrap();

        std::fs::write(
            dict_dir.path().join("de_DE.aff"),
            "SET UTF-8\nTRY esianrtolcdugmphbyfvkwz\n",
        )
        .unwrap();
        std::fs::write(dict_dir.path().join("de_DE.dic"), "1\nhallo\n").unwrap();

        let valid_config = AppConfig {
            theme: "custom_retro".to_string(),
            spell_enabled: true,
            spell_locale: "de_DE".to_string(),
            ..AppConfig::default()
        };
        let editor = EditorState::new_with_dirs(
            valid_config,
            &[theme_dir.path().to_path_buf()],
            &[dict_dir.path().to_path_buf()],
        )
        .unwrap();
        assert_eq!(editor.theme.name, "custom_retro");
        assert!(editor.status_message.is_none());
        let engine = editor
            .spell_engine
            .as_ref()
            .expect("custom spell engine should be loaded");
        assert!(engine.is_correct("hallo"));

        let missing_config = AppConfig {
            theme: "nonexistent_theme".to_string(),
            spell_enabled: true,
            spell_locale: "zz_ZZ".to_string(),
            ..AppConfig::default()
        };
        let fallback = EditorState::new_with_dirs(
            missing_config,
            &[theme_dir.path().to_path_buf()],
            &[dict_dir.path().to_path_buf()],
        )
        .unwrap();
        assert_eq!(fallback.theme.name, "crt_amber");
        assert!(fallback.spell_engine.is_some());
        let warning = fallback
            .status_message
            .as_deref()
            .expect("fallback should record a warning in status_message");
        assert!(warning.contains("nonexistent_theme"));
        assert!(warning.contains("zz_ZZ"));
    }

    #[test]
    fn multi_cursor_preserved_across_indent_move_and_clear_line() {
        let mut editor = EditorState::new(AppConfig::default()).unwrap();
        editor.insert_text("alpha\nbeta");
        editor
            .buffers
            .active_mut()
            .document
            .set_selection(SelectionSet::from_ranges(vec![
                Selection::point(0),
                Selection::point(6),
            ]));

        editor.dispatch(Action::Indent).unwrap();
        assert_eq!(
            editor.buffers.active().document.text(),
            "    alpha\n    beta"
        );
        assert_eq!(editor.buffers.active().document.selection().len(), 2);
        assert_eq!(
            editor.buffers.active().document.selection().ranges(),
            &[Selection::point(4), Selection::point(14)]
        );

        editor.dispatch(Action::MoveRight).unwrap();
        assert_eq!(editor.buffers.active().document.selection().len(), 2);
        assert_eq!(
            editor.buffers.active().document.selection().ranges(),
            &[Selection::point(5), Selection::point(15)]
        );

        editor.dispatch(Action::Dedent).unwrap();
        assert_eq!(editor.buffers.active().document.text(), "alpha\nbeta");
        assert_eq!(editor.buffers.active().document.selection().len(), 2);

        let mut bullet_editor = EditorState::new(AppConfig::default()).unwrap();
        bullet_editor.insert_text("- \n- ");
        bullet_editor
            .buffers
            .active_mut()
            .document
            .set_selection(SelectionSet::from_ranges(vec![
                Selection::point(2),
                Selection::point(5),
            ]));

        bullet_editor.dispatch(Action::InsertNewline).unwrap();
        assert_eq!(bullet_editor.buffers.active().document.text(), "\n");
        assert_eq!(bullet_editor.buffers.active().document.selection().len(), 2);
        assert_eq!(
            bullet_editor.buffers.active().document.selection().ranges(),
            &[Selection::point(0), Selection::point(1)]
        );

        bullet_editor.dispatch(Action::Escape).unwrap();
        assert_eq!(bullet_editor.buffers.active().document.selection().len(), 1);
    }

    #[test]
    fn mixed_multicursor_enter_handles_clear_and_insert_lines_together() {
        // Case 1: primary cursor on empty bullet (index 0), secondary on normal text (index 1).
        let mut editor = EditorState::new(AppConfig::default()).unwrap();
        editor.insert_text("- \nhello");
        let initial_sel = SelectionSet::from_ranges_with_primary(
            vec![Selection::point(2), Selection::point(8)],
            0,
        );
        editor
            .buffers
            .active_mut()
            .document
            .set_selection(initial_sel.clone());

        editor.dispatch(Action::InsertNewline).unwrap();
        assert_eq!(editor.buffers.active().document.text(), "\nhello\n");
        assert_eq!(editor.buffers.active().document.selection().len(), 2);
        assert_eq!(
            editor.buffers.active().document.selection().primary_index(),
            0
        );
        assert_eq!(
            editor.buffers.active().document.selection().ranges(),
            &[Selection::point(0), Selection::point(7)]
        );

        editor.dispatch(Action::Undo).unwrap();
        assert_eq!(editor.buffers.active().document.text(), "- \nhello");
        assert_eq!(editor.buffers.active().document.selection(), &initial_sel);

        // Case 2: primary cursor on normal text (index 1), secondary on empty bullet (index 0).
        let mut editor2 = EditorState::new(AppConfig::default()).unwrap();
        editor2.insert_text("- \nhello");
        let initial_sel2 = SelectionSet::from_ranges_with_primary(
            vec![Selection::point(2), Selection::point(8)],
            1,
        );
        editor2
            .buffers
            .active_mut()
            .document
            .set_selection(initial_sel2.clone());

        editor2.dispatch(Action::InsertNewline).unwrap();
        assert_eq!(editor2.buffers.active().document.text(), "\nhello\n");
        assert_eq!(editor2.buffers.active().document.selection().len(), 2);
        assert_eq!(
            editor2
                .buffers
                .active()
                .document
                .selection()
                .primary_index(),
            1
        );
        assert_eq!(
            editor2.buffers.active().document.selection().ranges(),
            &[Selection::point(0), Selection::point(7)]
        );

        editor2.dispatch(Action::Undo).unwrap();
        assert_eq!(editor2.buffers.active().document.text(), "- \nhello");
        assert_eq!(editor2.buffers.active().document.selection(), &initial_sel2);
    }

    #[test]
    fn insert_newline_multicursor_overlapping_clear_line_and_selection_is_atomic() {
        // Case A: backward selection spanning into empty bullet line + point cursor at end of it.
        let mut editor_a = EditorState::new(AppConfig::default()).unwrap();
        editor_a.insert_text("hello\n- ");
        let sel_a = SelectionSet::from_ranges_with_primary(
            vec![Selection::new(7, 2), Selection::point(8)],
            0,
        );
        editor_a
            .buffers
            .active_mut()
            .document
            .set_selection(sel_a.clone());

        editor_a.dispatch(Action::InsertNewline).unwrap();
        assert_eq!(editor_a.buffers.active().document.text(), "he\n \n");

        editor_a.dispatch(Action::Undo).unwrap();
        assert_eq!(editor_a.buffers.active().document.text(), "hello\n- ");
        assert_eq!(editor_a.buffers.active().document.selection(), &sel_a);

        // Case B: point cursor at start of empty bullet line + selection starting inside it.
        let mut editor_b = EditorState::new(AppConfig::default()).unwrap();
        editor_b.insert_text("- \nhello");
        let sel_b = SelectionSet::from_ranges_with_primary(
            vec![Selection::point(0), Selection::new(1, 5)],
            0,
        );
        editor_b
            .buffers
            .active_mut()
            .document
            .set_selection(sel_b.clone());

        editor_b.dispatch(Action::InsertNewline).unwrap();
        assert_eq!(editor_b.buffers.active().document.text(), "\n-\nllo");
        assert_eq!(
            editor_b.buffers.active().document.selection().ranges(),
            &[Selection::point(1), Selection::point(3)]
        );

        editor_b.dispatch(Action::Undo).unwrap();
        assert_eq!(editor_b.buffers.active().document.text(), "- \nhello");
        assert_eq!(editor_b.buffers.active().document.selection(), &sel_b);

        // Case C: single non-empty selection ending on empty bullet line.
        let mut editor_c = EditorState::new(AppConfig::default()).unwrap();
        editor_c.insert_text("hello\n- ");
        let sel_c = SelectionSet::from_ranges(vec![Selection::new(2, 8)]);
        editor_c.buffers.active_mut().document.set_selection(sel_c);

        editor_c.dispatch(Action::InsertNewline).unwrap();
        assert_eq!(editor_c.buffers.active().document.text(), "he\n");

        editor_c.dispatch(Action::Undo).unwrap();
        assert_eq!(editor_c.buffers.active().document.text(), "hello\n- ");
    }

    #[test]
    fn insert_newline_multicursor_point_cursors_on_empty_continuation_line_clear_cleanly() {
        let cases = [
            ("- ", vec![Selection::point(0), Selection::point(1)]),
            ("- ", vec![Selection::point(1), Selection::point(2)]),
            ("  - ", vec![Selection::point(1), Selection::point(2)]),
        ];

        for (initial_text, ranges) in cases {
            let mut editor = EditorState::new(AppConfig::default()).unwrap();
            editor.insert_text(initial_text);
            let initial_sel = SelectionSet::from_ranges_with_primary(ranges, 0);
            editor
                .buffers
                .active_mut()
                .document
                .set_selection(initial_sel.clone());

            editor.dispatch(Action::InsertNewline).unwrap();
            assert_eq!(editor.buffers.active().document.text(), "");
            assert_eq!(
                editor.buffers.active().document.selection().ranges(),
                &[Selection::point(0)]
            );

            editor.dispatch(Action::Undo).unwrap();
            assert_eq!(editor.buffers.active().document.text(), initial_text);
            assert_eq!(editor.buffers.active().document.selection(), &initial_sel);
        }
    }

    #[test]
    fn editor_persists_personal_dictionary_and_preserves_words_across_locale_switch() {
        let dict_dir = tempfile::tempdir().unwrap();
        let dict_path = dict_dir.path().to_path_buf();

        let mut editor =
            EditorState::new_with_dirs(AppConfig::default(), &[], std::slice::from_ref(&dict_path))
                .unwrap();
        editor.insert_text("xyzzyword quuxword");

        // Add "xyzzyword" to the personal dictionary via the quick-fix popup.
        let pos_personal = editor
            .buffers
            .active()
            .document
            .position_to_char(Position { line: 0, col: 2 });
        editor
            .buffers
            .active_mut()
            .document
            .set_selection(SelectionSet::point(pos_personal));
        assert!(editor.open_spell_quick_fix_at_cursor());
        assert!(editor.add_spell_popup_word_to_personal_dict());

        // Ignore "quuxword" for the session via the quick-fix popup.
        let pos_ignored = editor
            .buffers
            .active()
            .document
            .position_to_char(Position { line: 0, col: 12 });
        editor
            .buffers
            .active_mut()
            .document
            .set_selection(SelectionSet::point(pos_ignored));
        assert!(editor.open_spell_quick_fix_at_cursor());
        assert!(editor.ignore_spell_popup_word());

        // personal.dic must be persisted on disk.
        let personal_dic = dict_path.join("personal.dic");
        assert!(personal_dic.is_file());

        // A fresh EditorState using the same dict_dir loads "xyzzyword" and does not flag it.
        let mut reloaded =
            EditorState::new_with_dirs(AppConfig::default(), &[], std::slice::from_ref(&dict_path))
                .unwrap();
        reloaded.insert_text("xyzzyword quuxword");
        let (_, reloaded_diags) = reloaded.active_analysis();
        assert!(!reloaded_diags.iter().any(|d| d.word == "xyzzyword"));
        assert!(reloaded_diags.iter().any(|d| d.word == "quuxword"));

        // Switching spellcheck locale on the original editor preserves both personal and ignored words.
        editor
            .switch_spell_locale("en_US", std::slice::from_ref(&dict_path))
            .unwrap();
        let (_, switched_diags) = editor.active_analysis();
        assert!(
            switched_diags.is_empty(),
            "expected personal and ignored words to survive locale switch, got {switched_diags:?}"
        );
    }

    #[test]
    fn editor_switch_spell_locale_after_disabled_startup_loads_and_preserves_personal_dict() {
        let dict_dir = tempfile::tempdir().unwrap();
        let dict_path = dict_dir.path().to_path_buf();
        let personal_dic = dict_path.join("personal.dic");
        std::fs::write(&personal_dic, "preexistingword\n").unwrap();

        let config = AppConfig {
            spell_enabled: false,
            ..AppConfig::default()
        };
        let mut editor =
            EditorState::new_with_dirs(config, &[], std::slice::from_ref(&dict_path)).unwrap();
        editor
            .switch_spell_locale("en_US", std::slice::from_ref(&dict_path))
            .unwrap();

        editor.insert_text("preexistingword newlyaddedword");
        let (_, diags) = editor.active_analysis();
        assert!(
            !diags.iter().any(|d| d.word == "preexistingword"),
            "expected preexistingword from personal.dic not to be flagged, got {diags:?}"
        );
        assert!(
            diags.iter().any(|d| d.word == "newlyaddedword"),
            "expected newlyaddedword to be flagged before adding, got {diags:?}"
        );

        let pos_new = editor
            .buffers
            .active()
            .document
            .position_to_char(Position { line: 0, col: 18 });
        editor
            .buffers
            .active_mut()
            .document
            .set_selection(SelectionSet::point(pos_new));
        assert!(editor.open_spell_quick_fix_at_cursor());
        assert!(editor.add_spell_popup_word_to_personal_dict());

        let saved = std::fs::read_to_string(&personal_dic).unwrap();
        let words: Vec<&str> = saved.lines().collect();
        assert!(
            words.contains(&"preexistingword"),
            "expected preexistingword to remain in personal.dic, got: {saved:?}"
        );
        assert!(
            words.contains(&"newlyaddedword"),
            "expected newlyaddedword to be added to personal.dic, got: {saved:?}"
        );
    }

    #[test]
    fn active_wrapped_layout_caches_and_invalidates_on_edit_width_wrap_and_tab_change() {
        let mut editor = EditorState::new(AppConfig::default()).unwrap();
        editor.insert_text("first line of sample text\nsecond line with more content");

        let _ = editor.active_wrapped_layout(40, true, 4);
        let _ = editor.active_wrapped_layout(40, true, 4);
        assert_eq!(editor.layout_recompute_count(), 1);

        let _ = editor.active_wrapped_layout(20, true, 4);
        assert_eq!(editor.layout_recompute_count(), 2);

        let _ = editor.active_wrapped_layout(20, false, 4);
        assert_eq!(editor.layout_recompute_count(), 3);

        let _ = editor.active_wrapped_layout(20, false, 2);
        assert_eq!(editor.layout_recompute_count(), 4);

        editor.insert_text("x");
        let _ = editor.active_wrapped_layout(20, false, 2);
        assert_eq!(editor.layout_recompute_count(), 5);

        let _ = editor.active_wrapped_layout(20, false, 2);
        assert_eq!(editor.layout_recompute_count(), 5);
    }

    #[test]
    fn cached_getters_return_none_when_stale_after_edit_spell_or_buffer_switch() {
        let mut editor = EditorState::new(AppConfig::default()).unwrap();

        // Populate both caches -> both cached getters return Some.
        let _ = editor.active_analysis();
        let _ = editor.active_wrapped_layout(40, true, 4);
        assert!(editor.cached_active_analysis().is_some());
        assert!(editor.cached_wrapped_layout().is_some());

        // After edit -> both return None.
        editor.insert_text("a");
        assert!(editor.cached_active_analysis().is_none());
        assert!(editor.cached_wrapped_layout().is_none());

        // Repopulate both and switch spell locale -> analysis is None, layout remains Some.
        let _ = editor.active_analysis();
        let _ = editor.active_wrapped_layout(40, true, 4);
        assert!(editor.cached_active_analysis().is_some());
        assert!(editor.cached_wrapped_layout().is_some());
        editor.switch_spell_locale("en_US", &[]).unwrap();
        assert!(editor.cached_active_analysis().is_none());
        assert!(editor.cached_wrapped_layout().is_some());

        // Repopulate both and dispatch Action::NewBuffer -> both None and layout_cache cleared.
        let _ = editor.active_analysis();
        let _ = editor.active_wrapped_layout(40, true, 4);
        assert!(editor.cached_active_analysis().is_some());
        assert!(editor.cached_wrapped_layout().is_some());
        editor.dispatch(Action::NewBuffer).unwrap();
        assert!(editor.cached_active_analysis().is_none());
        assert!(editor.cached_wrapped_layout().is_none());
        assert!(editor.layout_cache.is_none());

        // Repopulate and dispatch Action::PrevBuffer -> both None and layout_cache cleared.
        let _ = editor.active_analysis();
        let _ = editor.active_wrapped_layout(40, true, 4);
        assert!(editor.cached_active_analysis().is_some());
        assert!(editor.cached_wrapped_layout().is_some());
        editor.dispatch(Action::PrevBuffer).unwrap();
        assert!(editor.cached_active_analysis().is_none());
        assert!(editor.cached_wrapped_layout().is_none());
        assert!(editor.layout_cache.is_none());

        // Edit buffer, repopulate, and close via Action::CloseBuffer + confirm_dirty_action(true).
        editor.insert_text("b");
        let _ = editor.active_analysis();
        let _ = editor.active_wrapped_layout(40, true, 4);
        assert!(editor.cached_active_analysis().is_some());
        assert!(editor.cached_wrapped_layout().is_some());
        editor.dispatch(Action::CloseBuffer).unwrap();
        assert_eq!(editor.overlay, OverlayMode::ConfirmCloseBuffer);
        editor.confirm_dirty_action(true);
        assert!(editor.cached_active_analysis().is_none());
        assert!(editor.cached_wrapped_layout().is_none());
        assert!(editor.layout_cache.is_none());

        // Repopulate with 2 buffers and switch directly via buffers.switch_to(...) -> both None.
        editor.dispatch(Action::NewBuffer).unwrap();
        assert_eq!(editor.buffers.len(), 2);
        let target_index = if editor.buffers.active_index() == 0 {
            1
        } else {
            0
        };
        let _ = editor.active_analysis();
        let _ = editor.active_wrapped_layout(40, true, 4);
        assert!(editor.cached_active_analysis().is_some());
        assert!(editor.cached_wrapped_layout().is_some());
        assert!(editor.buffers.switch_to(target_index));
        assert!(editor.cached_active_analysis().is_none());
        assert!(editor.cached_wrapped_layout().is_none());
    }

    #[test]
    fn select_all_occurrences_seeds_from_cursor_word_or_selection_when_query_empty() {
        // 1a. Collapsed caret inside "alpha" in "alpha beta alpha_2 alpha" with empty query.
        let mut editor = EditorState::new(AppConfig::default()).unwrap();
        editor.insert_text("alpha beta alpha_2 alpha");
        editor
            .buffers
            .active_mut()
            .document
            .set_selection(SelectionSet::point(2));
        editor.dispatch(Action::SelectAllOccurrences).unwrap();
        assert_eq!(editor.find_replace.query.pattern, "alpha");
        assert!(editor.find_replace.query.whole_word);
        assert!(!editor.find_replace.query.use_regex);
        assert_eq!(editor.buffers.active().document.selection().len(), 2);
        assert_eq!(editor.find_replace.matches.len(), 2);

        // 1b. Collapsed caret at the end of "alpha|" with empty query.
        let mut editor = EditorState::new(AppConfig::default()).unwrap();
        editor.insert_text("alpha beta alpha_2 alpha");
        editor
            .buffers
            .active_mut()
            .document
            .set_selection(SelectionSet::point(5));
        editor.dispatch(Action::SelectAllOccurrences).unwrap();
        assert_eq!(editor.find_replace.query.pattern, "alpha");
        assert!(editor.find_replace.query.whole_word);
        assert!(!editor.find_replace.query.use_regex);
        assert_eq!(editor.buffers.active().document.selection().len(), 2);

        // 2. Non-empty primary selection "foo(1)" in "foo(1) bar foo(1)" with empty query.
        let mut editor = EditorState::new(AppConfig::default()).unwrap();
        editor.insert_text("foo(1) bar foo(1)");
        editor
            .buffers
            .active_mut()
            .document
            .set_selection(SelectionSet::from_ranges(vec![Selection::new(0, 6)]));
        editor.dispatch(Action::SelectAllOccurrences).unwrap();
        assert_eq!(editor.find_replace.query.pattern, "foo(1)");
        assert!(!editor.find_replace.query.use_regex);
        assert!(!editor.find_replace.query.whole_word);
        assert_eq!(editor.buffers.active().document.selection().len(), 2);
        assert_eq!(editor.find_replace.matches.len(), 2);

        // 3. Collapsed caret on whitespace in "a   b" (char offset 2) with empty query.
        let mut editor = EditorState::new(AppConfig::default()).unwrap();
        editor.insert_text("a   b");
        editor
            .buffers
            .active_mut()
            .document
            .set_selection(SelectionSet::point(2));
        editor.dispatch(Action::SelectAllOccurrences).unwrap();
        assert_eq!(editor.buffers.active().document.selection().len(), 1);
        assert!(editor.find_replace.query.pattern.is_empty());
    }
}
