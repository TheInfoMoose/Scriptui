## Problem Description
In crates/scriptui-tui/src/viewport.rs:830, viewport_renders_and_wraps_vs16_emoji_flags_and_zwj_graphemes computes z_x via grapheme_display_width("\u{1F469}\u{200D}\u{1F4BB}", 0, 4) instead of asserting literal column 2, and crates/scriptui-core/src/layout.rs:529-538 omits a literal grapheme_display_width("\u{1F469}\u{200D}\u{1F4BB}", 0, 4) == 2 check (only wrapping it at viewport_width = 1). Fix: assert width 2 directly in both layout.rs and viewport.rs so a regression to width 4 fails the tests.

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
