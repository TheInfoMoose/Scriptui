# scriptui-tui (`crates/scriptui-tui`)

## Scope
Interactive Ratatui terminal frontend and `scriptui` binary built on `scriptui_core`:
- **Terminal & CLI (`cli.rs`, `terminal.rs`, `app.rs`):** `--theme`, `--locale`, `dict import`, raw-mode `TerminalGuard` with bracketed paste, OSC 52 clipboard encoding, and Unix signal handling.
- **Panes & Overlays (`chrome.rs`, `layout_tree.rs`, `viewport.rs`, `preview_pane.rs`, `find_bar.rs`, `palette.rs`, `modals.rs`, `mouse.rs`):** Tab bar, line-number gutter, resizable split Markdown preview, command palette (`Ctrl+P`), spellcheck quick-fix (`Ctrl+.`), and mouse hit-testing.

## Connections
- **Depends on:** `scriptui_core`
- **Invoked by:** `scripts`
- **Documented by:** `docs`
