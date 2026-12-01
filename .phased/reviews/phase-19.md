# Phase 19 review

Range: `b15d75fdbfc10188e7e83ff190d06125a6e79557..f98d9b8fc7b5fa57332c2b5f4c982ca0ad549309`

## Independent pass

Traced all 8 changed code files in full (`crates/scriptui-core/src/{editor,markdown,spell}.rs`, `crates/scriptui-tui/src/{app,find_bar,palette,viewport}.rs`, `crates/scriptui-tui/tests/tui_integration.rs`) against base `b15d75fdbfc10188e7e83ff190d06125a6e79557` and verified `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` (all green). No regressions or sensitive data found.

### Findings

1. **`crates/scriptui-core/src/editor.rs:390-394`, `441-443`, `712`, `746`, `752`, `762`, `768`** — `new defect`
   - **Trigger:** Call `EditorState::active_wrapped_layout` or `EditorState::active_analysis`, then mutate the active document or switch/create/close a buffer (`Action::NewBuffer`, `Action::CloseBuffer`, `Action::NextBuffer`, `Action::PrevBuffer`, `OverlayMode::ConfirmCloseBuffer`), and call the new public getters `cached_wrapped_layout()` or `cached_active_analysis()` without first calling `active_*`.
   - **Effect:** Both public getters return `Some(...)` with stale data from the previous revision/buffer instead of verifying cache freshness (`doc_id`, `buffer_index`, `doc_revision`, `spell_revision`). Additionally, unlike `analysis_cache`, `layout_cache` is not cleared on `NewBuffer` / `CloseBuffer` / `NextBuffer` / `PrevBuffer` / `ConfirmCloseBuffer` (only on `open_file`), retaining a closed buffer's `WrappedLayout` until the next `active_wrapped_layout` call. (`render_editor_viewport` currently avoids staleness by calling `active_*` immediately beforehand.)

2. **`crates/scriptui-core/src/editor.rs:570-582` & `crates/scriptui-tui/src/palette.rs:360-361`** — `new defect`
   - **Trigger:** Start with `spell_enabled = false` and an unreadable/corrupted `personal.dic`, then switch spell locale through the Command Palette (`PaletteItemKind::Locale`).
   - **Effect:** `switch_spell_locale` records the load failure in `self.status_message`, and `palette.rs:361` immediately overwrites `state.status_message` with `"Spell locale: {loc}"`, silently hiding the personal dictionary load warning from the user.

3. **`crates/scriptui-core/src/markdown.rs:558-611`** — `new defect`
   - **Trigger:** A tab-indented fenced code block inside a list item (e.g. `"- item\n\t```rust\n\tlet x = 1;\n\t```\n"`).
   - **Effect:** `opening_fence_context` computes `container_indent` from raw byte length (`"\t".len() == 1`), while `is_closing_fence` counts only ASCII spaces (`b' '`), yielding `leading_spaces == 0 < container_indent`. `is_closing_fence` returns `false`, so the closing fence line remains included in `CodeBlockRegion` (`end_line`).

### Not checked
- Interactive terminal rendering (real TTY / crossterm event loop) and runtime frame-time benchmarks on multi-megabyte documents (only `TestBackend` unit/integration tests and static analysis were run).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step compliance
- **STEP 19A (`TASK-0094`, `Advances: BUG-0048`):** All contract clauses, `Must still work` invariants, and tests (`active_wrapped_layout_caches_and_invalidates_on_edit_width_wrap_and_tab_change`, `large_file_cached_analysis_and_viewport_render_responsiveness` with `< 500ms` intact and `layout_recompute_count() == 1`) are met.
- **STEP 19B (`TASK-0095`, `Advances: BUG-0044, BUG-0047`):** All contract clauses and tests (`parse_gfm_excludes_closing_fence_in_blockquotes_and_indented_lists`, `parse_gfm_preserves_paragraph_continuation_and_advances_autolink_cursor_past_image`) are met.
- **STEP 19C (`TASK-0096`, `Advances: BUG-0045, TASK-0090`):** All contract clauses and tests (`editor_switch_spell_locale_after_disabled_startup_loads_and_preserves_personal_dict`, `spell_handles_ascii_digit_tokens_without_flagging_pure_numbers`) are met.
- **STEP 19D (`TASK-0097`, `Advances: BUG-0046`):** All contract clauses and tests (`find_bar_sanitizes_control_chars_at_standard_and_narrow_widths`, `palette_sanitizes_control_chars_in_query_and_labels_at_standard_and_narrow_widths`) are met.
- **Unrequested changes / validator misses / deferrals / amendments:** None. All 8 changed code files match `ALLOWED_FILES` across 19A–19D; 0 deferrals, 0 amendments.

### Independent finding origins & filed items
1. **`editor.rs:390-394,441-443,712,746,752,762,768`** (`new defect`, low) — Origin: **`plan`** (STEP 19A specified `cached_*` getters without freshness validation and only listed `open_file` for clearing `layout_cache`). Filed as **`BUG-0049`** (`pending`).
2. **`editor.rs:570-582` & `palette.rs:360-361`** (`new defect`, low) — Origin: **`plan`** (STEP 19C wrote `self.status_message` in `switch_spell_locale` while `palette.rs` was outside `ALLOWED_FILES` and unconditionally overwrites `status_message`). Filed as **`BUG-0050`** (`pending`).
3. **`markdown.rs:558-611`** (`new defect`, low) — Origin: **`coder`** (STEP 19B's closing-fence helper counts only ASCII spaces `b' '` and raw byte length, missing tab-indented list/blockquote fences). Filed as **`BUG-0051`** (`pending`).

## Handoff

- **Verdict:** PASS — all 4 steps (19A–19D) met contract; `fmt`, `clippy`, and `cargo test --workspace` green; 0 regressions, 3 low-severity follow-ups filed.
- **Ready to close (`Advances:`):** `BUG-0048` (19A), `BUG-0044` & `BUG-0047` (19B), `BUG-0045` & `TASK-0090` (19C), `BUG-0046` (19D).
- **Deferred steps to re-split:** None (0 deferrals, 0 amendments in Phase 19).
- **New pending items (by priority):**
  - Low: `BUG-0049` (`cached_active_analysis` / `cached_wrapped_layout` freshness check & `layout_cache` clear on buffer switch/close)
  - Low: `BUG-0050` (palette locale switch overwrites `personal.dic` load error status message)
  - Low: `BUG-0051` (`markdown.rs` closing-fence detection does not handle tab-indented list/blockquote fences)
- **User decisions needed:**
  1. Approve closing `BUG-0044`, `BUG-0045`, `BUG-0046`, `BUG-0047`, `BUG-0048`, `TASK-0090` (and confirm whether superseded Phase 18 deferred tasks `TASK-0091`–`TASK-0093` should also be closed).
  2. Decide whether Phase 20 cuts `v0.1.0` or first picks up remaining pending items (`BUG-0049`–`BUG-0051`, `BUG-0033`, `TASK-0063`, `TASK-0064`).
