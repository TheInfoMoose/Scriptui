# scriptui-core (`crates/scriptui-core`)

## Scope
Headless text editor and Markdown IDE engine with zero TUI toolkit dependencies:
- **Buffer & Editing (`buffer.rs`, `buffers.rs`, `history.rs`, `selection.rs`, `indent.rs`, `search.rs`):** Ropey rope buffer, multi-buffer management, transactional undo/redo, multi-cursor selections, and literal/regex find & replace.
- **GFM, Layout & Spellcheck (`markdown.rs`, `preview.rs`, `highlight.rs`, `layout.rs`, `spell.rs`):** `comrak` GFM parsing, `syntect` syntax highlighting, styled live preview, grapheme-aware soft wrap, and embedded `en_US` Hunspell spellcheck (`assets/dicts/`).
- **Config & Themes (`config.rs`, `theme.rs`, `keymap.rs`):** CUA keymap, TOML config (`~/.config/scriptui/config.toml`), and 5 built-in retro palettes (`crt_amber`, `phosphor_green`, `ice_cyan`, `vector_magenta`, `high_contrast_mono`).

## Connections
- **Consumed by:** `scriptui_tui`
- **Documented by:** `docs`
