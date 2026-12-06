# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-05

### Added

- CUA text editing with transactional undo/redo, clean-point `dirty` state tracking, auto-indent, indent/dedent, extended Unicode grapheme-cluster display-width soft word wrapping, cell mapping, and viewport rendering, line-number gutter, and OSC 52 clipboard sync.
- Multiple buffer tabs with file open, atomic `O_EXCL` file saves, save-as, close prompts, tab navigation, active-tab horizontal scrolling with overflow indicators, and grapheme-cluster display-width truncation and padding across the tab bar and status bar.
- Inline find and replace with literal, case-sensitive, whole-word, and regular-expression modes, plus multi-cursor selection and `Ctrl+Shift+L` select-all-occurrences seeding from the active selection or word under cursor.
- Inline cursor editing, cursor-aware bracketed paste, extended Unicode grapheme-cluster display-width horizontal scrolling, and visual cursor highlighting across Find/Replace, Command Palette, and File Prompt overlays, plus grapheme-cluster display-width sizing for spellcheck and confirmation modals.
- Live styled GitHub Flavored Markdown (GFM) preview in split-pane and expanded full-pane modes with CommonMark paragraph reflow, hard/soft line-break rendering, and grapheme-cluster display-width wrapping and table truncation.
- GFM syntax highlighting in the editor viewport.
- Hunspell spellcheck with a bundled `en_US` dictionary (including expanded contraction coverage and curly-apostrophe normalization), quick-fix modal, and `scriptui dict import` for additional locales.
- Five built-in retro-futuristic palettes (`crt_amber`, `phosphor_green`, `ice_cyan`, `vector_magenta`, `high_contrast_mono`) and custom TOML theme support, switchable via CLI, config, or the Command Palette.
- Mouse support for caret placement, drag selection, independent editor/preview scrolling, tab switching, right-click spellcheck quick-fix, and split-pane resizing.
- Unix signal handling (`SIGTERM`, `SIGHUP`, `SIGTSTP`) with guaranteed terminal state restoration and clean exit error reporting outside the alternate screen.
- CLI options (`--theme`, `--locale`, `[FILE...]`, `dict import`) and optional TOML configuration at `~/.config/scriptui/config.toml` (respecting `$XDG_CONFIG_HOME`).

[Unreleased]: https://github.com/TheInfoMoose/Scriptui/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/TheInfoMoose/Scriptui/releases/tag/v0.1.0
