# Phase 28 review

Range: `7ae057a8861dc01ee784e80aee9354b2b0c4e073..35982686f24587f9ab69d12b0abcdb596f854ffc`

## Independent pass

Zero code defects found in the Phase 28 code diff (`crates/scriptui-core/src/preview.rs`).

### What was traced
- **Changed code files:** Read the full diff of `crates/scriptui-core/src/preview.rs` (`split_word_pieces` at lines 1175–1193 and unit/integration test `preview_keeps_whitespace_combining_mark_graphemes_intact` at lines 1689–1741).
- **Regressions vs. launch (`7ae057a8`):** Traced `split_word_pieces` on empty input, ASCII words, multi-character whitespace runs (`"  \t "`), CRLF (`"\r\n"`), control-char whitespace + combining marks (`"\t\u{0301}"`, split by UAX #29 GB4), and spacing whitespace + combining marks (`" \u{0301}"`, `"\u{00A0}\u{0301}"`, `"\u{3000}\u{0301}"`). Standard word/whitespace runs behave identically to launch; spacing-whitespace + combining-mark extended grapheme clusters are now preserved intact as non-whitespace graphemes.
- **State, callers, and siblings:**
  - Verified `wrap_segments` (`crates/scriptui-core/src/preview.rs:1117`) `piece.chars().all(char::is_whitespace)` is strictly equivalent to `split_word_pieces`'s per-grapheme `in_ws` classification.
  - Verified `trim_trailing_whitespace` (`crates/scriptui-core/src/preview.rs:1195–1207`) preserves trailing `" \u{0301}"` clusters because `str::trim_end()` stops at the non-whitespace combining mark.
  - Verified long-piece fallback in `wrap_segments` (`crates/scriptui-core/src/preview.rs:1147–1158`) and `truncate_segments` (`crates/scriptui-core/src/preview.rs:1230–1237`) already iterate `.graphemes(true)`.
  - Checked siblings across `crates/`: `crates/scriptui-core/src/layout.rs:280` compares full grapheme slices (`graphemes[i].2 == " " || graphemes[i].2 == "\t"`) and already keeps `" \u{0301}"` intact; `crates/scriptui-tui/src/preview_pane.rs:135` (`sanitize_control_chars`) leaves spaces and combining marks unchanged.
- **Layout (narrow/wide widths):** Verified narrow widths (`max_width = 1`, `build_preview` width `20` and clamping) including wide whitespace + combining mark clusters (`"\u{3000}\u{0301}"`) do not split or loop.
- **Tests:** Verified each assertion in `preview_keeps_whitespace_combining_mark_graphemes_intact` fails against `<base>` (`char_indices()`), exercises `split_word_pieces`, `wrap_segments`, and end-to-end `build_preview`, and leaves all prior assertions intact.
- **Sensitive data:** None found in the diff.
- **Static & test verification:** `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` all passed (`0` exit code).

### What was not checked
- `CHANGELOG.md` (excluded as documentation during the blind code pass; checked in the contract pass).
- Live terminal emulator rendering of `" \u{0301}"` outside `ratatui::backend::TestBackend`.

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step audit
- **STEP 28A (`TASK-0133`, commit `8f0d524`, close `7605231`):**
  - Scope lock respected (`crates/scriptui-core/src/preview.rs` only; `width.max(20)` clamp, public signatures, and `Cargo.{toml,lock}` untouched).
  - All `Contract & Behavior`, `Must still work`, `Tests`, and `POST_GATE` requirements met (`grapheme_indices(true)`, `chars().all(char::is_whitespace)`, contiguous slice coalescing, and `preview_keeps_whitespace_combining_mark_graphemes_intact` covering direct `split_word_pieces`, direct `wrap_segments`, and end-to-end `build_preview` at `width = 20`).
  - Matches `.rocket/components/scriptui_core.toml` boundary.
- **STEP 28B (`TASK-0134`, commit `097a8a2`, close `3598268`):**
  - Scope lock respected (`CHANGELOG.md` only; exact 1-line date re-stamp from `## [0.1.0] - 2026-12-02` to `## [0.1.0] - 2026-12-03`).
  - All `Contract & Behavior`, `Must still work`, and `POST_GATE` requirements met (Keep a Changelog headings, `grapheme-cluster` wording, and `[Unreleased]` / `[0.1.0]` comparison links intact).
  - Matches `.rocket/components/docs.toml` boundary.

### Deferrals, amendments & deviations
- **Deferrals:** None in Phase 28 (resolves prior Phase 27 deferral `.phased/deferred/27C.md`).
- **Amendments:** None.
- **Unrequested changes / validator gaps:** None.
- **Independent findings origin assignment:** None (zero findings in Independent pass).

### `Advances:` items proposed to close (pending approval)
- `BUG-0063` (`pre_production/inbox`, `pending`): Fixed and regression-tested in STEP 28A (`8f0d524`).
- `TASK-0127` (`pre_production/inbox`, `pending`, `source_ref = "STEP 27C"`): Superseded and completed by STEP 28A (`8f0d524`).
- `TASK-0130` (`pre_production/inbox`, `pending`): `build_preview` `width = 20` test adjustment completed in STEP 28A (`8f0d524`).

## Finding Triage Cards

No findings to file (0 independent findings, 0 contract gaps).

## Handoff

- **Verdict:** PASS (`7ae057a8..35982686`). STEP 28A (`TASK-0133`, `8f0d524`) and STEP 28B (`TASK-0134`, `097a8a2`) met all contracts, scope locks, and workspace verification gates (`cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`).
- **Filed (`next-phase`):** None.
- **Filed (`backlog`):** None.
- **Closed `Advances:` items:** `BUG-0063`, `TASK-0127`, `TASK-0130` (all closed at `8f0d524`); `.rocket/` synced via `rktb pull`.
- **Deferred steps to re-split:** None.
- **Decisions for the user:** Phase 28 resolves the last Phase 27 deferral and stamps `CHANGELOG.md` `[0.1.0]` to `2026-12-03`. Ready for the `[USER]` `v0.1.0` release cut (push `master`, tag `v0.1.0`, verify release workflow) or a fresh `phase-plan` session if you want to pull any remaining parked/backlog items before tagging.
