## Problem Description
In crates/scriptui-tui/src/app.rs:451-487, handle_paste_event calls push_str on find_replace.query.pattern, find_replace.replacement, palette.query, and file_prompt_input, ignoring query_cursor/replacement_cursor/file_prompt_cursor and leaving them stale after mid-string cursor movement.

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
