## Problem Description
In crates/scriptui-tui/src/viewport.rs:53-58 (called at 146-153), ensure_cursor_visible checks cursor_visual_col >= scroll_col + width without factoring wide grapheme display width (cursor_w >= 2). When soft_wrap = false and follow_cursor = true, a cursor on a 2-cell grapheme (CJK, VS16 emoji, flag, ZWJ) at scroll_col + visible_width - 1 does not scroll right, so render_editor_viewport hits the right-edge straddle branch (viewport.rs:398-410) and renders a blank space under the cursor. Fix: include cursor_w (clamped to viewport width) in ensure_cursor_visible right-edge scroll adjustment and add a NOWRAP wide-cursor edge test.

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
