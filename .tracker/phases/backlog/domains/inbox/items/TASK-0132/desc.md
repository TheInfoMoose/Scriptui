## Problem Description
In crates/scriptui-tui/src/viewport.rs:868-893, subtest #4 of viewport_renders_and_wraps_vs16_emoji_flags_and_zwj_graphemes tests left/right horizontal-scroll straddling on unstyled text and asserts only .symbol() == " ". Because render_editor_viewport already clears the viewport to " " with base_style (viewport.rs:209-216), deleting the left-edge straddle branch (viewport.rs:411-419) still passes. Fix: apply a non-default background (e.g., selection over the straddling grapheme) and assert buf0[(2, 0)].bg and buf1[(0, 0)].bg match that style.

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
