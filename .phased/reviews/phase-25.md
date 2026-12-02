# Phase 25 review

Range: `c329755c27381f9a71a627d4f4a55f9c172ef2e9..fb513ac42e3f93e0cfc8f063085bfcf958a5fa69`

## Independent pass

Changed code/config files inspected in full:
- `.github/workflows/release.yml` (`softprops/action-gh-release@v2` -> `@v3`)
- `crates/scriptui-tui/src/chrome.rs` (`truncate_to_width` rewritten to iterate `Span::raw(text).styled_graphemes(Style::default())` with `max_width == 0` guard; unit test `tab_bar_truncates_vs16_emoji_and_combining_marks_by_grapheme_width` added)

Traced:
- `truncate_to_width` and `render_tab_bar` across ASCII, CJK, VS16 emoji (`\u{2764}\u{FE0F}`), NFD combining marks (`e\u{0301}`), ZWJ/flag graphemes, `max_width` 0/1/odd/even, narrow widths 0/1/2/3, non-zero `area.x`, left/right overflow indicators (`‹` / `›`), and `TabHitbox` bounds. No regressions or new defects in `truncate_to_width` or `render_tab_bar`.
- `.github/workflows/release.yml` YAML validity, workflow triggers/permissions, and `softprops/action-gh-release@v3` compatibility (`generate_release_notes`, `files`, Node 24 runtime). No regressions found.
- Workspace gates: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` all exited 0 (91 core + 59 tui + 14 integration tests passed).
- Sensitive data scan on changed files: clean.

### Findings

1. **`crates/scriptui-tui/src/chrome.rs:686-693, 745-768` (`test defect`)**
   - **Trigger:** Running `tab_bar_truncates_vs16_emoji_and_combining_marks_by_grapheme_width` with `if max_width == 0` removed from `truncate_to_width` (line 48) or with the prior `for ch in text.chars()` implementation on the NFD combining-mark cases.
   - **Effect:** Line 686 tests `max_width == 0` on `"\u{2764}\u{FE0F}a"` (first grapheme width 2 > 0), so the loop breaks even without the `max_width == 0` early return — only a leading zero-width grapheme (e.g., `"\u{0301}a"`) exercises line 48. Likewise, the NFD combining-mark checks (`truncate_to_width("e\u{0301}e\u{0301}x", 2)` and `nfd_state` at width 10) also passed under the old char-by-char loop because `\u{0301}` has width 0 (`width + 0 <= max_width`); multi-char graphemes whose trailing code points have non-zero individual width (e.g., regional indicator flags `🇺🇸` or ZWJ emoji `👨‍👩‍👧‍👦`) are not tested. (The VS16 emoji cases in sections 1, 2, and 4 do genuinely fail on the old code.)

2. **`crates/scriptui-tui/src/chrome.rs:364-401` (`old bug`)**
   - **Trigger:** Rendering `render_status_bar` when the active buffer filename, status message, locale, or theme name contains wide characters (CJK/emoji such as `日本語` or `🔥`) or NFD combining marks (`e\u{0301}`), especially when the bar fills or truncates.
   - **Effect:** `render_status_bar` computes `right_len`, `left_full_len`, and `left_used` via `.chars().count()` and truncates via `.chars().take(...)` rather than grapheme display width. Wide chars undercount columns (over-padding and clipping right-side telemetry off-screen), and `.chars().take(...)` can split combining marks or VS16 emoji sequences at the truncation boundary.

3. **`crates/scriptui-core/src/preview.rs:1146-1157, 1229-1236` (`old bug`)**
   - **Trigger:** Markdown preview hard-breaking an unbreakable token (`wrap_segments`) or truncating a narrow table cell (`truncate_segments`) that contains VS16 emoji (`\u{2764}\u{FE0F}`) or multi-char wide graphemes (flags, ZWJ sequences).
   - **Effect:** Whole-segment measurement uses `UnicodeWidthStr::width` (width 2 for `❤️`), whereas the fallback char loops use `UnicodeWidthChar::width(ch)` (`1 + 0 = 1` for `❤️`), undercounting column width (overflowing table cells/misaligning borders) and allowing mid-grapheme splits.

4. **`crates/scriptui-tui/src/modals.rs:41-46, 174` (`old bug`)**
   - **Trigger:** Opening the spell popup or confirm modal when a misspelled word, suggestion, or modal title/body (e.g., filename in dirty-close confirm) contains wide CJK or emoji characters.
   - **Effect:** `desired_width` is computed with `.chars().count()` instead of display width, sizing the modal narrower than its rendered content.

### Not checked
- Live GitHub Actions execution of `.github/workflows/release.yml` on `ubuntu-latest` / `macos-15` or publishing a tag against GitHub's release API with `softprops/action-gh-release@v3`.
- Rendering on physical terminal emulators (tested only via `ratatui::backend::TestBackend`).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step verification
- **STEP 25A (`TASK-0118`, commit `eb5f058`, Advances: `BUG-0057`):**
  - **Contract & Behavior:** Met. Single-line upgrade of `softprops/action-gh-release@v2` -> `@v3` in `.github/workflows/release.yml:77`; `Publish GitHub Release`, `generate_release_notes: true`, `files`, triggers, permissions, matrix (`ubuntu-latest`, `macos-15`), `actions/checkout@v7`, `actions/upload-artifact@v7`, and `actions/download-artifact@v8` preserved unchanged.
  - **Must still work / POST_GATE:** Met. YAML structural gate and workspace fmt/clippy/tests all pass.
  - **Scope / deviations:** None.
- **STEP 25B (`TASK-0119`, commit `b8977a2`, Advances: `BUG-0058`):**
  - **Contract & Behavior:** Met. `truncate_to_width` returns `(String::new(), 0)` on `max_width == 0`, iterates `Span::raw(text).styled_graphemes(Style::default())`, measures `Span::raw(grapheme.symbol).width()`, and breaks before exceeding `max_width`. `render_tab_bar` preserves `›` at `area.right() - 1` and exact non-overlapping `TabHitbox` widths.
  - **Must still work / Tests / POST_GATE:** Met. All four planned sub-cases of `chrome::tests::tab_bar_truncates_vs16_emoji_and_combining_marks_by_grapheme_width` and all existing workspace tests pass.
  - **Scope / deviations:** None.

### Deferrals & Amendments
- **Deferrals:** None in Phase 25.
- **Amendments:** None in Phase 25.

### Independent finding origins & filed items
1. **`crates/scriptui-tui/src/chrome.rs:686-693, 745-768` (`test defect`)** — **Origin: `plan`** (STEP 25B `Tests` explicitly specified `"\u{2764}\u{FE0F}a"` at `max_width == 0` and the `e\u{0301}` cases; coder implemented the spec verbatim). Filed as **`TASK-0120`** (`pending`, `low`).
2. **`crates/scriptui-tui/src/chrome.rs:364-401` (`old bug`)** — **Origin: `pre-existing`** (outside STEP 25B scope). Filed as **`BUG-0059`** (`pending`, `low`).
3. **`crates/scriptui-core/src/preview.rs:1146-1157, 1229-1236` (`old bug`)** — **Origin: `pre-existing`** (outside Phase 25 scope). Filed as **`BUG-0060`** (`pending`, `low`).
4. **`crates/scriptui-tui/src/modals.rs:41-46, 174` (`old bug`)** — **Origin: `pre-existing`** (outside Phase 25 scope). Filed as **`BUG-0061`** (`pending`, `low`).

### `Advances:` items ready to close (pending user approval)
- **`BUG-0057`** (`pending`, `high`) — satisfied by STEP 25A (`eb5f058`).
- **`BUG-0058`** (`pending`, `low`) — satisfied by STEP 25B (`b8977a2`).

## Handoff

**Verdict:** PASS (both Phase 25 steps meet all contracts and gates; zero regressions or new code defects).

**Advances ready to close on approval:**
- `BUG-0057` (high) — fixed by STEP 25A (`eb5f058`), release publish upgraded to `softprops/action-gh-release@v3`.
- `BUG-0058` (low) — fixed by STEP 25B (`b8977a2`), tab bar `truncate_to_width` uses grapheme clusters.

**New pending items (all low, non-blocking for v0.1.0):**
- `TASK-0120` (low, origin `plan`): add leading zero-width `max_width==0` and multi-char non-zero-width grapheme checks to tab bar truncation test.
- `BUG-0059` (low, pre-existing): `render_status_bar` uses `.chars().count()`/`.chars().take()` instead of grapheme display width.
- `BUG-0060` (low, pre-existing): `preview.rs` `wrap_segments` hard-break and `truncate_segments` use `UnicodeWidthChar` instead of grapheme clusters.
- `BUG-0061` (low, pre-existing): `modals.rs` spell/confirm `desired_width` uses `.chars().count()` instead of display width.

**Deferred steps to re-split:** None.

**Decisions for user:**
- Confirm closing `BUG-0057` and `BUG-0058` (reply `approved`).
- Decide whether to cut `v0.1.0` tag now (after pushing `master` and confirming CI green) or fold `BUG-0059`–`BUG-0061` / `TASK-0120` into a follow-up phase.
