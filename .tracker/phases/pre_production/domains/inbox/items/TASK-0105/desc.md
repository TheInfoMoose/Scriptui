## Problem Description
STEP 21B spec gap: ALLOWED_FILES only permits editing `crates/scriptui-core/src/preview.rs`, but `crates/scriptui-tui/src/preview_pane.rs:255-288` (`render_preview_pane_caches_until_doc_theme_or_width_changes`) relies on `"Line 1\nLine 2\n...\nLine 12\n"` rendering as 12 separate preview lines so the preview exceeds the 14-row viewport height. Once plain-paragraph `NodeValue::SoftBreak` reflows to spaces per STEP 21B, that fixture collapses to 10 preview lines (`<= 14`), clamping `pane_state.scroll_line` to `0` and failing `assert!(pane_state.scroll_line > initial_scroll)` in `cargo test --workspace`. Location: `crates/scriptui-tui/src/preview_pane.rs:257-288`.
Lapse: L2 file outside ALLOWED_FILES
Kind: scope-lapse
Found during: STEP 21B (Neon)

## Reproduction Steps
n/a (spec gap)

## Fix Log & Agent Notes
