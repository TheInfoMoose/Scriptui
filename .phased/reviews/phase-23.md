# Phase 23 review

Range: `5daaee649ee019b71d45789de67db878ea1ab703..c755f5e41007357b18362a027795178110dfad6f` (`5daaee6..c755f5e`)

## Independent pass

### Findings

1. **`crates/scriptui-tui/src/modals.rs:250-325` and `crates/scriptui-tui/src/find_bar.rs:36-138` (also affects `crates/scriptui-tui/src/palette.rs:265`)** — `new defect`
   - **Trigger:** Rendering an overlay text field (File Prompt, Command Palette, Find, or Replace) containing combining marks (e.g., NFD `"e\u{0301}x"`) or VS16/multi-codepoint emoji clusters (e.g., `"❤️"` = `'\u{2764}'` + `'\u{FE0F}'`):
     1. Cursor on a base character before a combining mark (`cursor = Some(0)` in `"e\u{0301}x"`), or on the combining mark itself (`cursor = Some(1)`).
     2. Left-scroll truncation where `used` has reached `text_budget`/`max_cols` right after a combining mark (e.g., `"a\u{0301}b"` with `max_cols = 2`, `cursor = None`).
     3. Long input containing VS16-widened emoji sequences whose joined `UnicodeWidthStr::width` (`2` in `unicode-width 0.2.0`) exceeds the sum of per-`char` widths (`1 + 0 = 1`).
   - **Effect:**
     1. Splitting spans at scalar `char` index separates `'\u{0301}'` into its own `Span` (`Span::styled("\u{0301}", cursor_style)` or leading `"\u{0301}x"`). Ratatui renders each `Span` independently and skips zero-width graphemes, so the combining accent disappears when the cursor is on `'e'`, and both the accent and the entire cursor highlight disappear (zero cells with `cursor_bg`) when the cursor is on `'\u{0301}'`.
     2. Because `widths[start - 1] == 0`, `used.saturating_add(0) > budget` is false, so the backward loops (`modals.rs:270-277`, `modals.rs:296-303`; `find_bar.rs:61-68`, `find_bar.rs:82-89`, `find_bar.rs:105-112`) include the combining mark and then stop before its base character, slicing an orphaned leading combining mark (`"\u{0301}b"`).
     3. Per-`char` width accounting undercounts VS16-widened sequences by 1 column each compared to Ratatui's joined `Span` rendering, allowing the input to exceed `max_cols` and clip modal right borders (`modals.rs`, `palette.rs`) or right-hand badges (`find_bar.rs`).

### What was traced
- Read full diffs of all 4 changed code files: `crates/scriptui-tui/src/app.rs`, `crates/scriptui-tui/src/find_bar.rs`, `crates/scriptui-tui/src/modals.rs`, `crates/scriptui-tui/src/palette.rs`.
- Traced `insert_at_overlay_cursor` and `handle_paste_event` (`app.rs:48-69, 471-543`) across all overlay modes, `None`/`Some(0)`/`Some(mid)`/`Some(out_of_bounds)` cursors, multi-byte UTF-8, CRLF flattening, and empty pastes.
- Traced every writer and reset path of `FindBarState` (`focus`, `query_cursor`, `replacement_cursor`) across `handle_find_bar_key`, pass-through actions (`is_find_bar_passthrough_action`), `handle_key_event`, `handle_mouse_event`, `sync_find_bar_state`, and `handle_palette_key`.
- Traced `visible_input_spans` column budgets and UI layouts below 80 columns down to `(0, 0)` across `render_find_bar` (both rows, `width = 1..80`, badge preservation threshold `width >= 55` for `0/0` and `>= 57` for Replace), `render_file_prompt`, and `render_command_palette`.
- Verified `sanitize_control_chars` (`chrome.rs:10-23`) is strictly 1-to-1 on `char`s, keeping char-index cursors aligned with sanitized text, and verified both `ratatui 0.29.0` and `scriptui-core` resolve `unicode-width 0.2.0` in `Cargo.lock`.
- Checked all 4 new unit tests for assertion strength and verified no existing tests or assertions were weakened or deleted.
- Checked all changed files for sensitive data (none found).
- Ran `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` (all passed: 91 `scriptui-core`, 55 `scriptui-tui` unit, 14 integration tests).

### What was not checked
- Live interactive terminal rendering (tested via Ratatui `TestBackend` unit/integration tests only).
- Runtime behavior with grapheme-level combining marks or VS16 emoji in `TestBackend` (traced statically from `visible_input_spans`, `unicode-width 0.2.0`, and Ratatui's `Span` rendering).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step-by-step verification
- **STEP 23A (`TASK-0112`, `35bce17`, `app.rs`):** All `Contract & Behavior`, `Must still work`, and `Tests` requirements met. Scope strictly locked to `crates/scriptui-tui/src/app.rs`. Advances `BUG-0052` and `BUG-0053` completely.
- **STEP 23B (`TASK-0113`, `00358e2`, `modals.rs`, `palette.rs`):** All `Contract & Behavior`, `Must still work`, and `Tests` requirements met for single-codepoint ASCII and double-width CJK inputs. Scope strictly locked to `modals.rs` and `palette.rs`. Advances `BUG-0054` and `BUG-0055`.
- **STEP 23C (`TASK-0114`, `eff4cc2`, `find_bar.rs`):** All `Contract & Behavior`, `Must still work`, and `Tests` requirements met for single-codepoint ASCII and double-width CJK inputs. Scope strictly locked to `find_bar.rs`. Note: `visible_input_spans` was duplicated in `find_bar.rs` (adding `focused: bool`) because STEP 23C's `ALLOWED_FILES` excluded `modals.rs`. Advances `BUG-0054` and `BUG-0055`.
- **Deferrals / Amendments / Deviations:** None. All 3 steps passed validator confirmation on round 1 (`StepPassed`) with zero unrequested changes.

### Finding origins & tracker mapping
| # | Location | Class | Origin | Neb item |
| :--- | :--- | :--- | :--- | :--- |
| 1 | `modals.rs:250-325`, `find_bar.rs:36-138`, `palette.rs:265` | `new defect` | `plan` | `BUG-0056` (`low`, `pending`) |

- Origin note for #1: STEP 23B (`STEPPED_IMPLEMENTATION_PLAN.md:3306,3315`) and STEP 23C (`:3371,3380`) specified per-scalar-`char` width measurement and single-`char` cursor span splitting rather than grapheme-cluster windowing/styling. Not withdrawn; filed as `BUG-0056`.

### `Advances:` items ready to close (pending user approval)
- `BUG-0052` — Bracketed paste now inserts at the active overlay cursor and advances it across Find, Replace, Command Palette, and File Prompt (`app.rs`).
- `BUG-0053` — `FindBarState` resets both `query_cursor` and `replacement_cursor` alongside `focus` on pass-through overlay and buffer transitions (`app.rs`).
- `BUG-0054` — Overlay input scrolling now measures terminal display columns instead of scalar `char` counts across File Prompt, Command Palette, and Find/Replace (`modals.rs`, `palette.rs`, `find_bar.rs`).
- `BUG-0055` — Theme-colored cursor cell highlighting is rendered across File Prompt, Command Palette, and the focused Find/Replace field (`modals.rs`, `palette.rs`, `find_bar.rs`).

## Handoff

- **Verdict:** PASS WITH MINOR FINDINGS (all 3 steps met contracts; 0 regressions; 1 low-severity grapheme-cluster follow-up filed).
- **Close on approval:** `BUG-0052`, `BUG-0053`, `BUG-0054`, `BUG-0055`.
- **New pending items (by priority):**
  - Low: `BUG-0056` — Overlay `visible_input_spans` splits combining marks and undercounts VS16 emoji clusters (`modals.rs`, `palette.rs`, `find_bar.rs`); good opportunity to unify the duplicated `visible_input_spans` helper at the same time.
- **Deferred steps to re-split:** None.
- **Decisions for user:**
  - Confirm closing `BUG-0052`, `BUG-0053`, `BUG-0054`, and `BUG-0055`.
  - Decide whether to schedule `BUG-0056` or remaining pending items (`TASK-0063`, `TASK-0064`, `BUG-0020`–`BUG-0025` triage) in the next phase, or proceed to release-cut prep.
