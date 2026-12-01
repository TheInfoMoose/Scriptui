# Phase 20 review

Range: `d18792093efbe9501d11f8669c1590bbde8df9b6..b15bfe26c4b69c1d3e4617cccc47ad75f9bbadb5`

## Independent pass

**Findings:** None (0 findings).

### What was traced
- `crates/scriptui-core/src/editor.rs`:
  - `cached_active_analysis` and `cached_wrapped_layout` now validate `(doc_id, buffer_index, doc_revision)` (and `spell_revision` for analysis), preventing stale reads after document edits, spell state changes, or direct `buffers.switch_to(...)`.
  - All buffer lifecycle/switch paths in `EditorState` (`open_file`, `confirm_dirty_action` close, `Action::NewBuffer`, `Action::CloseBuffer`, `Action::NextBuffer`, `Action::PrevBuffer`) clear both `analysis_cache` and `layout_cache`.
  - Verified all `cached_wrapped_layout` / `cached_active_analysis` callers in `crates/scriptui-tui/src/viewport.rs` and all `spell_revision` writers.
  - Verified new unit test `cached_getters_return_none_when_stale_after_edit_spell_or_buffer_switch` covers edit, spell switch, `NewBuffer`, `PrevBuffer`, dirty `CloseBuffer` + confirm, and direct `buffers.switch_to`.
- `crates/scriptui-core/src/markdown.rs`:
  - Traced CommonMark 4-column tab-stop expansion in `opening_fence_context` and `is_closing_fence` across single/nested blockquotes, tabs immediately after `>`, tabs inside list containers, mixed spaces/tabs, and unclosed fences with over-indented backticks.
  - Verified UTF-8 boundary safety (`&line[idx..]` only advances over ASCII `' '`, `'\t'`, `'>'`).
  - Verified new unit test `parse_gfm_handles_tab_indented_closing_fences_in_lists_and_blockquotes` exercises list tab-indented close, blockquote tab-indented close, and unclosed top-level fence with tab-indented body backticks.
- `crates/scriptui-tui/src/palette.rs`:
  - Traced `PaletteItemKind::Locale` in `handle_palette_key`: takes `prev_status` before `switch_spell_locale`, restores `prev_status` on `Err`, preserves any warning written by `switch_spell_locale` (e.g., `personal.dic` load failure), and sets `"Spell locale: {loc}"` on clean switch.
  - Checked all `status_message` writers across `crates/scriptui-tui/` and `app.rs` error handling.
  - Verified new unit test `palette_locale_switch_preserves_personal_dict_load_warning_and_sets_status_on_clean_switch` covers corrupt `personal.dic` warning preservation, clean switch overwriting prior status, and failed switch rollback.
- Static & test gates: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` (87 `scriptui-core` + 44 `scriptui-tui` + 14 `tui_integration` tests) all passed.
- Sensitive data scan: none found in changed files.

### What was not checked
- Live interactive PTY / terminal emulator rendering and real user filesystem `personal.dic` permission errors.

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step compliance
- **STEP 20A (`d706cb1`, `TASK-0098`, Advances `BUG-0049`):** All contract items, scope locks, and test cases (`cached_getters_return_none_when_stale_after_edit_spell_or_buffer_switch`) met without deviation.
- **STEP 20B (`1494a39`, `TASK-0099`, Advances `BUG-0050`):** All contract items, scope locks, and test cases (`palette_locale_switch_preserves_personal_dict_load_warning_and_sets_status_on_clean_switch`, including error-path rollback) met without deviation.
- **STEP 20C (`a41312d`, `TASK-0100`, Advances `BUG-0051`):** All contract items, scope locks, and test cases (`parse_gfm_handles_tab_indented_closing_fences_in_lists_and_blockquotes`) met without deviation.

### Deferrals & amendments
- None in Phase 20.

### Finding origins
- No findings from the independent pass.

### `Advances:` items ready to close (pending user approval)
- `BUG-0049` (fixed by STEP 20A)
- `BUG-0050` (fixed by STEP 20B)
- `BUG-0051` (fixed by STEP 20C)

## Handoff

- **Verdict:** PASS — Phase 20 cleanly resolves all three Phase 19 follow-up bugs (`BUG-0049`, `BUG-0050`, `BUG-0051`) with zero regressions, zero deferrals, zero amendments, and all workspace gates green (`cargo fmt`, `clippy -D warnings`, 145 tests).
- **New items filed:** None.
- **Items ready to close on approval:** `BUG-0049`, `BUG-0050`, `BUG-0051`.
- **Deferred steps to re-split:** None.
- **Decisions for user:** Confirm closure of `BUG-0049`, `BUG-0050`, `BUG-0051` and whether to proceed to the `v0.1.0` release cut phase (re-stamping `CHANGELOG.md`, pushing `master`, and tagging `v0.1.0`) or triage remaining pending backlog items first.
