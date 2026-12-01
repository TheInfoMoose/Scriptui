# Phase 22 review

Range: `cd6ff0d..da4bdd9`

## Independent pass

### Findings

1. **`crates/scriptui-tui/src/app.rs:451-487`** — **Bracketed paste ignores cursor position and leaves stale cursor in Find/Replace, Command Palette, and File Prompt** (`new defect`)
   - **Trigger:** Open Find (`Ctrl+F`), Replace (`Ctrl+H`), Command Palette (`Ctrl+P`), or Open/Save As (`Ctrl+O`/`Ctrl+S`), type `"abcd"`, press `Left` twice (cursor at char index 2), then paste `"XY"` via `Event::Paste`.
   - **Effect:** `handle_paste_event` calls `.push_str(&single_line)` on `find_replace.query.pattern`, `find_replace.replacement`, `palette.query`, and `file_prompt_input`, appending to the end (`"abcdXY"`) instead of inserting at the cursor (`"abXYcd"`), and leaves `query_cursor`, `replacement_cursor`, and `file_prompt_cursor` stale at `Some(2)`.

2. **`crates/scriptui-tui/src/app.rs:236-254`, `crates/scriptui-tui/src/app.rs:344-360`** — **`FindBarState` cursors are not reset on overlay/buffer transitions via pass-through shortcuts** (`new defect`)
   - **Trigger:** Open Find (`Ctrl+F`) or Replace (`Ctrl+H`), type `"hello"`, move cursor mid-string with `Home`/`Left` (`query_cursor = Some(0)`), leave the overlay via a pass-through global shortcut (e.g. `Ctrl+P`, `Ctrl+O`, `Ctrl+S`, `Ctrl+PageDown`), then re-open Find (`Ctrl+F`).
   - **Effect:** `sync_find_bar_state` and `Action::OpenFind | Action::OpenReplace` reset `self.find_bar.focus = FindFocus::Query`, but never clear `self.find_bar.query_cursor` or `self.find_bar.replacement_cursor`. Subsequent typing inserts at the stale mid-string position instead of the end.

3. **`crates/scriptui-tui/src/find_bar.rs:34-49`, `crates/scriptui-tui/src/modals.rs:244-258`, `crates/scriptui-tui/src/palette.rs:203-217`** — **`visible_input_slice` counts Unicode scalar values instead of display width, clipping wide/CJK characters and hiding the cursor/tail** (`new defect`; `test defect` in `find_bar.rs:902-915`, `modals.rs:741-752`, `palette.rs:816-826`)
   - **Trigger:** Enter CJK or other double-width characters whose display width exceeds the available column width (e.g. 14 CJK chars = 28 display cells in an 18-column File Prompt or 16-column Command Palette, or 12+ CJK chars in the Find bar).
   - **Effect:** `visible_input_slice` slices by `chars().count()` rather than terminal column width (unlike `chrome.rs::truncate_to_width`). When wide chars fill `max_chars` slots, the slice takes up to `2 * max_chars` columns; Ratatui clips the right side, hiding the tail and active cursor position, and in `find_bar.rs` pushing the match counter and toggle badges off the right edge. The corresponding CJK unit tests only verify no-panic without asserting visibility of the tail/cursor.

4. **`crates/scriptui-tui/src/find_bar.rs:124-164`, `crates/scriptui-tui/src/modals.rs:293-301`, `crates/scriptui-tui/src/palette.rs:276-288`** — **No visual cursor indicator is rendered in Find/Replace, Command Palette, or File Prompt inputs** (`new defect`)
   - **Trigger:** Open Find/Replace, Command Palette, or File Prompt, type text, and move the cursor mid-string with `Left`/`Right`/`Home`.
   - **Effect:** All three renderers draw the visible input slice as a single uniformly styled `Span` and never position the terminal cursor or highlight the cursor cell, leaving the user with no visual indication of the insertion point while editing mid-string.

### Traced and clean
- `crates/scriptui-core/src/editor.rs`: `handle_select_all_occurrences` and `extract_word_at_caret` handle collapsed caret inside/at-end of word, non-empty primary selection, whitespace no-op, and UTF-8 char offsets cleanly.
- `crates/scriptui-tui/src/chrome.rs`: `compute_visible_tab_window`, `indicator_flags`, `truncate_to_width`, and `render_tab_bar` compute display-width-aware tab windows, non-overlapping hitboxes, and ultra-narrow (`0..=3`) fallbacks without panic.
- `crates/scriptui-tui/tests/tui_integration.rs`: Regex toggle, 20x8 narrow viewport overlay assertions, and `de_DE` CLI locale override all strengthen existing coverage without loosening prior assertions.
- `CHANGELOG.md`: Standard Keep a Changelog reference links; no sensitive data in any diff.
- Verification gates: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` all pass.

### Not checked
- Interactive rendering and input/paste behavior in a live terminal emulator (real TTY resize and mouse hit-testing).
- Unchanged modules outside the traced state writers (`app.rs`, `search.rs`).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step-by-step contract check
- **STEP 22A (`chrome.rs`, `TASK-0106`, advances `BUG-0033`):** All `Contract & Behavior`, `Must still work`, and test requirements met.
- **STEP 22B (`editor.rs`, `TASK-0107`, advances `BUG-0033`):** All `Contract & Behavior`, `Must still work`, and test requirements met.
- **STEP 22C (`editor.rs`, `modals.rs`, `palette.rs`, `TASK-0108`, advances `BUG-0033`):** All stated contract items met; `ALLOWED_FILES` omitted `app.rs` (paste path) and specified char-count slicing without visual cursor rendering.
- **STEP 22D (`find_bar.rs`, `TASK-0109`, advances `BUG-0033`):** All stated contract items met; `ALLOWED_FILES` omitted `app.rs` (`sync_find_bar_state`, `OpenFind`/`OpenReplace`, paste path) and did not specify display-width slicing or visual cursor rendering.
- **STEP 22E (`tui_integration.rs`, `TASK-0110`, advances `TASK-0057`, `TASK-0058`, `TASK-0059`):** All three assertion strengthenings met with zero weakened assertions.
- **STEP 22F (`CHANGELOG.md`, `TASK-0111`, advances `TASK-0049`):** Both Keep a Changelog reference links added cleanly.
- **Deferrals / Amendments:** None (6/6 steps landed cleanly).
- **Unrequested changes / validator misses:** None beyond the plan-scoped omissions below.

### Finding origins & tracker items
| # | Origin | Severity | Filed ID | Summary |
| :---: | :--- | :---: | :--- | :--- |
| 1 | `plan` | medium | `BUG-0052` | `app.rs::handle_paste_event` appends instead of inserting at overlay cursor |
| 2 | `plan` | medium | `BUG-0053` | `app.rs` does not reset `FindBarState` cursors on pass-through overlay/buffer switches |
| 3 | `plan` | low | `BUG-0054` | `visible_input_slice` slices by scalar chars instead of display width (clips CJK/wide text) |
| 4 | `plan` | low | `BUG-0055` | No visual cursor indicator rendered in Find/Replace, Command Palette, or File Prompt |

### `Advances:` items ready to close (pending user `approved`)
- `BUG-0033`, `TASK-0049`, `TASK-0057`, `TASK-0058`, `TASK-0059`

## Handoff
- **Verdict:** PASS WITH FOLLOW-UPS (6/6 steps landed, 0 regressions, 0 deferrals; 4 plan-origin overlay defects filed).
- **Medium:** `BUG-0052` (bracketed paste ignores overlay cursor in `app.rs`), `BUG-0053` (`FindBarState` cursors not reset on pass-through overlay/buffer transitions in `app.rs`).
- **Low:** `BUG-0054` (`visible_input_slice` uses char count instead of display width in `find_bar.rs`/`modals.rs`/`palette.rs`), `BUG-0055` (no visual cursor indicator in overlay inputs).
- **Deferred steps to re-split:** None.
- **Ready to close on approval:** `BUG-0033`, `TASK-0049`, `TASK-0057`, `TASK-0058`, `TASK-0059`.
- **User decisions:** Decide whether to fix `BUG-0052`–`BUG-0055` in Phase 23 before release or defer low-severity polish (`BUG-0054`/`BUG-0055`) post-`v0.1.0`.
