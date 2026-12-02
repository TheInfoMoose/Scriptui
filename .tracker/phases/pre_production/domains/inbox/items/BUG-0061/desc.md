## Problem Description
crates/scriptui-tui/src/modals.rs:41-46, 174: render_spell_popup and render_confirm_modal compute desired_width from .chars().count() instead of Unicode display width, sizing modals narrower than wide CJK/emoji words or filenames.

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
