## Problem Description
In crates/scriptui-tui/src/app.rs:236-254 and 344-360, sync_find_bar_state and Action::OpenFind|OpenReplace reset find_bar.focus to Query but never clear query_cursor or replacement_cursor. Leaving Find/Replace via a pass-through shortcut (e.g. Ctrl+P, Ctrl+O, Ctrl+S, Ctrl+PageDown) and reopening leaves a stale mid-string cursor.

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
