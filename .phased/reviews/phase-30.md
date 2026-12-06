# Phase 30 review

Range: `116c04528ae3c2b41dbc92a1f6221782923e1521..f1dcaa49c6cf010717abb391a84ecdcfe522b7ea`

## Independent pass

No defects found in the changed code files (`crates/scriptui-core/src/layout.rs`, `crates/scriptui-tui/src/viewport.rs`).

### What was traced
- **`crates/scriptui-tui/src/viewport.rs`:**
  - Verified `ensure_cursor_visible` preserves its exact signature and width-1 delegation to `ensure_cursor_visible_with_width`.
  - Traced `ensure_cursor_visible_with_width` horizontal scroll math across narrow (`1x1`, `3x2`), standard, and long-line (`5x2`) viewports, `cursor_width == 0`, `cursor_width > viewport_width` (wide graphemes and tabs), `soft_wrap == true` vs `false`, left/right edge transitions, and `usize::MAX` saturation. Clamping `effective_cursor_w = cursor_width.max(1).min(width)` guarantees `*scroll_col <= cursor_visual_col` and prevents left-edge overshoot while keeping full multi-cell graphemes visible whenever `viewport_width >= cursor_width`.
  - Traced `cursor_grapheme_width` against `render_editor_viewport` (both `follow_cursor` scroll computation and cursor overlay styling) for VS16 emoji, regional-indicator flags, ZWJ clusters, CJK wide chars, tabs, control characters, combining marks, mid-grapheme logical columns, and end-of-line positions.
  - Checked sibling scroll/viewport callers across `crates/` (`app.rs`, `mouse.rs`, `buffers.rs`, `modals.rs`, `lib.rs`); `render_editor_viewport` is the sole caller updating editor `scroll_col`.
  - Audited modified and added tests in `viewport.rs`: verified the ZWJ test no longer computes its own expected column tautologically (now asserts literal column `2`), verified left/right straddle space styling uses a real selection spanning `[0, 4)` with `selection_bg != base_bg` and off-screen cursor head so the assertion cannot pass on unstyled background cells, and verified the new `nowrap_wide_cursor_at_right_edge_scrolls_to_keep_full_grapheme_visible` test exercises the real `render_editor_viewport` path for VS16, CJK, ZWJ, `1x1`, and long-line flag cases without loosening any prior assertions.
- **`crates/scriptui-core/src/layout.rs`:**
  - Inspected `grapheme_display_width`, `line_graphemes`, `logical_col_to_display_col`, `display_col_to_logical_col`, and `compute_wrapped_layout` (backed by `unicode-width 0.2.0`).
  - Audited the added literal `2` assertion in `grapheme_layout_wraps_and_maps_vs16_flags_zwj_and_combining_marks` and the new `zwj_grapheme_has_literal_width_two_in_layout` test; all expected widths, wrap ranges, and cell mappings use literal values.
- **Verification & hygiene:**
  - Ran `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` (all green: 95 `scriptui-core` unit tests, 63 `scriptui-tui` unit tests, 14 `tui_integration` tests).
  - Checked changed code for sensitive data; none found.

### What was not checked
- Documentation changes (`README.md`, `CHANGELOG.md`) were deferred to the post-seal pass per blind-review rules.
- Live terminal emulator rendering (e.g., Kitty/Alacritty/WezTerm/xterm glyph width agreement on ZWJ sequences) was not executed; verification relied on `TestBackend` and `unicode-width 0.2.0`.

<!-- SEALED: Independent pass locked -->

## Contract pass

All three automated Phase 30 steps (`STEP 30A`, `STEP 30B`, `STEP 30C`) completed on round 1 with zero deferrals, zero amendments, zero scope violations, and zero unmet contract items.

### Step-by-step audit
- **STEP 30A (`a3a32ddc`, `TASK-0136`, component `scriptui_core`, Advances `TASK-0131`):**
  - Strictly test-only diff inside `crates/scriptui-core/src/layout.rs`.
  - Meets every `Contract & Behavior` clause: added literal `2` assertion for `"\u{1F469}\u{200D}\u{1F4BB}"` in `grapheme_layout_wraps_and_maps_vs16_flags_zwj_and_combining_marks` (`layout.rs:531-534`) and added `zwj_grapheme_has_literal_width_two_in_layout` (`layout.rs:648-701`) covering display width, line width `3`, soft-wrap at widths `3` and `2`, and bidirectional cell mapping with literal column `2`.
  - No production code or existing assertions modified.
- **STEP 30B (`79e800ae`, `TASK-0137`, component `scriptui_tui`, Advances `BUG-0064`, `TASK-0131`, `TASK-0132`):**
  - Strictly scoped to `crates/scriptui-tui/src/viewport.rs`.
  - Meets every `Contract & Behavior` clause:
    - `pub fn ensure_cursor_visible` retains its exact signature and delegates with `cursor_width = 1` to `pub fn ensure_cursor_visible_with_width` (`viewport.rs:28-85`), preserving vertical scroll/clamping and `soft_wrap = true` reset while clamping `effective_cursor_w = cursor_width.max(1).min(width)` in `NOWRAP` mode.
    - `render_editor_viewport` computes `cursor_w` via shared `cursor_grapheme_width` (`viewport.rs:87-107`) for both `follow_cursor = true` scrolling (`viewport.rs:192-208`) and cursor overlay styling (`viewport.rs:496-502`).
    - Replaced the tautological `z_x` assertion in `viewport_renders_and_wraps_vs16_emoji_flags_and_zwj_graphemes` with literal `(2, 0)` assertions (`viewport.rs:878-880`).
    - Added full-line `Selection::new(0, 4)` (`selection_bg != base_bg`) and verified `buf0[(2, 0)].bg == selection_bg` and `buf1[(0, 0)].bg == selection_bg` (`viewport.rs:916-951`).
    - Added `nowrap_wide_cursor_at_right_edge_scrolls_to_keep_full_grapheme_visible` (`viewport.rs:964-1048`) covering all 4 contracted scenarios (VS16/CJK/ZWJ at `3x2`, degenerate `1x1` width clamp, and long-line flag at `5x2`).
- **STEP 30C (`c5eeffe9`, `TASK-0138`, component `docs`, Advances `BUG-0065`):**
  - Strictly scoped to `README.md` (1 line) and `CHANGELOG.md` (1 line).
  - `README.md:29` accurately references `.tar.gz` tarballs, `.sha256` checksums, `x86_64-unknown-linux-gnu`, `aarch64-apple-darwin`, and `https://github.com/TheInfoMoose/Scriptui/releases` (verified against `.github/workflows/release.yml:18-82`), with `"not yet available"` removed.
  - `CHANGELOG.md:9` re-stamped to `## [0.1.0] - 2026-12-05`; all other headings, bullets, and comparison links preserved unchanged.
- **[USER] 30D (operator action):** Pending operator execution after this review closes the backlog items (no `v0.1.0` tag created yet).

### Independent findings origin assignment
- None (zero independent findings; zero contract gaps).

### Deferrals, amendments, and validator deviations
- Deferrals: none.
- Amendments: none.
- Validator deviations: none.

## Pre-filing Triage

### Finding Triage Cards
- None — zero new defects, regressions, test defects, or contract gaps to file.

### Proposed `Advances:` closures (pending operator approval)
- `BUG-0064` (`backlog/inbox`, pending, low) — fixed by `STEP 30B` (`79e800ae`).
- `BUG-0065` (`backlog/inbox`, pending, low) — fixed by `STEP 30C` (`c5eeffe9`).
- `TASK-0131` (`backlog/inbox`, pending, low) — fixed by `STEP 30A` (`a3a32ddc`) + `STEP 30B` (`79e800ae`).
- `TASK-0132` (`backlog/inbox`, pending, low) — fixed by `STEP 30B` (`79e800ae`).

## Handoff

- **Verdict:** PASS (`116c0452..f1dcaa49`; `STEP 30A`, `STEP 30B`, `STEP 30C` all green on round 1; `cargo fmt`, `clippy -D warnings`, and `172` workspace tests pass).
- **Filed (`next-phase`):** none.
- **Filed (`backlog`):** none.
- **Closed (`Advances:`):** `BUG-0064`, `BUG-0065`, `TASK-0131`, `TASK-0132` (zero remaining pending items in `backlog`).
- **Deferred steps to re-split:** none.
- **Decisions / next actions for operator:**
  - Execute `[USER] 30D` to ship `v0.1.0`: optional real-terminal checklist (`TASK-0064`, `docs/functional-verification-matrix.md`), push `master` and verify CI green, create/push annotated tag `git tag -a v0.1.0 -m "ScripTUI v0.1.0" && git push origin v0.1.0`, and verify `.tar.gz` + `.sha256` assets on GitHub Releases.
  - No follow-up fix phase is required before `v0.1.0`; if planning post-`v0.1.0` work, start a fresh `Neon High` session with `/phase-plan` (or `/project-plan`).
