# Phase 26 review

Range: `83af64326c61371779343f4734bf75bd7261d464..30f3ac77ab8a2dd4695f3fae93534b7e087882aa` (`83af643..30f3ac7`)

## Independent pass

### What was traced
- Read all changed code diffs in full: `Cargo.lock`, `crates/scriptui-core/Cargo.toml`, `crates/scriptui-core/src/preview.rs`, `crates/scriptui-tui/src/chrome.rs`, `crates/scriptui-tui/src/modals.rs`.
- Verified `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` (all green: 92 core unit tests, 61 TUI unit tests, 14 integration tests).
- Traced `wrap_segments`, `truncate_segments`, `split_word_pieces`, `segments_char_width`, and `render_table` in `crates/scriptui-core/src/preview.rs` (plus `crates/scriptui-tui/src/preview_pane.rs`) against narrow widths, zero-width budgets, VS16 emoji, regional indicator flags, ZWJ clusters, and combining marks.
- Traced `truncate_to_width`, `render_tab_bar`, and all three layout branches of `render_status_bar` in `crates/scriptui-tui/src/chrome.rs` across full-fit, left-truncation, right-truncation, and ultra-narrow widths (0..=3, 38, 40, 54, 56, 68).
- Traced `modal_desired_width`, `render_spell_quick_fix`, and `render_confirm_modal` in `crates/scriptui-tui/src/modals.rs` across wide CJK/emoji, NFD combining marks, narrow/zero-sized viewports, and border clamping.
- Grepped the workspace for width/char-counting siblings (`find_bar.rs`, `palette.rs`, `layout.rs`, `viewport.rs`) and checked diffs for sensitive data (none found).
- Confirmed no regressions in any changed code path relative to `<base>`.

### Findings

1. **`crates/scriptui-tui/src/chrome.rs:923-935`** — `test defect`
   - **Trigger:** Subtest #4 of `status_bar_measures_and_truncates_wide_and_grapheme_text` renders `render_status_bar` at widths `38` and `40` (hitting the `right_width > total_width` branch at `chrome.rs:403-408` where `right_width == 48`).
   - **Effect:** The assertions only check that split grapheme fragments (`\u{1F1FA}`, `\u{1F1F8}`, `\u{2764}`, `\u{FE0F}`) are absent; no positive content assertion checks that the truncated right text (e.g., `"Ln 1, Col 1 │ WRAP │ SPC 4 │ en_US │ "` at width 38 and the intact `"\u{1F1FA}\u{1F1F8}"` flag at width 40) was actually rendered. If the `right_width > total_width` branch emitted an empty bar, this test and the entire suite would still pass.

2. **`crates/scriptui-core/src/layout.rs:142-250` & `crates/scriptui-tui/src/viewport.rs:297-328`** — `old bug`
   - **Trigger:** Editor buffer lines containing multi-codepoint grapheme clusters whose display width differs from the sum of `UnicodeWidthChar::width(ch)` (e.g., VS16 emoji `\u{2764}\u{FE0F}`, regional indicator flags `\u{1F1FA}\u{1F1F8}`, or ZWJ sequences) under soft-wrap, cursor/mouse cell mapping, or viewport rendering.
   - **Effect:** Sibling of the preview/chrome fixes: `layout.rs` still measures and wraps per scalar `char` via `UnicodeWidthChar::width`, and `viewport.rs` iterates `styled_chars` per scalar `char`, so VS16 emoji are measured as 1 column instead of 2 and regional indicator flags / ZWJ clusters can be split across soft-wrap boundaries.

3. **`crates/scriptui-core/src/preview.rs:1175-1193`** — `old bug`
   - **Trigger:** Markdown paragraph text containing a whitespace character immediately followed by a combining mark (e.g., `" \u{0301}"`), which UAX #29 treats as one extended grapheme cluster.
   - **Effect:** `split_word_pieces` partitions on `char::is_whitespace` rather than grapheme cluster boundaries, splitting the base space from the combining mark; if this lands at line start (`current_width == 0`), `wrap_segments` drops the whitespace piece and emits an orphaned combining mark.

### What was not checked
- Live interactive terminal rendering across terminal emulators (e.g., kitty, Alacritty, GNOME Terminal, xterm) for emoji/flag width parity with `unicode-width 0.2.0`.
- Unmodified subsystems outside the width/grapheme sibling grep (undo/redo history, search/replace engine, file I/O, CLI argument parsing).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step compliance
- **STEP 26A (`TASK-0121`, `4dd4ee1`, Advances: `BUG-0059`, `TASK-0120`):** All `Contract & Behavior`, `Must still work`, scope lock (`crates/scriptui-tui/src/chrome.rs` only), and `Tests` items met. `BUG-0059` and `TASK-0120` are satisfied and ready to close after user approval.
- **STEP 26B (`TASK-0122`, `9a5fc52`, Advances: `BUG-0060`):** All `Contract & Behavior`, `Must still work`, `cargo deny check licenses bans sources`, scope lock (`Cargo.lock`, `crates/scriptui-core/Cargo.toml`, `crates/scriptui-core/src/preview.rs`), and `Tests` items met. `unicode-segmentation = "1"` resolved cleanly to the existing `1.13.3` lockfile entry. `BUG-0060` is satisfied and ready to close after user approval.
- **STEP 26C (`TASK-0123`, `7efbcf8`, Advances: `BUG-0061`):** All `Contract & Behavior`, `Must still work`, scope lock (`crates/scriptui-tui/src/modals.rs`), and `Tests` items met. Confirm modal widths remain `50` (`ConfirmQuit`) and `51` (`ConfirmCloseBuffer`). `BUG-0061` is satisfied and ready to close after user approval.

### Unrequested changes, validator deviations, deferrals, amendments
- None. All three steps ran in order with zero deferrals and zero amendments.

### Finding origins & filed items
1. **Finding 1 (`crates/scriptui-tui/src/chrome.rs:923-935`, `test defect`)** — **Origin: `plan`**. STEP 26A's test spec (subtest #4) only required negative assertions for widths `38` and `40`, which the coder followed verbatim. Filed as **`TASK-0124`** (`pending`, `low`, `inbox`).
2. **Finding 2 (`crates/scriptui-core/src/layout.rs:142-250` & `crates/scriptui-tui/src/viewport.rs:297-328`, `old bug`)** — **Origin: `pre-existing`**. Unmodified in Phase 26; sibling per-char `UnicodeWidthChar` measurement/wrapping in editor layout and viewport. Filed as **`BUG-0062`** (`pending`, `low`, `inbox`).
3. **Finding 3 (`crates/scriptui-core/src/preview.rs:1175-1193`, `old bug`)** — **Origin: `pre-existing`**. Unmodified `split_word_pieces` splits space + combining mark clusters. Filed as **`BUG-0063`** (`pending`, `low`, `inbox`).

## Handoff
- **Verdict:** PASS (zero regressions, zero new code defects; all Phase 26 contracts and gates met; 1 low test defect + 2 low pre-existing sibling/edge-case bugs filed).
- **Ready to close (`Advances:` — pending user `approved`):** `BUG-0059`, `BUG-0060`, `BUG-0061`, `TASK-0120`.
- **New pending items (by priority):**
  - Low: `TASK-0124` (positive assertions in status-bar narrow right-truncation test), `BUG-0062` (editor `layout.rs`/`viewport.rs` grapheme-cluster wrapping & width), `BUG-0063` (preview `split_word_pieces` space+combining-mark split).
- **Deferred steps to re-split:** None.
- **Decisions for user:**
  - Approve closing `BUG-0059`, `BUG-0060`, `BUG-0061`, and `TASK-0120`.
  - Decide whether to schedule a Phase 27 polish pass for `BUG-0062` / `TASK-0124` / `BUG-0063` or proceed to release / remaining open backlog (`TASK-0063`, `TASK-0064`).
