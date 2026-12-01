# Phase 21 review

Range: `a13abe4d5a0ed6994814cec4d6326bf293a1f10d..656a7c0ef8dc1ab996ca5177d420481d5821072e`

## Independent pass

No defects found.

### What was traced
- `crates/scriptui-core/src/preview.rs`:
  - `render_heading` now passes `end_line` and computes `rule_line = end_line.max(self.last_source_line)` for H1/H2 underline rules, preserving monotonic `source_line` across multiline setext headings (both soft-broken and hard-broken, and inside blockquotes/lists).
  - `preserve_soft_breaks_depth` counter added to `PreviewRenderer`, incremented/decremented across all exit paths of `render_blockquote` (both alert and standard branches) and `render_list`. `NodeValue::SoftBreak` now emits a styled space `" "` when depth is 0 (plain paragraphs and headings) and `InlineToken::HardBreak` when depth > 0 (blockquotes and lists). Explicit `NodeValue::LineBreak` continues to emit `InlineToken::HardBreak`.
  - Verified `preview_soft_break_in_blockquote_and_bullet_renders_on_new_lines` updated its plain-paragraph assertion to exact equality (`"plain one plain two"`) rather than weakening coverage, and new tests cover setext multiline heading monotonicity and plain paragraph reflow + explicit hard breaks.
- `crates/scriptui-tui/src/preview_pane.rs`:
  - Updated fixture in `render_preview_pane_caches_until_doc_theme_or_width_changes` from plain lines to bullet list items so the rendered preview remains taller than the 16-row test viewport after plain-paragraph soft-break reflow; all cache rebuild and scroll assertions remain intact.
- `crates/scriptui-core/src/spell.rs`:
  - `PersonalDictionary::add`, `PersonalDictionary::contains`, and `SpellEngine::ignore_word` normalize `\u{2019}` to `'` via `normalize_apostrophes`.
  - Traced sibling paths: `PersonalDictionary::load_from_file` delegates to `add`, `SpellEngine::copy_user_words_from` delegates to `add` and `ignore_word`, and `is_correct`/`suggest` already normalize apostrophes.
- `crates/scriptui-tui/src/terminal.rs`:
  - Extracted `TerminalLifecycleOps` trait, `RealTerminalOps`, `handle_suspend_with_ops`, and `TerminalGuardInner<O>` with `TerminalGuard` delegating to `TerminalGuardInner<RealTerminalOps>`.
  - Traced rollback paths on `enter_screen_and_create_terminal` failure, `register_signals` failure, `reenter_raw_and_screen` failure during suspend/resume, and `Drop` signal unregistration + best-effort terminal restore.
  - Verified `split_for_event_loop` clones `SignalFlags` (sharing the underlying `Arc<AtomicBool>` flags) and borrows `ops` and `terminal` cleanly.
- `crates/scriptui-tui/src/app.rs`:
  - Refactored `run_event_loop` to delegate to generic `run_event_loop_with`, using `guard.split_for_event_loop()` and passing `&mut io::stdout()` as the clipboard writer (preserving per-write locking behavior).
  - Verified the new `run_event_loop_dispatches_events_handles_suspend_and_exits_on_terminate` test exercises initial draw, idle poll ticks (no redraw), Key/Paste/Resize/Mouse events, suspend redraw, clipboard write error capture in `status_message`, and immediate exit on `should_terminate` without an extra draw.
- Verification gates: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` (90 core unit tests + 46 TUI unit tests + 14 TUI integration tests) all exited 0.
- Sensitive data scan: no real IPs, hostnames, emails, tokens, client names, or internal paths introduced.

### What was not checked
- Live TTY / real Unix `SIGTSTP`/`SIGCONT`/`SIGTERM`/`SIGHUP` signal delivery against `RealTerminalOps` (only mocked lifecycle ops and `TestBackend` were executed in the sandbox).
- Non-Unix (`#[cfg(not(unix))]`) compilation target.

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step-by-step contract check
- **STEP 21A (`TASK-0101`, Advances `BUG-0015`):** Met all contract items, scope lock (`crates/scriptui-core/src/preview.rs`), and test requirements (`setext_multiline_heading_underline_has_monotonic_source_lines`).
- **STEP 21B (`TASK-0102`, Advances `BUG-0014`):** Initially deferred (`2cbd4aa`, `.phased/deferred/21B.md`) on an L2 scope lapse (`TASK-0105`: `crates/scriptui-tui/src/preview_pane.rs` cache test fixture assumed plain-paragraph `SoftBreak` produced separate lines). Restaged (`13257f4`) with `preview_pane.rs` test-fixture scope added, then executed (`2c27c18`) and closed (`656a7c0`). All contract items, drops, and tests (`preview_plain_paragraph_reflows_soft_breaks_and_honors_explicit_hard_breaks`) are met. No amendments to ratify or reverse.
- **STEP 21C (`TASK-0103`, Advances `BUG-0016`):** Met all contract items, scope lock (`crates/scriptui-core/src/spell.rs`), and test requirements (`ignore_word_and_personal_dictionary_normalize_curly_apostrophes`).
- **STEP 21D (`TASK-0104`, Advances `TASK-0064`):** Met all contract items, scope lock (`crates/scriptui-tui/src/terminal.rs`, `crates/scriptui-tui/src/app.rs`), and test requirements (`terminal_guard_lifecycle_handles_enter_rollback_suspend_and_drop`, `run_event_loop_dispatches_events_handles_suspend_and_exits_on_terminate`). Note: `TASK-0064` remains only partially satisfied because the 5 `[USER]` real-terminal checklist items in `docs/functional-verification-matrix.md:56-65` (and `main.rs` entry-point coverage) remain unchecked/open.

### Independent findings origin
None (zero independent findings).

### Items ready to close (pending user `approved`)
- `BUG-0014` (fully resolved by STEP 21B)
- `BUG-0015` (fully resolved by STEP 21A)
- `BUG-0016` (fully resolved by STEP 21C)
- `TASK-0105` (scope-lapse task from STEP 21B deferral, fully resolved by restaged STEP 21B)
- **Keep pending:** `TASK-0064` (automated tests for `TerminalGuard`/`run_event_loop` done, but 5 `[USER]` real-terminal checks in `docs/functional-verification-matrix.md:56-65` remain unchecked).

## Handoff
- **Verdict:** PASS (all 4 steps 21A–21D completed cleanly; 0 new defects; all fmt/clippy/test gates green).
- **New items filed:** None.
- **Items ready to close on approval:** `BUG-0014`, `BUG-0015`, `BUG-0016`, `TASK-0105`.
- **Keep pending:** `TASK-0064` (remaining: 5 `[USER]` real-terminal checks in `docs/functional-verification-matrix.md:56-65`).
- **Deferred steps to re-split:** None (21B was restaged and completed).
- **Decisions for user:** Approve closing `BUG-0014`, `BUG-0015`, `BUG-0016`, and `TASK-0105`, and confirm keeping `TASK-0064` pending until manual real-terminal verification is completed.

