# Phase 27 review

Range: `e70b70d41b43a8a823d47274393d8ba65fb60cb3..9c5845d85b33c44134a3fc06283f5061e9f3802f`

## Independent pass

Traced all changed Rust files (`crates/scriptui-core/src/layout.rs`, `crates/scriptui-core/src/lib.rs`, `crates/scriptui-tui/src/viewport.rs`, `crates/scriptui-tui/src/chrome.rs`) against launch commit `e70b70d41b43a8a823d47274393d8ba65fb60cb3`, checked callers across `scriptui-core` and `scriptui-tui` (`mouse.rs`, `highlight.rs`, `editor.rs`, `buffer.rs`, `chrome.rs`, `preview.rs`), verified `unicode-width` 0.2.0 grapheme widths (VS16, flags, ZWJ, keycaps, combining marks, control chars), and ran `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` (all green). No regressions, no new runtime defects, and no sensitive data found in the diff.

### Findings

1. **`crates/scriptui-tui/src/viewport.rs:830` (and `crates/scriptui-core/src/layout.rs:529-538,582`) — `test defect`**
   - **Trigger:** `viewport_renders_and_wraps_vs16_emoji_flags_and_zwj_graphemes` computes `let z_x = grapheme_display_width("\u{1F469}\u{200D}\u{1F4BB}", 0, 4) as u16;` and asserts `zwj_buf[(z_x, 0)].symbol() == "Z"`. Meanwhile `layout.rs` never asserts `grapheme_display_width("\u{1F469}\u{200D}\u{1F4BB}", 0, 4) == 2` and only wraps the ZWJ sequence at `viewport_width = 1` (where any width > 1 wraps identically).
   - **Effect:** Tautological test assertion for ZWJ display width: if `grapheme_display_width` regressed on ZWJ clusters to return `4` instead of `2`, both `render_editor_viewport` and `z_x` would agree on column `4` and all tests in `layout.rs` and `viewport.rs` would still pass.

2. **`crates/scriptui-tui/src/viewport.rs:868-893` — `test defect`**
   - **Trigger:** The horizontal-scroll straddle test (`scroll_col = 0` and `scroll_col = 1` on unstyled `"\u{1F1FA}\u{1F1F8}\u{2764}\u{FE0F}"` at width `3`) asserts only `buf0[(2, 0)].symbol() == " "` and `buf1[(0, 0)].symbol() == " "` without any non-default foreground/background style (e.g., selection or heading).
   - **Effect:** Because `render_editor_viewport` (`viewport.rs:209-216`) already clears the entire area to `" "` with `base_style` before drawing text, deleting the newly added left-edge straddle branch (`viewport.rs:411-419`) still leaves `buf1[(0, 0)]` as `" "` and `buf1[(1, 0)]` as `"\u{2764}\u{FE0F}"` — the test passes even if that branch is removed or broken.

3. **`crates/scriptui-tui/src/viewport.rs:53-58` (called from `viewport.rs:146-153`) — `old bug`**
   - **Trigger:** `soft_wrap = false`, `follow_cursor = true`, and cursor rests on a width-2 grapheme (CJK, VS16 emoji, flag, or ZWJ) starting at the last visible column (`cursor_visual_col == scroll_col + visible_width - 1`, e.g., `"ab\u{2764}\u{FE0F}"` at `visible_width = 3`, cursor at `col = 2`).
   - **Effect:** `ensure_cursor_visible` only checks `cursor_visual_col >= scroll_col + width` without adding the grapheme's display width, so `scroll_col` does not advance; the renderer then hits the right-edge straddle branch (`viewport.rs:398-410`) and replaces the grapheme under the cursor with a highlighted blank `" "` cell. (Pre-existing before Phase 27 for wide CJK chars; now also affects multi-scalar wide graphemes.)

### Not checked
- Interactive live terminal rendering (real terminal emulator glyph width/cursor rendering across kitty/alacritty/wezterm/xterm); verification relied on `ratatui::backend::TestBackend` and `unicode-width` 0.2.0.
- `CHANGELOG.md` (deferred to post-seal contract pass).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step-by-step audit
- **STEP 27A (`TASK-0125`, `dadfa8a`, Advances `BUG-0062`):** Met all `Contract & Behavior`, `Must still work`, `Tests`, and `POST_GATE` requirements in `crates/scriptui-core/src/layout.rs` and `crates/scriptui-core/src/lib.rs`. No unrequested changes.
- **STEP 27B (`TASK-0126`, `a700920`, Advances `BUG-0062`):** Met all `Contract & Behavior`, `Must still work`, `Tests`, and `POST_GATE` requirements in `crates/scriptui-tui/src/viewport.rs`. No unrequested changes.
- **STEP 27C (`TASK-0127`, `8d05683`, Advances `BUG-0063`):** **Deferred (`orrery: scope review needed`).** Production code in `.git/phased/deferred/27C.patch` (`split_word_pieces` via `grapheme_indices(true)` + `all(char::is_whitespace)`) was sound, but `STEPPED_IMPLEMENTATION_PLAN.md:4140-4141` specified end-to-end `build_preview` assertions at widths `5` and `6`, which contradict `crates/scriptui-core/src/preview.rs:56` (`let effective_width = width.max(20);`). Implementer properly filed `TASK-0130` (`high`, scope-lapse) and halted; `crates/scriptui-core/src/preview.rs` was restored. `BUG-0063` remains unfixed.
- **STEP 27D (`TASK-0128`, `a3458c3`, Advances `TASK-0124`):** Met all `Contract & Behavior`, `Must still work`, `Tests`, and `POST_GATE` requirements in `crates/scriptui-tui/src/chrome.rs`. Test-only change; no production changes.
- **STEP 27E (`TASK-0129`, `66974d2`):** Met all `Contract & Behavior`, `Must still work`, and `POST_GATE` requirements in `CHANGELOG.md` (`## [0.1.0] - 2026-12-02` and grapheme-cluster wording). Note: GFM preview grapheme wrapping/table truncation landed in Phase 26B, so `CHANGELOG.md` remains truthful despite STEP 27C's deferral of the `BUG-0063` whitespace+combining-mark edge case.
- **Amendments:** None.

### Origin mapping for Independent pass findings
- **Finding #1 (`viewport.rs:830` / `layout.rs:529-538,582` ZWJ width tautology):** Origin `plan` — `STEPPED_IMPLEMENTATION_PLAN.md:4073` explicitly prescribed `z_x = grapheme_display_width("\u{1F469}\u{200D}\u{1F4BB}", 0, 4) as u16` and line 3996 omitted a literal ZWJ width assertion. Retained (not withdrawn).
- **Finding #2 (`viewport.rs:868-893` unstyled horizontal-scroll straddle test):** Origin `plan` — `STEPPED_IMPLEMENTATION_PLAN.md:4078-4080` explicitly specified unstyled text and `.symbol() == " "` assertions only. Retained (not withdrawn).
- **Finding #3 (`viewport.rs:53-58` `ensure_cursor_visible` ignores wide grapheme width at right edge):** Origin `pre-existing` — `ensure_cursor_visible` was untouched in Phase 27.

### `Advances:` items status
- `BUG-0062` (pending): **Propose close** — satisfied by STEP 27A + STEP 27B.
- `TASK-0124` (pending): **Propose close** — satisfied by STEP 27D.
- `BUG-0063` (pending): **Keep open** — STEP 27C (`TASK-0127`) deferred; `TASK-0130` filed for spec clamp conflict.

## Finding Triage Cards (Pre-filing — Pending Operator Approval)

### Card 1: Deferred STEP 27C (`BUG-0063` / `TASK-0127` / `TASK-0130`)
- **Class:** `contract gap`
- **Origin:** `plan`
- **Location:** `scriptui_core` — `crates/scriptui-core/src/preview.rs:56,1175-1193`
- **Impact:** Concrete runtime impact — Markdown preview `split_word_pieces` still splits whitespace+combining-mark clusters (`" \u{0301}"`), allowing orphaned leading combining marks when wrapping paragraphs (`BUG-0063` remains unfixed).
- **Fix sketch:** Re-stage STEP 27C using `.git/phased/deferred/27C.patch`'s `split_word_pieces` fix (`grapheme_indices(true)` + `all(char::is_whitespace)`) and update the two `build_preview` end-to-end test assertions to use `width = 20` with a ~18–20 column prefix so wrapping triggers under `width.max(20)`. Blast radius: 1 file (`crates/scriptui-core/src/preview.rs`).
- **Recommended disposition:** **Already tracked (`BUG-0063`, `TASK-0127`, `TASK-0130` — no new `neb` item needed)**; recommend `[next-phase]` if closing `BUG-0063` before `v0.1.0` (or route `BUG-0063` / `TASK-0127` / `TASK-0130` to `[backlog]` if cutting `v0.1.0` immediately).

### Card 2: `ensure_cursor_visible` ignores wide grapheme width at right viewport edge
- **Class:** `old bug`
- **Origin:** `pre-existing`
- **Location:** `scriptui_tui` — `crates/scriptui-tui/src/viewport.rs:53-58,146-153`
- **Impact:** Concrete runtime impact (low-severity edge case) — in `NOWRAP` mode with `follow_cursor = true`, placing the cursor on a 2-cell grapheme at the rightmost visible column (`scroll_col + visible_width - 1`) does not scroll right, so the renderer blanks the grapheme under the cursor as `" "`.
- **Fix sketch:** Account for `cursor_w` (clamped to viewport width) when computing horizontal scroll bounds in `ensure_cursor_visible` and add a `NOWRAP` wide-cursor edge test. Blast radius: 1 file (`crates/scriptui-tui/src/viewport.rs`).
- **Recommended disposition:** `[backlog]` — pre-existing low-severity `NOWRAP` edge case; not a Phase 27 regression and should not delay `v0.1.0`.

### Card 3: Tautological ZWJ display-width assertion in viewport/layout tests
- **Class:** `test defect`
- **Origin:** `plan`
- **Location:** `scriptui_tui` + `scriptui_core` — `crates/scriptui-tui/src/viewport.rs:830`, `crates/scriptui-core/src/layout.rs:529-538`
- **Impact:** `synthetic/test-only` — runtime width of `"\u{1F469}\u{200D}\u{1F4BB}"` is verified as `2` under `unicode-width 0.2.0`, but tests compute `z_x` from `grapheme_display_width` and would pass if ZWJ width regressed to `4`.
- **Fix sketch:** Assert `grapheme_display_width("\u{1F469}\u{200D}\u{1F4BB}", 0, 4) == 2` in `layout.rs` and assert literal column `2` in `viewport.rs:830`. Blast radius: 2 test-only edits (`layout.rs`, `viewport.rs`).
- **Recommended disposition:** `[backlog]` (or `[drop]`) — `synthetic/test-only`, zero runtime impact.

### Card 4: Horizontal-scroll straddle test uses unstyled text
- **Class:** `test defect`
- **Origin:** `plan`
- **Location:** `scriptui_tui` — `crates/scriptui-tui/src/viewport.rs:868-893`
- **Impact:** `synthetic/test-only` — production straddle branches (`viewport.rs:398-419`) are correct, but subtest #4 uses unstyled text and asserts only `.symbol() == " "`, so deleting the new left-edge straddle branch (`viewport.rs:411-419`) still passes against the viewport background clear.
- **Fix sketch:** Apply a non-default background (e.g., selection over the straddling grapheme) in subtest #4 and assert `buf1[(0, 0)].bg` and `buf0[(2, 0)].bg` match the grapheme's style. Blast radius: 1 test-only edit (`crates/scriptui-tui/src/viewport.rs`).
- **Recommended disposition:** `[backlog]` (or `[drop]`) — `synthetic/test-only`, zero runtime impact.

## Handoff

- **Verdict:** PASS WITH DEFERRAL (STEP 27A, 27B, 27D, 27E passed cleanly; 0 regressions; STEP 27C deferred).
- **Closed `Advances:` items:** `BUG-0062` (STEP 27A+27B), `TASK-0124` (STEP 27D).
- **Next-phase (`pre_production` — already tracked, no duplicates filed):**
  - `BUG-0063` (low), `TASK-0127` (deferred STEP 27C), `TASK-0130` (high, scope-lapse): re-stage STEP 27C in Phase 28 reusing `.git/phased/deferred/27C.patch`'s `split_word_pieces` change (`crates/scriptui-core/src/preview.rs`), updating the two `build_preview` end-to-end test assertions to wrap at `width = 20` (respecting `preview.rs:56` `width.max(20)` clamp).
- **Backlog (`backlog/inbox`, `pending`):**
  - `BUG-0064` (low): `ensure_cursor_visible` (`crates/scriptui-tui/src/viewport.rs:53-58`) ignores wide grapheme width at the right viewport edge in `NOWRAP` mode.
  - `TASK-0131` (low, test-only): replace tautological ZWJ `z_x` calculation in `viewport.rs:830` and add literal width-2 check in `layout.rs:529-538`.
  - `TASK-0132` (low, test-only): assert styled straddle cell background in `viewport.rs:868-893` so deleting `viewport.rs:411-419` cannot pass.
- **Decisions for Phase 28 / release cut:**
  - Confirm whether to re-stamp `CHANGELOG.md` `[0.1.0]` date to the actual tag date (`2026-12-03`+) alongside the 1-step Phase 28 fix for `BUG-0063` before tagging `v0.1.0`.
