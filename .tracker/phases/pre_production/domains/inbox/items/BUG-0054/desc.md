## Problem Description
In crates/scriptui-tui/src/find_bar.rs:34-49, modals.rs:244-258, and palette.rs:203-217, visible_input_slice slices by chars().count() rather than terminal display columns (unlike chrome.rs::truncate_to_width). Double-width CJK/emoji inputs exceed the inner width, clipping the tail/cursor and pushing Find bar badges off-screen. Existing CJK tests only check no-panic without asserting tail/cursor visibility.

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
