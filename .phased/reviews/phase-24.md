# Phase 24 review

Range: `39db05b6997853c7fd7329a98c88fef89ac1fb73..134378a2de3d807d2935ad6a139011e57bd9cbf9`

## Independent pass

### Traced
- Read all diffs in full across `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `CHANGELOG.md`, `crates/scriptui-tui/src/modals.rs`, `crates/scriptui-tui/src/find_bar.rs`, and `crates/scriptui-tui/src/palette.rs`.
- Verified `visible_input_spans` grapheme segmentation (`Span::styled_graphemes`) and display-width accounting (`Span::raw(grapheme.symbol).width()`) directly against `ratatui 0.29.0`'s `Span::styled_graphemes` and `Buffer::set_stringn` implementations, across empty inputs, trailing cursors, mid-cluster char indices, focused vs unfocused states, narrow/zero widths, combining marks, VS16 emoji, and zero-width characters.
- Audited all 3 new unit tests (`visible_input_spans_handles_combining_marks_and_vs16_emoji`, `find_bar_handles_combining_marks_and_vs16_emoji`, `palette_handles_combining_marks_and_vs16_emoji`) and verified no pre-existing assertions were loosened or deleted.
- Grepped sibling display-width / truncation helpers across `crates/` and audited `CHANGELOG.md` claims against the codebase and sensitive-data rules.
- Ran `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (all 163 tests passed), and Python YAML parse checks on both workflow files.

### Findings

1. **`.github/workflows/release.yml:77` — `softprops/action-gh-release@v2` left on deprecated Node 20 runtime** (`old bug`)
   - **Trigger:** Pushing a `v*.*.*` release tag triggers the `publish` job (which is skipped on `workflow_dispatch` dry runs due to `if: startsWith(github.ref, 'refs/tags/v')`).
   - **Effect:** While `actions/checkout`, `actions/upload-artifact`, and `actions/download-artifact` were upgraded to Node 24-compatible major versions (`@v7`/`@v8`), line 77 remains on `softprops/action-gh-release@v2` (Node 20; Node 24 support moved to `@v3`). With GitHub Actions removing Node 20 from hosted runners in September 2026, the tag-triggered `publish` job can fail at the final GitHub Release publication step.

2. **`crates/scriptui-tui/src/chrome.rs:47-61` — `truncate_to_width` measures per-`char` width instead of grapheme clusters** (`old bug`)
   - **Trigger:** Rendering `render_tab_bar` when a buffer filename contains VS16 emoji (e.g., `"\u{2764}\u{FE0F}"`) or multi-scalar grapheme clusters and exceeds the remaining tab bar width (`*full_width > remaining`), invoking `truncate_to_width(full_label, remaining)`.
   - **Effect:** `Span::raw(&full_label).width()` measures VS16 clusters as width 2, whereas `truncate_to_width` encodes and measures each scalar separately (`\u{2764}` = 1, `\u{FE0F}` = 0). `truncate_to_width` therefore undercounts display width by up to half, returning a string wider than `remaining` (pushing the `›` overflow indicator off the right edge) and recording misaligned `TabHitbox` coordinates.

### Not checked
- Live execution of `.github/workflows/ci.yml` and `.github/workflows/release.yml` on GitHub-hosted `ubuntu-latest` and `macos-15` runners (including `cargo-deny-action@v2`, artifact transfer between `upload-artifact@v7` and `download-artifact@v8`, and macOS `aarch64-apple-darwin` compilation/tests).
- `cargo deny check` locally.
- Visual rendering on physical terminal emulators outside Ratatui's `TestBackend`.

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step compliance
- **STEP 24A (`TASK-0115`, `21bb98a`, Advances: `BUG-0056`):** Met all `Contract & Behavior`, `Must still work`, `SCOPE_LOCK`, and `Tests` requirements. Unified `visible_input_spans` in `crates/scriptui-tui/src/modals.rs`, removed duplicate helper in `find_bar.rs`, wired `palette.rs` and `find_bar.rs` call sites, and added all 3 grapheme-cluster/VS16 test functions. `BUG-0056` is resolved and ready to close on approval.
- **STEP 24B (`TASK-0116`, `b4b24aa`):** Met all literal contract items (`macos-15`, `actions/checkout@v7`, `actions/upload-artifact@v7`, `actions/download-artifact@v8`, YAML valid) within `SCOPE_LOCK`. However, the step contract explicitly instructed preserving `softprops/action-gh-release@v2`, contradicting the step goal of migrating away from Node.js 20 actions (Finding 1).
- **STEP 24C (`TASK-0117`, `6a24d26`):** Met all `Contract & Behavior` and `Must still work` requirements (`CHANGELOG.md` date `2026-12-01`, all required v0.1.0 summary points, Keep a Changelog links preserved, `target/release/scriptui --version` prints `scriptui 0.1.0`).
- **Deferrals / Amendments:** None in Phase 24 (all 3 steps passed validation on round 1).

### Finding origins & tracker IDs
1. **`.github/workflows/release.yml:77` (`softprops/action-gh-release@v2` on removed Node 20 runtime)** — Origin: **`plan`** (STEP 24B Contract item 2 explicitly required preserving `@v2`). Filed as **`BUG-0057`** (`high`, `pending`).
2. **`crates/scriptui-tui/src/chrome.rs:47-61` (`truncate_to_width` per-`char` width undercounts VS16 clusters)** — Origin: **`pre-existing`** (`chrome.rs` was outside Phase 24 scope; sibling of `BUG-0056`). Filed as **`BUG-0058`** (`low`, `pending`).

## Handoff

**Verdict:** PASS WITH FOLLOW-UP (all 3 steps met their contracts; 1 high-priority plan gap blocks tagging `v0.1.0` cleanly, plus 1 low pre-existing sibling bug).

**Filed pending items (by priority):**
- High: `BUG-0057` — Upgrade `.github/workflows/release.yml:77` from `softprops/action-gh-release@v2` (Node 20) to `@v3` (Node 24) before pushing the `v0.1.0` tag.
- Low: `BUG-0058` — Upgrade `crates/scriptui-tui/src/chrome.rs:47-61` (`truncate_to_width`) to measure grapheme clusters instead of scalar chars (pre-existing sibling of `BUG-0056`).

**Advances ready to close (pending user `approved`):**
- `BUG-0056` (resolved by STEP 24A / `21bb98a`).

**Deferred steps to re-split:** None.

**Decisions for the user:**
1. Fix `BUG-0057` (`softprops/action-gh-release@v3`) before cutting the `v0.1.0` tag (recommended; `publish` only runs on `refs/tags/v*` so dry runs won't catch it).
2. Decide whether to fix `BUG-0058` before `v0.1.0` or defer to post-`v0.1.0`.
3. Confirm live GitHub Actions CI + `workflow_dispatch` release dry run after pushing `master`.
