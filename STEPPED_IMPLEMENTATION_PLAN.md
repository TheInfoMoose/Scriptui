# ScripTUI — Stepped Implementation Plan

## Step Execution Roadmap

**Workflow:** phased

**Base gate:** `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`

**Forbidden paths:** `STEPPED_IMPLEMENTATION_PLAN.md:docs/*:.phased/*:.orrery/*:scripts/*`

**Planning files:** `docs/*`

**How to read this:** work goes strictly top to bottom through **Up Next**, one step at a time. The **#** column is the only order. Step IDs are kept because commits and notes cite them. A step whose "Waits on" names an Open Question or a **[USER]** action doesn't start until that's resolved.

**Who runs what (phased workflow + Orrery):**
- **Project / phase planner (fresh `Neon High` session, `/project-plan` / `/phase-plan`)** writes roadmap goals and the active phase as **contract steps**: behavior, public interfaces, exact user-visible strings, and test outcomes. Neon chooses the implementation; the planner never pre-writes code. Stops for operator approval before staging. (`Carbon Medium`/`Carbon High` flagged only for complex steps, architectural escalations, or `--profile high-assurance`.)
- **Phase issue fixer (fresh `Neon High` session, `/phase-issue`)** handles a phase that stopped early or deferred a step: diagnoses the deferral, amends gates or re-splits steps (`Carbon` only for complex escalations).
- **Phase reviewer (fresh `Neon High` session, `/phase-review`)** runs an independent blind code-first pass sealed before inspecting the plan or contracts, then audits against snapshot-backed step commits (`git show <sha>`). The planner never reviews its own phase. (`Carbon High` only for complex or `--profile high-assurance` reviews.)
- **Orchestrator / Validator (Hydrogen / Orrery)** handles mechanical intra-phase step dispatch and checklist validation only. At the start of each step, `phased:step_start` (`scripts/phased-step.sh pregate` + `neb start` + `scripts/phased-step.sh start`) takes a repository snapshot. After Neon finishes, `phased:step_check` (`scripts/phased-step.sh check`) validates scope and `POST_GATE` strictly against that snapshot diff, the validator checks the diff against the contract, and `phased:step_commit` commits the step and closes its Nebulous task.
- **Coder (Neon Medium `/goal` -> Neon High `/boost` or Strike-1 retry)** executes one step inside `ALLOWED_FILES`. It never commits, never edits this plan or forbidden paths, and files bugs or scope lapses as **pending** Nebulous items.
- **Two code-fault failures** on one step, or an unamendable scope lapse → the step is deferred (`phased:step_defer`: saves attempt patch, restores step files, parks the task). A step whose `PRE_GATE` fails is deferred without dispatching an agent. Deferrals exceeding `max(2, ⌈steps/3⌉)` stop the phase early.

**Phase goal (Phase 30):** Clear all remaining `v0.1.0` backlog polish items (`BUG-0064`, `BUG-0065`, `TASK-0131`, `TASK-0132`), re-stamp `CHANGELOG.md` `[0.1.0]` to `2026-12-05`, and execute the `[USER]` `v0.1.0` release cut (push `master`, create and push annotated tag `v0.1.0`, and verify GitHub Release tarballs and SHA256 checksums).

**Side findings, bugs and scope lapses** become **pending neb items**, reviewed once at phase end. Every Up Next row has a neb task (`source_ref` = `STEP <ID>`); commits start with `[<TASK-ID>](<scope>)`.

### Up Next

| # | Step | Command | Scope | Target Files | Waits on |
| :---: | :--- | :---: | :--- | :--- | :--- |
| 1 | **STEP 30A** | `/goal` | core | `crates/scriptui-core/src/layout.rs` | — |
| 2 | **STEP 30B** | `/goal` | tui | `crates/scriptui-tui/src/viewport.rs` | — |
| 3 | **STEP 30C** | `/goal` | docs | `README.md`, `CHANGELOG.md` | — |
| 4 | **[USER] 30D** | — | Push `master`, tag `v0.1.0`, and verify GitHub Release assets | `git tag v0.1.0`, `.github/workflows/release.yml` | STEP 30A, STEP 30B, STEP 30C |

### Completed

| Step ID | Status | Command | Scope | Target Files |
| :--- | :---: | :---: | :--- | :--- |
| **STEP 1A** | Done (`5997d28`) | `/goal` | core | `Cargo.toml`, `Cargo.lock`, `crates/scriptui-core/Cargo.toml`, `lib.rs`, `error.rs`, `selection.rs` |
| **STEP 1B** | Done (`be17f82`) | `/goal` | buffer | `crates/scriptui-core/src/buffer.rs`, `lib.rs` |
| **STEP 1C** | Done (`e47c1dc`) | `/goal` | history | `crates/scriptui-core/src/history.rs`, `lib.rs` |
| **STEP 1D** | Done (`38ecf17`) | `/goal` | indent | `crates/scriptui-core/src/indent.rs`, `lib.rs` |
| **STEP 1E** | Done (`24ccfa5`) | `/goal` | search | `crates/scriptui-core/src/search.rs`, `lib.rs` |
| **STEP 1F** | Done (`e63dd3b`) | `/goal` | theme | `crates/scriptui-core/src/theme.rs`, `config.rs`, `lib.rs` |
| **STEP 2A** | Done (`ba7a4eb`) | `/goal` | markdown | `crates/scriptui-core/Cargo.toml`, `Cargo.lock`, `error.rs`, `markdown.rs`, `lib.rs` |
| **STEP 2B** | Done (`1cfaac5`) | `/goal` | highlight | `crates/scriptui-core/src/highlight.rs`, `lib.rs` |
| **STEP 2C** | Done (`6df87bc`) | `/goal` | preview | `crates/scriptui-core/src/preview.rs`, `lib.rs` |
| **STEP 2D** | Done (`636d07e`) | `/goal` | spell | `crates/scriptui-core/assets/dicts/en_US.{aff,dic}`, `spell.rs`, `lib.rs` |
| **STEP 2E** | Done (`4893402`) | `/goal` | theme | `crates/scriptui-core/src/theme.rs`, `tests/markdown_spell_pipeline.rs` |
| **STEP 3A** | Done (`981129a`) | `/goal` | keymap | `crates/scriptui-core/src/keymap.rs`, `crates/scriptui-core/src/lib.rs` |
| **STEP 3B** | Done (`dcfbfec`) | `/goal` | buffers | `crates/scriptui-core/src/buffers.rs`, `crates/scriptui-core/src/lib.rs` |
| **STEP 3C** | Done (`435c363`) | `/goal` | layout | `crates/scriptui-core/src/layout.rs`, `crates/scriptui-core/src/lib.rs` |
| **STEP 3D** | Done (`f550a6e`) | `/goal` | editor | `crates/scriptui-core/src/editor.rs`, `crates/scriptui-core/src/lib.rs` |
| **STEP 3E** | Done (`55ff020`) | `/goal` | editor | `crates/scriptui-core/tests/editor_state_pipeline.rs` |
| **STEP 4A** | Done (`cb65eb7`) | `/goal` | core | `crates/scriptui-core/src/keymap.rs`, `crates/scriptui-core/src/editor.rs` |
| **STEP 4B** | Done (`ce7fdec`) | `/goal` | tui | `Cargo.toml`, `Cargo.lock`, `crates/scriptui-tui/Cargo.toml`, `cli.rs`, `lib.rs` |
| **STEP 4C** | Done (`3d1268a`) | `/goal` | tui | `crates/scriptui-tui/src/terminal.rs`, `crates/scriptui-tui/src/lib.rs` |
| **STEP 4D** | Done (`717bb4e`) | `/goal` | tui | `crates/scriptui-tui/src/layout_tree.rs`, `chrome.rs`, `lib.rs` |
| **STEP 4E** | Done (`0bdaf71`) | `/goal` | tui | `crates/scriptui-tui/src/viewport.rs`, `crates/scriptui-tui/src/lib.rs` |
| **STEP 4F** | Done (`af440cb`) | `/goal` | tui | `crates/scriptui-tui/src/mouse.rs`, `crates/scriptui-tui/src/lib.rs` |
| **STEP 4G** | Done (`192900d`) | `/goal` | tui | `crates/scriptui-tui/src/app.rs`, `main.rs`, `Cargo.toml`, `lib.rs` |
| **STEP 5A** | Done (`e9d0ac6`) | `/goal` | core | `crates/scriptui-core/src/keymap.rs`, `crates/scriptui-core/src/editor.rs` |
| **STEP 5B** | Done (`83b727e`) | `/goal` | tui | `crates/scriptui-tui/src/viewport.rs`, `crates/scriptui-tui/src/app.rs` |
| **STEP 5C** | Done (`6cd4249`) | `/goal` | tui | `crates/scriptui-tui/src/preview_pane.rs`, `crates/scriptui-tui/src/lib.rs` |
| **STEP 5D** | Done (`0b651e9`) | `/goal` | tui | `crates/scriptui-tui/src/find_bar.rs`, `crates/scriptui-tui/src/lib.rs` |
| **STEP 5E** | Done (`c2140a5`) | `/goal` | tui | `crates/scriptui-tui/src/palette.rs`, `crates/scriptui-tui/src/lib.rs` |
| **STEP 5F** | Done (`d096a7f`) | `/goal` | tui | `crates/scriptui-tui/src/modals.rs`, `crates/scriptui-tui/src/lib.rs` |
| **STEP 5G** | Done (`7199130`) | `/goal` | tui | `crates/scriptui-tui/src/app.rs`, `crates/scriptui-tui/src/mouse.rs` |
| **STEP 6A** | Done (`835176c`) | `/goal` | core | `crates/scriptui-core/src/buffer.rs`, `crates/scriptui-core/src/editor.rs` |
| **STEP 6B** | Done (`a3c05b0`) | `/goal` | tui | `crates/scriptui-tui/src/find_bar.rs`, `crates/scriptui-tui/src/preview_pane.rs`, `crates/scriptui-tui/src/app.rs` |
| **STEP 6C** | Done (`1096f90`) | `/goal` | core | `crates/scriptui-core/Cargo.toml`, `Cargo.lock`, `crates/scriptui-core/src/layout.rs` |
| **STEP 6D** | Done (`3845e5b`) | `/goal` | core | `crates/scriptui-core/src/editor.rs`, `crates/scriptui-tui/src/viewport.rs` |
| **STEP 6E** | Done (`1141a77`) | `/goal` | tui | `crates/scriptui-tui/src/terminal.rs`, `crates/scriptui-tui/src/app.rs` |
| **STEP 6F** | Done (`176be56`) | `/goal` | tui | `crates/scriptui-tui/tests/tui_integration.rs` |
| **STEP 6G** | Done (`872842e`) | `/goal` | docs | `README.md` |
| **STEP 7A** | Done (`bac6c81`) | `/goal` | core | `crates/scriptui-core/src/buffer.rs`, `crates/scriptui-core/src/editor.rs`, `crates/scriptui-tui/src/modals.rs` |
| **STEP 7B** | Done (`2860be3`) | `/goal` | core | `crates/scriptui-core/src/layout.rs`, `crates/scriptui-core/src/lib.rs` |
| **STEP 7C** | Done (`d6c1076`) | `/goal` | tui | `crates/scriptui-tui/src/viewport.rs`, `crates/scriptui-tui/src/mouse.rs` |
| **STEP 8D** | Done (`706671e`) | `/goal` | release | `LICENSE`, `Cargo.toml`, `crates/scriptui-core/Cargo.toml`, `crates/scriptui-tui/Cargo.toml`, `crates/scriptui-tui/tests/tui_integration.rs` |
| **STEP 8E** | Done (`4b7b777`) | `/goal` | docs | `CHANGELOG.md`, `README.md` |
| **STEP 9A** | Done (`cf4c593`) | `/goal` | preview | `crates/scriptui-core/src/preview.rs` |
| **STEP 9B** | Done (`1fd9ba3`) | `/goal` | spell | `crates/scriptui-core/assets/dicts/en_US.aff`, `crates/scriptui-core/assets/dicts/en_US.dic`, `crates/scriptui-core/src/spell.rs` |
| **STEP 10A** | Done (`511824c`) | `/goal` | core | `crates/scriptui-core/src/spell.rs`, `crates/scriptui-core/tests/editor_state_pipeline.rs` |
| **STEP 10B** | Done (`ec1a9ee`) | `/goal` | tui | `crates/scriptui-tui/tests/tui_integration.rs` |
| **STEP 10C** | Done (`26bed7f`) | `/goal` | cli | `crates/scriptui-tui/tests/tui_integration.rs` |
| **[USER] 11B** | Done (`25892eb`) | `/teamwork` | audit | `docs/codebase-audit-report.md` |
| **STEP 12A** | Done (`daa9fac`) | `/goal` | tooling | `deny.toml`, `THIRD_PARTY_LICENSES.md`, `Cargo.toml`, `crates/scriptui-core/Cargo.toml`, `crates/scriptui-tui/Cargo.toml` |
| **STEP 12B** | Done (`eff070c`) | `/goal` | core | `crates/scriptui-core/src/indent.rs`, `crates/scriptui-core/src/buffer.rs`, `crates/scriptui-core/src/spell.rs` |
| **STEP 12C** | Done (`b0addbd`) | `/goal` | core | `crates/scriptui-core/src/history.rs`, `crates/scriptui-core/src/editor.rs`, `crates/scriptui-tui/src/modals.rs` |
| **STEP 12D** | Done (`a01c7eb`) | `/goal` | tui | `crates/scriptui-core/src/buffers.rs`, `crates/scriptui-tui/src/app.rs`, `crates/scriptui-tui/src/palette.rs` |
| **STEP 12E** | Done (`f5febeb`) | `/goal` | perf | `crates/scriptui-core/src/highlight.rs`, `crates/scriptui-tui/src/preview_pane.rs` |
| **STEP 12F** | Done (`213e951`) | `/goal` | tui | `crates/scriptui-tui/Cargo.toml`, `Cargo.lock`, `crates/scriptui-tui/src/terminal.rs`, `crates/scriptui-tui/src/app.rs`, `crates/scriptui-tui/src/main.rs` |
| **STEP 13A** | Done (`756f64c`) | `/goal` | tui | `crates/scriptui-tui/src/terminal.rs`, `crates/scriptui-tui/src/app.rs` |
| **STEP 13B** | Done (`16bfde8`) | `/goal` | tui | `crates/scriptui-tui/src/find_bar.rs`, `crates/scriptui-tui/src/app.rs` |
| **STEP 13C** | Done (`82f06dc`) | `/goal` | core | `crates/scriptui-core/src/theme.rs`, `crates/scriptui-core/src/spell.rs`, `crates/scriptui-core/src/buffer.rs` |
| **STEP 13D** | Done (`9bc15ff`) | `/goal` | core | `crates/scriptui-core/src/selection.rs`, `crates/scriptui-core/src/editor.rs` |
| **STEP 13E** | Done (`489e5f2`) | `/goal` | preview | `crates/scriptui-core/src/preview.rs`, `crates/scriptui-tui/src/app.rs` |
| **STEP 14A** | Done (`be6c288`) | `/goal` | tui | `crates/scriptui-tui/src/find_bar.rs`, `crates/scriptui-tui/src/modals.rs`, `crates/scriptui-tui/src/palette.rs` |
| **STEP 14B** | Done (`aed0790`) | `/goal` | core | `crates/scriptui-core/src/buffer.rs` |
| **STEP 14C** | Done (`206333d`) | `/goal` | core | `crates/scriptui-core/src/editor.rs` |
| **STEP 14D** | Done (`5167e8d`) | `/goal` | ci | `.github/workflows/ci.yml` |
| **STEP 15A** | Done (`7f8259d`) | `/goal` | tui | `crates/scriptui-tui/src/find_bar.rs` |
| **STEP 15B** | Done (`53e831a`) | `/goal` | core | `crates/scriptui-core/src/editor.rs` |
| **STEP 15C** | Done (`78d8ea7`) | `/goal` | ci | `.github/workflows/release.yml` |
| **STEP 16A** | Done (`3295889`) | `/goal` | core | `crates/scriptui-core/src/editor.rs` |
| **STEP 17A** | Done (`3b78f12`) | `/goal` | core | `crates/scriptui-core/src/buffer.rs` |
| **STEP 17B** | Done (`050a8d0`) | `/goal` | tui | `crates/scriptui-tui/src/viewport.rs` |
| **STEP 17C** | Done (`0e34d8f`) | `/goal` | tui | `crates/scriptui-tui/src/chrome.rs`, `crates/scriptui-tui/src/preview_pane.rs`, `crates/scriptui-tui/src/modals.rs` |
| **STEP 17D** | Done (`35aeb39`) | `/goal` | core | `crates/scriptui-core/src/markdown.rs` |
| **STEP 17E** | Done (`e8fe6b6`) | `/goal` | core | `crates/scriptui-core/src/spell.rs`, `crates/scriptui-core/src/editor.rs` |
| **STEP 19A** | Done (`ca06b36`) | `/goal` | core,tui | `crates/scriptui-core/src/editor.rs`, `crates/scriptui-tui/src/viewport.rs`, `crates/scriptui-tui/src/app.rs`, `crates/scriptui-tui/tests/tui_integration.rs` |
| **STEP 19B** | Done (`13c7725`) | `/goal` | core | `crates/scriptui-core/src/markdown.rs` |
| **STEP 19C** | Done (`8b3eeb7`) | `/goal` | core | `crates/scriptui-core/src/editor.rs`, `crates/scriptui-core/src/spell.rs` |
| **STEP 19D** | Done (`bf2021c`) | `/goal` | tui | `crates/scriptui-tui/src/find_bar.rs`, `crates/scriptui-tui/src/palette.rs` |
| **STEP 20A** | Done (`d706cb1`) | `/goal` | core | `crates/scriptui-core/src/editor.rs` |
| **STEP 20B** | Done (`1494a39`) | `/goal` | tui | `crates/scriptui-tui/src/palette.rs` |
| **STEP 20C** | Done (`a41312d`) | `/goal` | core | `crates/scriptui-core/src/markdown.rs` |
| **STEP 21A** | Done (`dfc8b52`) | `/goal` | core | `crates/scriptui-core/src/preview.rs` |
| **STEP 21B** | Done (`2c27c18`) | `/goal` | core | `crates/scriptui-core/src/preview.rs`, `crates/scriptui-tui/src/preview_pane.rs` |
| **STEP 21C** | Done (`6076bd5`) | `/goal` | core | `crates/scriptui-core/src/spell.rs` |
| **STEP 21D** | Done (`49a368e`) | `/goal` | tui | `crates/scriptui-tui/src/terminal.rs`, `crates/scriptui-tui/src/app.rs` |
| **STEP 22A** | Done (`70189fc`) | `/goal` | tui | `crates/scriptui-tui/src/chrome.rs` |
| **STEP 22B** | Done (`f7b18a2`) | `/goal` | core | `crates/scriptui-core/src/editor.rs` |
| **STEP 22C** | Done (`8f331c7`) | `/goal` | core,tui | `crates/scriptui-core/src/editor.rs`, `crates/scriptui-tui/src/modals.rs`, `crates/scriptui-tui/src/palette.rs` |
| **STEP 22D** | Done (`6786eb7`) | `/goal` | tui | `crates/scriptui-tui/src/find_bar.rs` |
| **STEP 22E** | Done (`7f10e68`) | `/goal` | tui | `crates/scriptui-tui/tests/tui_integration.rs` |
| **STEP 22F** | Done (`603607a`) | `/goal` | docs | `CHANGELOG.md` |
| **STEP 23A** | Done (`35bce17`) | `/goal` | tui | `crates/scriptui-tui/src/app.rs` |
| **STEP 23B** | Done (`00358e2`) | `/goal` | tui | `crates/scriptui-tui/src/modals.rs`, `crates/scriptui-tui/src/palette.rs` |
| **STEP 23C** | Done (`eff4cc2`) | `/goal` | tui | `crates/scriptui-tui/src/find_bar.rs` |
| **STEP 24A** | Done (`21bb98a`) | `/goal` | tui | `crates/scriptui-tui/src/modals.rs`, `crates/scriptui-tui/src/palette.rs`, `crates/scriptui-tui/src/find_bar.rs` |
| **STEP 24B** | Done (`b4b24aa`) | `/goal` | ci | `.github/workflows/ci.yml`, `.github/workflows/release.yml` |
| **STEP 24C** | Done (`6a24d26`) | `/goal` | docs | `CHANGELOG.md` |
| **STEP 25A** | Done (`eb5f058`) | `/goal` | ci | `.github/workflows/release.yml` |
| **STEP 25B** | Done (`b8977a2`) | `/goal` | tui | `crates/scriptui-tui/src/chrome.rs` |
| **STEP 26A** | Done (`4dd4ee1`) | `/goal` | tui | `crates/scriptui-tui/src/chrome.rs` |
| **STEP 26B** | Done (`9a5fc52`) | `/goal` | preview | `crates/scriptui-core/Cargo.toml`, `Cargo.lock`, `crates/scriptui-core/src/preview.rs` |
| **STEP 26C** | Done (`7efbcf8`) | `/goal` | tui | `crates/scriptui-tui/src/modals.rs` |
| **STEP 27A** | Done (`dadfa8a`) | `/goal` | core | `crates/scriptui-core/src/layout.rs`, `crates/scriptui-core/src/lib.rs` |
| **STEP 27B** | Done (`a700920`) | `/goal` | tui | `crates/scriptui-tui/src/viewport.rs` |
| **STEP 27D** | Done (`a3458c3`) | `/goal` | tui | `crates/scriptui-tui/src/chrome.rs` |
| **STEP 27E** | Done (`66974d2`) | `/goal` | docs | `CHANGELOG.md` |
| **STEP 28A** | Done (`8f0d524`) | `/goal` | preview | `crates/scriptui-core/src/preview.rs` |
| **STEP 28B** | Done (`097a8a2`) | `/goal` | docs | `CHANGELOG.md` |
| **STEP 29A** | Done (`f06e70a`) | `/goal` | docs | `CHANGELOG.md` |

### Future phases

**Decisions (2026-11-22):**
- Phase 8 cascaded (8A POST_GATE fault → 8B/8C PRE_GATEs failed); 8C moves out so Phase 8 is local-only release prep (8A + 8B).
- Release targets stay `x86_64-unknown-linux-gnu` + `aarch64-apple-darwin`; no Windows or macOS x86_64 for v0.1.0.
- Known bugs (`BUG-0012`, `BUG-0013`, both `status = "open"` in neb), functional verification, and the full multiagent audit + fixes run **before** CI & release workflows and the `v0.1.0` tag.
- Because the tag now lands several phases after STEP 8B, the CHANGELOG release date is re-stamped in the release-cut phase.

**Phase 9 — Known bug fixes: BUG-0012 & BUG-0013 (routine).**
- Note for `/phase-plan 9`: `BUG-0012` and `BUG-0013` both have `status = "open"` in neb, whereas `neb list --status pending` queries `pending` by default — run `neb show BUG-0012` and `neb show BUG-0013` explicitly when staging Phase 9.
- Goal: fix preview markdown line breaks (`BUG-0012`, block quotes/bullets pressing Enter renders on the previous line in preview) and spellcheck dictionary coverage (`BUG-0013`, `en_US` dictionary rejects contractions like `"don't"` and standard words like `"emphasized"` and `"cascade"`).
- Done: both `BUG-0012` and `BUG-0013` are closed with regression tests that fail before the fix and pass after.
- Steps: 9A fix `BUG-0012` (markdown/preview line break handling + tests); 9B fix `BUG-0013` (validate/update `en_US` dictionary and/or tokenization + tests).

**Phase 10 — Functional verification (routine).**
- Goal: prove every user-facing behavior the README documents actually works, automated where possible and by hand where a real terminal is required.
- Done: a coverage matrix in `docs/` maps every README CLI flag, config field, keybinding, mouse action, theme and spellcheck flow to an automated test or a `[USER]` checklist row; automated gaps are closed; the checklist passes on Linux and macOS (OQ-3); every failure is a neb bug.
- Steps: 10A core-engine coverage gaps (`scriptui-core` tests); 10B TUI coverage gaps (`TestBackend` integration tests: keybindings, mouse, modals, preview, find/replace); 10C CLI/config/theme/dict-import coverage gaps; 10D `[USER]` real-terminal checklist run (raw mode restore, bracketed paste, OSC 52, mouse, resize).

**Phase 11 — Full multiagent app audit (read-only review + tooling).**
- Goal: a whole-codebase multiagent audit before CI and release: security/robustness (file I/O and paths, theme/dict import, regex input, panics/`unwrap`s, terminal restore on panic), correctness (Unicode, large files, undo/redo edge cases), performance, dependency licenses/advisories, and code quality.
- Done: an audit report in `docs/` with each finding rated; every finding filed as a pending neb item; `deny.toml` added and `cargo deny check` (advisories + licenses) runs clean locally or with documented exceptions.
- Steps: 11A `[REVIEW]` multiagent audit writes the audit report in `docs/` and files pending neb items; 11B add `deny.toml` and verify `cargo deny check` locally (CI integration follows in Phase 13).

**Phase 12 — Audit and verification fixes (risky: scope set by findings).**
- Goal: fix the neb bugs from Phases 10–11 (and any picked pending items from earlier phases) selected at the Phase 11 review.
- Done: every picked item closed with a test that fails before the fix; unpicked items stay pending with a target version.
- Steps: staged by `/phase-plan 12` from the picked neb items (one step per fix, 1–3 files each).

**Phase 13 — CI & release workflows (risky: only verifiable on GitHub).**
- Goal: GitHub Actions CI on `master` push/PR (fmt, clippy, test, `cargo deny check`, release build) and a tag-triggered release workflow producing Linux x86_64 + macOS arm64 tarballs with SHA256 files.
- Done: both workflow files exist and pass a local syntax gate; `[USER]` pushes `master` and CI goes green; the release workflow is exercised once per OQ-2 before the real tag.
- Steps: 13A CI workflow (`.github/workflows/ci.yml`); 13B tag-triggered release workflow (`.github/workflows/release.yml`); 13C `[USER]` push `master`, confirm CI green, run the release dry run.
- Carries over deferred STEP 8C / TASK-0044. `/phase-plan 13` replaces the old 8C block (its `python3 yaml` POST_GATE is OQ-1).

**Phase 14 — v0.1.0 release cut.**
- Goal: ship `v0.1.0`.
- Done: CHANGELOG date matches the tag date; `master` pushed; annotated tag `v0.1.0` pushed; GitHub release has both tarballs and `.sha256` files.
- Steps: 14A re-stamp `CHANGELOG.md` `[0.1.0]` date and add any Phase 9–12 fixes under it; 14B `[USER]` push `master`, `git tag -a v0.1.0 -m "ScripTUI v0.1.0"`, push the tag, check the release assets.

### Open Questions

- **OQ-1 (Phase 14 — resolved):** PyYAML (`python3 -c 'import yaml'`) is confirmed installed on the host and used for YAML syntax validation in STEP 14D's `POST_GATE`.
- **OQ-2 (Phase 15 — resolved):** `.github/workflows/release.yml` includes a `workflow_dispatch` trigger that runs the full build and packaging matrix and uploads workflow artifacts without creating a GitHub Release; `publish` runs only on `refs/tags/v*`.
- **OQ-3 (Phase 10 — resolved):** `[USER]` real-terminal checklist targets Linux desktop terminals (e.g., GNOME Terminal / Alacritty / Kitty / WezTerm); checklist lives in `docs/functional-verification-matrix.md`.

### Parked

Tracked in neb: `neb list --status pending`. Reviewed at phase end; only picked items become steps.
Medium and low audit findings (`BUG-0014`–`BUG-0016`, `BUG-0026`–`BUG-0033`, `TASK-0049`, `TASK-0057`–`TASK-0059`, `TASK-0064`) remain pending in `neb` for post-Phase-12 triage.

---

## Phase 8 Step Blocks

### STEP 8A: Release Metadata, MIT `LICENSE` & Release Profile Tuning

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 8A: Add root MIT LICENSE, complete Cargo workspace package metadata and [profile.release] tuning (preserving unwinding panic for TerminalGuard), and verify release binary --version output.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.toml
  - crates/scriptui-core/Cargo.toml
  - crates/scriptui-tui/Cargo.toml
  - LICENSE
READ_ONLY_REFS:
  - Cargo.toml:1-9 (workspace.package)
  - crates/scriptui-core/Cargo.toml:1-20
  - crates/scriptui-tui/Cargo.toml:1-19
  - crates/scriptui-tui/src/cli.rs:6-11 (clap version attribute)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do NOT set `panic = "abort"` in `[profile.release]` (TerminalGuard::drop relies on unwinding to restore raw terminal mode on panic).
  - Do NOT modify any Rust source files or Cargo.lock dependencies.

[PRE_GATE]
grep -qE '^version = "0\.1\.0"' Cargo.toml && grep -qE '^license = "MIT"' Cargo.toml

[MUTATION_SPEC]
1. LICENSE:
   - Create root `LICENSE` containing the standard MIT License text with `Copyright (c) 2026 ScripTUI Contributors`.
2. Cargo.toml:
   - Under `[workspace.package]`, add:
     - `repository = "https://github.com/TheInfoMoose/Scriptui"`
     - `readme = "README.md"`
     - `keywords = ["tui", "editor", "markdown", "ratatui", "terminal"]`
     - `categories = ["command-line-utilities", "text-editors"]`
   - Append `[profile.release]` with:
     - `lto = "thin"`
     - `codegen-units = 1`
     - `strip = "symbols"`
3. crates/scriptui-core/Cargo.toml and crates/scriptui-tui/Cargo.toml:
   - Under `[package]`, add:
     - `repository.workspace = true`
     - `readme.workspace = true`
     - `keywords.workspace = true`
     - `categories.workspace = true`

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo build --release && "${CARGO_TARGET_DIR:-target}/release/scriptui" --version | grep -qE '^scriptui 0\.1\.0$' && test -f LICENSE

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 8B: `CHANGELOG.md` (v0.1.0) & `README.md` Installation / License Sections

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 8B: Add Keep-a-Changelog CHANGELOG.md for v0.1.0 and update README.md with Cargo installation instructions, changelog link, and MIT license section.

[SCOPE_LOCK]
ALLOWED_FILES:
  - CHANGELOG.md
  - README.md
READ_ONLY_REFS:
  - README.md:14-43 (Quick Start / Build & Run)
  - README.md:185-193 (Development & Verification)
  - LICENSE:1-21
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not remove or weaken any existing README.md tables or keybinding documentation.

[PRE_GATE]
test -f LICENSE && grep -qE '^## Development & Verification' README.md

[MUTATION_SPEC]
1. CHANGELOG.md:
   - Create `CHANGELOG.md` following Keep a Changelog 1.1.0 and Semantic Versioning 2.0.0.
   - Include `## [0.1.0] - 2026-11-22` with concise `### Added` bullets covering:
     - Headless `scriptui-core` engine: Ropey `DocumentBuffer` with monotonic `doc_id`, multi-buffer `BufferManager`, transactional undo/redo, multi-cursor `SelectionSet`, auto-indent/dedent, literal & regex find/replace, and Unicode display-width + tab-stop soft wrapping.
     - GitHub Flavored Markdown & spellcheck pipeline: `comrak` GFM parsing, `syntect` fenced code block highlighting, live styled Markdown preview, cached per-revision analysis, and embedded `en_US` Hunspell spellcheck with custom locale import (`scriptui dict import`).
     - Ratatui + Crossterm TUI (`scriptui-tui`): CLI (`clap`), `TerminalGuard` with bracketed paste and OSC 52 clipboard sync, 5 built-in retro-futuristic palettes + custom TOML themes, tab bar, line-number gutter, display-cell aligned viewport & mouse routing, split/full Markdown preview pane, inline find/replace bar, command palette, and spellcheck/file/unsaved-changes modals.
     - Packaging & release metadata: MIT `LICENSE`, workspace release profile, and multi-palette `TestBackend` integration test suite.
2. README.md:
   - Under `## Quick Start`, add a `### Install` subsection (before or after `### Build & Run`) showing `cargo install --path crates/scriptui-tui` and verifying with `scriptui --version`.
   - At the end of `README.md` (after `## Development & Verification`), add `## Changelog & License` linking to `[CHANGELOG.md](CHANGELOG.md)` and noting the MIT license in `[LICENSE](LICENSE)`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE '^## \[0\.1\.0\]' CHANGELOG.md && grep -qE 'cargo install --path crates/scriptui-tui' README.md && grep -qE '\[LICENSE\]\(LICENSE\)' README.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 8C: GitHub Actions CI & Tag-Triggered Release Workflows

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 8C: Add GitHub Actions CI workflow (fmt, clippy, test, release build) and tag-triggered release workflow (v* tags building Linux/macOS tarballs with SHA256 checksums).

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/ci.yml
  - .github/workflows/release.yml
READ_ONLY_REFS:
  - Cargo.toml:1-25
  - crates/scriptui-tui/Cargo.toml:1-25
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not hardcode any secrets, tokens, or personal paths (use `${{ secrets.GITHUB_TOKEN }}` / default `GITHUB_TOKEN` permissions only).

[PRE_GATE]
test -f LICENSE && test -f CHANGELOG.md

[MUTATION_SPEC]
1. .github/workflows/ci.yml:
   - Name: `CI`
   - Triggers: `push` on branches `["master"]`, `pull_request` on branches `["master"]`.
   - Permissions: `contents: read`.
   - Job `check` on `ubuntu-latest`:
     - `actions/checkout@v4`
     - `dtolnay/rust-toolchain@stable` with `components: rustfmt, clippy`
     - `Swatinem/rust-cache@v2`
     - Run `cargo fmt --all -- --check`
     - Run `cargo clippy --workspace --all-targets -- -D warnings`
     - Run `cargo test --workspace`
     - Run `cargo build --release`
2. .github/workflows/release.yml:
   - Name: `Release`
   - Triggers: `push` on tags `["v*"]`.
   - Permissions: `contents: write`.
   - Job `build` with `strategy.matrix.include`:
     - `{ os: ubuntu-latest, target: x86_64-unknown-linux-gnu }`
     - `{ os: macos-14, target: aarch64-apple-darwin }`
   - Steps in `build`:
     - `actions/checkout@v4`
     - `dtolnay/rust-toolchain@stable` with `targets: ${{ matrix.target }}`
     - `Swatinem/rust-cache@v2`
     - Build: `cargo build --release --locked --target ${{ matrix.target }} -p scriptui-tui`
     - Package tarball `scriptui-${{ github.ref_name }}-${{ matrix.target }}.tar.gz` containing `target/${{ matrix.target }}/release/scriptui`, `README.md`, `LICENSE`, and `CHANGELOG.md`, plus a `.sha256` checksum file (using `sha256sum` on Linux / `shasum -a 256` on macOS).
     - Upload artifacts with `actions/upload-artifact@v4`.
   - Job `publish` (`needs: build`, `runs-on: ubuntu-latest`):
     - `actions/download-artifact@v4` with `merge-multiple: true` into `dist/`.
     - `softprops/action-gh-release@v2` with `files: dist/*` and `generate_release_notes: true`.

[POST_GATE]
python3 -c 'import yaml; yaml.safe_load(open(".github/workflows/ci.yml")); yaml.safe_load(open(".github/workflows/release.yml"))' && cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 8D: MIT License, Release Metadata and Release Profile

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 8D: Add an MIT LICENSE, inherited release metadata and a tuned [profile.release]; the release binary prints `scriptui 0.1.0` for --version (re-split of deferred STEP 8A).

[SCOPE_LOCK]
ALLOWED_FILES:
  - LICENSE (NEW)
  - Cargo.toml
  - crates/scriptui-core/Cargo.toml
  - crates/scriptui-tui/Cargo.toml
  - crates/scriptui-tui/tests/tui_integration.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/src/cli.rs:6-21 (Cli: `name = "scriptui"`, `version` already derived from CARGO_PKG_VERSION)
  - crates/scriptui-tui/tests/tui_integration.rs:1-21 (imports; `Cli` is already imported from scriptui_tui)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No dependency added, removed or version-changed (Cargo.lock must not change). No change to `[workspace.package] version`, `edition`, `license` or `description`. No `panic` key in any profile. No source file under `src/`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: The repo carries a standard MIT license, both crates inherit complete release metadata from the workspace, and `cargo build --release` produces an optimized, stripped `scriptui` binary whose `--version` output is exactly `scriptui 0.1.0`.

Contract & Behavior:
  1. `LICENSE` (new, repo root): the standard OSI MIT License text, unmodified. First line exactly `MIT License`. Copyright line exactly `Copyright (c) 2026 InfoMoose`.
  2. `Cargo.toml` `[workspace.package]`: keep the four existing keys unchanged; add:
     - `readme = "README.md"`
     - `keywords = ["editor", "markdown", "tui", "terminal", "ratatui"]`
     - `categories = ["text-editors", "command-line-utilities"]`
  3. `Cargo.toml`: add a `[profile.release]` table with exactly these keys: `opt-level = 3`, `lto = true`, `codegen-units = 1`, `strip = true`. Panic strategy stays the default (unwind).
  4. `crates/scriptui-core/Cargo.toml` and `crates/scriptui-tui/Cargo.toml` `[package]`: keep existing keys; add `readme.workspace = true`, `keywords.workspace = true`, `categories.workspace = true`.
  5. `crates/scriptui-tui/tests/tui_integration.rs`: add one integration test (below). Add any `use` it needs (e.g. `clap::Parser`, `clap::error::ErrorKind`); `clap` is already a normal dependency of scriptui-tui, so no Cargo change is needed for it.

Must still work:
  - `cargo build`, `cargo test --workspace` and every existing test in both crates, unchanged.
  - Panic unwinding (terminal restore on panic relies on the default `panic = "unwind"`).
  - `scriptui --help`, the `dict import` subcommand, `--theme` / `--locale` flags (cli.rs is not touched).
  - Cargo.lock unchanged.

Drops: none

Tests:
  - `cli_version_matches_workspace_version`: `Cli::try_parse_from(["scriptui", "--version"])` -> returns `Err(e)` with `e.kind() == ErrorKind::DisplayVersion`, and `e.to_string().trim()` equals `"scriptui 0.1.0"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qx 'MIT License' LICENSE && grep -qx 'Copyright (c) 2026 InfoMoose' LICENSE && grep -qx '\[profile.release\]' Cargo.toml && grep -qx 'lto = true' Cargo.toml && grep -qx 'strip = true' Cargo.toml && grep -qx 'keywords.workspace = true' crates/scriptui-core/Cargo.toml && grep -qx 'keywords.workspace = true' crates/scriptui-tui/Cargo.toml && grep -q 'fn cli_version_matches_workspace_version' crates/scriptui-tui/tests/tui_integration.rs && test "$(cargo run --release -q -p scriptui-tui -- --version)" = 'scriptui 0.1.0'

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 8E: CHANGELOG and README Installation, Releases and License

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 8E: Add CHANGELOG.md with the 0.1.0 entry and add Installation, Releases and License sections to README.md (re-split of deferred STEP 8B).

[SCOPE_LOCK]
ALLOWED_FILES:
  - CHANGELOG.md (NEW)
  - README.md
READ_ONLY_REFS:
  - README.md (all sections: the CHANGELOG lists only features documented here)
  - LICENSE (added by STEP 8D)
  - Cargo.toml ([workspace.package] version, [profile.release])
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No existing README section's heading or text is changed, reordered or removed. No URLs to this project's GitHub repository (none is configured yet).

[PRE_GATE]
test -f LICENSE && grep -qx '\[profile.release\]' Cargo.toml

[MUTATION_SPEC]
Goal: A reader can see what 0.1.0 contains, how to install `scriptui`, how releases are versioned, and that the project is MIT-licensed.

Contract & Behavior:
  1. `CHANGELOG.md` (new, repo root), Keep a Changelog 1.1.0 style:
     - Line 1 exactly `# Changelog`.
     - A short intro stating the format follows Keep a Changelog and the project uses Semantic Versioning.
     - `## [Unreleased]` heading with no entries.
     - `## [0.1.0] - 2026-11-22` heading (date is a placeholder; Phase 13 re-stamps it to the tag date), followed by `### Added` with one bullet per user-facing feature area the README documents: CUA editing with undo/redo and auto-indent, multiple buffers, find/replace (regex) and multi-cursor, GFM Markdown live preview, syntax highlighting, Hunspell spellcheck with bundled `en_US` and `scriptui dict import`, built-in and custom themes, mouse support, CLI options and the configuration file. No feature the README does not document.
     - No link reference definitions (no repository URL exists yet).
  2. `README.md`: insert three new top-level sections; existing content stays byte-identical:
     - `## Installation`, placed directly after the `## Architecture` section and before `## Quick Start`. States that a Rust stable toolchain (via rustup) is required; shows a `bash` fenced block containing exactly `cargo install --path crates/scriptui-tui --locked`; says this installs the `scriptui` binary into `~/.cargo/bin`; shows `scriptui --version` printing `scriptui 0.1.0`. States that prebuilt binaries for Linux x86_64 (`x86_64-unknown-linux-gnu`) and macOS Apple Silicon (`aarch64-apple-darwin`) are planned for GitHub releases; must not claim they are available now.
     - `## Releases`, placed after `## Development & Verification`. States versions follow Semantic Versioning, release builds use the tuned `[profile.release]` (LTO, single codegen unit, stripped), and changes are recorded in `CHANGELOG.md` (relative link `[CHANGELOG.md](CHANGELOG.md)`).
     - `## License`, the last section of the file. States the project is licensed under the MIT License, with relative link `[LICENSE](LICENSE)`.

Must still work:
  - Every existing README section (Architecture through Development & Verification), including the `cargo build --release` comment naming `target/release/scriptui` and the verification commands.
  - Base gate passes (docs-only change).

Drops: none

Tests:
  - None in Rust (docs-only step). POST_GATE greps verify every required heading and the install command.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qx '# Changelog' CHANGELOG.md && grep -qx '## \[Unreleased\]' CHANGELOG.md && grep -qx '## \[0.1.0\] - 2026-11-22' CHANGELOG.md && grep -qx '### Added' CHANGELOG.md && grep -qx '## Installation' README.md && grep -qx '## Releases' README.md && grep -qx '## License' README.md && grep -qx 'cargo install --path crates/scriptui-tui --locked' README.md && grep -q '\[LICENSE\](LICENSE)' README.md && grep -q '\[CHANGELOG.md\](CHANGELOG.md)' README.md && test "$(grep '^## ' README.md | tail -n 1)" = '## License' && test "$(grep -n '^## ' README.md | grep -A1 '## Architecture' | tail -n 1 | cut -d: -f2)" = '## Installation'

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 9 Step Blocks

### STEP 9A: Preview Markdown Soft-Break Line Rendering (`BUG-0012`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 9A: Render markdown soft breaks as line breaks in the live preview so Enter in block quotes, bullets, and paragraphs starts a new preview line (BUG-0012).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/preview.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/preview.rs:841-875 (collect_inline_node, SoftBreak, LineBreak)
  - crates/scriptui-core/src/preview.rs:985-1012 (render_wrapped_tokens)
  - crates/scriptui-core/src/preview.rs:645-660 (render_table HardBreak flattening)
  - crates/scriptui-core/src/preview.rs:392-520 (render_blockquote, render_list)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do NOT modify markdown.rs, indent.rs, or any TUI files.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Pressing Enter in the editor inside block quotes, bullet/ordered lists, or paragraphs renders subsequent lines on separate preview lines with active prefixes preserved instead of collapsing onto the previous line.

Contract & Behavior:
  1. `crates/scriptui-core/src/preview.rs` (`PreviewRenderer::collect_inline_node`):
     - Emit `InlineToken::HardBreak` for `NodeValue::SoftBreak` (matching `NodeValue::LineBreak`) instead of a `" "` `StyledSegment`.
     - Preserve `prefix_stack` across soft breaks (blockquote `"│ "` bars and list-item continuation indent) and keep `render_wrapped_tokens` source-line mapping (`base_source_line + break_idx`) monotonic.
     - Table cell rendering (`render_table`) continues flattening `InlineToken::HardBreak` to a single space `" "`.

Must still work:
  - `preview_renders_tables_tasks_alerts_code_and_breaks` (explicit two-space hard breaks, GFM alerts, task lists, tables, code blocks).
  - `preview_scroll_sync_maps_source_and_preview_lines` (monotonic `source_line_to_preview_line` and `preview_line_to_source_line` roundtrip).
  - `full_gfm_document_highlights_previews_and_spellchecks` in `crates/scriptui-core/tests/markdown_spell_pipeline.rs`.

Drops: none

Tests:
  - `preview_soft_break_in_blockquote_and_bullet_renders_on_new_lines`: call `build_preview("> first quote line\n> second quote line\n\n- bullet line one\n  bullet line two\n\nplain one\nplain two\n", &theme, 80)` -> `plain_lines()` places `"second quote line"` on a later line index than `"first quote line"` (both prefixed with `"│ "`), `"bullet line two"` on a later line index than `"bullet line one"` (with continuation indent rather than `"• "`), and `"plain two"` on a later line index than `"plain one"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn preview_soft_break_in_blockquote_and_bullet_renders_on_new_lines' crates/scriptui-core/src/preview.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 9B: Bundled `en_US` Hunspell Dictionary & Contraction Coverage (`BUG-0013`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 9B: Replace the stub en_US dictionary with the full standard en_US Hunspell dictionary and ensure contractions and standard English words pass spellcheck (BUG-0013).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/assets/dicts/en_US.aff
  - crates/scriptui-core/assets/dicts/en_US.dic
  - crates/scriptui-core/src/spell.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/spell.rs:11-12 (BUNDLED_EN_US_AFF, BUNDLED_EN_US_DIC)
  - crates/scriptui-core/src/spell.rs:211-232 (SpellEngine::is_correct, suggest)
  - crates/scriptui-core/src/spell.rs:234-340 (SpellEngine::check_document)
  - crates/scriptui-core/src/spell.rs:387-393 (is_apostrophe, is_word_char)
  - crates/scriptui-core/tests/markdown_spell_pipeline.rs:6-58
  - crates/scriptui-core/tests/editor_state_pipeline.rs:76-115
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do NOT modify Cargo.toml, Cargo.lock, or any TUI files.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `SpellEngine::default_en_us()` uses a full standard `en_US` Hunspell dictionary so common English words, inflections, and contractions (including `"don't"`, `"emphasized"`, and `"cascade"`) are accepted while genuine misspellings like `"wrld"` and `"documnt"` are still flagged with suggestions.

Contract & Behavior:
  1. `crates/scriptui-core/assets/dicts/en_US.aff` and `crates/scriptui-core/assets/dicts/en_US.dic`:
     - Replace the 712-line stub dictionary with the full standard `en_US` Hunspell dictionary (sourced from `/usr/share/hunspell/en_US.aff` and `/usr/share/hunspell/en_US.dic`, normalized to UTF-8 LF line endings) so `spellbook::Dictionary::new(BUNDLED_EN_US_AFF, BUNDLED_EN_US_DIC)` loads cleanly.
  2. `crates/scriptui-core/src/spell.rs`:
     - `SpellEngine::is_correct`, `SpellEngine::suggest`, and `SpellEngine::check_document` must accept contractions with ASCII `'` and curly `\u{2019}` apostrophes (e.g., `"don't"`, `"don\u{2019}t"`, `"Don't"`), as well as `"emphasized"` and `"cascade"`, while preserving original byte/column spans in `SpellDiagnostic`. If `spellbook` does not fold `\u{2019}` via `ICONV`, normalize `\u{2019}` to `'` when querying the dictionary.

Must still work:
  - `default_en_us_flags_misspelling_and_suggests` (`"hello wrld"` flags `"wrld"` and suggests `"world"`).
  - `spell_skips_code_ranges_and_respects_personal_and_ignore`.
  - `import_and_load_custom_locale_and_reject_traversal`.
  - `full_gfm_document_highlights_previews_and_spellchecks` (`"documnt"` flagged, `"document"` suggested).
  - `soft_wrap_layout_spell_quick_fix_and_preview_sync`.

Drops: none

Tests:
  - `default_en_us_accepts_contractions_and_standard_english_words`: `SpellEngine::default_en_us()` -> `check_document("I don't think you\u{2019}ve emphasized the cascade. Don't stop.", &[])` returns an empty `Vec`, and `is_correct("don't")`, `is_correct("don\u{2019}t")`, `is_correct("emphasized")`, `is_correct("cascade")` all return `true`, while `is_correct("wrld")` returns `false`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn default_en_us_accepts_contractions_and_standard_english_words' crates/scriptui-core/src/spell.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 10 Step Blocks

### STEP 10A: Core-Engine README Coverage Gaps & Curly-Apostrophe Suggest Test (`TASK-0053`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 10A: Add unit/integration tests closing scriptui-core README coverage gaps (full CUA keymap, config flags, navigation/selection/escape) and curly-apostrophe spell suggestions (TASK-0053).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/spell.rs
  - crates/scriptui-core/tests/editor_state_pipeline.rs
READ_ONLY_REFS:
  - README.md:60-72 (Configuration fields and defaults)
  - README.md:111-188 (Keybindings CUA Default)
  - crates/scriptui-core/src/keymap.rs:160-385 (Keymap::default_cua)
  - crates/scriptui-core/src/config.rs:24-84 (AppConfig)
  - crates/scriptui-core/src/editor.rs:245-275,665-760 (EditorState::new, dispatch)
  - crates/scriptui-core/src/spell.rs:237-244 (SpellEngine::suggest)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do NOT modify production logic unless a test exposes a genuine bug (if so, file a pending neb bug rather than changing files outside ALLOWED_FILES). Do NOT weaken any existing test.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Every README-documented CUA keybinding, `AppConfig` option, core navigation/selection/escape action, and `SpellEngine::suggest` with curly apostrophes (`\u{2019}`) is verified by automated tests in `scriptui-core`.

Contract & Behavior:
  1. `crates/scriptui-core/src/spell.rs` (unit tests only):
     - Add `default_en_us_suggests_for_curly_apostrophe_misspelling` covering `SpellEngine::suggest` on a misspelled contraction containing `\u{2019}` (closes `TASK-0053`).
  2. `crates/scriptui-core/tests/editor_state_pipeline.rs` (integration tests only):
     - Add `readme_default_cua_keymap_covers_every_documented_shortcut` asserting `Keymap::default_cua().lookup(...)` maps every shortcut documented in `README.md` (`Ctrl+N`, `Ctrl+O`, `Ctrl+S`, `Ctrl+Shift+S`, `Ctrl+W`, `Ctrl+PageDown`, `Ctrl+PageUp`, `Ctrl+Q`, `Enter`, `Backspace`, `Delete`, `Tab`, `Shift+Tab`/`BackTab`, `Ctrl+C`, `Ctrl+X`, `Ctrl+V`, `Ctrl+A`, `Ctrl+Z`, `Ctrl+Y`, `Ctrl+Shift+Z`, `Esc`, `Ctrl+F`, `Ctrl+H`, `F3`, `Shift+F3`, `Ctrl+Shift+L`, `Ctrl+P`, `F1`, `Ctrl+.`, `Ctrl+Shift+P`, `Alt+P`, `Alt+Z`, `Left`/`Right`/`Up`/`Down`, `Home`/`End`, `PageUp`/`PageDown`, `Shift+Left`/`Shift+Right`/`Shift+Up`/`Shift+Down`, `Shift+Home`/`Shift+End`) to its exact `Action`.
     - Add `config_flags_control_spellcheck_preview_split_and_soft_wrap` verifying `AppConfig::load_or_default` (missing path returns defaults; partial TOML merges defaults; invalid TOML returns `Err`), `spell_enabled = false` yields zero spell diagnostics in `EditorState::active_analysis()`, `preview_split_percent = 35` produces `PreviewMode::Split(35)` on `Action::TogglePreview`, and `Action::ToggleSoftWrap` / `Action::ToggleLineNumbers` flip `config.soft_wrap` / `config.line_numbers`.
     - Add `editor_navigation_selection_cut_find_prev_and_escape_collapse` exercising `SelectAll`, `Cut`, `MoveHome`/`MoveEnd`/`PageUp`/`PageDown`, `SelectLeft`/`SelectRight`/`SelectUp`/`SelectDown`/`SelectHome`/`SelectEnd`, `FindNext`/`FindPrev` wrap-around, and `Action::Escape` collapsing a multi-cursor selection back to one cursor.

Must still work:
  - All existing `scriptui-core` unit and integration tests unchanged.

Drops: none

Tests:
  - `default_en_us_suggests_for_curly_apostrophe_misspelling`: `SpellEngine::default_en_us().suggest("don\u{2019}tt", 5)` -> non-empty suggestions containing `"don't"`.
  - `readme_default_cua_keymap_covers_every_documented_shortcut`: `Keymap::default_cua()` -> every README CUA shortcut resolves to its documented `Action`.
  - `config_flags_control_spellcheck_preview_split_and_soft_wrap`: `AppConfig::load_or_default` on missing/partial/invalid temp files + `EditorState::new` with `spell_enabled = false` and `preview_split_percent = 35` -> zero spell diagnostics on `"wrld"`, `TogglePreview` enters `PreviewMode::Split(35)`, and `ToggleSoftWrap`/`ToggleLineNumbers` toggle config booleans.
  - `editor_navigation_selection_cut_find_prev_and_escape_collapse`: `EditorState::new(AppConfig::default())` with multi-line text -> `SelectEnd` selects to line end, `Cut` removes selection, `FindNext`/`FindPrev` cycle matches in both directions, and `Escape` after `SelectAllOccurrences` collapses `selection().len()` to `1`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn default_en_us_suggests_for_curly_apostrophe_misspelling' crates/scriptui-core/src/spell.rs && grep -qE 'fn readme_default_cua_keymap_covers_every_documented_shortcut' crates/scriptui-core/tests/editor_state_pipeline.rs && grep -qE 'fn config_flags_control_spellcheck_preview_split_and_soft_wrap' crates/scriptui-core/tests/editor_state_pipeline.rs && grep -qE 'fn editor_navigation_selection_cut_find_prev_and_escape_collapse' crates/scriptui-core/tests/editor_state_pipeline.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 10B: TUI End-to-End Coverage Gaps (`TestBackend` Keybindings, Modals, Mouse & Narrow Layout)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 10B: Add TestBackend integration tests in scriptui-tui covering README file/buffer modals, Find/Replace inline shortcuts, editing/OSC52/redo, mouse interactions, and narrow-viewport rendering.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/tests/tui_integration.rs
READ_ONLY_REFS:
  - README.md:111-201 (Keybindings and Mouse Interactions)
  - crates/scriptui-tui/src/app.rs:98-355 (render_frame, handle_key_event, handle_mouse_event, handle_paste_event)
  - crates/scriptui-tui/src/modals.rs:103-310 (spell quick fix, confirm modal, file prompt)
  - crates/scriptui-tui/src/find_bar.rs:1-160 (FindFocus, handle_find_bar_key)
  - crates/scriptui-tui/src/mouse.rs:1-180 (MouseRouter::handle_mouse)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do NOT modify any file under `src/`. Do NOT weaken or remove any existing test in `tui_integration.rs`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: All README-documented interactive TUI workflows (file/buffer lifecycle and dirty confirmation modals, Find/Replace inline shortcuts and F3 navigation, editing/selection/OSC 52 cut & copy/redo/bracketed paste, mouse click/drag/tab/right-click spell/divider resize, and narrow-terminal rendering with long text) are verified through real `TuiApp` event handlers and `TestBackend` rendering.

Contract & Behavior:
  1. `crates/scriptui-tui/tests/tui_integration.rs`:
     - Add 5 integration tests exercising `TuiApp::handle_key_event`, `TuiApp::handle_mouse_event`, `TuiApp::handle_paste_event`, and `TuiApp::render_frame` on `TestBackend`:
       a. `tui_file_buffer_lifecycle_and_dirty_confirm_modals`: tests `Ctrl+N` (new buffer), `Ctrl+PageDown`/`Ctrl+PageUp` (tab switch), `Ctrl+Shift+S` (`SaveAsPrompt` -> type temp file path -> `Enter` writes file to disk), further edit + `Ctrl+S` (saves updated content), `Ctrl+O` (`OpenFilePrompt` -> type second temp file path -> `Enter` loads it), dirty edit + `Ctrl+W` (`ConfirmCloseBuffer` -> `n` keeps buffer, `Ctrl+W` then `y` closes it), dirty edit + `Ctrl+Q` (`ConfirmQuit` -> `n` cancels, `Ctrl+Q` then `y` sets `state.should_quit == true`).
       b. `tui_find_replace_bar_inline_shortcuts_and_f3_navigation`: tests `Ctrl+H` (opens `OverlayMode::Replace`), `Alt+C` (toggles `case_sensitive`), `Alt+W` (toggles `whole_word`), `Alt+R` (toggles `use_regex`), `Tab` / `Shift+Tab` (switches `find_bar.focus`), `Enter` (next match in Find / replace active match in Replace), `Shift+Enter` (previous match), `Ctrl+Enter` (replace all), `Esc` (closes bar), `F3` / `Shift+F3` (navigates matches after closing bar), and `Ctrl+Shift+L` (selects all occurrences as multi-cursors).
       c. `tui_editing_selection_osc52_cut_copy_redo_and_bracketed_paste`: tests `Ctrl+A` (select all), `Ctrl+C` (writes OSC 52 `\x1b]52;c;` sequence to clipboard buffer), `Ctrl+X` (writes OSC 52 and deletes selection), `handle_paste_event` (inserts pasted text), `Ctrl+Z` (undo), `Ctrl+Y` and `Ctrl+Shift+Z` (redo), `Shift+Right` / `Shift+End` / `Shift+Home` (extends selection), `Alt+Z` (toggles `config.soft_wrap`), and `Esc` (collapses multi-cursor to 1).
       d. `tui_mouse_click_drag_tab_right_click_spell_and_split_divider`: renders `TuiApp` on `TestBackend::new(100, 24)` with two tabs and `"hello wrld"` in the active buffer -> left-click inside editor moves caret, left-click + drag + up creates non-empty selection, right-click on `"wrld"` moves caret and opens `OverlayMode::SpellQuickFix`, `Esc` closes modal, left-click on second tab hitbox switches active tab, left-click on preview edge tab opens `PreviewMode::Split(_)`, left-click + drag + up on split divider updates `config.preview_split_percent` clamped within `20..=80`.
       e. `tui_narrow_viewport_and_long_lines_render_without_panic`: renders `TuiApp` on `TestBackend::new(40, 12)` with a 200-character single line containing a misspelling (`"wrld"`) under both `soft_wrap = true` and `soft_wrap = false`, and with each overlay active (`Find`, `CommandPalette`, `SpellQuickFix`) -> every draw succeeds with non-empty rendered cells in the viewport and overlay regions.

Must still work:
  - All existing tests in `crates/scriptui-tui/tests/tui_integration.rs` unchanged and passing.

Drops: none

Tests:
  - `tui_file_buffer_lifecycle_and_dirty_confirm_modals`: `TuiApp::from_cli` + temp dir -> Save As, Save, Open, tab switch, dirty Close/Quit cancel and confirm all produce exact file/buffer/quit states.
  - `tui_find_replace_bar_inline_shortcuts_and_f3_navigation`: `TuiApp::from_cli` with multi-occurrence text -> all Find/Replace inline shortcuts, `F3`/`Shift+F3`, and `Ctrl+Shift+L` update toggles, matches, text, and selections as documented.
  - `tui_editing_selection_osc52_cut_copy_redo_and_bracketed_paste`: `TuiApp::from_cli` -> `Ctrl+C`/`Ctrl+X` emit OSC 52, `Ctrl+Z`/`Ctrl+Y`/`Ctrl+Shift+Z` undo/redo, `Shift+Arrows`/`Home`/`End` extend selection, `Alt+Z` toggles soft wrap, `Esc` collapses multi-cursor.
  - `tui_mouse_click_drag_tab_right_click_spell_and_split_divider`: `TuiApp::render_frame` + `handle_mouse_event` -> editor click/drag, right-click spell quick-fix, tab bar click, preview edge tab click, and split divider drag clamp all succeed.
  - `tui_narrow_viewport_and_long_lines_render_without_panic`: `TestBackend::new(40, 12)` with 200-char line -> renders cleanly across wrap modes and `Find`/`CommandPalette`/`SpellQuickFix` overlays.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn tui_file_buffer_lifecycle_and_dirty_confirm_modals' crates/scriptui-tui/tests/tui_integration.rs && grep -qE 'fn tui_find_replace_bar_inline_shortcuts_and_f3_navigation' crates/scriptui-tui/tests/tui_integration.rs && grep -qE 'fn tui_editing_selection_osc52_cut_copy_redo_and_bracketed_paste' crates/scriptui-tui/tests/tui_integration.rs && grep -qE 'fn tui_mouse_click_drag_tab_right_click_spell_and_split_divider' crates/scriptui-tui/tests/tui_integration.rs && grep -qE 'fn tui_narrow_viewport_and_long_lines_render_without_panic' crates/scriptui-tui/tests/tui_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 10C: CLI Binary, `XDG_CONFIG_HOME`, Config & Custom Theme Coverage (`TASK-0048`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 10C: Add end-to-end CLI binary, XDG_CONFIG_HOME dict-import, multi-file startup, config-driven TUI rendering, and custom TOML theme tests, and read CARGO_PKG_VERSION in the version test (TASK-0048).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/tests/tui_integration.rs
READ_ONLY_REFS:
  - README.md:46-109 (CLI Options, Configuration, Themes, Hunspell Dictionaries)
  - crates/scriptui-tui/src/main.rs:1-38 (dict import CLI path and XDG_CONFIG_HOME)
  - crates/scriptui-tui/src/app.rs:65-91 (TuiApp::from_cli)
  - crates/scriptui-core/src/theme.rs:287-330 (resolve_theme, load_theme_file)
  - crates/scriptui-tui/tests/tui_integration.rs:465-471 (cli_version_matches_workspace_version)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do NOT mutate process-global environment variables (`std::env::set_var`) in tests (use `Command::env` for subprocess isolation so parallel tests cannot race). Do NOT modify `src/` files.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: The compiled `scriptui` binary's `--version`, `--help`, and `dict import` (respecting `XDG_CONFIG_HOME` and rejecting invalid locales), `TuiApp::from_cli` multi-file startup and flag overrides, `line_numbers = false` / `spell_enabled = false` TUI rendering, and custom TOML theme overrides are verified end-to-end, and `cli_version_matches_workspace_version` reads `env!("CARGO_PKG_VERSION")` instead of hardcoding `"0.1.0"` (closes `TASK-0048`).

Contract & Behavior:
  1. `crates/scriptui-tui/tests/tui_integration.rs`:
     - Update `cli_version_matches_workspace_version` to compare `err.to_string().trim()` against `format!("scriptui {}", env!("CARGO_PKG_VERSION"))` (closes `TASK-0048`).
     - Add `cli_binary_version_help_and_dict_import_with_xdg_config_home` invoking `std::process::Command::new(env!("CARGO_BIN_EXE_scriptui"))` with `.env("XDG_CONFIG_HOME", temp_xdg)`:
       - `--version` exits 0 and stdout equals `format!("scriptui {}\n", env!("CARGO_PKG_VERSION"))`.
       - `--help` exits 0 and stdout contains `--theme`, `--locale`, and `dict`.
       - `dict import xx_CLI <dic> <aff>` exits 0, stdout contains `"Imported dictionary for 'xx_CLI'"`, and `<temp_xdg>/scriptui/dicts/xx_CLI.dic` and `xx_CLI.aff` exist with the source contents.
       - `dict import ../bad <dic> <aff>` exits non-zero and stderr is non-empty.
     - Add `cli_startup_opens_multiple_files_and_overrides_config`:
       - Invokes `TuiApp::from_cli` with two temporary Markdown files (`first.md`, `second.md`), `theme: Some("ice_cyan")`, `locale: Some("en_US")` -> opens both buffers in tabs with expected names/contents and sets `state.theme.name == "ice_cyan"`.
       - Constructs a `TuiApp` (or `EditorState::new`) with `AppConfig { line_numbers: false, spell_enabled: false, ..AppConfig::default() }`, inserts `"hello wrld"`, renders on `TestBackend::new(80, 16)` -> `viewport.gutter_width == 0` and `active_analysis().1` (spell diagnostics) is empty.
     - Add `custom_toml_theme_overrides_builtin_and_validates_names`:
       - Writes a valid TOML theme overriding `crt_amber` (with a distinct background RGB such as `{ r = 1, g = 2, b = 3 }`) into `<temp>/themes/crt_amber.toml`, calls `scriptui_core::resolve_theme("crt_amber", &[themes_dir])` -> returns the custom theme's RGB rather than the built-in `#0A0A08`, and `resolve_theme("../escape", &[themes_dir])` returns `Err`.

Must still work:
  - All existing and `STEP 10B` tests in `crates/scriptui-tui/tests/tui_integration.rs` unchanged and passing.

Drops: none

Tests:
  - `cli_version_matches_workspace_version`: `Cli::try_parse_from(["scriptui", "--version"])` -> matches `format!("scriptui {}", env!("CARGO_PKG_VERSION"))`.
  - `cli_binary_version_help_and_dict_import_with_xdg_config_home`: real `scriptui` binary via `Command::new(env!("CARGO_BIN_EXE_scriptui"))` with isolated `XDG_CONFIG_HOME` -> `--version`, `--help`, valid `dict import`, and traversal rejection all behave as documented.
  - `cli_startup_opens_multiple_files_and_overrides_config`: `TuiApp::from_cli` with 2 files + `--theme ice_cyan` -> 2 tabs loaded with `"ice_cyan"`; `line_numbers = false` + `spell_enabled = false` renders with `gutter_width == 0` and zero diagnostics.
  - `custom_toml_theme_overrides_builtin_and_validates_names`: `resolve_theme("crt_amber", &[temp_themes_dir])` -> custom background RGB overrides built-in; `resolve_theme("../escape", ...)` -> `Err`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'CARGO_PKG_VERSION' crates/scriptui-tui/tests/tui_integration.rs && grep -qE 'fn cli_binary_version_help_and_dict_import_with_xdg_config_home' crates/scriptui-tui/tests/tui_integration.rs && grep -qE 'fn cli_startup_opens_multiple_files_and_overrides_config' crates/scriptui-tui/tests/tui_integration.rs && grep -qE 'fn custom_toml_theme_overrides_builtin_and_validates_names' crates/scriptui-tui/tests/tui_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 11 Step Blocks

### STEP 11A: Add `deny.toml` & Verify `cargo deny check` Locally

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 11A: Add workspace root `deny.toml` enforcing RustSec advisories, SPDX license allowlist, dependency bans, and registry sources, verified cleanly with `cargo deny check`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - deny.toml (NEW)
READ_ONLY_REFS:
  - Cargo.toml:1-18 (workspace package metadata and MIT license)
  - crates/scriptui-core/Cargo.toml:1-23 (core dependencies)
  - crates/scriptui-tui/Cargo.toml:1-22 (tui dependencies)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do NOT modify `Cargo.toml`, `Cargo.lock`, Rust source files, or `docs/*`. Do NOT globally disable `unmaintained`, `unsound`, or `yanked` advisory checks.

[PRE_GATE]
command -v cargo-deny >/dev/null

[MUTATION_SPEC]
Goal: Running `cargo deny check` at the workspace root enforces dependency security advisories, SPDX license compliance, wildcard/version bans, and registry source restrictions and exits `0` with every transitive exception explicitly documented.

Contract & Behavior:
  1. `deny.toml` (cargo-deny v2 schema compatible with `cargo-deny 0.20+`):
     - `[graph]`: set `targets` to `["x86_64-unknown-linux-gnu", "aarch64-apple-darwin"]` and `all-features = true`.
     - `[advisories]`:
       - Keep vulnerability, unsound, and yanked advisory checks enabled at default strictness (`deny`).
       - Ignore only the three unmaintained transitive advisories that have no safe upstream upgrade in the current dependency tree, each with a `reason` documenting its crate chain:
         - `RUSTSEC-2025-0141` (`bincode 1.3.3` via `syntect 5.3.0`)
         - `RUSTSEC-2024-0436` (`paste 1.0.15` via `ratatui 0.29.0`)
         - `RUSTSEC-2024-0320` (`yaml-rust 0.4.5` via `syntect 5.3.0`)
     - `[licenses]`:
       - Set `confidence-threshold = 0.8`.
       - Allow only the SPDX licenses present in the workspace dependency graph: `"MIT"`, `"Apache-2.0"`, `"Apache-2.0 WITH LLVM-exception"`, `"BSD-2-Clause"`, `"BSD-3-Clause"`, `"0BSD"`, `"BSL-1.0"`, `"Zlib"`, `"Unlicense"`, `"Unicode-3.0"`, and `"MPL-2.0"` (with an inline comment noting `"MPL-2.0"` is for `spellbook`, file-level weak copyleft).
     - `[bans]`:
       - `multiple-versions = "warn"`
       - `wildcards = "deny"`
       - `highlight = "all"`
     - `[sources]`:
       - `unknown-registry = "deny"`
       - `unknown-git = "deny"`
       - `allow-registry = ["https://github.com/rust-lang/crates.io-index"]`
       - `allow-git = []`

Must still work:
  - `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` continue to pass unchanged.

Drops: none

Tests:
  - `cargo deny check` (advisories, licenses, bans, sources): executed against the workspace `Cargo.lock` -> exits `0` with zero unapproved licenses, zero disallowed sources, and zero unacknowledged advisories.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo deny check && grep -qE 'RUSTSEC-2025-0141' deny.toml && grep -qE 'RUSTSEC-2024-0436' deny.toml && grep -qE 'RUSTSEC-2024-0320' deny.toml && grep -qE '"MPL-2.0"' deny.toml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 12 Step Blocks

### STEP 12A: `deny.toml`, Workspace Release Metadata & Third-Party License Notice (`TASK-0060`, `TASK-0061`, `TASK-0062`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 12A: Add workspace `deny.toml`, `THIRD_PARTY_LICENSES.md`, `repository`/`rust-version` metadata, and pinned `scriptui-core` version in `scriptui-tui/Cargo.toml` so `cargo deny check` passes cleanly (re-split of deferred STEP 11A).

[SCOPE_LOCK]
ALLOWED_FILES:
  - deny.toml (NEW)
  - THIRD_PARTY_LICENSES.md (NEW)
  - Cargo.toml
  - crates/scriptui-core/Cargo.toml
  - crates/scriptui-tui/Cargo.toml
READ_ONLY_REFS:
  - Cargo.toml:1-18 (workspace.package)
  - crates/scriptui-core/Cargo.toml:1-23
  - crates/scriptui-tui/Cargo.toml:1-22 (scriptui-core path dep on line 16)
  - LICENSE:1-21
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do NOT modify `Cargo.lock`, any Rust source files, or `docs/*`. Do NOT globally disable `unmaintained`, `unsound`, or `yanked` advisory checks.

[PRE_GATE]
command -v cargo-deny >/dev/null

[MUTATION_SPEC]
Goal: `cargo deny check` passes with zero errors at the workspace root, both crates inherit `repository` and `rust-version`, and third-party license attributions for bundled dictionaries and `spellbook` (`MPL-2.0`) are documented in `THIRD_PARTY_LICENSES.md`.

Contract & Behavior:
  1. `Cargo.toml` `[workspace.package]`: keep all existing keys unchanged; add:
     - `repository = "https://github.com/TheInfoMoose/Scriptui"`
     - `rust-version = "1.80"`
  2. `crates/scriptui-core/Cargo.toml` and `crates/scriptui-tui/Cargo.toml` `[package]`: keep existing keys; add `repository.workspace = true` and `rust-version.workspace = true`.
  3. `crates/scriptui-tui/Cargo.toml` `[dependencies]`: update `scriptui-core` to `{ version = "0.1.0", path = "../scriptui-core" }` so `cargo-deny` wildcard checks pass.
  4. `deny.toml` (cargo-deny v2 schema compatible with `cargo-deny 0.20+`):
     - `[graph]`: `targets = ["x86_64-unknown-linux-gnu", "aarch64-apple-darwin"]`, `all-features = true`.
     - `[advisories]`: keep vulnerability, unsound, and yanked checks at default strictness; ignore only the three unmaintained transitive advisories with explicit `reason` strings naming their crate chains: `RUSTSEC-2025-0141` (`bincode 1.3.3` via `syntect 5.3.0`), `RUSTSEC-2024-0436` (`paste 1.0.15` via `ratatui 0.29.0`), `RUSTSEC-2024-0320` (`yaml-rust 0.4.5` via `syntect 5.3.0`).
     - `[licenses]`: `confidence-threshold = 0.8`; allow only `"MIT"`, `"Apache-2.0"`, `"Apache-2.0 WITH LLVM-exception"`, `"BSD-2-Clause"`, `"BSD-3-Clause"`, `"0BSD"`, `"BSL-1.0"`, `"Zlib"`, `"Unlicense"`, `"Unicode-3.0"`, and `"MPL-2.0"` (comment noting `spellbook` file-level weak copyleft).
     - `[bans]`: `multiple-versions = "warn"`, `wildcards = "deny"`, `highlight = "all"`.
     - `[sources]`: `unknown-registry = "deny"`, `unknown-git = "deny"`, `allow-registry = ["https://github.com/rust-lang/crates.io-index"]`, `allow-git = []`.
  5. `THIRD_PARTY_LICENSES.md` (new, repo root):
     - Document third-party notices for:
       - `crates/scriptui-core/assets/dicts/en_US.aff` and `en_US.dic` (SCOWL / Hunspell `en_US` English dictionary, BSD/MIT-style permissive copyright notice).
       - `spellbook` crate (`MPL-2.0`, Mozilla Public License 2.0, file-level weak copyleft).
     - Must not contain local host filesystem paths.

Must still work:
  - `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass unchanged.
  - `Cargo.lock` remains unchanged.

Drops: none

Tests:
  - `cargo deny check`: executed at workspace root against `Cargo.lock` -> exits `0` with zero unapproved licenses, zero wildcard errors, zero disallowed sources, and zero unacknowledged advisories.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo deny check && test -f THIRD_PARTY_LICENSES.md && grep -qE 'MPL-2\.0' THIRD_PARTY_LICENSES.md && grep -qE 'en_US' THIRD_PARTY_LICENSES.md && grep -qE '^rust-version = "1\.80"' Cargo.toml && grep -qE '^repository = "https://github\.com/TheInfoMoose/Scriptui"' Cargo.toml && grep -qE 'scriptui-core = \{ version = "0\.1\.0", path = "\.\./scriptui-core" \}' crates/scriptui-tui/Cargo.toml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 12B: UTF-8 Safe Task-List Parsing, `O_EXCL` Atomic File I/O & Buffer Helpers (`BUG-0017`, `BUG-0020` part 1, `BUG-0025`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 12B: Fix UTF-8 slice panic in `indent::parse_task_list`, enforce `O_EXCL` unique temp files in atomic saves and locale import, guard no-op `apply_insert` dirtying, and add `DocumentBuffer::empty_with_path`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/indent.rs
  - crates/scriptui-core/src/buffer.rs
  - crates/scriptui-core/src/spell.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/indent.rs:74-96 (parse_task_list)
  - crates/scriptui-core/src/buffer.rs:38-145,268-288 (empty, save_atomic, apply_insert)
  - crates/scriptui-core/src/spell.rs:59-110,355-396 (PersonalDictionary::save_to_file, import_locale_files)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do NOT add new external crates or change existing public method signatures.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Multi-byte UTF-8 lines never panic on Enter, atomic saves and dictionary imports create unique temp files with `O_EXCL` (`create_new(true)`) so symlinks/collisions cannot be overwritten, empty no-op inserts leave `dirty` unchanged, and `DocumentBuffer::empty_with_path` constructs a clean named buffer.

Contract & Behavior:
  1. `crates/scriptui-core/src/indent.rs` (`parse_task_list`):
     - Never slice `&trimmed[1..6]` without checking UTF-8 char boundaries or using safe prefix matching (e.g., `trimmed[1..].strip_prefix(" [ ] ")` / `" [x] "` / `" [X] "`).
     - Lines where a multi-byte UTF-8 character straddles byte offset 6 (e.g., `"-    é"`, `"- é"`, `"*  日本語"`) must not panic and must fall through to normal unordered-bullet or plain-newline handling.
  2. `crates/scriptui-core/src/buffer.rs`:
     - Add `pub fn empty_with_path(path: PathBuf) -> Self`: creates an empty buffer with `path: Some(path)`, `dirty: false`, `last_disk_mtime: None`, `selection: SelectionSet::point(0)`, `revision: 0`, and a fresh `doc_id`.
     - `DocumentBuffer::apply_insert`: set `self.dirty = true` and increment `self.revision` ONLY when at least one edit actually changed content (`edit.start < edit.end || !text.is_empty()`). A no-op insert (`""` with point cursor(s)) leaves `dirty` and `revision` unchanged.
     - `DocumentBuffer::save_atomic`: create the sibling temp file using `OpenOptions::new().write(true).create_new(true)` (`O_EXCL`) with a unique name combining PID and a monotonic atomic counter (retrying on `ErrorKind::AlreadyExists` up to a bounded retry limit before returning `ScriptuiError::Io`). Remove the temp file on write/sync/rename error.
  3. `crates/scriptui-core/src/spell.rs`:
     - `PersonalDictionary::save_to_file`: use `OpenOptions::new().write(true).create_new(true)` (`O_EXCL`) with a unique temp filename (PID + atomic counter, bounded retry on `AlreadyExists`), `flush` + `sync_all`, and atomic `fs::rename`, cleaning up the temp file on error.
     - `import_locale_files`: write both `{locale}.dic` and `{locale}.aff` via `O_EXCL` unique temp files in `dest_dir` (`flush` + `sync_all`) before renaming into place; clean up any temp files on failure so partial/corrupted files are not left behind.

Must still work:
  - All existing `indent.rs`, `buffer.rs`, and `spell.rs` unit tests (including task list continuation, empty task list clearing, `save_atomic`, `PersonalDictionary::save_to_file`, and `import_locale_files`).

Drops: none

Tests:
  - `task_list_multibyte_utf8_at_byte_six_does_not_panic` (in `indent.rs`): `compute_enter_outcome("-    é", IndentConfig::default(), true)` and `compute_enter_outcome("-   é", IndentConfig::default(), true)` -> does not panic and returns `EnterOutcome::Insert("\n- ".to_string())`.
  - `empty_insert_does_not_mark_buffer_dirty_and_empty_with_path_is_clean` (in `buffer.rs`): `DocumentBuffer::empty_with_path(PathBuf::from("new.md"))` -> `is_dirty() == false`, `path() == Some(Path::new("new.md"))`, and `apply_insert("")` with point selection keeps `is_dirty() == false` and `revision() == 0`.
  - `save_atomic_skips_preexisting_temp_collision_with_o_excl` (in `buffer.rs`): `save_atomic()` writes target content cleanly even if a stale `.scriptui.tmp.*` file exists in the same directory, leaving no leftover temp files.
  - `personal_dict_and_locale_import_use_atomic_o_excl_writes` (in `spell.rs`): `PersonalDictionary::save_to_file` and `import_locale_files` succeed cleanly into a temp directory and leave no leftover `.tmp` files behind.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn empty_with_path' crates/scriptui-core/src/buffer.rs && grep -qE 'create_new\(true\)' crates/scriptui-core/src/buffer.rs && grep -qE 'create_new\(true\)' crates/scriptui-core/src/spell.rs && grep -qE 'fn task_list_multibyte_utf8_at_byte_six_does_not_panic' crates/scriptui-core/src/indent.rs && grep -qE 'fn empty_insert_does_not_mark_buffer_dirty_and_empty_with_path_is_clean' crates/scriptui-core/src/buffer.rs && grep -qE 'fn personal_dict_and_locale_import_use_atomic_o_excl_writes' crates/scriptui-core/src/spell.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 12C: Clean-Point Undo `dirty` Tracking, Internal `Ctrl+V` Clipboard & `EditorState::new_with_dirs` (`BUG-0019`, `BUG-0020` part 2, `BUG-0018` core)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 12C: Track clean-point save depth in `UndoStack` (wired into Save/SaveAs), implement internal clipboard for `Action::Copy`/`Cut`/`Paste`, and add `EditorState::new_with_dirs` for custom themes and spell locales.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/history.rs
  - crates/scriptui-core/src/editor.rs
  - crates/scriptui-tui/src/modals.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/history.rs:12-80 (UndoStack)
  - crates/scriptui-core/src/editor.rs:225-275,619-649,719-733 (EditorState::new, Save, Undo/Redo, Cut/Copy/Paste)
  - crates/scriptui-core/src/buffer.rs:165-172 (is_dirty, set_dirty)
  - crates/scriptui-core/src/theme.rs:306-330 (resolve_theme)
  - crates/scriptui-core/src/spell.rs:195-215 (SpellEngine::load_locale)
  - crates/scriptui-tui/src/modals.rs:285-307 (SaveAsPrompt Enter)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do NOT break `EditorState::new(config)` or existing `UndoStack` method signatures.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Undoing back to the initial or last-saved state clears `DocumentBuffer::is_dirty()`, `Action::Copy`/`Cut`/`Paste` work through an internal editor clipboard, and `EditorState::new_with_dirs` resolves custom themes and non-default spell locales from configured directories with visible fallback warnings.

Contract & Behavior:
  1. `crates/scriptui-core/src/history.rs` (`UndoStack`):
     - Track the saved stack depth (`saved_depth: Option<usize>`, initialized to `Some(0)` in `UndoStack::new` and reset to `Some(0)` in `UndoStack::clear`).
     - Add `pub fn mark_saved(&mut self)` (sets `saved_depth = Some(self.undo_entries.len())`) and `pub fn is_at_saved_state(&self) -> bool` (returns `self.saved_depth == Some(self.undo_entries.len())`).
     - In `record`: if `saved_depth` is `Some(d)` and `d > self.undo_entries.len()` (branching after undoing past the saved point), set `saved_depth = None`. When `undo_entries.len() > self.max_entries` evicts index 0, decrement `saved_depth` by 1 if `d > 0`, or set `saved_depth = None` if `d == 0`.
     - In `undo` and `redo`: after applying raw edits and restoring selection, call `buf.set_dirty(!self.is_at_saved_state())`.
  2. `crates/scriptui-core/src/editor.rs` (`EditorState`):
     - Add `pub fn new_with_dirs(config: AppConfig, theme_dirs: &[PathBuf], dict_dirs: &[PathBuf]) -> ScriptuiResult<Self>`:
       - Resolve `config.theme` via `resolve_theme(&config.theme, theme_dirs)`. On `Err`, fall back to `default_theme()?` and record a non-fatal warning in `status_message` naming the missing/invalid theme.
       - When `config.spell_enabled` is `true`, if `config.spell_locale.is_empty()` or `config.spell_locale == "en_US"`, load `SpellEngine::default_en_us().ok()`; otherwise call `SpellEngine::load_locale(&config.spell_locale, dict_dirs)` and on `Err`, fall back to `SpellEngine::default_en_us().ok()` while recording a non-fatal warning in `status_message` naming the locale.
     - Keep `pub fn new(config: AppConfig) -> ScriptuiResult<Self>` delegating to `Self::new_with_dirs(config, &[], &[])`.
     - Add internal clipboard storage on `EditorState` with `pub fn clipboard(&self) -> &str` and `pub fn set_clipboard(&mut self, text: impl Into<String>)`.
     - In `EditorState::dispatch`:
       - `Action::Save`: after `save_atomic()?`, call `active.history.mark_saved()`.
       - `Action::Copy`: if `self.selected_text()` is non-empty, store it in `self.clipboard`.
       - `Action::Cut`: if `self.selected_text()` is non-empty, store it in `self.clipboard` before calling `self.handle_delete(true)`.
       - `Action::Paste`: if `!self.clipboard.is_empty()`, clone and insert it via `self.insert_text(&text)`.
  3. `crates/scriptui-tui/src/modals.rs` (`handle_file_prompt_key`):
     - In `OverlayMode::SaveAsPrompt` `KeyCode::Enter`: after `save_as_atomic(...)` succeeds, call `active.history.mark_saved()`.

Must still work:
  - All existing `history.rs`, `editor.rs`, `modals.rs`, and `tui_integration.rs` tests.
  - `EditorState::new(config)` behavior for built-in themes and `en_US` spellcheck.

Drops: none

Tests:
  - `undo_back_to_initial_or_saved_state_clears_dirty_flag` (in `history.rs`): edit -> `is_dirty() == true` -> `undo()` -> `is_dirty() == false` -> `redo()` -> `is_dirty() == true`; then `mark_saved()` + `buf.set_dirty(false)` -> second edit -> `is_dirty() == true` -> `undo()` -> `is_dirty() == false`; undoing past saved point and recording a new edit makes `is_at_saved_state() == false`.
  - `editor_copy_cut_and_paste_roundtrip_via_internal_clipboard` (in `editor.rs`): insert `"hello world"`, select `"hello"`, `dispatch(Action::Copy)`, move to end, `dispatch(Action::Paste)` -> `"hello worldhello"`; select `"world"`, `dispatch(Action::Cut)`, `dispatch(Action::Paste)` -> restores `"world"` and records undoable transactions.
  - `editor_new_with_dirs_loads_custom_theme_and_locale_or_warns` (in `editor.rs`): temp theme TOML and temp locale `.dic`/`.aff` in `theme_dirs`/`dict_dirs` -> `EditorState::new_with_dirs` loads both without warnings; unknown theme/locale falls back to defaults and sets `status_message.is_some()`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn mark_saved' crates/scriptui-core/src/history.rs && grep -qE 'pub fn new_with_dirs' crates/scriptui-core/src/editor.rs && grep -qE 'pub fn clipboard' crates/scriptui-core/src/editor.rs && grep -qE 'mark_saved\(\)' crates/scriptui-tui/src/modals.rs && grep -qE 'fn undo_back_to_initial_or_saved_state_clears_dirty_flag' crates/scriptui-core/src/history.rs && grep -qE 'fn editor_copy_cut_and_paste_roundtrip_via_internal_clipboard' crates/scriptui-core/src/editor.rs && grep -qE 'fn editor_new_with_dirs_loads_custom_theme_and_locale_or_warns' crates/scriptui-core/src/editor.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 12D: Startup Config/Theme/Locale Wiring, CLI New-File Creation, Custom-Theme Palette & `KeyEventKind::Repeat` (`BUG-0018`, `BUG-0019` TUI, `BUG-0021`, `BUG-0022`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 12D: Wire TuiApp startup to load custom themes/locales and warn on bad config.toml, open non-existent CLI paths as clean named buffers, list custom themes in CommandPalette, accept `KeyEventKind::Repeat`, and forward `Action::Copy` to `EditorState`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/buffers.rs
  - crates/scriptui-tui/src/app.rs
  - crates/scriptui-tui/src/palette.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/buffers.rs:106-152 (BufferManager::open_file)
  - crates/scriptui-core/src/buffer.rs:38-65 (DocumentBuffer::empty_with_path)
  - crates/scriptui-core/src/editor.rs:245-275 (EditorState::new_with_dirs)
  - crates/scriptui-tui/src/app.rs:65-100,172-268 (from_cli, refresh_palette_entries, handle_key_event)
  - crates/scriptui-tui/src/palette.rs:30-105 (discover_installed_locales, build_palette_entries)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do NOT break `BufferManager::open_file` or `build_palette_entries(extra_locales)` signatures.

[PRE_GATE]
grep -qE 'pub fn empty_with_path' crates/scriptui-core/src/buffer.rs && grep -qE 'pub fn new_with_dirs' crates/scriptui-core/src/editor.rs

[MUTATION_SPEC]
Goal: Launching `scriptui` with a non-existent file creates a clean named buffer ready to save, `--theme`/`--locale` and `config.toml` resolve custom themes/dictionaries and surface config parse warnings, custom themes appear in the command palette, held keys (`KeyEventKind::Repeat`) repeat normally, and `Ctrl+C` + `Ctrl+V` works end-to-end in `TuiApp`.

Contract & Behavior:
  1. `crates/scriptui-core/src/buffers.rs` (`BufferManager`):
     - Add `pub fn open_or_create_file(&mut self, path: &Path) -> ScriptuiResult<BufferId>`:
       - Calls `self.open_file(path)`; if that returns `Err(ScriptuiError::Io { source, .. })` with `source.kind() == io::ErrorKind::NotFound`, creates a clean `DocumentBuffer::empty_with_path(path.to_path_buf())`, reusing the initial empty untitled buffer if appropriate (matching `open_file`'s `replace_initial` rule) and deduplicating against any already-open buffer with the same `path`.
       - Non-`NotFound` I/O errors (e.g., permission denied, directory path) still return `Err`.
  2. `crates/scriptui-tui/src/palette.rs`:
     - Add `pub fn discover_custom_themes(theme_dirs: &[PathBuf]) -> Vec<String>`: scans `theme_dirs` for valid `*.toml` files (stem passes safe theme identifier rules, sorted and deduplicated).
     - Add `pub fn build_palette_entries_with_themes(extra_themes: &[String], extra_locales: &[String]) -> Vec<PaletteEntry>`: includes all built-in themes plus any non-duplicate `extra_themes` as `PaletteItemKind::Theme(name)` entries (`id: format!("theme.{name}")`, `label: format!("Theme: {name}")`).
     - Keep `pub fn build_palette_entries(extra_locales: &[String]) -> Vec<PaletteEntry>` delegating to `build_palette_entries_with_themes(&[], extra_locales)`.
  3. `crates/scriptui-tui/src/app.rs` (`TuiApp`):
     - `TuiApp::from_cli`:
       - Compute `config_dir = AppConfig::default_config_dir()`, `theme_dirs = [config_dir.join("themes")]`, `dict_dirs = [config_dir.join("dicts")]`.
       - Load `config_path = config_dir.join("config.toml")` via `AppConfig::load_or_default(&config_path)`. On `Err(err)`, fall back to `AppConfig::default()` and preserve a visible warning string (`format!("Config error ({}): {err}", config_path.display())`) to store in `state.status_message` (joining with any theme/locale warning if both occur).
       - Initialize `EditorState::new_with_dirs(config, &theme_dirs, &dict_dirs)?`.
       - Open each path in `&cli.files` via `state.buffers.open_or_create_file(path)?`.
     - `TuiApp::refresh_palette_entries`: discover custom themes from `config_dir.join("themes")` alongside locales from `config_dir.join("dicts")` and call `build_palette_entries_with_themes(&custom_themes, &locales)`.
     - `TuiApp::handle_key_event`:
       - Accept `KeyEventKind::Press | KeyEventKind::Repeat` (return `Ok(())` only for `KeyEventKind::Release` / other kinds).
       - In the `Action::Copy` match arm, call `self.state.dispatch(Action::Copy)?;` in addition to emitting OSC 52 so `Ctrl+C` populates the internal clipboard for `Ctrl+V`.

Must still work:
  - All existing `buffers.rs`, `palette.rs`, `app.rs`, and `tui_integration.rs` tests (including OSC 52 copy/cut, CLI startup with existing files, and `KeyEventKind::Release` being ignored).

Drops: none

Tests:
  - `open_or_create_file_creates_clean_named_buffer_for_missing_path` (in `buffers.rs`): `BufferManager::open_or_create_file(&nonexistent_path)` -> succeeds, replaces initial empty untitled tab, `is_dirty() == false`, `path() == Some(&nonexistent_path)`, and second call with same path deduplicates to the same `BufferId`.
  - `discover_custom_themes_and_palette_entries_include_custom_toml` (in `palette.rs`): temp dir with `solarized.toml` -> `discover_custom_themes` returns `["solarized"]` and `build_palette_entries_with_themes` contains `PaletteItemKind::Theme("solarized")`.
  - `tui_app_handles_repeat_keys_ctrl_c_v_and_nonexistent_cli_file` (in `app.rs`): `TuiApp::from_cli` with a non-existent temp file path succeeds with a clean named buffer; sending `KeyEventKind::Repeat` character `'a'` inserts `'a'` while `KeyEventKind::Release` is ignored; `Ctrl+A` + `Ctrl+C` + `End` + `Ctrl+V` duplicates the text and emits OSC 52.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn open_or_create_file' crates/scriptui-core/src/buffers.rs && grep -qE 'pub fn discover_custom_themes' crates/scriptui-tui/src/palette.rs && grep -qE 'pub fn build_palette_entries_with_themes' crates/scriptui-tui/src/palette.rs && grep -qE 'KeyEventKind::Repeat' crates/scriptui-tui/src/app.rs && grep -qE 'fn open_or_create_file_creates_clean_named_buffer_for_missing_path' crates/scriptui-core/src/buffers.rs && grep -qE 'fn discover_custom_themes_and_palette_entries_include_custom_toml' crates/scriptui-tui/src/palette.rs && grep -qE 'fn tui_app_handles_repeat_keys_ctrl_c_v_and_nonexistent_cli_file' crates/scriptui-tui/src/app.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 12E: Static `SyntaxSet` Caching & Revision-Keyed Preview Pane Cache (`BUG-0023`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 12E: Cache syntect's default `SyntaxSet` in a process-wide `LazyLock` and cache `PreviewDocument` inside `PreviewPaneState` keyed by `(doc_id, revision, theme_name, width)` to eliminate per-frame rebuilds.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/highlight.rs
  - crates/scriptui-tui/src/preview_pane.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/highlight.rs:80-130 (CodeHighlighter)
  - crates/scriptui-core/src/preview.rs:15-50 (PreviewDocument, build_preview)
  - crates/scriptui-tui/src/preview_pane.rs:10-70 (PreviewPaneState, render_preview_pane)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do NOT change `render_preview_pane`'s function signature or `CodeHighlighter::new()` / `highlight_block()` signatures.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Creating `CodeHighlighter::new()` reuses a single lazily initialized process-wide `SyntaxSet`, and `render_preview_pane` reuses its cached `PreviewDocument` across frames whenever the active document id, revision, theme name, and preview inner width are unchanged.

Contract & Behavior:
  1. `crates/scriptui-core/src/highlight.rs` (`CodeHighlighter`):
     - Store `SyntaxSet::load_defaults_newlines()` in a `static DEFAULT_SYNTAX_SET: LazyLock<SyntaxSet>` (or `OnceLock<SyntaxSet>`).
     - `CodeHighlighter` borrows `&'static SyntaxSet` so `CodeHighlighter::new()` performs zero deserialization after first initialization.
     - Expose `pub fn syntax_set_ptr(&self) -> *const SyntaxSet` (or `#[cfg(test)]` / `pub` helper) so unit tests can assert two `CodeHighlighter::new()` instances share the identical `SyntaxSet` allocation.
  2. `crates/scriptui-tui/src/preview_pane.rs` (`PreviewPaneState`, `render_preview_pane`):
     - Keep `pub scroll_line`, `pub total_lines`, `pub viewport_height`, `pub sync_enabled` and `Default` / `Debug` / `Clone` on `PreviewPaneState`.
     - Add an internal cache storing `(doc_id: u64, doc_revision: u64, theme_name: String, inner_width: usize, preview_doc: PreviewDocument)` and a counter `rebuild_count: u64` with `pub fn rebuild_count(&self) -> u64`.
     - In `render_preview_pane`: only call `state.build_active_preview(inner_width)` and increment `rebuild_count` when the cache is empty or any of `(doc_id, doc_revision, state.theme.name, inner_width)` changed; otherwise render directly from the cached `PreviewDocument` (still updating scroll sync for `editor_top_source_line` and `viewport_height`).

Must still work:
  - All existing `highlight.rs`, `preview_pane.rs`, and `tui_integration.rs` tests, including narrow preview rendering (`area.width < 2 || area.height < 2` early return) and scroll sync when `editor_top_source_line` changes without a document edit.

Drops:
  - `PreviewPaneState` no longer derives `Copy`, `PartialEq`, or `Eq` (it now owns the cached `PreviewDocument`; no callers in the workspace rely on `Copy` or `PartialEq` for `PreviewPaneState`).

Tests:
  - `code_highlighter_reuses_static_syntax_set` (in `highlight.rs`): two `CodeHighlighter::new()` instances share the same `SyntaxSet` pointer and both highlight a Rust snippet identically.
  - `render_preview_pane_caches_until_doc_theme_or_width_changes` (in `preview_pane.rs`): rendering the same `EditorState` twice at `(60, 16)` keeps `pane_state.rebuild_count() == 1` even when `editor_top_source_line` changes; inserting text increments `rebuild_count()` to `2`; changing `area.width` to `40` increments `rebuild_count()` to `3`; changing `state.theme` increments `rebuild_count()` to `4`; rendering at `(40, 16)` again keeps `rebuild_count() == 4`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'LazyLock|OnceLock' crates/scriptui-core/src/highlight.rs && grep -qE 'pub fn rebuild_count' crates/scriptui-tui/src/preview_pane.rs && grep -qE 'fn code_highlighter_reuses_static_syntax_set' crates/scriptui-core/src/highlight.rs && grep -qE 'fn render_preview_pane_caches_until_doc_theme_or_width_changes' crates/scriptui-tui/src/preview_pane.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 12F: Unix Signal Handling (`SIGTERM`/`SIGHUP`/`SIGTSTP`) & Alt-Screen Exit Error Ordering (`BUG-0024`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 12F: Register Unix `SIGTERM`/`SIGHUP`/`SIGTSTP` signal flags in `TerminalGuard`, poll them in `TuiApp::run_event_loop` for clean terminal restore/suspend, and drop `TerminalGuard` before printing exit errors in `main.rs`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/Cargo.toml
  - Cargo.lock
  - crates/scriptui-tui/src/terminal.rs
  - crates/scriptui-tui/src/app.rs
  - crates/scriptui-tui/src/main.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/Cargo.toml:15-22 (dependencies; signal-hook 0.3.18 is already in Cargo.lock)
  - crates/scriptui-tui/src/terminal.rs:19-76 (TerminalGuard, restore_terminal_best_effort)
  - crates/scriptui-tui/src/app.rs:380-418 (run_event_loop)
  - crates/scriptui-tui/src/main.rs:31-53 (TerminalGuard::enter, run_event_loop, error exit)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do NOT add any crate not already present in `Cargo.lock` (`signal-hook = "0.3"` only under `[target.'cfg(unix)'.dependencies]`). Do NOT weaken `deny.toml`.

[PRE_GATE]
test -f deny.toml && command -v cargo-deny >/dev/null

[MUTATION_SPEC]
Goal: Receiving `SIGTERM` or `SIGHUP` exits the event loop cleanly so `TerminalGuard::drop` restores the terminal, `SIGTSTP` restores the terminal before suspending and re-enters TUI mode on resume, and any `run_event_loop` error is printed to stderr only after `TerminalGuard` has dropped and left the alternate screen.

Contract & Behavior:
  1. `crates/scriptui-tui/Cargo.toml` and `Cargo.lock`:
     - Add `[target.'cfg(unix)'.dependencies]` with `signal-hook = "0.3"` (matching `signal-hook 0.3.18` already in `Cargo.lock`; `cargo deny check` must still exit `0`).
  2. `crates/scriptui-tui/src/terminal.rs`:
     - Introduce a small helper `SignalFlags` (containing `terminate: Arc<AtomicBool>` and `suspend: Arc<AtomicBool>`) with testable methods `should_terminate(&self) -> bool` and `take_suspend(&self) -> bool` (`swap(false, Ordering::SeqCst)`).
     - On `#[cfg(unix)]`, `TerminalGuard::enter` registers `signal_hook::flag::register` for `SIGTERM` and `SIGHUP` -> `terminate`, and `SIGTSTP` -> `suspend`, storing the `SigId`s and unregistering them in `TerminalGuard::drop` alongside `restore_terminal_best_effort()`. On non-Unix targets, `SignalFlags` stays `false` (no-op).
     - Expose on `TerminalGuard`:
       - `pub fn should_terminate(&self) -> bool`
       - `pub fn handle_suspend_if_requested(&mut self) -> io::Result<bool>`: if `take_suspend()` is `true`, on Unix restores the terminal (`restore_terminal_best_effort()`), raises `SIGSTOP` (`signal_hook::low_level::raise(signal_hook::consts::SIGSTOP)`), and upon `SIGCONT` resume re-enables raw mode, alt screen, mouse capture, bracketed paste, and calls `self.terminal.clear()?`, returning `Ok(true)`; returns `Ok(false)` when no suspend was requested.
  3. `crates/scriptui-tui/src/app.rs` (`TuiApp::run_event_loop`):
     - At the top of each loop iteration (and before redraw/poll), check `if guard.should_terminate() { self.state.should_quit = true; break; }`.
     - Poll `if guard.handle_suspend_if_requested()? { needs_redraw = true; }`.
  4. `crates/scriptui-tui/src/main.rs`:
     - Scope `guard` in a block so `guard` drops (leaving the alternate screen and disabling raw mode) BEFORE `eprintln!("ScripTUI exited with error: {err}")` runs on `Err(err)`.

Must still work:
  - All existing `terminal.rs`, `app.rs`, and `tui_integration.rs` tests.
  - `TerminalGuard` panic hook still restores the terminal on unwind.
  - `cargo deny check` exits `0`.

Drops: none

Tests:
  - `signal_flags_report_terminate_and_consume_suspend_once` (in `terminal.rs`): toggling `terminate` makes `should_terminate() == true`; toggling `suspend` makes the first `take_suspend()` return `true` and the second return `false`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo deny check && grep -qE 'signal-hook' crates/scriptui-tui/Cargo.toml && grep -qE 'pub fn should_terminate' crates/scriptui-tui/src/terminal.rs && grep -qE 'pub fn handle_suspend_if_requested' crates/scriptui-tui/src/terminal.rs && grep -qE 'should_terminate\(\)' crates/scriptui-tui/src/app.rs && grep -qE 'fn signal_flags_report_terminate_and_consume_suspend_once' crates/scriptui-tui/src/terminal.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 13 Step Blocks

### STEP 13A: TUI Input Modifier Filtering, OSC 52 Cap & `EINTR` Event Loop Retry

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0028`, `BUG-0035`, `BUG-0032` (OSC 52 cap)

```text
[STEP_ID]
STEP 13A: Ignore Super/Hyper/Meta modifiers in key chord mapping and char insertion, cap OSC 52 clipboard output at MAX_OSC52_BYTES, and retry crossterm event::poll/event::read on ErrorKind::Interrupted (EINTR).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/terminal.rs
  - crates/scriptui-tui/src/app.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/keymap.rs:1-80 (KeyChord, KeyModifiers)
  - crates/scriptui-tui/src/terminal.rs:177-247 (crossterm_key_to_chord, write_osc52_clipboard)
  - crates/scriptui-tui/src/app.rs:237-286,399-445 (handle_key_event, run_event_loop)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not alter internal EditorState clipboard behavior for Action::Copy/Action::Cut.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Pressing Super/Hyper/Meta shortcuts (e.g. Super+s or Super+Left) neither inserts characters nor triggers editor navigation, oversized copies do not emit unbounded OSC 52 terminal sequences, and Unix signal interruption (EINTR) in event::poll/event::read retries the event loop instead of exiting with an error.

Contract & Behavior:
  1. `crates/scriptui-tui/src/terminal.rs`:
     - In `crossterm_key_to_chord(event: KeyEvent) -> Option<KeyChord>`, return `None` whenever `event.modifiers.intersects(CrosstermKeyModifiers::SUPER | CrosstermKeyModifiers::HYPER | CrosstermKeyModifiers::META)`.
     - Define `pub const MAX_OSC52_BYTES: usize = 74_994;` (100 KiB base64-encoded limit). In `write_osc52_clipboard<W: Write>(writer: &mut W, text: &str) -> io::Result<()>`, if `text.len() > MAX_OSC52_BYTES`, return `Ok(())` without writing an OSC 52 escape sequence.
  2. `crates/scriptui-tui/src/app.rs`:
     - In `TuiApp::handle_key_event`, in the `KeyCode::Char(c)` fallback branch, require `!key.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SUPER | KeyModifiers::HYPER | KeyModifiers::META)` before inserting text.
     - In `TuiApp::run_event_loop` (and via a testable helper `poll_and_read_event` or equivalent taking poll/read closures), treat `Err(err)` where `err.kind() == io::ErrorKind::Interrupted` from either `event::poll` or `event::read` as `Ok(None)` so the loop continues and checks `guard.should_terminate()` / `guard.handle_suspend_if_requested()`. Non-`Interrupted` errors still propagate.

Must still work:
  - Normal `Ctrl`, `Alt`, `Shift`, and unmodified keybindings and text input.
  - Normal-sized OSC 52 copy/cut sequences (`<= MAX_OSC52_BYTES`) and internal `EditorState` clipboard for all sizes.

Drops: none

Tests:
  - `crossterm_key_to_chord_ignores_super_hyper_meta`: `KeyEvent` with `SUPER`, `HYPER`, or `META` on `Char('s')` and `Left` -> `crossterm_key_to_chord` returns `None`.
  - `write_osc52_clipboard_skips_oversized_payload`: writing `MAX_OSC52_BYTES + 1` bytes of `'a'` -> `Ok(())` and output buffer remains empty, while `"hello"` still writes `\x1b]52;c;aGVsbG8=\x07`.
  - `super_modifier_key_does_not_insert_text`: `TuiApp::handle_key_event` with `Char('s')` + `KeyModifiers::SUPER` -> buffer text remains empty.
  - `eintr_retry_continues_on_interrupted`: helper returns `Ok(None)` when poll or read returns `ErrorKind::Interrupted`, and propagates `ErrorKind::BrokenPipe`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'MAX_OSC52_BYTES' crates/scriptui-tui/src/terminal.rs && grep -qE 'fn crossterm_key_to_chord_ignores_super_hyper_meta' crates/scriptui-tui/src/terminal.rs && grep -qE 'fn write_osc52_clipboard_skips_oversized_payload' crates/scriptui-tui/src/terminal.rs && grep -qE 'ErrorKind::Interrupted' crates/scriptui-tui/src/app.rs && grep -qE 'fn eintr_retry_continues_on_interrupted' crates/scriptui-tui/src/app.rs && grep -qE 'fn super_modifier_key_does_not_insert_text' crates/scriptui-tui/src/app.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 13B: Find/Replace Key Capture & Focus/Match State Reset

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0026`

```text
[STEP_ID]
STEP 13B: Prevent unhandled navigation/Delete keys in Find/Replace from leaking to the editor, reset FindFocus::Query on open/close, and clear stale find matches across buffer switches.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/find_bar.rs
  - crates/scriptui-tui/src/app.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/src/find_bar.rs:108-210 (handle_find_bar_key)
  - crates/scriptui-tui/src/app.rs:190-287,289-340 (handle_key_event, handle_mouse_event)
  - crates/scriptui-core/src/editor.rs:480-560 (Action dispatch for OpenFind/OpenReplace/buffer switching)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not break F3/Shift+F3 navigation after closing Find/Replace with Esc.

[PRE_GATE]
grep -qE 'fn super_modifier_key_does_not_insert_text' crates/scriptui-tui/src/app.rs

[MUTATION_SPEC]
Goal: When the Find/Replace bar is open, Delete and cursor/page navigation keys (Left, Right, Up, Down, Home, End, PageUp, PageDown) never mutate or move the underlying editor; reopening Find/Replace starts with FindFocus::Query; and switching/closing/opening buffers clears stale find_replace.matches and active_match.

Contract & Behavior:
  1. `crates/scriptui-tui/src/find_bar.rs`:
     - In `handle_find_bar_key`, consume (`Ok(true)`) `KeyCode::Delete`, `Left`, `Right`, `Up`, `Down`, `Home`, `End`, `PageUp`, `PageDown` (and any non-hotkey unmodified/Shift character or Backspace) without mutating the editor.
     - Only allow explicit global/find-mode shortcuts (`Ctrl+F`, `Ctrl+H`, `F3`, `Shift+F3`, `Ctrl+Q`, `Ctrl+S`) to return `Ok(false)` so `app.rs` can handle them; all other unhandled keys while Find/Replace is open must not fall through to editor text insertion or cursor movement.
  2. `crates/scriptui-tui/src/app.rs`:
     - When `OverlayMode::Find` or `OverlayMode::Replace` is entered (via keybinding or palette) or exited, reset `self.find_bar.focus = FindFocus::Query`.
     - Whenever switching, closing, or opening a buffer (`NextBuffer`, `PrevBuffer`, `CloseBuffer`, `NewBuffer`, mouse tab click, or `OpenFilePrompt` completion), clear `self.state.find_replace.matches` and set `self.state.find_replace.active_match = None` (and reset `self.find_bar.focus = FindFocus::Query` if an overlay was open).

Must still work:
  - `Esc` closes Find/Replace, `Tab`/`BackTab` toggles focus in Replace mode, `Alt+C`/`Alt+W`/`Alt+R` toggle find options, `Enter`/`Shift+Enter`/`Ctrl+Enter`/`Alt+Enter` work as before.
  - `F3` / `Shift+F3` after closing Find/Replace still jumps to matches for the current buffer.

Drops: none

Tests:
  - `find_bar_consumes_navigation_and_delete_keys`: `handle_find_bar_key` with `OverlayMode::Find` and `Delete`, `Left`, `Right`, `Home`, `End`, `PageUp`, `PageDown` -> returns `Ok(true)` and leaves editor text/cursor untouched when dispatched through `TuiApp::handle_key_event`.
  - `find_bar_focus_and_matches_reset_across_buffer_switch`: focus `FindFocus::Replacement` in Replace mode with active matches on buffer 0, switch to buffer 1 via `Ctrl+Tab` (or `NextBuffer`), and reopen Replace -> `find_replace.matches` is empty, `active_match` is `None`, and `find_bar.focus` is `FindFocus::Query`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn find_bar_consumes_navigation_and_delete_keys' crates/scriptui-tui/src/find_bar.rs && grep -qE 'fn find_bar_focus_and_matches_reset_across_buffer_switch' crates/scriptui-tui/src/app.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 13C: Core Symlink Containment, Locale Rename Rollback, Max File Size & Empty Insert Guard

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0032` (core), `BUG-0034`, `BUG-0036`

```text
[STEP_ID]
STEP 13C: Enforce canonical directory containment on theme and locale loads, roll back dic_dest if aff_dest rename fails in import_locale_files, cap DocumentBuffer::from_file at MAX_FILE_BYTES, and avoid pushing no-op BufferEdits on empty point-selection inserts.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/theme.rs
  - crates/scriptui-core/src/spell.rs
  - crates/scriptui-core/src/buffer.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/theme.rs:306-331 (resolve_theme)
  - crates/scriptui-core/src/spell.rs:205-247,405-470 (load_locale, import_locale_files)
  - crates/scriptui-core/src/buffer.rs:116-135,290-338 (from_file, apply_insert)
  - crates/scriptui-core/src/editor.rs:370-388 (insert_text calling UndoStack::record)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Symlinks escaping theme or dictionary search directories are rejected, failed `.aff` rename in `import_locale_files` leaves no partial `.dic` on disk, files larger than `MAX_FILE_BYTES` fail cleanly before reading into memory, and `apply_insert("")` on a point selection emits no `BufferEdit` so `UndoStack::is_at_saved_state()` stays accurate.

Contract & Behavior:
  1. `crates/scriptui-core/src/theme.rs`:
     - In `resolve_theme(name: &str, search_dirs: &[PathBuf])`, canonicalize each existing `dir` and `candidate` path; only load `candidate` if `canonical_candidate.starts_with(&canonical_dir)` (rejecting/skipping symlinks that escape `dir`).
  2. `crates/scriptui-core/src/spell.rs`:
     - In `SpellEngine::load_locale(locale: &str, search_dirs: &[PathBuf])`, canonicalize each `dir`, `aff_path`, and `dic_path`; only load if both canonical paths start with `canonical_dir`.
     - In `import_locale_files`, before overwriting `dic_dest`, record whether `dic_dest` already existed (and its prior bytes if so). If `fs::rename(&aff_tmp, &aff_dest)` fails, remove `aff_tmp` and restore `dic_dest` (write back prior bytes if it existed, or remove `dic_dest` if it did not) before returning `Err`.
  3. `crates/scriptui-core/src/buffer.rs`:
     - Define `pub const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;` (64 MiB). In `DocumentBuffer::from_file(path: &Path)`, check `fs::metadata(path)?.len() > MAX_FILE_BYTES` before `fs::read_to_string`, returning `ScriptuiError::Io` with `io::ErrorKind::InvalidData`.
     - In `DocumentBuffer::apply_insert(&mut self, text: &str)`, skip pushing a `BufferEdit` when `text.is_empty() && start == end`, so `apply_insert("")` on point selections returns an empty `Vec`.

Must still work:
  - Valid custom themes and locales inside their respective directories load normally.
  - Non-empty inserts and empty inserts replacing a non-empty selection (`start < end`) still record `BufferEdit` and mark `dirty = true`.

Drops: none

Tests:
  - `resolve_theme_rejects_symlink_escape` (in `theme.rs`, `#[cfg(unix)]`): symlink inside theme dir pointing outside -> `resolve_theme` does not load the outside file.
  - `load_locale_rejects_symlink_escape` (in `spell.rs`, `#[cfg(unix)]`): symlinked `.dic`/`.aff` pointing outside dict dir -> `load_locale` returns `Err`.
  - `import_locale_files_rolls_back_dic_on_aff_rename_failure` (in `spell.rs`): simulate failure on second rename (e.g. `aff_dest` is a non-empty directory) -> `import_locale_files` returns `Err` and `dic_dest` is absent (or restored to prior content).
  - `empty_insert_on_point_selection_returns_no_edits` (in `buffer.rs`): `DocumentBuffer::empty()` with `apply_insert("")` -> returns empty `Vec`, `dirty() == false`, `revision() == 0`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'MAX_FILE_BYTES' crates/scriptui-core/src/buffer.rs && grep -qE 'fn resolve_theme_rejects_symlink_escape' crates/scriptui-core/src/theme.rs && grep -qE 'fn load_locale_rejects_symlink_escape' crates/scriptui-core/src/spell.rs && grep -qE 'fn import_locale_files_rolls_back_dic_on_aff_rename_failure' crates/scriptui-core/src/spell.rs && grep -qE 'fn empty_insert_on_point_selection_returns_no_edits' crates/scriptui-core/src/buffer.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 13D: Multi-Cursor Preservation & `SelectionSet::normalize` Primary Remapping

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0029`

```text
[STEP_ID]
STEP 13D: Remap SelectionSet::primary across sort/merge in normalize(), and preserve all cursors in handle_indent, move_primary_selection, and ClearCurrentLine.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/selection.rs
  - crates/scriptui-core/src/editor.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/selection.rs:56-145 (SelectionSet, normalize)
  - crates/scriptui-core/src/editor.rs:843-990 (handle_insert_newline, handle_indent, move_primary_selection)
  - crates/scriptui-core/src/indent.rs:1-120 (indent_lines, dedent_lines)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
grep -qE 'fn empty_insert_on_point_selection_returns_no_edits' crates/scriptui-core/src/buffer.rs

[MUTATION_SPEC]
Goal: Sorting or merging ranges in SelectionSet::normalize() keeps `primary` pointing at the original primary range (or the merged range containing it), and indent/dedent, cursor movement, and ClearCurrentLine preserve multiple cursors instead of collapsing to primary.

Contract & Behavior:
  1. `crates/scriptui-core/src/selection.rs`:
     - In `SelectionSet::normalize(&mut self)`, tag each range with whether it was the `primary` element before sorting; after sorting and merging overlapping/adjacent ranges, set `self.primary` to the index of the merged range that absorbed the tagged primary element (falling back to `0` only if empty).
  2. `crates/scriptui-core/src/editor.rs`:
     - In `handle_indent(&mut self, indent: bool)`, collect the unique line ranges covered by all selections in `selection_before.ranges()`, indent/dedent each affected line once (in reverse or merged line-range order so offsets stay consistent), and shift every selection range in `selection_before` rather than collapsing to `primary`.
     - In `move_primary_selection` (and `Action::Move*` / `Action::Select*`), apply the motion to every selection in `doc.selection()` and rebuild `SelectionSet` preserving `primary` rather than collapsing multi-cursors to a single selection.
     - In `EnterOutcome::ClearCurrentLine` (inside `handle_insert_newline`), clear the current list-prefix line(s) for all cursors without collapsing multi-cursors (or apply per-cursor line clears in reverse offset order).

Must still work:
  - Single-cursor indent/dedent, cursor movement, selection extension, and `Enter` list continuation/clear.
  - `Escape` still collapses multi-cursors to primary when no overlay is open.

Drops: none

Tests:
  - `normalize_remaps_primary_across_sort_and_merge` (in `selection.rs`): build a `SelectionSet` where `primary` is at a higher offset that sorts earlier or merges with another range -> `set.primary()` returns the range containing that original primary selection.
  - `multi_cursor_preserved_across_indent_move_and_clear_line` (in `editor.rs`): with 2 cursors on different lines, `Action::Indent`, `Action::MoveRight`, and `Enter` on an empty bullet line (`- `) -> `selection().len() == 2` after each operation and both lines are updated.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn normalize_remaps_primary_across_sort_and_merge' crates/scriptui-core/src/selection.rs && grep -qE 'fn multi_cursor_preserved_across_indent_move_and_clear_line' crates/scriptui-core/src/editor.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 13E: `PreviewMode::Expanded` Scroll Sync & `unicode_width` Table/Preview Layout

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0027`

```text
[STEP_ID]
STEP 13E: Measure preview text and table widths with unicode_width, shrink wide tables to fit narrow viewports, and map scroll_line to logical source line in PreviewMode::Expanded.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/preview.rs
  - crates/scriptui-tui/src/app.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/preview.rs:150-185,480-560,670-715,1050-1170 (table widths, wrapping, borders)
  - crates/scriptui-core/src/layout.rs:1-120 (WrappedLayout::compute)
  - crates/scriptui-tui/src/app.rs:116-155 (render_frame, editor_top_source_line)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
grep -qE 'fn find_bar_focus_and_matches_reset_across_buffer_switch' crates/scriptui-tui/src/app.rs

[MUTATION_SPEC]
Goal: CJK/emoji/wide characters in Markdown preview align and wrap by terminal display width instead of `chars().count()`, wide tables shrink to fit narrow preview widths, and `PreviewMode::Expanded` syncs preview scroll using the logical source line corresponding to visual `scroll_line`.

Contract & Behavior:
  1. `crates/scriptui-core/src/preview.rs`:
     - Replace `.chars().count()` width measurements (table cells, borders, labels, inline wrapping, list markers) with `unicode_width::UnicodeWidthStr::width` (treating `unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0)` for per-char wrapping).
     - When rendering a table whose total column + border width exceeds the target `width`, shrink column widths proportionally (down to a minimum column width of 1) and wrap/truncate cell content to fit within `width`.
  2. `crates/scriptui-tui/src/app.rs`:
     - In `TuiApp::render_frame`, when `regions.editor` is `None` (i.e. `PreviewMode::Expanded`) and `regions.preview` is `Some(preview_rect)`, compute `editor_top_source_line` by mapping the active buffer's `scroll_line` through `WrappedLayout::compute` (using the last editor width or `preview_rect.width.max(1)` as fallback) instead of passing visual `scroll_line` directly as logical line.

Must still work:
  - ASCII Markdown tables, headings, lists, blockquotes, and code blocks render identically at standard widths.
  - `PreviewMode::Split` scroll sync continues to use the rendered `wrapped_layout`.

Drops: none

Tests:
  - `wide_table_shrinks_and_measures_display_width` (in `preview.rs`): render a table with wide CJK text (`"日本語テスト"`) and long column text at `width = 24` -> every rendered line's `UnicodeWidthStr::width` is `<= 24`.
  - `expanded_preview_scroll_sync_maps_visual_scroll_to_logical_line` (in `app.rs`): buffer with a long wrapped paragraph on line 0 followed by a heading on line 1, `scroll_line > 0` within the wrapped paragraph, and `PreviewMode::Expanded` -> `render_frame` maps `editor_top_source_line` to `0` (not `scroll_line`).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'UnicodeWidthStr' crates/scriptui-core/src/preview.rs && grep -qE 'fn wide_table_shrinks_and_measures_display_width' crates/scriptui-core/src/preview.rs && grep -qE 'fn expanded_preview_scroll_sync_maps_visual_scroll_to_logical_line' crates/scriptui-tui/src/app.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 14 Step Blocks

### STEP 14A: Find/Replace Global Shortcut Passthrough & Modal/Palette Modifier Filtering

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0037`, `BUG-0040`

```text
[STEP_ID]
STEP 14A: Pass global shortcuts through handle_find_bar_key instead of swallowing non-whitelisted keys, and filter SUPER/HYPER/META (and confirm-modal modifiers) in modals.rs and palette.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/find_bar.rs
  - crates/scriptui-tui/src/modals.rs
  - crates/scriptui-tui/src/palette.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/src/find_bar.rs:108-235,332-405 (handle_find_bar_key, find_bar_consumes_navigation_and_delete_keys)
  - crates/scriptui-tui/src/app.rs:344-379 (Action::NextBuffer/PrevBuffer/CloseBuffer/NewBuffer find-bar reset, SUPER/HYPER/META filter)
  - crates/scriptui-tui/src/modals.rs:198-217,260-285 (handle_confirm_modal_key, handle_file_prompt_key)
  - crates/scriptui-tui/src/palette.rs:285-330 (handle_palette_key)
  - crates/scriptui-core/src/keymap.rs:161-260 (Keymap::default_cua global shortcuts)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify app.rs or keymap.rs.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: While Find/Replace is open, unmodified/Shift navigation and delete keys stay captured inside the find bar while all global shortcuts (including Ctrl+PageDown/Up, Ctrl+W/N/O, Ctrl+Shift+S/P, Ctrl+P, F1, Alt+P, Alt+Z) pass through to TuiApp::handle_key_event; meanwhile, OpenFilePrompt, SaveAsPrompt, CommandPalette, and ConfirmQuit/ConfirmCloseBuffer ignore SUPER/HYPER/META (and modified confirm) keys.

Contract & Behavior:
  1. `crates/scriptui-tui/src/find_bar.rs` (`handle_find_bar_key`):
     - Consume `Delete`, `Left`, `Right`, `Up`, `Down`, `Home`, `End`, `PageUp`, and `PageDown` only when `!key.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SUPER | KeyModifiers::HYPER | KeyModifiers::META)` (so unmodified and `Shift`-modified navigation/delete keys do not leak into the editor buffer, while `Ctrl+PageDown`/`Ctrl+PageUp` pass through).
     - For `Alt+<char>` (when `key.modifiers.contains(KeyModifiers::ALT)` and `!key.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::SUPER | KeyModifiers::HYPER | KeyModifiers::META)`), consume only `'c' | 'w' | 'r'` (case-insensitive) to toggle case-sensitivity, whole-word, and regex. Return `Ok(false)` for other `Alt` chords (such as `Alt+P`, `Alt+Z`).
     - Return `Ok(false)` for unhandled keys (do not swallow unmatched keys with `_ => Ok(true)`), so global shortcuts (`Ctrl+F`, `Ctrl+H`, `Ctrl+Q`, `Ctrl+S`, `Ctrl+Shift+S`, `Ctrl+N`, `Ctrl+O`, `Ctrl+W`, `Ctrl+P`, `Ctrl+Shift+P`, `Ctrl+PageDown`, `Ctrl+PageUp`, `F1`, `F3`, `Shift+F3`, `Alt+P`, `Alt+Z`) pass through to `TuiApp::handle_key_event`.
  2. `crates/scriptui-tui/src/modals.rs`:
     - In `handle_file_prompt_key`, filter `KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SUPER | KeyModifiers::HYPER | KeyModifiers::META` on `KeyCode::Char(c)` so `Super`/`Hyper`/`Meta`-modified characters are not appended to `state.file_prompt_input`.
     - In `handle_confirm_modal_key`, accept `KeyCode::Char('y' | 'Y' | 'n' | 'N')` only when `!key.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SUPER | KeyModifiers::HYPER | KeyModifiers::META)`, and accept `KeyCode::Enter` / `KeyCode::Esc` only when `key.modifiers.is_empty()`. Return `false` for modified keys (e.g. `Ctrl+Y`, `Super+Y`, `Alt+N`, `Ctrl+Enter`).
  3. `crates/scriptui-tui/src/palette.rs`:
     - In `handle_palette_key`, filter `KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SUPER | KeyModifiers::HYPER | KeyModifiers::META` on `KeyCode::Char(c)` so `Super`/`Hyper`/`Meta`-modified characters are not appended to `state.palette.query`.

Must still work:
  - `find_bar_consumes_navigation_and_delete_keys` (unmodified Delete/Left/Right/Up/Down/Home/End/PageUp/PageDown remain consumed and never mutate the editor buffer or selection).
  - `find_bar_typing_toggles_replace_and_alt_enter_multicursor` (typing, `Alt+C`/`Alt+W`/`Alt+R`, `Tab`, `Enter`, `Shift+Enter`, `Ctrl+Enter`, `Alt+Enter`, `Esc`).
  - Existing modal and command palette typing, uppercase (`Shift+Char`), `Enter`, `Backspace`, and `Esc` tests.

Drops: none

Tests:
  - `find_bar_passes_through_global_shortcuts_and_resets_on_ctrl_pagedown` (in `find_bar.rs`): verify `handle_find_bar_key` returns `Ok(false)` for `Ctrl+PageDown`, `Ctrl+PageUp`, `Ctrl+W`, `Ctrl+N`, `Ctrl+O`, `Ctrl+Shift+S`, `Ctrl+P`, `Ctrl+Shift+P`, `F1`, `Alt+P`, and `Alt+Z`; then on a `TuiApp` with 2 buffers, `OverlayMode::Replace`, `bar_state.focus = FindFocus::Replacement`, and populated `find_replace.matches`, dispatch `Ctrl+PageDown` through `TuiApp::handle_key_event` -> active buffer switches, `find_replace.matches` is empty, `find_replace.active_match` is `None`, and `find_bar.focus == FindFocus::Query`.
  - `modals_ignore_super_hyper_meta_and_modified_confirm_keys` (in `modals.rs`): in `OverlayMode::OpenFilePrompt`, `Super+s`, `Hyper+a`, and `Meta+b` leave `file_prompt_input` empty while plain `'a'` appends `'a'`; in `OverlayMode::ConfirmQuit`, `Ctrl+Y`, `Super+Y`, `Alt+N`, and `Ctrl+Enter` return `false` and leave `overlay == OverlayMode::ConfirmQuit`, while plain `'n'` returns `true` and dismisses the modal.
  - `palette_ignores_super_hyper_meta_char_input` (in `palette.rs`): in `OverlayMode::CommandPalette`, `Super+s`, `Hyper+x`, and `Meta+z` leave `palette.query` empty while plain `'t'` appends `'t'`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn find_bar_passes_through_global_shortcuts_and_resets_on_ctrl_pagedown' crates/scriptui-tui/src/find_bar.rs && grep -qE 'fn modals_ignore_super_hyper_meta_and_modified_confirm_keys' crates/scriptui-tui/src/modals.rs && grep -qE 'fn palette_ignores_super_hyper_meta_char_input' crates/scriptui-tui/src/palette.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 14B: Preserve `SelectionSet::primary_index` in `DocumentBuffer` Edits & Test `MAX_FILE_BYTES`

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0038`, `TASK-0076`

```text
[STEP_ID]
STEP 14B: Preserve SelectionSet::primary_index in DocumentBuffer::apply_insert and apply_delete, and add a unit test for DocumentBuffer::from_file MAX_FILE_BYTES rejection.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/buffer.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/buffer.rs:117-145,305-413 (from_file, MAX_FILE_BYTES, apply_insert, apply_delete)
  - crates/scriptui-core/src/selection.rs:64-95 (SelectionSet::from_ranges_with_primary, primary_index)
  - crates/scriptui-core/Cargo.toml:24-25 (tempfile dev-dependency)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change MAX_FILE_BYTES value or SelectionSet API.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Multi-cursor inserts and deletes in `DocumentBuffer` preserve which cursor is primary (`primary_index`) instead of resetting it to `0`, and `DocumentBuffer::from_file` rejecting files larger than `MAX_FILE_BYTES` is covered by an automated unit test.

Contract & Behavior:
  1. `crates/scriptui-core/src/buffer.rs`:
     - In `DocumentBuffer::apply_insert` and `DocumentBuffer::apply_delete`, capture `self.selection.primary_index()` before rebuilding `self.selection` and construct the new selection via `SelectionSet::from_ranges_with_primary(new_ranges, primary_index)` so `primary_index` tracks the same cursor (or the merged range containing it after `normalize`).
     - Keep `self.selection.clamp(self.len_chars())`, empty-insert no-op behavior, `dirty`, and `revision` semantics unchanged.

Must still work:
  - Single-cursor and multi-cursor insert/delete offsets, undo/redo inverse edits, and `empty_insert_does_not_dirty_or_bump_revision`.
  - `DocumentBuffer::from_file` reading normal files up to `MAX_FILE_BYTES`.

Drops: none

Tests:
  - `apply_insert_and_delete_preserve_nonzero_primary_index` (in `buffer.rs`): build a `DocumentBuffer` from `"alpha beta gamma"` with `SelectionSet::from_ranges_with_primary(vec![Selection::point(5), Selection::point(10)], 1)` -> after `apply_insert("!")`, `selection().primary_index() == 1` and `selection().primary() == Selection::point(12)`; after `apply_delete(true)`, `selection().primary_index() == 1` and `selection().primary() == Selection::point(10)`.
  - `from_file_rejects_files_exceeding_max_file_bytes` (in `buffer.rs`): create a temporary sparse file (`tempfile::NamedTempFile`) with `set_len(MAX_FILE_BYTES + 1)` -> `DocumentBuffer::from_file(tmp.path())` returns `Err(ScriptuiError::Io { source, .. })` where `source.kind() == std::io::ErrorKind::InvalidData` and `source.to_string()` contains `"exceeds maximum allowed size"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'from_ranges_with_primary' crates/scriptui-core/src/buffer.rs && grep -qE 'fn apply_insert_and_delete_preserve_nonzero_primary_index' crates/scriptui-core/src/buffer.rs && grep -qE 'fn from_file_rejects_files_exceeding_max_file_bytes' crates/scriptui-core/src/buffer.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 14C: Mixed-Cursor `handle_insert_newline` Per-Cursor Handling

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0039`

```text
[STEP_ID]
STEP 14C: Evaluate EnterOutcome per cursor line in EditorState::handle_insert_newline so mixed ClearCurrentLine and Insert cursors both apply in one atomic undoable transaction.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/editor.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/editor.rs:844-906 (handle_insert_newline)
  - crates/scriptui-core/src/indent.rs (compute_enter_indent, EnterOutcome)
  - crates/scriptui-core/src/selection.rs:64-95 (SelectionSet::from_ranges_with_primary)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify indent.rs or buffer.rs.

[PRE_GATE]
grep -qE 'from_ranges_with_primary' crates/scriptui-core/src/buffer.rs

[MUTATION_SPEC]
Goal: Pressing Enter with multiple cursors where some cursors sit on empty list/quote markers (`EnterOutcome::ClearCurrentLine`) and others sit on normal text or non-empty list items (`EnterOutcome::Insert`) applies each cursor's own `EnterOutcome` in one undoable transaction while preserving all cursors and `primary_index`.

Contract & Behavior:
  1. `crates/scriptui-core/src/editor.rs` (`EditorState::handle_insert_newline`):
     - Compute `EnterOutcome` (`compute_enter_indent`) for each cursor's line (respecting `gfm.is_line_in_code_block(line)` and `self.config.indent`).
     - Apply all per-cursor edits in reverse document order so earlier offsets remain valid:
       - For `EnterOutcome::ClearCurrentLine`: clear that line's full content (`line_start..line_end` -> `""`), coalescing multiple cursors on the same cleared line so the line is cleared at most once, and place resulting caret(s) at `line_start`.
       - For `EnterOutcome::Insert(text)`: replace that cursor's selection span (`sel.start()..sel.end()`) with `text` and place the resulting caret at `shifted_start + text.chars().count()`.
     - Rebuild `SelectionSet` via `SelectionSet::from_ranges_with_primary(..., selection_before.primary_index())`, clamp to `doc.len_chars()`, and record all edits in a single `EditTransaction` in `active.history` so one `Action::Undo` restores the exact pre-Enter text and `SelectionSet`.

Must still work:
  - Single-cursor auto-indent, Markdown list/task/quote continuation, empty list-marker clearing, and fenced code-block Enter behavior.
  - `multi_cursor_preserved_across_indent_move_and_clear_line`.
  - Homogeneous multi-cursor Enter (all `Insert` or all `ClearCurrentLine`).

Drops: none

Tests:
  - `mixed_multicursor_enter_handles_clear_and_insert_lines_together` (in `editor.rs`):
    - Case 1 (primary on empty bullet): text `"- \nhello"`, cursors at `2` (primary, index `0`) and `8` -> `Action::InsertNewline` produces `"\nhello\n"`, `selection().len() == 2`, `selection().primary_index() == 0`; `Action::Undo` restores `"- \nhello"` and the original `SelectionSet`.
    - Case 2 (primary on normal text): text `"- \nhello"`, cursors at `2` and `8` (primary, index `1`) -> `Action::InsertNewline` produces `"\nhello\n"`, `selection().len() == 2`, `selection().primary_index() == 1`; `Action::Undo` restores `"- \nhello"` and the original `SelectionSet`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn mixed_multicursor_enter_handles_clear_and_insert_lines_together' crates/scriptui-core/src/editor.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 14D: Full-Suite GitHub Actions CI Workflow (`.github/workflows/ci.yml`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 14D: Add GitHub Actions CI workflow running rustfmt, clippy, full workspace tests (Linux + macOS), cargo deny check, and locked release build on master pushes and PRs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/ci.yml (NEW)
READ_ONLY_REFS:
  - Cargo.toml:1-20 (workspace members, rust-version, release profile)
  - deny.toml:1-38 (cargo-deny configuration and target triples)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do NOT create .github/workflows/release.yml in this step. Do not hardcode secrets, tokens, or personal paths.

[PRE_GATE]
test -f deny.toml

[MUTATION_SPEC]
Goal: Every push to `master` and pull request targeting `master` runs the full CI verification suite (formatting, clippy, full workspace test suite on Linux and macOS, `cargo deny check`, and locked release build).

Contract & Behavior:
  1. `.github/workflows/ci.yml` (new):
     - `name: CI`
     - Triggers: `push` on `branches: [master]` and `pull_request` on `branches: [master]`.
     - Top-level `permissions:` with `contents: read` only.
     - Job `check` (`runs-on: ubuntu-latest`):
       - `actions/checkout@v4`
       - `dtolnay/rust-toolchain@stable` with `components: rustfmt, clippy`
       - `Swatinem/rust-cache@v2`
       - Run `cargo fmt --all -- --check`
       - Run `cargo clippy --workspace --all-targets -- -D warnings`
       - Run `cargo test --workspace`
       - Run `EmbarkStudios/cargo-deny-action@v2` with `command: check`
       - Run `cargo build --release --locked`
     - Job `macos-test` (`runs-on: macos-14`):
       - `actions/checkout@v4`
       - `dtolnay/rust-toolchain@stable`
       - `Swatinem/rust-cache@v2`
       - Run `cargo test --workspace`

Must still work:
  - Local workspace build, clippy, formatting, and all unit/integration tests unchanged.

Drops: none

Tests:
  - None in Rust (workflow YAML step). `POST_GATE` parses `.github/workflows/ci.yml` with PyYAML and asserts the `name`, `check` job, `macos-test` job, and required CI commands are present.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 -c 'import yaml; d = yaml.safe_load(open(".github/workflows/ci.yml")); assert d["name"] == "CI" and "check" in d["jobs"] and "macos-test" in d["jobs"]' && grep -qE 'cargo fmt --all -- --check' .github/workflows/ci.yml && grep -qE 'cargo clippy --workspace --all-targets -- -D warnings' .github/workflows/ci.yml && grep -qE 'cargo test --workspace' .github/workflows/ci.yml && grep -qE 'cargo-deny-action' .github/workflows/ci.yml && grep -qE 'cargo build --release --locked' .github/workflows/ci.yml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


### STEP 15A: Restrict Find/Replace Bar Passthrough to Non-Editing Global Shortcuts

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0041`

```text
[STEP_ID]
STEP 15A: Trap document-editing, history, selection, multi-cursor, spell-quick-fix, and unbound chords in `handle_find_bar_key` while continuing to pass through non-editing global shortcuts.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/find_bar.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/src/app.rs:260-380 (TuiApp::handle_key_event overlay dispatch and keymap fallback)
  - crates/scriptui-tui/src/terminal.rs:175-210 (crossterm_key_to_chord)
  - crates/scriptui-core/src/keymap.rs:99-365 (Action enum and Keymap::default_cua)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify TuiApp::handle_key_event or Keymap::default_cua.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Pressing document-editing or selection shortcuts (`Ctrl+Z`, `Ctrl+Y`, `Ctrl+Shift+Z`, `Ctrl+X`, `Ctrl+C`, `Ctrl+V`, `Ctrl+A`, `Ctrl+Shift+L`, `Ctrl+.`) or unbound chords while `OverlayMode::Find` or `OverlayMode::Replace` is open never mutates the underlying document, selection, clipboard, or overlay, while non-editing global shortcuts still pass through to `TuiApp`.

Contract & Behavior:
  1. `crates/scriptui-tui/src/find_bar.rs` (`handle_find_bar_key`):
     - Preserve direct handling of Find/Replace bar controls: `Esc`, `Tab`/`BackTab`, `Enter` variants (`Alt+Enter`, `Ctrl+Enter`, `Shift+Enter`, plain `Enter`), `Alt+C`/`Alt+W`/`Alt+R` toggles (without `CONTROL|SUPER|HYPER|META`), `Backspace`, printable characters without `CONTROL|ALT|SUPER|HYPER|META`, and plain navigation/delete keys.
     - For any other key (including `Alt+<char>` other than `c`/`w`/`r` and the fallback arm), look up `crate::terminal::crossterm_key_to_chord(key).and_then(|c| state.keymap.lookup(c))`.
     - Return `Ok(false)` (pass through to `TuiApp`) ONLY when the resolved `Action` is a non-editing global/window/view/buffer/search action:
       `Action::Save`, `Action::SaveAs`, `Action::OpenFile`, `Action::NewBuffer`, `Action::CloseBuffer`, `Action::NextBuffer`, `Action::PrevBuffer`, `Action::Quit`, `Action::OpenFind`, `Action::OpenReplace`, `Action::FindNext`, `Action::FindPrev`, `Action::OpenCommandPalette`, `Action::TogglePreview`, `Action::ExpandPreview`, `Action::ToggleSoftWrap`, `Action::ToggleLineNumbers`.
     - Return `Ok(true)` (consume/trap) for all other keys: document-editing/history/selection/navigation/multi-cursor/spell actions (`Undo`, `Redo`, `Cut`, `Copy`, `Paste`, `SelectAll`, `SelectAllOccurrences`, `OpenSpellQuickFix`, `Select*`, `Move*`, `Page*`, `InsertNewline`, `Backspace`, `Delete`, `Indent`, `Dedent`, `Escape`), `SUPER`/`HYPER`/`META` chords, and any unbound chord.

Must still work:
  - Find/Replace query and replacement typing, `Backspace`, `Tab`/`BackTab`, `Esc`, `Enter` variants, and `Alt+C`/`Alt+W`/`Alt+R`.
  - Existing tests `find_bar_consumes_navigation_and_delete_keys` and `find_bar_passes_through_global_shortcuts_and_resets_on_ctrl_pagedown` (all non-editing global shortcuts still return `Ok(false)` and trigger their `TuiApp` actions).

Drops: none

Tests:
  - `find_bar_traps_document_editing_shortcuts_end_to_end`: Create a `TuiApp`, insert `"alpha beta"` then `" gamma"` (so undo history is non-empty), select text or position the caret, open `OverlayMode::Find` (`Ctrl+F`), and dispatch `Ctrl+Z`, `Ctrl+Y`, `Ctrl+Shift+Z`, `Ctrl+A`, `Ctrl+C`, `Ctrl+X`, `Ctrl+V`, `Ctrl+Shift+L`, `Ctrl+.`, and unbound `Alt+X` through both `handle_find_bar_key` (asserting `Ok(true)`) and `TuiApp::handle_key_event` (asserting document text, selection, OSC 52 clipboard output buffer, and `OverlayMode::Find` are unchanged); repeat with `OverlayMode::Replace` (`Ctrl+H`) active.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn find_bar_traps_document_editing_shortcuts_end_to_end' crates/scriptui-tui/src/find_bar.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 15B: Prevent Overlapping Edits in Multi-Cursor `handle_insert_newline`

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0042`

```text
[STEP_ID]
STEP 15B: Guard `EditorState::handle_insert_newline` so `ClearCurrentLine` never overlaps another selection or non-empty selection and `planned_edits` are validated disjoint before any buffer mutation.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/editor.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/indent.rs:1-80 (EnterOutcome, compute_enter_indent)
  - crates/scriptui-core/src/selection.rs:1-140 (Selection, SelectionSet::from_ranges_with_primary)
  - crates/scriptui-core/src/buffer.rs:160-240 (apply_raw_edit)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change EnterOutcome or compute_enter_indent semantics.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Multi-cursor `Action::InsertNewline` never returns partial unrecorded `OutOfBounds` errors or corrupts surrounding text when a selection starts, ends, or spans inside a line whose `compute_enter_indent` returns `EnterOutcome::ClearCurrentLine`.

Contract & Behavior:
  1. `crates/scriptui-core/src/editor.rs` (`EditorState::handle_insert_newline`):
     - When `compute_enter_indent` returns `EnterOutcome::ClearCurrentLine` for a cursor on `line` (`[line_start, line_end)`), emit a `ClearCurrentLine` edit `(line_start, line_end, "")` ONLY when:
       (a) that cursor's selection is empty (`sel.is_empty()`), AND
       (b) no other selection in `selection_before.ranges()` overlaps `[line_start, line_end)` (strictly: `other_start < line_end && other_end > line_start`).
     - Otherwise (when the cursor itself is a non-empty selection, or another selection overlaps `[line_start, line_end)`), fall back to inserting `"\n"` at `(sel_start, sel_end)` for that cursor so all planned edits remain strictly disjoint.
     - After sorting `planned_edits` by `(start, end)` and BEFORE calling `active.document.apply_raw_edit`, verify every edit satisfies `start <= end && end <= len_chars` and consecutive edits satisfy `prev.end <= next.start`; if violated, return `Err(ScriptuiError::OutOfBounds { .. })` without mutating `active.document`.
     - Preserve caret-offset shifting, `SelectionSet::from_ranges_with_primary(..., selection_before.primary_index())`, and single atomic `EditTransaction` undo/redo recording.

Must still work:
  - Single-cursor and multi-cursor `Action::InsertNewline` on regular lines, indented/bullet/quote continuation lines, multiple point cursors on the same empty bullet line, and non-overlapping mixed `ClearCurrentLine` + `Insert` cursors (including `insert_newline_multicursor_clears_empty_bullet_and_inserts_on_other_line`).
  - `Action::Undo` and `Action::Redo` restore exact document text and `SelectionSet` (including `primary_index`).

Drops: none

Tests:
  - `insert_newline_multicursor_overlapping_clear_line_and_selection_is_atomic`:
    - Case A: `"hello\n- "` with `[Selection::new(7, 2), Selection::point(8)]` (`primary_index = 0`) -> `dispatch(Action::InsertNewline)` returns `Ok(())`, buffer becomes `"he\n \n"`, and `dispatch(Action::Undo)` restores `"hello\n- "` with `[Selection::new(7, 2), Selection::point(8)]`.
    - Case B: `"- \nhello"` with `[Selection::point(0), Selection::new(1, 5)]` (`primary_index = 0`) -> `dispatch(Action::InsertNewline)` returns `Ok(())`, buffer becomes `"\n-\nllo"` with point selections at `1` and `3`, and `dispatch(Action::Undo)` restores `"- \nhello"` with `[Selection::point(0), Selection::new(1, 5)]`.
    - Case C: `"hello\n- "` with single non-empty selection `[Selection::new(2, 8)]` -> `dispatch(Action::InsertNewline)` returns `Ok(())`, buffer becomes `"he\n"`, and `dispatch(Action::Undo)` restores `"hello\n- "`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn insert_newline_multicursor_overlapping_clear_line_and_selection_is_atomic' crates/scriptui-core/src/editor.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 15C: Tag-Triggered and Dry-Run GitHub Actions Release Workflow (`.github/workflows/release.yml`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 15C: Add `.github/workflows/release.yml` building Linux x86_64 and macOS arm64 tarballs with SHA256 checksums on `v*.*.*` tags (publishing GitHub Release) and on `workflow_dispatch` (dry-run artifact upload without publishing).

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/release.yml (NEW)
READ_ONLY_REFS:
  - .github/workflows/ci.yml:1-41 (existing GitHub Actions conventions and action versions)
  - Cargo.toml:1-20 (workspace metadata and release profile)
  - crates/scriptui-tui/Cargo.toml:1-27 (binary name `scriptui`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify `.github/workflows/ci.yml`, `CHANGELOG.md`, or `Cargo.toml`. Do not hardcode secrets, tokens, or personal paths.

[PRE_GATE]
test -f .github/workflows/ci.yml && test -f THIRD_PARTY_LICENSES.md && test -f LICENSE

[MUTATION_SPEC]
Goal: Pushing a `v*.*.*` tag builds and packages `scriptui` release tarballs and `.sha256` files for `x86_64-unknown-linux-gnu` and `aarch64-apple-darwin` and publishes them to a GitHub Release, while triggering `workflow_dispatch` runs the full build and packaging matrix and uploads workflow artifacts without creating a GitHub Release.

Contract & Behavior:
  1. `.github/workflows/release.yml` (new):
     - `name: Release`
     - Triggers:
       - `push` with `tags: ["v*.*.*"]`
       - `workflow_dispatch:` (no required inputs)
     - Top-level `permissions:` with `contents: read` only.
     - Job `build`:
       - `strategy.fail-fast: false`
       - `strategy.matrix.include` with exactly two entries:
         - `os: ubuntu-latest`, `target: x86_64-unknown-linux-gnu`
         - `os: macos-14`, `target: aarch64-apple-darwin`
       - `runs-on: ${{ matrix.os }}`
       - Steps:
         - `actions/checkout@v4`
         - `dtolnay/rust-toolchain@stable` with `targets: ${{ matrix.target }}`
         - `Swatinem/rust-cache@v2`
         - Build locked release binary: `cargo build --release --locked --target ${{ matrix.target }}`
         - Package `scriptui-${VERSION}-${{ matrix.target }}.tar.gz` (using `${GITHUB_REF_NAME}` on tag push and `dry-run-${GITHUB_SHA::7}` on `workflow_dispatch`) containing the `scriptui` binary (`target/${{ matrix.target }}/release/scriptui`), `README.md`, `LICENSE`, and `THIRD_PARTY_LICENSES.md`, and generate `scriptui-${VERSION}-${{ matrix.target }}.tar.gz.sha256` (supporting both `sha256sum` on Linux and `shasum -a 256` on macOS).
         - Upload the `.tar.gz` and `.tar.gz.sha256` files via `actions/upload-artifact@v4`.
     - Job `publish`:
       - `needs: [build]`
       - `if: startsWith(github.ref, 'refs/tags/v')`
       - `runs-on: ubuntu-latest`
       - `permissions:` with `contents: write`
       - Steps:
         - Download all built artifacts via `actions/download-artifact@v4` (with `merge-multiple: true` into a staging directory such as `dist`).
         - Publish the GitHub Release via `softprops/action-gh-release@v2` attaching `dist/*.tar.gz` and `dist/*.tar.gz.sha256` with `generate_release_notes: true`.

Must still work:
  - `.github/workflows/ci.yml` unchanged; local workspace build, clippy, formatting, and all unit/integration tests unchanged.

Drops: none

Tests:
  - None in Rust (workflow YAML step). `POST_GATE` parses `.github/workflows/release.yml` with PyYAML and asserts `name == "Release"`, triggers (`push.tags` contains `v*.*.*` and `workflow_dispatch` present), exact two-target `build` matrix (`x86_64-unknown-linux-gnu` on `ubuntu-latest`, `aarch64-apple-darwin` on `macos-14`), `publish` job tag-only `if` condition (`refs/tags/v`) and `contents: write` permission, and required build/release steps.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 -c 'import yaml; d = yaml.safe_load(open(".github/workflows/release.yml")); on = d.get("on", d.get(True)); assert d["name"] == "Release" and "workflow_dispatch" in on and "v*.*.*" in on["push"]["tags"]; targets = {m["target"]: m["os"] for m in d["jobs"]["build"]["strategy"]["matrix"]["include"]}; assert targets == {"x86_64-unknown-linux-gnu": "ubuntu-latest", "aarch64-apple-darwin": "macos-14"}; pub = d["jobs"]["publish"]; assert "refs/tags/v" in pub["if"] and pub["permissions"]["contents"] == "write"' && grep -qE 'cargo build --release --locked --target' .github/workflows/release.yml && grep -qE 'action-gh-release' .github/workflows/release.yml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 16A: Allow Multiple Point Cursors on Same Empty Continuation Line in `handle_insert_newline`

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0043`

```text
[STEP_ID]
STEP 16A: Guard `overlapped_by_other` in `EditorState::handle_insert_newline` so empty sibling point cursors do not block `ClearCurrentLine`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/editor.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/indent.rs:1-80 (EnterOutcome, compute_enter_indent)
  - crates/scriptui-core/src/selection.rs:1-140 (Selection, SelectionSet::from_ranges_with_primary)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `EnterOutcome` or `compute_enter_indent` semantics, and do not weaken or delete existing `insert_newline_multicursor_overlapping_clear_line_and_selection_is_atomic` assertions.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Pressing Enter (`Action::InsertNewline`) with multiple point (empty) cursors on the same empty list or blockquote continuation line clears the line cleanly to `""` and collapses the cursors to `Selection::point(line_start)`, rather than splitting the marker or leaving `"\n"`.

Contract & Behavior:
  1. `crates/scriptui-core/src/editor.rs` (`EditorState::handle_insert_newline`, `EnterOutcome::ClearCurrentLine` branch):
     - In `overlapped_by_other`, ignore empty sibling selections (`!other.is_empty()` must hold in addition to `other_idx != idx` and `other_start < line_end && other_end > line_start`).
     - When two or more empty point cursors sit anywhere on the same `ClearCurrentLine` line (at `line_start`, strictly inside `(line_start, line_end)`, or at `line_end`), `overlapped_by_other` evaluates to `false` for each, `cleared_lines.insert(line)` emits a single `(line_start, line_end, String::new())` edit, and `SelectionSet::from_ranges_with_primary` collapses the resulting `Selection::point(line_start)` ranges.
     - Non-empty sibling selections overlapping `(line_start, line_end)` still set `overlapped_by_other = true` so `ClearCurrentLine` falls back to `"\n"` insertion and `planned_edits` remain disjoint.

Must still work:
  - `insert_newline_multicursor_overlapping_clear_line_and_selection_is_atomic` (Cases A, B, and C, including undo restoration).
  - Single-cursor `ClearCurrentLine` on empty list/blockquote lines and `EnterOutcome::Insert` multi-cursor behavior.

Drops: none

Tests:
  - `insert_newline_multicursor_point_cursors_on_empty_continuation_line_clear_cleanly`: exercise `EditorState::dispatch(Action::InsertNewline)` on (a) `"- "` with `Selection::point(0)` and `Selection::point(1)`, (b) `"- "` with `Selection::point(1)` and `Selection::point(2)`, and (c) `"  - "` with `Selection::point(1)` and `Selection::point(2)` -> each clears the buffer to `""`, collapses selection to `&[Selection::point(0)]`, and restores original text and selection on `Action::Undo`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn insert_newline_multicursor_point_cursors_on_empty_continuation_line_clear_cleanly' crates/scriptui-core/src/editor.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


## Phase 17 Step Blocks

### STEP 17A: Atomic CRLF Deletion in `DocumentBuffer::apply_delete`

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0030`

```text
[STEP_ID]
STEP 17A: Treat `\r\n` pairs atomically during point-cursor backward and forward deletion in `DocumentBuffer::apply_delete`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/buffer.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/selection.rs:1-140 (Selection, SelectionSet)
  - crates/scriptui-core/src/editor.rs:970-1005 (handle_delete caller)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `apply_insert`, `apply_raw_edit`, or non-empty range deletion semantics.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Pressing Backspace or Delete on a point cursor adjacent to a `\r\n` line ending removes the entire `\r\n` pair as a single atomic `BufferEdit`, preventing orphaned `\r` or `\n` characters.

Contract & Behavior:
  1. `crates/scriptui-core/src/buffer.rs` (`DocumentBuffer::apply_delete(&mut self, backward: bool) -> Vec<BufferEdit>`):
     - For a point selection (`start == end`) with `backward == true`: if `start >= 2` and `self.rope.char(start - 2) == '\r'` and `self.rope.char(start - 1) == '\n'`, delete `(start - 2, start)` so both characters are removed in one `BufferEdit` with `removed == "\r\n"`. Otherwise preserve `(start - 1, start)` (or `(0, 0)` at offset 0).
     - For a point selection (`start == end`) with `backward == false`: if `start + 1 < len_chars` and `self.rope.char(start) == '\r'` and `self.rope.char(start + 1) == '\n'`, delete `(start, start + 2)` so both characters are removed in one `BufferEdit` with `removed == "\r\n"`. Otherwise preserve `(start, start + 1)` (or `(len_chars, len_chars)` at EOF).
     - Non-empty selections (`start < end`) continue deleting their exact `(start, end)` span unchanged.
     - If multiple cursors produce overlapping or duplicate deletion spans (for example, one cursor between `\r` and `\n` and another immediately after `\n`), merge overlapping non-empty spans before removing in reverse order so `rope.remove` never panics and cursor shifts remain accurate.
     - Resulting `BufferEdit` entries remain ordered so undo/redo restores `\r\n` atomically.

Must still work:
  - LF (`\n`) backward and forward deletion, standalone `\r` deletion, non-empty selection deletion, multi-cursor deletion, `dirty` and `revision` updates, and undo/redo in `EditorState`.

Drops: none

Tests:
  - `apply_delete_backward_and_forward_remove_crlf_atomically`: exercise `DocumentBuffer::apply_delete` on `"ab\r\ncd"` with point cursor at offset 4 (`backward = true`) -> `"abcd"`, `removed == "\r\n"`, cursor at 2; `"ab\r\ncd"` with point cursor at offset 2 (`backward = false`) -> `"abcd"`, `removed == "\r\n"`, cursor at 2; standalone `"a\rb"` and `"a\nb"` still delete 1 char; multi-cursor at offsets 3 and 4 deleting backward removes `"\r\n"` cleanly without panicking.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn apply_delete_backward_and_forward_remove_crlf_atomically\b' crates/scriptui-core/src/buffer.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 17B: Viewport Combining-Mark Rendering and Wide-Char Cursor Handling

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0030`

```text
[STEP_ID]
STEP 17B: Attach Unicode combining marks to their preceding visible cell and style all visible cells of wide-character cursors in `render_editor_viewport`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/viewport.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/layout.rs:140-175 (char_display_width, logical_to_visual_cells)
  - crates/scriptui-core/src/buffer.rs:240-290 (char_to_position, line_text)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change gutter width calculations, soft-wrap layout algorithms, or mouse hit-testing signatures.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Unicode combining marks (such as `e\u{0301}`) render attached to their base cell instead of disappearing, and cursors positioned on wide characters (such as CJK or emoji) highlight all visible cells of the glyph without overflowing narrow viewports.

Contract & Behavior:
  1. `crates/scriptui-tui/src/viewport.rs` (`render_editor_viewport` character loop):
     - Track the screen coordinate `(x, y)` of the most recently rendered visible base character cell on the current visual line (reset on each visual line and cleared whenever a base character is offscreen or skipped).
     - When `w == 0`: if `!ch.is_control()`, append `ch` onto the existing symbol of the last rendered visible cell on that visual line (preserving its style) instead of dropping `ch`. Zero-width control characters (`ch.is_control()`) remain skipped and do not attach to cells.
     - When a wide character (`w >= 2`) straddles the right viewport boundary (`display_col >= h_scroll`, `display_col < h_scroll + visible_width`, and `display_col + w > h_scroll + visible_width`), clear the partial cell(s) within `text_area` (space with `style`) so no stale glyph remains.
  2. `crates/scriptui-tui/src/viewport.rs` (`render_editor_viewport` cursor overlay loop):
     - Determine the display width `cursor_w` of the character at `sel.head` on the logical line (defaulting to `1` at EOL/EOF or for control/zero-width characters; otherwise `char_display_width(ch, vis_col, tab_width).max(1)`).
     - Style every visible cell in `screen_x..(screen_x + cursor_w)` that lies strictly inside `text_area` (`x < text_area.right()`) with `cursor_style` so wide-character cursors highlight both columns when fully visible and clamp safely at narrow viewport edges without out-of-bounds access.

Must still work:
  - Narrow viewports (`2x2`, `10x4`), long lines with soft-wrap and horizontal scroll (`h_scroll > 0`), tab indent guides, multi-cursor rendering, and existing `viewport_renders_*` tests.

Drops: none

Tests:
  - `viewport_attaches_combining_marks_and_styles_wide_char_cursor_cells`: render `"e\u{0301} 漢a"` through `render_editor_viewport` on `TestBackend` with cursor on `'漢'` -> cell at `'e'` has symbol `"e\u{0301}"`, both cells of `'漢'` have `cursor_style` (`fg == cursor_fg`, `bg == cursor_bg`), and rendering a narrow viewport where `'漢'` straddles the right edge of `text_area` completes without panicking or overflowing `text_area`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn viewport_attaches_combining_marks_and_styles_wide_char_cursor_cells\b' crates/scriptui-tui/src/viewport.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 17C: Sanitize C0/C1 Control Characters in Chrome, Preview Pane, and Modals

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0030`

```text
[STEP_ID]
STEP 17C: Sanitize C0/C1 control characters before rendering untrusted strings in `chrome.rs`, `preview_pane.rs`, and `modals.rs`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/chrome.rs
  - crates/scriptui-tui/src/preview_pane.rs
  - crates/scriptui-tui/src/modals.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/src/app.rs:140-210 (render_frame callers)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not alter key-handling behavior, modal dimensions for clean ASCII strings, or preview caching invariants.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Untrusted filenames, status messages, Markdown preview segments, spellcheck diagnostics/suggestions, and file prompt inputs cannot inject raw C0/C1 control bytes (`\x1b`, `\r`, `\n`, `\x07`, `\x08`, `\x9b`, etc.) into Ratatui `Span` or `Block` titles.

Contract & Behavior:
  1. Sanitization rule (applied consistently across all three modules):
     - Replace `'\t'` with `' '` and replace every other character matching `ch.is_control()` (U+0000..=U+001F and U+007F..=U+009F) with `'?'`. Printable characters (ASCII and Unicode) pass through unchanged.
  2. `crates/scriptui-tui/src/chrome.rs`:
     - In `render_tab_bar`, sanitize `buf.display_name()` before formatting/truncating tab labels and computing `tab_width`.
     - In `render_status_bar`, sanitize `active.display_name()`, `state.status_message`, `locale_str`, and `theme_str` before rendering spans.
  3. `crates/scriptui-tui/src/preview_pane.rs`:
     - In `render_preview_pane`, sanitize each `seg.text` before constructing `Span::styled(...)`.
  4. `crates/scriptui-tui/src/modals.rs`:
     - In `render_spell_quick_fix`, sanitize `popup.diagnostic.word` (for title and personal/ignore action labels) and every suggestion string before computing modal width and rendering spans.
     - In `render_file_prompt`, sanitize `state.file_prompt_input` before constructing `Span::styled(...)`.

Must still work:
  - Clean ASCII/UTF-8 tab bar, status bar, preview pane `[SYNC]` rendering, spell quick-fix modal, and file prompt modal at standard and narrow viewport sizes (including `20x1` status/tab bar and `24x6` modals with long text).

Drops: none

Tests:
  - `chrome_sanitizes_control_chars_in_tabs_and_status_bar` (in `chrome.rs`): render a tab whose filename contains `"\x1b[31mred\x07\r.md"` and a `status_message` containing `"warn\x1b[2J\x08\x9b!"` at both `80x1` and `20x1` -> no cell in the rendered `TestBackend` buffer contains any `ch.is_control()`, while printable substrings (`red`, `warn`) remain rendered.
  - `preview_pane_sanitizes_control_chars_in_segments` (in `preview_pane.rs`): render a document containing `"\x1b[31mhello\x07\x9b"` via `render_preview_pane` -> no rendered cell contains any `ch.is_control()`, while `"hello"` is rendered.
  - `modals_sanitize_control_chars_in_spell_and_file_prompts` (in `modals.rs`): render `SpellQuickFix` with word/suggestion containing `"\x1b[31m"` and `OpenFilePrompt` with `file_prompt_input` containing `"/tmp/a\x1b[2J\x07b.md"` at both `60x10` and `24x6` -> no rendered cell contains any `ch.is_control()`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn chrome_sanitizes_control_chars_in_tabs_and_status_bar\b' crates/scriptui-tui/src/chrome.rs && grep -qE 'fn preview_pane_sanitizes_control_chars_in_segments\b' crates/scriptui-tui/src/preview_pane.rs && grep -qE 'fn modals_sanitize_control_chars_in_spell_and_file_prompts\b' crates/scriptui-tui/src/modals.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 17D: Fix GFM Parsing Edge Cases in `markdown.rs`

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0031`

```text
[STEP_ID]
STEP 17D: Fix duplicate autolinks, unclosed fenced code block bounds, reference link definition spellcheck skipping, and CRLF front matter byte ranges in `parse_gfm`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/markdown.rs
READ_ONLY_REFS:
  - crates/scriptui-core/tests/markdown_spell_pipeline.rs:1-85 (full GFM + spell pipeline assertions)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change public struct definitions (`MdTokenKind`, `MdSpan`, `CodeBlockRegion`, `GfmDocument`) or `gfm_options` feature flags.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `parse_gfm` accurately locates repeated autolinks, preserves body lines of unclosed fenced code blocks at EOF, skips reference link definitions from spellcheck, and computes exact byte spans and line offsets for CRLF front matter.

Contract & Behavior:
  1. `crates/scriptui-core/src/markdown.rs` (duplicate autolinks):
     - Maintain a monotonic search cursor within the enclosing block (or document) when locating synthetic-sourcepos GFM autolinks so repeated identical autolinks (e.g., two occurrences of `https://example.com/a` in the same paragraph) each resolve to their own distinct byte range, emitting separate `MdTokenKind::Link` spans and `spell_skip_byte_ranges` entries.
  2. `crates/scriptui-core/src/markdown.rs` (unclosed fenced code blocks at EOF):
     - For `NodeValue::CodeBlock(cb)` with `cb.fenced == true`, inspect the source text of `span.end_line` to verify whether it is a valid closing fence (up to 3 leading spaces, at least 3 repeated backticks `` ` `` or tildes `~` matching the fence character, and only optional trailing whitespace). Only set `body_end = span.end_line - 1` when `span.end_line` is a closing fence; otherwise keep `body_end = span.end_line` and `body_start = (span.start_line + 1).min(span.end_line)`.
  3. `crates/scriptui-core/src/markdown.rs` (reference link definitions):
     - Scan document lines outside code blocks and front matter for CommonMark reference link definitions (up to 3 leading spaces, `[non-empty label]:`, optional whitespace, non-empty destination URL or `<...>` destination, optional title) and add their source byte ranges to `spell_skip_byte_ranges` so URLs and reference labels are excluded from spellcheck.
  4. `crates/scriptui-core/src/markdown.rs` (CRLF front matter):
     - For `NodeValue::FrontMatter(raw)`, compute the original source byte range from `self.line_index` using the front matter line count (`self.line_offset`) rather than `raw.len()`, so CRLF (`\r\n`) front matter spans its full original byte range (including all `\r` bytes and the closing `---` line) in both `MdTokenKind::FrontMatter` and `spell_skip_byte_ranges`, while subsequent AST nodes keep accurate 0-based line numbers.

Must still work:
  - Closed fenced code blocks, indented code blocks, single autolinks, LF front matter, GFM alerts, tables, task lists, and `markdown_spell_pipeline` integration tests.

Drops: none

Tests:
  - `parse_gfm_handles_duplicate_autolinks_unclosed_fence_ref_defs_and_crlf_front_matter`: exercise `parse_gfm` on (a) `"Visit https://example.com/a and https://example.com/a"` -> 2 distinct `MdTokenKind::Link` spans at different columns and both byte ranges skipped; (b) `"```rust\nlet x = 1;\nlet y = 2;"` -> `code_blocks[0]` has `start_line == 1`, `end_line == 2`, `language == "rust"`, and `is_line_in_code_block(2).is_some()`; (c) `"[docs]: https://example.com/wrld\n\nSee [docs].\n"` -> byte range of the reference definition line is covered by `spell_skip_byte_ranges`; (d) `"---\r\ntitle: wrld\r\n---\r\n# Heading\r\n"` -> `MdTokenKind::FrontMatter` spans lines `0..=2`, `spell_skip_byte_ranges` covers the full CRLF front matter bytes through the closing `---`, and `MdTokenKind::Heading(1)` is on line `3`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn parse_gfm_handles_duplicate_autolinks_unclosed_fence_ref_defs_and_crlf_front_matter\b' crates/scriptui-core/src/markdown.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 17E: Wire `PersonalDictionary` Persistence, Preserve User Words Across Locale Switch, and Support ASCII Digits in Spellcheck Tokens

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0031`

```text
[STEP_ID]
STEP 17E: Align spellcheck tokenization with Hunspell ASCII-digit `WORDCHARS`, wire `PersonalDictionary` load/save in `EditorState`, and preserve personal and ignored words across `switch_spell_locale`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/spell.rs
  - crates/scriptui-core/src/editor.rs
READ_ONLY_REFS:
  - crates/scriptui-core/assets/dicts/en_US.aff:1-20 (WORDCHARS 0123456789)
  - crates/scriptui-tui/src/app.rs:83-113 (EditorState::new_with_dirs caller)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `EditorState::new` or `EditorState::new_with_dirs` method signatures or `PersonalDictionary::load_from_file` / `save_to_file` signatures.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Spellchecking keeps alphanumeric tokens like `"1st"` and `"utf8"` intact without flagging pure numbers, `EditorState` loads and persists `personal.dic` automatically in the configured dictionary directory, and switching spellcheck locales preserves both personal-dictionary and session-ignored words.

Contract & Behavior:
  1. `crates/scriptui-core/src/spell.rs`:
     - Update `is_word_char` to accept ASCII digits (`ch.is_alphabetic() || ch.is_ascii_digit() || is_apostrophe(ch)`).
     - In `SpellEngine::check_document`, skip any token that contains no alphabetic characters (e.g. `"2026"`, `"42"`) so pure numeric tokens are not flagged as misspellings, while alphanumeric words (`"1st"`, `"2nd"`, `"utf8"`) are checked as single tokens rather than split at digits.
     - Add public accessors/transfer methods on `SpellEngine`:
       - `pub fn personal(&self) -> &PersonalDictionary`
       - `pub fn set_personal(&mut self, personal: PersonalDictionary)`
       - `pub fn copy_user_words_from(&mut self, other: &SpellEngine)` — merges all words from `other.personal` and `other.ignored` into `self` without removing words already in `self`.
  2. `crates/scriptui-core/src/editor.rs`:
     - Store `personal_dict_path: Option<PathBuf>` on `EditorState`, set in `EditorState::new_with_dirs` to `dict_dirs.first().map(|dir| dir.join("personal.dic"))` (`None` when `dict_dirs` is empty).
     - In `EditorState::new_with_dirs`: when `spell_engine` is `Some` and `personal_dict_path` points to an existing file (`path.is_file()`), load it via `PersonalDictionary::load_from_file(&path)` and attach it via `engine.set_personal(...)`. On load error, append a non-fatal warning to `warnings` and continue with an empty `PersonalDictionary`.
     - In `EditorState::add_spell_popup_word_to_personal_dict(&mut self) -> bool`: after adding the word to `engine.personal_mut()`, if `self.personal_dict_path` is `Some(path)`, persist via `engine.personal().save_to_file(path)`. If saving fails, keep the in-memory word added, set `self.status_message` to a descriptive warning, and still return `true`.
     - In `EditorState::switch_spell_locale(&mut self, locale: &str, search_dirs: &[PathBuf]) -> ScriptuiResult<()>`: before assigning `self.spell_engine = Some(engine)`, if `self.spell_engine` is `Some(ref prev)`, call `engine.copy_user_words_from(prev)` so personal and session-ignored words survive locale switches.

Must still work:
  - `EditorState::new`, `EditorState::new_with_dirs`, `SpellEngine::default_en_us`, `SpellEngine::load_locale`, curly apostrophes (`don’t`), all-caps acronyms (`GFM`), `replace_active_and_all_and_spell_dict_helpers`, and `markdown_spell_pipeline`.

Drops: none

Tests:
  - `spell_handles_ascii_digit_tokens_without_flagging_pure_numbers` (in `spell.rs`): `SpellEngine::default_en_us().check_document("1st 2nd 2026 utf8", &[])` -> `"1st"`, `"2nd"`, and `"2026"` produce zero diagnostics, and any diagnostic for `"utf8"` reports `word == "utf8"` (not `"utf"`).
  - `editor_persists_personal_dictionary_and_preserves_words_across_locale_switch` (in `editor.rs`): construct `EditorState::new_with_dirs` with a temp `dict_dir`, add `"xyzzyword"` via `open_spell_quick_fix_at_cursor` + `add_spell_popup_word_to_personal_dict`, ignore `"quuxword"` via `ignore_spell_popup_word` -> `dict_dir/personal.dic` exists on disk, a fresh `EditorState::new_with_dirs` with the same `dict_dir` loads `"xyzzyword"` and does not flag it, and calling `switch_spell_locale("en_US", &[dict_dir])` on the original editor preserves both `"xyzzyword"` and `"quuxword"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn spell_handles_ascii_digit_tokens_without_flagging_pure_numbers\b' crates/scriptui-core/src/spell.rs && grep -qE 'fn editor_persists_personal_dictionary_and_preserves_words_across_locale_switch\b' crates/scriptui-core/src/editor.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 18 Step Blocks

### STEP 18A: Fix Nested Closing Fences, Paragraph-Continuation Ref-Defs, and Image Autolink Cursor (`BUG-0044`, `BUG-0047`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 18A: Fix nested closed fenced code blocks (blockquotes/indented list items), prevent paragraph continuations from matching reference-link skip ranges, and advance autolink_cursor past NodeValue::Image in markdown.rs (Advances: BUG-0044, BUG-0047).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/markdown.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/markdown.rs:251-406 (CollectCtx, NodeValue::Link, NodeValue::CodeBlock)
  - crates/scriptui-core/src/markdown.rs:514-605 (is_closing_fence, collect_reference_link_def_skip_ranges, is_reference_link_definition)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do NOT change public types or signatures in `crates/scriptui-core/src/markdown.rs`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Nested closed fenced code blocks exclude their closing fence from `CodeBlockRegion`, paragraph-continuation lines beginning with `[label]: text` remain spellcheckable, and autolinks following an image with the same URL resolve to the autolink's own span and skip range.

Contract & Behavior:
  1. `crates/scriptui-core/src/markdown.rs` — closing fence detection (`BUG-0044`):
     - When computing `(body_start, body_end)` for a fenced `NodeValue::CodeBlock`, recognize closing fences inside container blocks:
       - Blockquote-prefixed lines (one or more `>` markers with optional surrounding spaces, e.g., `> ``` ` or `> > ``` `).
       - Indented list-item lines (leading indentation at or within 3 spaces of the opening fence's container indentation, e.g., `- item\n    ```rust\n    let x = 1;\n    ``` `).
     - For a closed fenced code block with at least one body line, `CodeBlockRegion.end_line` is `span.end_line - 1` (so `is_line_in_code_block(closing_fence_line)` is `None`).
     - Unclosed fenced code blocks at EOF (top-level or nested) still keep `CodeBlockRegion.end_line == span.end_line`.
     - A body line inside an unclosed top-level fenced code block that is indented 4 or more spaces past the opening fence's container (e.g., `    ``` ` inside a column-0 unclosed fence) is NOT treated as a closing fence.
  2. `crates/scriptui-core/src/markdown.rs` — reference link definition skip ranges (`BUG-0047`):
     - `collect_reference_link_def_skip_ranges` must NOT add lines that belong to a parsed `NodeValue::Paragraph` AST node (since CommonMark forbids link reference definitions from interrupting a paragraph).
     - Standalone link reference definitions (not part of a `Paragraph`, `CodeBlock`, or `FrontMatter`) remain covered by `spell_skip_byte_ranges`.
  3. `crates/scriptui-core/src/markdown.rs` — `NodeValue::Image` autolink cursor (`BUG-0047`):
     - When `CollectCtx::collect` visits `NodeValue::Image(_)`, advance `self.autolink_cursor` to at least the end byte offset of the image node's `sourcepos` range so a subsequent GFM autolink with the same URL in the same paragraph searches after the image rather than matching the URL inside the image syntax.

Must still work:
  - Top-level closed fenced code blocks, empty closed fenced code blocks (` ```rust\n``` `), unclosed fenced code blocks at EOF, duplicate GFM autolinks, standalone reference link definitions, CRLF front matter, and all existing `markdown.rs` and `markdown_spell_pipeline` tests.

Drops: none

Tests:
  - `parse_gfm_excludes_closing_fence_in_blockquotes_and_indented_lists`: parse (a) `"> ```rust\n> let x = 1;\n> ```\n"`, (b) `"- item\n    ```rust\n    let x = 1;\n    ```\n"`, and (c) unclosed top-level `"```rust\nlet x = 1;\n    ```"` -> (a) and (b) report `CodeBlockRegion` covering only the `let x = 1;` body line (`is_line_in_code_block` is `Some("rust")` on the body line and `None` on the closing fence line); (c) keeps `end_line == 2` because the 4-space-indented backticks are body text, not a closing fence.
  - `parse_gfm_preserves_paragraph_continuation_and_advances_autolink_cursor_past_image`: parse (a) `"See below\n[note]: wrld\n"` -> byte range of `"wrld"` is NOT covered by `spell_skip_byte_ranges`; parse (b) `"![alt](https://example.com/a) https://example.com/a"` -> the `MdTokenKind::Link` span and its `spell_skip_byte_ranges` entry cover the trailing autolink (`start_col == 30`, `end_col == 51`), not the URL inside `![alt](...)`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn parse_gfm_excludes_closing_fence_in_blockquotes_and_indented_lists\b' crates/scriptui-core/src/markdown.rs && grep -qE 'fn parse_gfm_preserves_paragraph_continuation_and_advances_autolink_cursor_past_image\b' crates/scriptui-core/src/markdown.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 18B: Load `personal.dic` on `switch_spell_locale` After Disabled Startup & Tighten Digit Token Test (`BUG-0045`, `TASK-0090`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 18B: Load existing personal.dic in EditorState::switch_spell_locale when spell_engine was None, and add a non-empty diagnostic count assertion in spell.rs (Advances: BUG-0045, TASK-0090).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/editor.rs
  - crates/scriptui-core/src/spell.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/editor.rs:269-303 (EditorState::new_with_dirs personal.dic loading)
  - crates/scriptui-core/src/editor.rs:486-520 (switch_spell_locale, add_spell_popup_word_to_personal_dict)
  - crates/scriptui-core/src/spell.rs:758-771 (spell_handles_ascii_digit_tokens_without_flagging_pure_numbers)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do NOT change public method signatures on `EditorState` or `SpellEngine`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Switching spell locale after starting with `spell_enabled = false` preserves existing on-disk `personal.dic` words instead of clobbering them on add, and the ASCII-digit spellcheck test fails if `check_document` returns empty.

Contract & Behavior:
  1. `crates/scriptui-core/src/editor.rs` — `EditorState::switch_spell_locale` (`BUG-0045`):
     - If `self.spell_engine` is `Some(ref prev)`, continue copying user words via `engine.copy_user_words_from(prev)`.
     - If `self.spell_engine` is `None` and `self.personal_dict_path` is `Some(ref path)` where `path.is_file()`, load `PersonalDictionary::load_from_file(path)` and attach it with `engine.set_personal(personal)`.
     - If `PersonalDictionary::load_from_file(path)` returns an error, do not fail the locale switch; set `self.status_message` to `Some(format!("Personal dictionary '{}' could not be loaded: {err}", path.display()))` and continue with an empty `PersonalDictionary`.
  2. `crates/scriptui-core/src/spell.rs` — `spell_handles_ascii_digit_tokens_without_flagging_pure_numbers` (`TASK-0090`):
     - Assert `diags.len() == 1` and `diags[0].word == "utf8"` for `engine.check_document("1st 2nd 2026 utf8", &[])` so the test cannot pass vacuously when `diags` is empty.

Must still work:
  - `EditorState::new_with_dirs` with `spell_enabled = true` and `spell_enabled = false`, `editor_persists_personal_dictionary_and_preserves_words_across_locale_switch`, `add_spell_popup_word_to_personal_dict`, `ignore_spell_popup_word`, and all existing `spell.rs` tests.

Drops: none

Tests:
  - `editor_switch_spell_locale_after_disabled_startup_loads_and_preserves_personal_dict` (in `editor.rs`): pre-create `dict_dir/personal.dic` containing `"preexistingword\n"`, initialize `EditorState::new_with_dirs` with `config.spell_enabled = false` and `&[dict_dir]`, call `switch_spell_locale("en_US", &[dict_dir])`, verify `"preexistingword"` is not flagged, then add `"newlyaddedword"` via `open_spell_quick_fix_at_cursor` + `add_spell_popup_word_to_personal_dict` -> `dict_dir/personal.dic` on disk contains both `"preexistingword"` and `"newlyaddedword"`.
  - `spell_handles_ascii_digit_tokens_without_flagging_pure_numbers` (in `spell.rs`): `engine.check_document("1st 2nd 2026 utf8", &[])` -> `diags.len() == 1` and `diags[0].word == "utf8"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn editor_switch_spell_locale_after_disabled_startup_loads_and_preserves_personal_dict\b' crates/scriptui-core/src/editor.rs && grep -qE 'assert_eq!\(diags\.len\(\), 1\)' crates/scriptui-core/src/spell.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 18C: Sanitize C0/C1 Control Characters in Find/Replace Bar and Command Palette (`BUG-0046`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 18C: Sanitize C0/C1 control characters when rendering find/replace inputs and command palette query and entry labels (Advances: BUG-0046).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/find_bar.rs
  - crates/scriptui-tui/src/palette.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/src/chrome.rs:10-23 (sanitize_control_chars)
  - crates/scriptui-tui/src/find_bar.rs:75-106 (render_find_bar)
  - crates/scriptui-tui/src/palette.rs:253-275 (render_command_palette)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do NOT mutate underlying `find_replace.query.pattern`, `find_replace.replacement`, `palette.query`, or `entry.label` data; sanitize only the rendered display strings.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Rendered cells in the find/replace bar and command palette never contain raw C0 or C1 control characters (`\x1b`, `\x07`, `\u{9b}`, etc.), even when queries, replacements, or dynamic palette labels (such as theme or locale names from disk) contain them.

Contract & Behavior:
  1. `crates/scriptui-tui/src/find_bar.rs`:
     - In `render_find_bar`, pass `state.find_replace.query.pattern` and `state.find_replace.replacement` through `crate::chrome::sanitize_control_chars` before constructing `Span::styled`.
  2. `crates/scriptui-tui/src/palette.rs`:
     - In `render_command_palette`, pass `state.palette.query` and each rendered `entry.label` through `crate::chrome::sanitize_control_chars` before constructing `Span::styled`.
  3. Rendering invariants:
     - Tabs (`\t`) render as spaces and all other `char::is_control()` characters (C0 and C1) render as `?`, matching `chrome.rs`, `modals.rs`, and `preview_pane.rs`.
     - Narrow viewports and long inputs/labels render cleanly without panicking or leaking raw control characters into any cell of the rendered region.

Must still work:
  - Find/replace query matching, replacement execution, `handle_find_bar_key`, `filter_palette_entries`, `handle_palette_key`, and all existing `find_bar.rs`, `palette.rs`, and `tui_integration.rs` tests.

Drops: none

Tests:
  - `find_bar_sanitizes_control_chars_at_standard_and_narrow_widths` (in `find_bar.rs`): render `render_find_bar` in `OverlayMode::Replace` via `TestBackend` at both `80x2` and narrow `20x2` with pattern `"a\x1b[31m\t\u{9b}long_query_text_here"` and replacement `"r\x07\x1b_long_replacement_text"` -> no cell in the rendered buffer contains a control character (`!ch.is_control()`), and at `80x2` the rendered text shows `?` in place of C0/C1 control chars and space in place of `\t` while `state.find_replace.query.pattern` and `state.find_replace.replacement` remain unmodified.
  - `palette_sanitizes_control_chars_in_query_and_labels_at_standard_and_narrow_widths` (in `palette.rs`): render `render_command_palette` via `TestBackend` at both `60x10` and narrow `24x6` with `state.palette.query = "theme\x1b\u{9b}"` and a `PaletteEntry` whose label is `"theme\x1b\u{9b}\t\x07_long_theme_label_name_for_narrow_clip"` (matching the query so both the query line and the entry row render) -> no cell in the rendered buffer contains a control character (`!ch.is_control()`), and at `60x10` the rendered text shows `?` for C0/C1 control chars and space for `\t` while `state.palette.query` and `entry.label` remain unmodified.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn find_bar_sanitizes_control_chars_at_standard_and_narrow_widths\b' crates/scriptui-tui/src/find_bar.rs && grep -qE 'fn palette_sanitizes_control_chars_in_query_and_labels_at_standard_and_narrow_widths\b' crates/scriptui-tui/src/palette.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 19 Step Blocks

### STEP 19A: Cache `WrappedLayout` & Eliminate Per-Frame Analysis Clones (`BUG-0048`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 19A: Cache WrappedLayout in EditorState and borrow cached GFM/spell analysis without per-frame cloning in render_editor_viewport so 5,000-line scroll frames pass under 500ms in debug builds (Advances: BUG-0048).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/editor.rs
  - crates/scriptui-tui/src/viewport.rs
  - crates/scriptui-tui/src/app.rs
  - crates/scriptui-tui/tests/tui_integration.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/editor.rs:335-389 (active_analysis, analysis_cache, open_file, analysis_recompute_count)
  - crates/scriptui-core/src/layout.rs:14-19,199-230 (WrappedLayout, compute_wrapped_layout)
  - crates/scriptui-tui/src/viewport.rs:96-205 (render_editor_viewport)
  - crates/scriptui-tui/src/app.rs:146-191 (render_frame layout handling)
  - crates/scriptui-tui/tests/tui_integration.rs:403-469 (large_file_cached_analysis_and_viewport_render_responsiveness)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do NOT relax, remove, or cfg-gate the `< Duration::from_millis(500)` assertion in `large_file_cached_analysis_and_viewport_render_responsiveness`.
  - Do NOT change the public signature of `render_editor_viewport` or `FrameState`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Scrolling a 5,000-line Markdown document reuses cached `WrappedLayout` and cached GFM/spell analysis without recomputing soft wraps or cloning `GfmDocument`/`Vec<SpellDiagnostic>` on every frame, keeping 10 scroll frames well under 500ms even in debug builds.

Contract & Behavior:
  1. `crates/scriptui-core/src/editor.rs` (`EditorState`):
     - Add a `WrappedLayout` cache keyed by `(doc_id, buffer_index, doc_revision, viewport_width, soft_wrap, tab_width)` and a `layout_recomputes: u64` counter initialized to `0` (parallel to `analysis_cache` / `analysis_recomputes`).
     - Expose public methods:
       - `pub fn active_wrapped_layout(&mut self, viewport_width: usize, soft_wrap: bool, tab_width: usize) -> &WrappedLayout` — returns the cached layout when the key matches; otherwise recomputes via `compute_wrapped_layout`, increments `layout_recomputes`, stores it, and returns `&WrappedLayout`.
       - `pub fn cached_wrapped_layout(&self) -> Option<&WrappedLayout>` — returns the currently cached `WrappedLayout` without recomputing.
       - `pub fn layout_recompute_count(&self) -> u64` — returns total `WrappedLayout` recomputations.
       - `pub fn cached_active_analysis(&self) -> Option<(&GfmDocument, &[SpellDiagnostic])>` — returns the currently cached GFM/spell analysis without cloning or recomputing.
     - In `EditorState::open_file`, clear the layout cache (`None`) alongside `analysis_cache` so replacing an empty buffer cannot serve stale layout.
  2. `crates/scriptui-tui/src/viewport.rs` (`render_editor_viewport`):
     - Keep the public signature `pub fn render_editor_viewport(frame: &mut Frame, area: Rect, state: &mut EditorState, follow_cursor: bool) -> (ViewportMetrics, WrappedLayout)` unchanged.
     - Populate/reuse the wrapped layout via `state.active_wrapped_layout(text_area.width.max(1) as usize, soft_wrap, tab_width)` instead of calling `compute_wrapped_layout` directly on every frame.
     - Populate/refresh analysis via `state.active_analysis()`, then borrow `(gfm_doc, spell_diagnostics)` via `state.cached_active_analysis()` and `layout` via `state.cached_wrapped_layout()` immutably during the visible-row rendering loop instead of cloning `GfmDocument` and `Vec<SpellDiagnostic>` on every frame.
  3. `crates/scriptui-tui/src/app.rs` (`TuiApp::render_frame`):
     - In the preview-only fallback branch (`regions.editor.is_none()` with `regions.preview.is_some()`), obtain the layout via `self.state.active_wrapped_layout(fallback_width, self.state.config.soft_wrap, tab_width).clone()` instead of calling `compute_wrapped_layout` directly.
  4. `crates/scriptui-tui/tests/tui_integration.rs` (`large_file_cached_analysis_and_viewport_render_responsiveness`):
     - Keep `elapsed < Duration::from_millis(500)` intact.
     - Assert `app.state.layout_recompute_count() == 1` both after the initial render and after the 10 scroll frames.

Must still work:
  - Soft-wrap toggle (`Alt+Z`), terminal resize, buffer switching, `open_file` replacing an empty buffer, tab-width changes, preview-only scroll sync, mouse hit-testing, and all existing `editor.rs`, `viewport.rs`, `app.rs`, `mouse.rs`, and `tui_integration.rs` tests.

Drops: none

Tests:
  - `active_wrapped_layout_caches_and_invalidates_on_edit_width_wrap_and_tab_change` (in `editor.rs`): construct `EditorState` with a multi-line document, call `active_wrapped_layout(40, true, 4)` twice -> `layout_recompute_count() == 1`; then change `viewport_width` to `20`, toggle `soft_wrap` to `false`, change `tab_width` to `2`, and call `insert_text("x")` -> each change increments `layout_recompute_count()` by 1 (reaching `5`), and repeating the final call leaves `layout_recompute_count()` at `5`.
  - `large_file_cached_analysis_and_viewport_render_responsiveness` (in `tui_integration.rs`): 5,000+ line document rendered at `100x30` followed by 10 `MouseEventKind::ScrollDown` frames -> `analysis_recompute_count() == 1`, `layout_recompute_count() == 1`, `scroll_line > 0`, and `elapsed < Duration::from_millis(500)`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn active_wrapped_layout\b' crates/scriptui-core/src/editor.rs && grep -qE 'pub fn cached_active_analysis\b' crates/scriptui-core/src/editor.rs && grep -qE 'fn active_wrapped_layout_caches_and_invalidates_on_edit_width_wrap_and_tab_change\b' crates/scriptui-core/src/editor.rs && grep -qE 'layout_recompute_count' crates/scriptui-tui/tests/tui_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 19B: Fix Nested Closing Fences, Paragraph-Continuation Ref-Defs, and Image Autolink Cursor (`BUG-0044`, `BUG-0047`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 19B: Fix nested closed fenced code blocks (blockquotes/indented list items), prevent paragraph continuations from matching reference-link skip ranges, and advance autolink_cursor past NodeValue::Image in markdown.rs (re-stage of deferred STEP 18A; Advances: BUG-0044, BUG-0047).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/markdown.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/markdown.rs:251-406 (CollectCtx, NodeValue::Link, NodeValue::CodeBlock)
  - crates/scriptui-core/src/markdown.rs:514-605 (is_closing_fence, collect_reference_link_def_skip_ranges, is_reference_link_definition)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do NOT change public types or signatures in `crates/scriptui-core/src/markdown.rs`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Nested closed fenced code blocks exclude their closing fence from `CodeBlockRegion`, paragraph-continuation lines beginning with `[label]: text` remain spellcheckable, and autolinks following an image with the same URL resolve to the autolink's own span and skip range.

Contract & Behavior:
  1. `crates/scriptui-core/src/markdown.rs` — closing fence detection (`BUG-0044`):
     - When computing `(body_start, body_end)` for a fenced `NodeValue::CodeBlock`, recognize closing fences inside container blocks:
       - Blockquote-prefixed lines (one or more `>` markers with optional surrounding spaces, e.g., `> ``` ` or `> > ``` `).
       - Indented list-item lines (leading indentation at or within 3 spaces of the opening fence's container indentation, e.g., `- item\n    ```rust\n    let x = 1;\n    ``` `).
     - For a closed fenced code block with at least one body line, `CodeBlockRegion.end_line` is `span.end_line - 1` (so `is_line_in_code_block(closing_fence_line)` is `None`).
     - Unclosed fenced code blocks at EOF (top-level or nested) still keep `CodeBlockRegion.end_line == span.end_line`.
     - A body line inside an unclosed top-level fenced code block that is indented 4 or more spaces past the opening fence's container (e.g., `    ``` ` inside a column-0 unclosed fence) is NOT treated as a closing fence.
  2. `crates/scriptui-core/src/markdown.rs` — reference link definition skip ranges (`BUG-0047`):
     - `collect_reference_link_def_skip_ranges` must NOT add lines that belong to a parsed `NodeValue::Paragraph` AST node (since CommonMark forbids link reference definitions from interrupting a paragraph).
     - Standalone link reference definitions (not part of a `Paragraph`, `CodeBlock`, or `FrontMatter`) remain covered by `spell_skip_byte_ranges`.
  3. `crates/scriptui-core/src/markdown.rs` — `NodeValue::Image` autolink cursor (`BUG-0047`):
     - When `CollectCtx::collect` visits `NodeValue::Image(_)`, advance `self.autolink_cursor` to at least the end byte offset of the image node's `sourcepos` range so a subsequent GFM autolink with the same URL in the same paragraph searches after the image rather than matching the URL inside the image syntax.

Must still work:
  - Top-level closed fenced code blocks, empty closed fenced code blocks (` ```rust\n``` `), unclosed fenced code blocks at EOF, duplicate GFM autolinks, standalone reference link definitions, CRLF front matter, and all existing `markdown.rs` and `markdown_spell_pipeline` tests.

Drops: none

Tests:
  - `parse_gfm_excludes_closing_fence_in_blockquotes_and_indented_lists`: parse (a) `"> ```rust\n> let x = 1;\n> ```\n"`, (b) `"- item\n    ```rust\n    let x = 1;\n    ```\n"`, and (c) unclosed top-level `"```rust\nlet x = 1;\n    ```"` -> (a) and (b) report `CodeBlockRegion` covering only the `let x = 1;` body line (`is_line_in_code_block` is `Some("rust")` on the body line and `None` on the closing fence line); (c) keeps `end_line == 2` because the 4-space-indented backticks are body text, not a closing fence.
  - `parse_gfm_preserves_paragraph_continuation_and_advances_autolink_cursor_past_image`: parse (a) `"See below\n[note]: wrld\n"` -> byte range of `"wrld"` is NOT covered by `spell_skip_byte_ranges`; parse (b) `"![alt](https://example.com/a) https://example.com/a"` -> the `MdTokenKind::Link` span and its `spell_skip_byte_ranges` entry cover the trailing autolink (`start_col == 30`, `end_col == 51`), not the URL inside `![alt](...)`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn parse_gfm_excludes_closing_fence_in_blockquotes_and_indented_lists\b' crates/scriptui-core/src/markdown.rs && grep -qE 'fn parse_gfm_preserves_paragraph_continuation_and_advances_autolink_cursor_past_image\b' crates/scriptui-core/src/markdown.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 19C: Load `personal.dic` on `switch_spell_locale` After Disabled Startup & Tighten Digit Token Test (`BUG-0045`, `TASK-0090`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 19C: Load existing personal.dic in EditorState::switch_spell_locale when spell_engine was None, and add a non-empty diagnostic count assertion in spell.rs (re-stage of deferred STEP 18B; Advances: BUG-0045, TASK-0090).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/editor.rs
  - crates/scriptui-core/src/spell.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/editor.rs (EditorState::new_with_dirs personal.dic loading, switch_spell_locale, add_spell_popup_word_to_personal_dict)
  - crates/scriptui-core/src/spell.rs:758-771 (spell_handles_ascii_digit_tokens_without_flagging_pure_numbers)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do NOT change public method signatures on `EditorState` or `SpellEngine`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Switching spell locale after starting with `spell_enabled = false` preserves existing on-disk `personal.dic` words instead of clobbering them on add, and the ASCII-digit spellcheck test fails if `check_document` returns empty.

Contract & Behavior:
  1. `crates/scriptui-core/src/editor.rs` — `EditorState::switch_spell_locale` (`BUG-0045`):
     - If `self.spell_engine` is `Some(ref prev)`, continue copying user words via `engine.copy_user_words_from(prev)`.
     - If `self.spell_engine` is `None` and `self.personal_dict_path` is `Some(ref path)` where `path.is_file()`, load `PersonalDictionary::load_from_file(path)` and attach it with `engine.set_personal(personal)`.
     - If `PersonalDictionary::load_from_file(path)` returns an error, do not fail the locale switch; set `self.status_message` to `Some(format!("Personal dictionary '{}' could not be loaded: {err}", path.display()))` and continue with an empty `PersonalDictionary`.
  2. `crates/scriptui-core/src/spell.rs` — `spell_handles_ascii_digit_tokens_without_flagging_pure_numbers` (`TASK-0090`):
     - Assert `diags.len() == 1` and `diags[0].word == "utf8"` for `engine.check_document("1st 2nd 2026 utf8", &[])` so the test cannot pass vacuously when `diags` is empty.

Must still work:
  - `EditorState::new_with_dirs` with `spell_enabled = true` and `spell_enabled = false`, `editor_persists_personal_dictionary_and_preserves_words_across_locale_switch`, `add_spell_popup_word_to_personal_dict`, `ignore_spell_popup_word`, and all existing `spell.rs` tests.

Drops: none

Tests:
  - `editor_switch_spell_locale_after_disabled_startup_loads_and_preserves_personal_dict` (in `editor.rs`): pre-create `dict_dir/personal.dic` containing `"preexistingword\n"`, initialize `EditorState::new_with_dirs` with `config.spell_enabled = false` and `&[dict_dir]`, call `switch_spell_locale("en_US", &[dict_dir])`, verify `"preexistingword"` is not flagged, then add `"newlyaddedword"` via `open_spell_quick_fix_at_cursor` + `add_spell_popup_word_to_personal_dict` -> `dict_dir/personal.dic` on disk contains both `"preexistingword"` and `"newlyaddedword"`.
  - `spell_handles_ascii_digit_tokens_without_flagging_pure_numbers` (in `spell.rs`): `engine.check_document("1st 2nd 2026 utf8", &[])` -> `diags.len() == 1` and `diags[0].word == "utf8"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn editor_switch_spell_locale_after_disabled_startup_loads_and_preserves_personal_dict\b' crates/scriptui-core/src/editor.rs && grep -qE 'assert_eq!\(diags\.len\(\), 1\)' crates/scriptui-core/src/spell.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 19D: Sanitize C0/C1 Control Characters in Find/Replace Bar and Command Palette (`BUG-0046`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 19D: Sanitize C0/C1 control characters when rendering find/replace inputs and command palette query and entry labels (re-stage of deferred STEP 18C; Advances: BUG-0046).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/find_bar.rs
  - crates/scriptui-tui/src/palette.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/src/chrome.rs:10-23 (sanitize_control_chars)
  - crates/scriptui-tui/src/find_bar.rs:75-106 (render_find_bar)
  - crates/scriptui-tui/src/palette.rs:253-275 (render_command_palette)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do NOT mutate underlying `find_replace.query.pattern`, `find_replace.replacement`, `palette.query`, or `entry.label` data; sanitize only the rendered display strings.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Rendered cells in the find/replace bar and command palette never contain raw C0 or C1 control characters (`\x1b`, `\x07`, `\u{9b}`, etc.), even when queries, replacements, or dynamic palette labels (such as theme or locale names from disk) contain them.

Contract & Behavior:
  1. `crates/scriptui-tui/src/find_bar.rs`:
     - In `render_find_bar`, pass `state.find_replace.query.pattern` and `state.find_replace.replacement` through `crate::chrome::sanitize_control_chars` before constructing `Span::styled`.
  2. `crates/scriptui-tui/src/palette.rs`:
     - In `render_command_palette`, pass `state.palette.query` and each rendered `entry.label` through `crate::chrome::sanitize_control_chars` before constructing `Span::styled`.
  3. Rendering invariants:
     - Tabs (`\t`) render as spaces and all other `char::is_control()` characters (C0 and C1) render as `?`, matching `chrome.rs`, `modals.rs`, and `preview_pane.rs`.
     - Narrow viewports and long inputs/labels render cleanly without panicking or leaking raw control characters into any cell of the rendered region.

Must still work:
  - Find/replace query matching, replacement execution, `handle_find_bar_key`, `filter_palette_entries`, `handle_palette_key`, and all existing `find_bar.rs`, `palette.rs`, and `tui_integration.rs` tests.

Drops: none

Tests:
  - `find_bar_sanitizes_control_chars_at_standard_and_narrow_widths` (in `find_bar.rs`): render `render_find_bar` in `OverlayMode::Replace` via `TestBackend` at both `80x2` and narrow `20x2` with pattern `"a\x1b[31m\t\u{9b}long_query_text_here"` and replacement `"r\x07\x1b_long_replacement_text"` -> no cell in the rendered buffer contains a control character (`!ch.is_control()`), and at `80x2` the rendered text shows `?` in place of C0/C1 control chars and space in place of `\t` while `state.find_replace.query.pattern` and `state.find_replace.replacement` remain unmodified.
  - `palette_sanitizes_control_chars_in_query_and_labels_at_standard_and_narrow_widths` (in `palette.rs`): render `render_command_palette` via `TestBackend` at both `60x10` and narrow `24x6` with `state.palette.query = "theme\x1b\u{9b}"` and a `PaletteEntry` whose label is `"theme\x1b\u{9b}\t\x07_long_theme_label_name_for_narrow_clip"` (matching the query so both the query line and the entry row render) -> no cell in the rendered buffer contains a control character (`!ch.is_control()`), and at `60x10` the rendered text shows `?` for C0/C1 control chars and space for `\t` while `state.palette.query` and `entry.label` remain unmodified.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn find_bar_sanitizes_control_chars_at_standard_and_narrow_widths\b' crates/scriptui-tui/src/find_bar.rs && grep -qE 'fn palette_sanitizes_control_chars_in_query_and_labels_at_standard_and_narrow_widths\b' crates/scriptui-tui/src/palette.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 20 Step Blocks

### STEP 20A: Validate Cache Freshness in `cached_active_analysis` / `cached_wrapped_layout` & Clear `layout_cache` on Buffer Transitions (`BUG-0049`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 20A: Validate freshness in EditorState::cached_active_analysis and cached_wrapped_layout and clear layout_cache on buffer create, switch, and close transitions (Advances: BUG-0049).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/editor.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/editor.rs:351-460 (active_analysis, cached_active_analysis, active_wrapped_layout, cached_wrapped_layout, open_file)
  - crates/scriptui-core/src/editor.rs:703-770 (confirm_dirty_action, dispatch buffer transitions)
  - crates/scriptui-tui/src/viewport.rs:123-196 (callers of cached_wrapped_layout and cached_active_analysis)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do NOT change the public signatures of `cached_active_analysis`, `cached_wrapped_layout`, `active_analysis`, `active_wrapped_layout`, or `invalidate_analysis_cache`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Public cache getters `EditorState::cached_active_analysis()` and `EditorState::cached_wrapped_layout()` never return stale data after edits, spell changes, or buffer switches, and `layout_cache` is released immediately on buffer create, switch, and close transitions.

Contract & Behavior:
  1. `crates/scriptui-core/src/editor.rs` (`EditorState::cached_active_analysis`):
     - Return `Some((&cache.gfm, cache.spell_diagnostics.as_slice()))` only when `self.analysis_cache` matches the active buffer's `doc_id`, `buffer_index`, `doc_revision`, and `self.spell_revision`; otherwise return `None`.
  2. `crates/scriptui-core/src/editor.rs` (`EditorState::cached_wrapped_layout`):
     - Return `Some(&cache.layout)` only when `self.layout_cache` matches the active buffer's `doc_id`, `buffer_index`, and `doc_revision`; otherwise return `None`.
  3. `crates/scriptui-core/src/editor.rs` (buffer lifecycle transitions):
     - Clear `self.layout_cache = None` alongside `self.analysis_cache = None` on `Action::NewBuffer`, `Action::CloseBuffer` (`CloseResult::Closed`), `Action::NextBuffer`, `Action::PrevBuffer`, and `OverlayMode::ConfirmCloseBuffer` (matching `open_file`).

Must still work:
  - `active_analysis`, `active_wrapped_layout`, `layout_recompute_count`, `render_editor_viewport` cache hits, `large_file_cached_analysis_and_viewport_render_responsiveness`, and all existing `editor.rs` and `tui_integration.rs` tests.

Drops: none

Tests:
  - `cached_getters_return_none_when_stale_after_edit_spell_or_buffer_switch`: populate both caches via `active_analysis()` and `active_wrapped_layout(40, true, 4)` -> both `cached_active_analysis()` and `cached_wrapped_layout()` return `Some`; after `insert_text("a")` -> both return `None`; repopulate both and call `switch_spell_locale("en_US", &[])` -> `cached_active_analysis()` returns `None` while `cached_wrapped_layout()` remains `Some`; repopulate both and dispatch `Action::NewBuffer` -> both return `None` (and `self.layout_cache` is `None`); repopulate and dispatch `Action::PrevBuffer` -> both return `None`; repopulate, edit buffer, and close via `Action::CloseBuffer` + `confirm_dirty_action(true)` -> both return `None`; repopulate with 2 buffers and switch directly via `buffers.switch_to(...)` -> both return `None`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn cached_getters_return_none_when_stale_after_edit_spell_or_buffer_switch\b' crates/scriptui-core/src/editor.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 20B: Preserve `personal.dic` Load Warning on Command Palette Locale Switch (`BUG-0050`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 20B: Preserve personal.dic load-error status messages produced by switch_spell_locale when switching spell locale from the Command Palette (Advances: BUG-0050).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/palette.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/src/palette.rs:337-377 (handle_palette_key, PaletteItemKind::Locale)
  - crates/scriptui-core/src/editor.rs:562-587 (EditorState::switch_spell_locale)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do NOT change the public signature of `handle_palette_key` or `EditorState::switch_spell_locale`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Switching spell locale through the Command Palette after `spell_enabled = false` startup preserves any `personal.dic` load-error warning in `state.status_message` instead of overwriting it with `"Spell locale: <loc>"`, while clean locale switches still display `"Spell locale: <loc>"`.

Contract & Behavior:
  1. `crates/scriptui-tui/src/palette.rs` (`handle_palette_key`, `PaletteItemKind::Locale(loc)`):
     - Take any pre-existing `state.status_message` before calling `state.switch_spell_locale(&loc, dict_dirs)`.
     - If `state.switch_spell_locale(&loc, dict_dirs)` returns `Err(err)`, restore the prior `state.status_message` and propagate `Err(err)`.
     - If `state.switch_spell_locale(&loc, dict_dirs)` returns `Ok(())`:
       - When `switch_spell_locale` populated `state.status_message` (e.g., `"Personal dictionary '...' could not be loaded: ..."`), keep that warning intact.
       - Otherwise (`state.status_message` is `None`), set `state.status_message = Some(format!("Spell locale: {loc}"))`.

Must still work:
  - Clean Command Palette locale switching (including replacing a prior unrelated status message such as `"Saved"` with `"Spell locale: <loc>"`), error propagation for invalid locales, theme switching, action dispatch, indent toggling, and all existing `palette.rs` and `tui_integration.rs` tests.

Drops: none

Tests:
  - `palette_locale_switch_preserves_personal_dict_load_warning_and_sets_status_on_clean_switch`: (a) write invalid UTF-8 bytes (`&[0xFF, 0xFE, 0x00]`) to `<temp_dir>/personal.dic`, initialize `EditorState::new_with_dirs` with `config.spell_enabled = false` and `&[temp_dir]`, open `OverlayMode::CommandPalette`, select `PaletteItemKind::Locale("en_US")` and send `KeyCode::Enter` via `handle_palette_key` -> returns `Ok(true)`, `state.config.spell_locale == "en_US"`, and `state.status_message` contains `"Personal dictionary"` and `"could not be loaded"`; (b) on a default `EditorState` with `state.status_message = Some("Saved".to_string())`, execute the same palette locale switch -> returns `Ok(true)` and `state.status_message.as_deref() == Some("Spell locale: en_US")`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn palette_locale_switch_preserves_personal_dict_load_warning_and_sets_status_on_clean_switch\b' crates/scriptui-tui/src/palette.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 20C: Handle Tab-Indented Closing Fences in `markdown.rs` (`BUG-0051`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 20C: Use CommonMark 4-column tab stops in opening_fence_context and is_closing_fence so tab-indented fenced code blocks inside lists and blockquotes exclude their closing fence (Advances: BUG-0051).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/markdown.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/markdown.rs:383-436 (NodeValue::CodeBlock)
  - crates/scriptui-core/src/markdown.rs:558-611 (opening_fence_context, is_closing_fence)
  - crates/scriptui-core/src/markdown.rs:978-1018 (parse_gfm_excludes_closing_fence_in_blockquotes_and_indented_lists)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do NOT change public types or signatures in `crates/scriptui-core/src/markdown.rs`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Tab-indented closed fenced code blocks inside list items and blockquotes exclude their closing fence line from `CodeBlockRegion`, while tab-indented backticks inside an unclosed top-level fenced code block remain body lines.

Contract & Behavior:
  1. `crates/scriptui-core/src/markdown.rs` (`opening_fence_context`, `is_closing_fence`):
     - Compute leading indentation in CommonMark 4-column tab-stop columns (`b' '` advances column by `1`; `b'\t'` advances column by `4 - (col % 4)`) instead of raw byte length or ASCII spaces only.
     - Advance column position through blockquote markers (`>`), handling both spaces and tabs before `>` and an optional single space or 1 column of a tab immediately after `>`.
     - Treat a candidate line as a closing fence iff its blockquote depth matches `bq_depth`, its leading column indentation after the blockquote prefix lies in `container_indent..=(container_indent + 3)`, and the remaining content consists of at least `fence_length.max(3)` copies of `fence_char` followed only by optional whitespace.
     - Closed tab-indented fences inside list items (e.g., `"- item\n\t```rust\n\tlet x = 1;\n\t```\n"`) and blockquotes (`">\t```rust\n>\tlet x = 1;\n>\t```\n"`) exclude the closing fence line (`end_line == span.end_line - 1`).
     - A tab-indented fence-like line inside an unclosed top-level fenced code block (`"```rust\nlet x = 1;\n\t```"`) expands to column `4 > container_indent (0) + 3` and is NOT treated as a closing fence (`end_line == span.end_line`).

Must still work:
  - Space-indented list-item fences, space-prefixed blockquote fences, top-level closed/empty/unclosed fenced code blocks, and all existing `markdown.rs` and `markdown_spell_pipeline` tests.

Drops: none

Tests:
  - `parse_gfm_handles_tab_indented_closing_fences_in_lists_and_blockquotes`: parse (a) `"- item\n\t```rust\n\tlet x = 1;\n\t```\n"`, (b) `">\t```rust\n>\tlet x = 1;\n>\t```\n"`, and (c) unclosed top-level `"```rust\nlet x = 1;\n\t```"` -> (a) has `code_blocks.len() == 1`, `start_line == 2`, `end_line == 2`, `is_line_in_code_block(2)` is `Some("rust")` and `is_line_in_code_block(3)` is `None`; (b) has `code_blocks.len() == 1`, `start_line == 1`, `end_line == 1`, `is_line_in_code_block(1)` is `Some("rust")` and `is_line_in_code_block(2)` is `None`; (c) has `code_blocks.len() == 1`, `start_line == 1`, `end_line == 2`, and `is_line_in_code_block(2)` is `Some("rust")`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn parse_gfm_handles_tab_indented_closing_fences_in_lists_and_blockquotes\b' crates/scriptui-core/src/markdown.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 21A: Monotonic `source_line` on Multi-Line Setext Heading Underlines (`BUG-0015`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 21A: Ensure H1/H2 heading underline rules in preview.rs emit monotonic `source_line` values on multi-line Setext headings (Advances: BUG-0015).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/preview.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/preview.rs:277-295 (render_block Heading arm)
  - crates/scriptui-core/src/preview.rs:358-391 (render_heading)
  - crates/scriptui-core/src/preview.rs:1010-1038 (render_wrapped_tokens)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do NOT change `SoftBreak` handling in this step (handled in STEP 21B).
  - Do NOT change public types or signatures in `crates/scriptui-core/src/preview.rs`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Every `PreviewLine.source_line` emitted by `build_preview` for single-line ATX headings, single-line Setext headings, and multi-line Setext H1/H2 headings (including headings with line breaks) is non-decreasing across the heading text and its underline rule.

Contract & Behavior:
  1. `crates/scriptui-core/src/preview.rs` (`render_block`, `render_heading`):
     - Pass `end_line` into `render_heading` (or compute the underline rule's source line using `end_line.max(self.last_source_line)`).
     - When emitting the H1 (`━`) or H2 (`─`) underline rule after `render_wrapped_tokens`, use `end_line.max(self.last_source_line)` as the rule's `source_line` instead of the heading's starting `source_line`.
     - For ATX headings (`# Title`, `## Sub`), `source_line == end_line`, so the underline rule stays on the same `source_line` as the heading text (or `last_source_line` if wrapped/broken).
     - For Setext headings (`Line 1\nLine 2\n======` and `Line 1\nLine 2\n------`), the underline rule's `source_line` is `>=` every preceding heading line's `source_line` and equals the Setext underline source line (`end_line`) when `end_line >= self.last_source_line`.

Must still work:
  - ATX H1–H6 rendering, underline rule characters (`━` for H1, `─` for H2), scroll sync (`source_line_to_preview_line` / `preview_line_to_source_line`), and all existing `preview.rs` and `markdown_spell_pipeline` tests.

Drops: none

Tests:
  - `setext_multiline_heading_underline_has_monotonic_source_lines`: build preview (`width = 80`) for a document containing a multi-line Setext H1 (`"First H1 line\\\nSecond H1 line\n==============\n\n"`) and a multi-line Setext H2 (`"First H2 line\nSecond H2 line\n--------------\n\nBody paragraph\n"`) -> assert `doc.lines` is non-empty, both `"━"` and `"─"` underline rules are present, and `doc.lines.windows(2).all(|w| w[0].source_line <= w[1].source_line)` is `true`, with the H1 underline rule's `source_line == 2` and the H2 underline rule's `source_line == 6`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn setext_multiline_heading_underline_has_monotonic_source_lines\b' crates/scriptui-core/src/preview.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 21B: Preserve CommonMark Reflow for Plain-Paragraph `SoftBreak`s (`BUG-0014`)

* **Recommended Command:** `/goal`
* **Restaged:** 1

```text
[STEP_ID]
STEP 21B: Emit spaces for `NodeValue::SoftBreak` in plain paragraphs while keeping hard breaks inside blockquotes and list items so hard-wrapped Markdown paragraphs reflow in preview (Advances: BUG-0014).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/preview.rs
  - crates/scriptui-tui/src/preview_pane.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/preview.rs:155-222 (prefix_stack, pending_first_prefix)
  - crates/scriptui-core/src/preview.rs:393-522 (render_blockquote, render_list)
  - crates/scriptui-core/src/preview.rs:862-960 (collect_inlines, collect_inline_node)
  - crates/scriptui-core/src/preview.rs:1357-1434 (preview_soft_break_in_blockquote_and_bullet_renders_on_new_lines)
  - crates/scriptui-tui/src/preview_pane.rs:254-289 (render_preview_pane_caches_until_doc_theme_or_width_changes)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do NOT change public types or signatures in `crates/scriptui-core/src/preview.rs` or production code in `crates/scriptui-tui/src/preview_pane.rs`.

[PRE_GATE]
grep -qE 'fn setext_multiline_heading_underline_has_monotonic_source_lines\b' crates/scriptui-core/src/preview.rs

[MUTATION_SPEC]
Goal: Hard-wrapped plain Markdown paragraphs reflow smoothly to the preview pane width (CommonMark `SoftBreak` -> space), while explicit `LineBreak` (two trailing spaces or trailing `\`) still forces a line break everywhere and `SoftBreak` inside blockquotes and list items continues to render on new lines (`BUG-0012`).

Contract & Behavior:
  1. `crates/scriptui-core/src/preview.rs` (`collect_inline_node`, container context):
     - Distinguish `NodeValue::LineBreak` (always emits `InlineToken::HardBreak`) from `NodeValue::SoftBreak`.
     - For `NodeValue::SoftBreak`:
       - When inside a blockquote or list item (including nested blockquotes/lists and GFM alert blockquotes), emit `InlineToken::HardBreak` so pressing Enter inside a quote or bullet still renders on a new line with the container prefix/continuation indent.
       - Otherwise (plain top-level paragraphs, headings, tables, footnotes outside quote/list containers), emit a space `InlineToken::Segment` (`text: " ".to_string()` with the active `InlineStyle`) so hard-wrapped source lines reflow cleanly at the preview pane's available width.
     - Update the plain-paragraph check in `preview_soft_break_in_blockquote_and_bullet_renders_on_new_lines` to verify that `"plain one\nplain two\n"` reflows onto a single preview line `"plain one plain two"` at width `80`, while keeping the blockquote and bullet assertions unchanged.
  2. `crates/scriptui-tui/src/preview_pane.rs` (`render_preview_pane_caches_until_doc_theme_or_width_changes` test fixture only):
     - Update the test Markdown fixture so its body renders enough lines to exceed the 16-row viewport height under CommonMark paragraph reflow (e.g., separate paragraphs with blank lines or list items), keeping all cache and scroll-sync assertions unchanged.

Must still work:
  - Blockquote and list-item soft breaks rendering on separate lines with `│ ` and `• ` / `  ` continuation prefixes (`BUG-0012`), GFM alerts (`[!NOTE]` etc.), explicit Markdown hard line breaks (trailing `\` or two trailing spaces) in plain paragraphs, monotonic Setext heading `source_line`s (STEP 21A), narrow-width wrapping, and all existing `preview.rs` and `markdown_spell_pipeline` tests.

Drops: Plain top-level paragraphs no longer turn `NodeValue::SoftBreak` (single newline) into a forced line break in preview (reverts the plain-paragraph portion of STEP 9A so hard-wrapped Markdown paragraphs reflow at preview width; blockquotes, list items, and explicit Markdown `LineBreak` still emit hard breaks).

Tests:
  - `preview_plain_paragraph_reflows_soft_breaks_and_honors_explicit_hard_breaks`: build preview at `width = 80` and narrow `width = 24` for a hard-wrapped plain paragraph `"alpha beta\ngamma delta\n\nline one\\\nline two\n"` -> at `width = 80`, `"alpha beta gamma delta"` renders on a single line (reflowed, no forced break between `"beta"` and `"gamma"`), while `"line one"` and `"line two"` render on separate lines; at `width = 24`, `"alpha beta gamma delta"` wraps cleanly to `<= 24` display columns without ragged early breaks after `"beta"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn preview_plain_paragraph_reflows_soft_breaks_and_honors_explicit_hard_breaks\b' crates/scriptui-core/src/preview.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 21C: Normalize Curly Apostrophes in `PersonalDictionary` and `SpellEngine::ignore_word` (`BUG-0016`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 21C: Normalize U+2019 curly apostrophes to ASCII `'` in `PersonalDictionary::add`, `PersonalDictionary::contains`, and `SpellEngine::ignore_word` so curly and straight forms match symmetrically (Advances: BUG-0016).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/spell.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/spell.rs:109-179 (PersonalDictionary)
  - crates/scriptui-core/src/spell.rs:279-326 (copy_user_words_from, ignore_word, is_correct, check_exact)
  - crates/scriptui-core/src/spell.rs:524-538 (normalize_apostrophes, is_apostrophe)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do NOT change public method signatures or the bundled `en_US` dictionary files.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Adding or ignoring a word containing a curly apostrophe (`\u{2019}`) suppresses both curly-apostrophe and straight-apostrophe (`'`) spellings (and vice versa), including across `PersonalDictionary::save_to_file` / `load_from_file` and `copy_user_words_from`.

Contract & Behavior:
  1. `crates/scriptui-core/src/spell.rs` (`PersonalDictionary::add`, `PersonalDictionary::contains`):
     - `PersonalDictionary::add(&mut self, word: &str)` trims `word`, normalizes `\u{2019}` to `'` via `normalize_apostrophes`, and inserts the normalized string if non-empty.
     - `PersonalDictionary::contains(&self, word: &str) -> bool` normalizes `\u{2019}` to `'` before checking `self.words`, so `contains("foo\u{2019}s")` and `contains("foo's")` both return `true` regardless of which apostrophe form was passed to `add` or loaded from disk.
  2. `crates/scriptui-core/src/spell.rs` (`SpellEngine::ignore_word`):
     - `SpellEngine::ignore_word(&mut self, word: &str)` trims `word`, normalizes `\u{2019}` to `'` via `normalize_apostrophes`, and inserts the normalized string into `self.ignored` if non-empty.
     - As a result, `is_correct` and `check_document` treat both `"foo's"` and `"foo\u{2019}s"` (as well as capitalized forms like `"Foo's"` / `"Foo\u{2019}s"` when lowercase is stored) as correct after ignoring or adding either apostrophe variant.

Must still work:
  - `PersonalDictionary::save_to_file` / `load_from_file` round-trip, `SpellEngine::copy_user_words_from`, `SpellEngine::is_correct` and `suggest` for contractions (`don't`, `don\u{2019}t`), ASCII digit tokens, and all existing `spell.rs` and `editor_state_pipeline` tests.

Drops: none

Tests:
  - `ignore_word_and_personal_dictionary_normalize_curly_apostrophes`: (a) on `SpellEngine::default_en_us()`, call `ignore_word("zorb\u{2019}s")` -> `is_correct("zorb's")`, `is_correct("zorb\u{2019}s")`, and `is_correct("Zorb's")` are all `true`, and `check_document("zorb's and zorb\u{2019}s", &[])` returns empty; (b) on a fresh `SpellEngine::default_en_us()`, call `personal_mut().add("quux\u{2019}s")` -> `personal().contains("quux's")`, `personal().contains("quux\u{2019}s")`, `is_correct("quux's")`, and `is_correct("quux\u{2019}s")` are all `true`, and saving + reloading via `PersonalDictionary::save_to_file` / `load_from_file` preserves `contains("quux's")` and `contains("quux\u{2019}s")`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn ignore_word_and_personal_dictionary_normalize_curly_apostrophes\b' crates/scriptui-core/src/spell.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 21D: Headless Automated Tests for `TerminalGuard` Lifecycle & `TuiApp::run_event_loop` (`TASK-0064`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 21D: Add testable internal seams and deterministic headless unit tests for `TerminalGuard` lifecycle/rollback/suspend/drop in `terminal.rs` and `TuiApp::run_event_loop` in `app.rs` (Advances: TASK-0064).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/terminal.rs
  - crates/scriptui-tui/src/app.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/src/terminal.rs:21-175 (SignalFlags, register_unix_signals, TerminalGuard, Drop, restore_terminal_best_effort)
  - crates/scriptui-tui/src/app.rs:47-70 (poll_and_read_event)
  - crates/scriptui-tui/src/app.rs:495-544 (run_event_loop)
  - crates/scriptui-tui/src/main.rs:35-52 (TerminalGuard::enter, app.run_event_loop caller)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do NOT change the public signatures of `TerminalGuard::enter`, `TerminalGuard::terminal_mut`, `TerminalGuard::should_terminate`, `TerminalGuard::handle_suspend_if_requested`, or `TuiApp::run_event_loop`.
  - Tests MUST NOT require a real TTY, mutate process-wide terminal raw mode, or raise uncaught `SIGTERM`/`SIGSTOP` against the test runner process.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: The previously untested `TerminalGuard` lifecycle (enter rollback, suspend/resume, signal unregistration, and `Drop` restoration) and `TuiApp::run_event_loop` (initial draw, terminate exit, suspend redraw, key/mouse/paste/resize dispatch, and error capture) are verified by deterministic headless unit tests.

Contract & Behavior:
  1. `crates/scriptui-tui/src/terminal.rs`:
     - Extract internal lifecycle orchestration (e.g., an internal ops trait or helper used by `TerminalGuard`) so `TerminalGuard::enter`, `handle_suspend_if_requested`, and `Drop` run the exact same state transitions in production and in headless tests.
     - Enter rollback: if entering raw mode / alternate screen or registering signals fails after partial setup, restore is invoked and the error is returned without leaking registered signals.
     - Suspend/resume: `handle_suspend_if_requested` returns `Ok(false)` without calling restore/re-enter when the suspend flag is unset; when set, it clears the flag, invokes restore -> raise suspend -> re-enter raw mode & screen -> clear terminal, and returns `Ok(true)`; if re-enter fails, restore is called and the error is returned.
     - Drop: unregisters all registered signal IDs and invokes restore.
  2. `crates/scriptui-tui/src/app.rs`:
     - Delegate `TuiApp::run_event_loop(&mut self, guard: &mut TerminalGuard) -> io::Result<()>` to an internal testable driver (e.g., `run_event_loop_with`) parameterized over a `ratatui::backend::Backend`, terminate/suspend callbacks, event poll/read callbacks, and an OSC 52 `Write` sink.
     - Preserve exact loop semantics:
       - Initial `needs_redraw = true` draws before polling events.
       - `should_terminate() == true` sets `self.state.should_quit = true` and returns `Ok(())` without drawing or polling further.
       - `handle_suspend_if_requested()` returning `Ok(true)` sets `needs_redraw = true` and triggers a redraw.
       - `Event::Key`, `Event::Mouse`, `Event::Paste`, and `Event::Resize` dispatch to their respective handlers and set `needs_redraw = true`; handler errors are stored in `self.state.status_message` without aborting the loop.
       - `poll_and_read_event` returning `Ok(None)` does not trigger a redundant redraw.

Must still work:
  - `main.rs` calling `TerminalGuard::enter()` and `app.run_event_loop(&mut guard)`, `eintr_retry_continues_on_interrupted`, all existing `terminal.rs`, `app.rs`, and `tui_integration.rs` tests.

Drops: none

Tests:
  - `terminal_guard_lifecycle_handles_enter_rollback_suspend_and_drop`: using a mock lifecycle ops implementation in `terminal.rs`, verify (a) enter failure during screen setup or signal registration invokes restore and returns `Err`, (b) `handle_suspend_if_requested` returns `Ok(false)` when unset and executes `[restore, raise_suspend, reenter, clear]` returning `Ok(true)` when set (plus rollback restore on re-enter failure), and (c) dropping the guard unregisters signals and invokes restore.
  - `run_event_loop_dispatches_events_handles_suspend_and_exits_on_terminate`: using `TestBackend` and scripted event/signal callbacks in `app.rs`, verify (a) typing via `Event::Key`, pasting via `Event::Paste`, and `Event::Resize` update editor state and redraw, while `Ok(None)` poll ticks do not spuriously redraw; (b) `handle_suspend_if_requested` returning `Ok(true)` forces a redraw; (c) `should_terminate` returning `true` sets `self.state.should_quit = true` and exits `Ok(())`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn terminal_guard_lifecycle_handles_enter_rollback_suspend_and_drop\b' crates/scriptui-tui/src/terminal.rs && grep -qE 'fn run_event_loop_dispatches_events_handles_suspend_and_exits_on_terminate\b' crates/scriptui-tui/src/app.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 22 Step Blocks

### STEP 22A: Active-Tab Scrolling and Overflow Indicators in Tab Bar (`BUG-0033`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 22A: Scroll the tab bar to keep the active tab visible and render `‹`/`›` overflow indicators with accurate `TabHitbox` coordinates (`BUG-0033`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/chrome.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/src/chrome.rs:25-86 (TabHitbox, render_tab_bar)
  - crates/scriptui-tui/src/chrome.rs:320-417 (chrome tests)
  - crates/scriptui-tui/src/app.rs:135-145 (render_tab_bar caller)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not change the public signature of `render_tab_bar` or `TabHitbox`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: When open buffer tabs exceed the tab bar width, the active tab always stays visible with `‹` and/or `›` overflow indicators and accurate `TabHitbox` bounds for every rendered tab.

Contract & Behavior:
  1. `crates/scriptui-tui/src/chrome.rs` (`render_tab_bar`):
     - Keep signature `pub fn render_tab_bar(frame: &mut Frame, area: Rect, state: &EditorState) -> Vec<TabHitbox>`.
     - When all formatted tab labels fit within `area.width`, render all tabs `0..buffers.len()` with no overflow indicators and return one `TabHitbox` per buffer (preserving existing behavior).
     - When formatted tab labels exceed `area.width`:
       - Compute a contiguous visible window `[start..end)` that always includes `active_idx = state.buffers.active_index()`.
       - Reserve 1 cell on the left for `"‹"` whenever `start > 0` and 1 cell on the right for `"›"` whenever `end < buffers.len()` (at ultra-narrow widths such as `area.width <= 2`, prioritize rendering at least 1 cell of the active tab over consuming all cells with indicators).
       - Overflow indicators `"‹"` and `"›"` do not emit `TabHitbox` entries.
       - If the active tab's own label exceeds the available inner width, truncate it to fit so the active tab is still rendered and gets a valid `TabHitbox` inside `area`.
       - Every returned `TabHitbox` has `rect.x >= area.x`, `rect.right() <= area.right()`, `rect.y == area.y`, `rect.height == 1`, non-zero width, non-overlapping spans, and exact coordinates matching the rendered tab.
       - Never panic at any width (`0`, `1`, `2`, `3`, `20`, `80`) or with control characters / multi-byte UTF-8 filenames.

Must still work:
  - `chrome_renders_tabs_edge_handle_and_telemetry_status_bar` (all tabs fit -> `hitboxes.len() == state.buffers.len()`, no `‹`/`›`).
  - `chrome_sanitizes_control_chars_in_tabs_and_status_bar` (control chars sanitized at widths 80 and 20).
  - Mouse click tab switching via `TabHitbox` in `app.rs`/`mouse.rs`.

Drops: none

Tests:
  - `tab_bar_scrolls_to_active_tab_with_overflow_indicators_and_valid_hitboxes`: with 6 named buffers (`alpha.md`, `beta.md`, `gamma.md`, `delta.md`, `epsilon.md`, `zeta.md`) rendered at width 24:
    - active index 0 -> no `‹`, has `›`, `"alpha.md"` visible and present in `hitboxes`;
    - active index 3 -> has both `‹` and `›`, `"delta.md"` visible and present in `hitboxes`, all hitboxes strictly within `area` and non-overlapping;
    - active index 5 -> has `‹`, no `›`, `"zeta.md"` visible and present in `hitboxes`;
    - width 3 with a long active filename -> renders without panic and returns an active-tab hitbox within `0..3`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn tab_bar_scrolls_to_active_tab_with_overflow_indicators_and_valid_hitboxes\b' crates/scriptui-tui/src/chrome.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 22B: Seed `Action::SelectAllOccurrences` (`Ctrl+Shift+L`) from Selection or Cursor Word (`BUG-0033`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 22B: Seed `Action::SelectAllOccurrences` from the primary selection or word under/adjacent to the cursor when `find_replace.query.pattern` is empty (`BUG-0033`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/editor.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/editor.rs:845-855 (Action::SelectAllOccurrences dispatch)
  - crates/scriptui-core/src/editor.rs:1313-1331 (editor_state_find_select_all_and_command_palette_fuzzy_filter)
  - crates/scriptui-core/src/search.rs:1-80 (SearchQuery, select_all_occurrences)
  - crates/scriptui-core/tests/editor_state_pipeline.rs:515-526 (SelectAllOccurrences integration test)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Pressing `Ctrl+Shift+L` (`Action::SelectAllOccurrences`) works without pre-opening Find by seeding the query from the active selection or the word at the primary caret when `find_replace.query.pattern` is empty.

Contract & Behavior:
  1. `crates/scriptui-core/src/editor.rs` (`EditorState::dispatch`, `Action::SelectAllOccurrences`):
     - When `self.find_replace.query.pattern` is non-empty, preserve existing behavior unchanged (run `select_all_occurrences` with `self.find_replace.query`).
     - When `self.find_replace.query.pattern` is empty:
       - If the active document's primary selection is non-empty, extract the selected text, set `self.find_replace.query.pattern` to it, set `use_regex = false` and `whole_word = false`.
       - Otherwise (collapsed primary caret), extract the contiguous word (`ch.is_alphanumeric() || ch == '_'`) containing or immediately preceding the primary caret (e.g., caret at the end of `alpha|` still selects `alpha`). If non-empty, set `self.find_replace.query.pattern` to that word, `use_regex = false`, and `whole_word = true`.
       - If a non-empty pattern was seeded, refresh `self.find_replace` matches (`update_find_matches`) and call `select_all_occurrences` on the active document.
       - If no selection and no adjacent word exists (e.g., caret surrounded by whitespace/punctuation), leave selection and `find_replace.query.pattern` unchanged and return `Ok(())`.

Must still work:
  - `editor_state_find_select_all_and_command_palette_fuzzy_filter` and `crates/scriptui-core/tests/editor_state_pipeline.rs` (`SelectAllOccurrences` with a pre-populated `find_replace.query`).
  - `Alt+Enter` in `find_bar.rs` dispatching `Action::SelectAllOccurrences` with an active Find query.

Drops: none

Tests:
  - `select_all_occurrences_seeds_from_cursor_word_or_selection_when_query_empty`:
    - Collapsed caret inside/at end of `"alpha"` in `"alpha beta alpha_2 alpha"` with empty query -> `dispatch(Action::SelectAllOccurrences)` sets `pattern == "alpha"`, `whole_word == true`, `use_regex == false`, and creates 2 selections (excluding `"alpha_2"`).
    - Non-empty primary selection `"foo(1)"` in `"foo(1) bar foo(1)"` with empty query -> sets `pattern == "foo(1)"`, `use_regex == false`, `whole_word == false`, and creates 2 selections.
    - Collapsed caret on whitespace in `"a   b"` (char offset 2) with empty query -> returns `Ok(())`, leaves selection count at 1 and `pattern` empty.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn select_all_occurrences_seeds_from_cursor_word_or_selection_when_query_empty\b' crates/scriptui-core/src/editor.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 22C: Cursor Editing and Horizontal Input Scroll for File Prompt and Command Palette (`BUG-0033`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 22C: Add `Left`/`Right`/`Home`/`End`/`Delete` cursor editing and horizontal input scrolling to the File Prompt (`modals.rs`) and Command Palette (`palette.rs`) overlays (`BUG-0033`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/editor.rs
  - crates/scriptui-tui/src/modals.rs
  - crates/scriptui-tui/src/palette.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/editor.rs:82-86 (CommandPaletteState)
  - crates/scriptui-core/src/editor.rs:239-261 (EditorState)
  - crates/scriptui-core/src/editor.rs:853-857 (OpenCommandPalette)
  - crates/scriptui-tui/src/modals.rs:238-329 (render_file_prompt, handle_file_prompt_key)
  - crates/scriptui-tui/src/palette.rs:197-365 (render_command_palette, handle_palette_key)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not change the public signatures of `render_file_prompt`, `handle_file_prompt_key`, `render_command_palette`, or `handle_palette_key`.

[PRE_GATE]
grep -qE 'fn select_all_occurrences_seeds_from_cursor_word_or_selection_when_query_empty\b' crates/scriptui-core/src/editor.rs

[MUTATION_SPEC]
Goal: Users can move the cursor (`Left`, `Right`, `Home`, `End`), insert mid-string, forward-delete (`Delete`), and see long inputs horizontally scroll to keep the cursor visible in Open/Save-As file prompts and the Command Palette.

Contract & Behavior:
  1. `crates/scriptui-core/src/editor.rs`:
     - Add `pub query_cursor: Option<usize>` (default `None`, meaning pinned to the end of `query` in char units) to `CommandPaletteState`.
     - Add `pub file_prompt_cursor: Option<usize>` (default `None`, meaning pinned to the end of `file_prompt_input` in char units) to `EditorState`.
     - Reset `query_cursor = None` when `Action::OpenCommandPalette` clears `palette.query`, and reset `file_prompt_cursor = None` when `Action::OpenFile` or `Action::SaveAs` initializes `file_prompt_input`.
  2. `crates/scriptui-tui/src/modals.rs`:
     - `handle_file_prompt_key`:
       - Handle unmodified `Left`, `Right`, `Home`, `End`, `Delete`, `Backspace`, and `Char(c)` (ignoring Control/Alt/Super/Hyper/Meta combinations) against `state.file_prompt_input` and `state.file_prompt_cursor` in char indices, clamping safely if `file_prompt_input` was modified externally.
       - Reset `state.file_prompt_cursor = None` on `Esc` and on successful `Enter`.
     - `render_file_prompt`:
       - Horizontally scroll the sanitized `file_prompt_input` to a slice of at most `inner.width` characters containing the current cursor position so the cursor and newly typed tail stay visible when input exceeds `inner.width`.
       - Never panic at narrow widths (`0`, `1`, `20`) or with multi-byte UTF-8 paths.
  3. `crates/scriptui-tui/src/palette.rs`:
     - `handle_palette_key`:
       - Handle unmodified `Left`, `Right`, `Home`, `End`, `Delete`, `Backspace`, and `Char(c)` against `state.palette.query` and `state.palette.query_cursor` in char indices; reset `state.palette.selected_index = 0` on text edits (`Char`, `Backspace`, `Delete`); reset `state.palette.query_cursor = None` on `Esc` and `Enter`.
     - `render_command_palette`:
       - Horizontally scroll the sanitized `state.palette.query` on the `"> "` prompt row within `inner.width.saturating_sub(2)` characters so the cursor and tail remain visible when the query exceeds the modal width.
       - Never panic at narrow widths (`20x5`, `0x0`) or with multi-byte UTF-8 queries.

Must still work:
  - `spell_popup_confirm_modal_and_save_as_prompt_roundtrip` and all existing `modals.rs` tests.
  - All existing `palette.rs` tests (`Up`/`Down` list selection, fuzzy filtering, `Esc`, `Enter`).
  - Callers/tests that set `file_prompt_input` or `palette.query` directly before sending `Backspace`/`Char` (`None` cursor stays pinned to end).

Drops: none

Tests:
  - `file_prompt_supports_cursor_editing_and_horizontal_scroll` (in `modals.rs`): in `SaveAsPrompt`, type `"abcd"`, press `Left`, `Left`, `'X'` -> `"abXcd"`, `Home` + `Delete` -> `"bXcd"`, `End` + `'Z'` -> `"bXcdZ"`; then type a 70-char path ending in `"tail.md"` and render at `Rect::new(0, 0, 20, 5)` -> rendered buffer contains `"tail.md"`.
  - `palette_supports_cursor_editing_and_horizontal_scroll` (in `palette.rs`): in `CommandPalette`, type `"them"`, press `Home`, `'x'` -> `"xthem"`, `Left` + `Delete` -> `"them"`, `End` + `'e'` -> `"theme"`; then type a 70-char query ending in `"omega"` and render at `Rect::new(0, 0, 20, 6)` -> rendered prompt row contains `"omega"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn file_prompt_supports_cursor_editing_and_horizontal_scroll\b' crates/scriptui-tui/src/modals.rs && grep -qE 'fn palette_supports_cursor_editing_and_horizontal_scroll\b' crates/scriptui-tui/src/palette.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 22D: Cursor Editing and Horizontal Input Scroll for Find/Replace Bar (`BUG-0033`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 22D: Add `Left`/`Right`/`Home`/`End`/`Delete` cursor editing and horizontal input scrolling to the Find/Replace bar (`find_bar.rs`) (`BUG-0033`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/find_bar.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/src/find_bar.rs:12-247 (FindFocus, FindBarState, render_find_bar, handle_find_bar_key)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not change the public signatures of `render_find_bar` or `handle_find_bar_key`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Users can move the cursor (`Left`, `Right`, `Home`, `End`), insert mid-string, forward-delete (`Delete`), and see long Find/Replace inputs horizontally scroll to keep the cursor visible.

Contract & Behavior:
  1. `crates/scriptui-tui/src/find_bar.rs`:
     - Extend `FindBarState` (keeping `#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]`) with `pub query_cursor: Option<usize>` and `pub replacement_cursor: Option<usize>` (`None` = pinned to end in char units).
     - `handle_find_bar_key`:
       - Handle unmodified `Left`, `Right`, `Home`, `End`, `Delete`, `Backspace`, and `Char(c)` (ignoring Control/Alt/Super/Hyper/Meta combinations) for the active input (`Query` or `Replacement`), clamping safely if the underlying string was mutated externally.
       - Refresh matches (`refresh_find_matches(state)?`) after every `Query` mutation (`Char`, `Backspace`, `Delete`).
       - Keep `Up`, `Down`, `PageUp`, `PageDown` consumed (`Ok(true)`) so they do not leak to the editor behind the bar.
       - Reset `bar_state.focus = FindFocus::Query`, `bar_state.query_cursor = None`, and `bar_state.replacement_cursor = None` on `Esc` and `Alt+Enter`.
     - `render_find_bar`:
       - Horizontally scroll the sanitized query text (row 0) and replacement text (row 1) when wider than the available input width (accounting for the `" Find: "` / `" Replace: "` prefix and right-hand status/flag spans, with a usable minimum input window on narrow terminals) so the cursor and newly typed tail stay visible.
       - Never panic at narrow widths (`0`, `1`, `20x2`) or with multi-byte UTF-8 patterns/replacements.

Must still work:
  - All existing `find_bar.rs` tests and `tui_integration.rs` find/replace tests (`Alt+C`/`Alt+W`/`Alt+R`, `Tab`/`BackTab`, `Enter`/`Shift+Enter`/`Ctrl+Enter`/`Alt+Enter`, passthrough actions, control-char sanitization).

Drops: none

Tests:
  - `find_bar_supports_cursor_editing_and_horizontal_scroll`: in `OverlayMode::Replace`, type `"fo"`, press `Left`, `'x'` -> `"fxo"`, `Home` + `Delete` -> `"xo"`, `End` + `'z'` -> `"xoz"` (verifying match updates); press `Tab` to `Replacement`, type `"ab"`, press `Left`, `'1'` -> `"a1b"`; set a 60-char query ending in `"needle"` and render at `Rect::new(0, 0, 30, 2)` -> row 0 contains `"needle"`, and render at `Rect::new(0, 0, 20, 2)` without panic.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn find_bar_supports_cursor_editing_and_horizontal_scroll\b' crates/scriptui-tui/src/find_bar.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 22E: Tighten TUI Integration Test Assertions (`TASK-0057`, `TASK-0058`, `TASK-0059`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 22E: Tighten narrow-viewport overlay assertions, non-default `--locale` CLI override coverage, and regex metacharacter find-bar verification in `tui_integration.rs` (`TASK-0057`, `TASK-0058`, `TASK-0059`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/tests/tui_integration.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/tests/tui_integration.rs:615-670 (tui_find_replace_bar_inline_shortcuts_and_f3_navigation)
  - crates/scriptui-tui/tests/tui_integration.rs:1035-1095 (tui_narrow_viewport_and_long_lines_render_without_panic)
  - crates/scriptui-tui/tests/tui_integration.rs:1201-1235 (cli_startup_opens_multiple_files_and_overrides_config)
  - crates/scriptui-tui/src/palette.rs:230-260 (Command Palette title and prompt)
  - crates/scriptui-tui/src/modals.rs:31-40 (Spellcheck modal title and actions)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not weaken or delete any existing assertions in `tui_integration.rs`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Close three test-assertion gaps in `crates/scriptui-tui/tests/tui_integration.rs` so narrow-viewport overlays, non-default `--locale`, and regex find mode are genuinely verified.

Contract & Behavior:
  1. `TASK-0057` (`tui_narrow_viewport_and_long_lines_render_without_panic`):
     - For Overlay 2 (`CommandPalette`): assert overlay-specific rendered content (`"Command Palette"` title and `"> "` prompt in `buffer_text(buf)`) rather than only `rect_has_non_empty_cell(buf, frame_state.total_area)`.
     - For Overlay 3 (`SpellQuickFix`): assert overlay-specific rendered content (`"Spellcheck: wrld"` in `buffer_text(buf)`) rather than only `rendered.contains("wrld")` (which is already present in the editor text).
  2. `TASK-0058` (`cli_startup_opens_multiple_files_and_overrides_config`):
     - Pass a non-default CLI locale override (`locale: Some("de_DE".to_string())`) instead of `"en_US"` and assert `app.state.config.spell_locale == "de_DE"` (confirming `TuiApp::from_cli` applies `cli.locale` rather than leaving `AppConfig::default().spell_locale`).
  3. `TASK-0059` (`tui_find_replace_bar_inline_shortcuts_and_f3_navigation`):
     - While regex mode (`Alt+R`) is active, test a pattern containing regex metacharacters (e.g., `"foo\\w+"` matching `"foobar"` -> 1 match in regex mode vs 0 matches when `Alt+R` turns regex off, or `"f.."` matching `"foo"`/`"foobar"`/`"foo"` -> 3 matches in regex mode vs 0 in literal mode) before restoring the `"foo"` query for the subsequent replace and F3 checks.

Must still work:
  - All 14 integration tests in `crates/scriptui-tui/tests/tui_integration.rs` pass.

Drops: none

Tests:
  - `tui_narrow_viewport_and_long_lines_render_without_panic`: proves `"Command Palette"` and `"Spellcheck: wrld"` render at both `40x12` and `20x8`.
  - `cli_startup_opens_multiple_files_and_overrides_config`: proves `cli.locale = Some("de_DE")` overrides `AppConfig::default().spell_locale`.
  - `tui_find_replace_bar_inline_shortcuts_and_f3_navigation`: proves regex metacharacter matching executes through the find bar when `Alt+R` is toggled on and reverts to literal matching when toggled off.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'Command Palette' crates/scriptui-tui/tests/tui_integration.rs && grep -qE 'Spellcheck: wrld' crates/scriptui-tui/tests/tui_integration.rs && grep -qE '"de_DE"' crates/scriptui-tui/tests/tui_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 22F: Add Keep a Changelog Reference Link Definitions (`TASK-0049`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 22F: Add Keep a Changelog `[Unreleased]` and `[0.1.0]` reference link definitions to `CHANGELOG.md` (`TASK-0049`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - CHANGELOG.md
READ_ONLY_REFS:
  - CHANGELOG.md:1-21
  - Cargo.toml:1-15 (repository URL)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Render `[Unreleased]` and `[0.1.0]` headings in `CHANGELOG.md` as valid Keep a Changelog Markdown links pointing to the GitHub repository compare and release tag URLs.

Contract & Behavior:
  1. `CHANGELOG.md`:
     - Preserve all existing headings and bullet items unchanged.
     - Append the two Keep a Changelog reference link definitions at the bottom of the file:
       - `[Unreleased]: https://github.com/TheInfoMoose/Scriptui/compare/v0.1.0...HEAD`
       - `[0.1.0]: https://github.com/TheInfoMoose/Scriptui/releases/tag/v0.1.0`

Must still work:
  - Existing `## [Unreleased]` and `## [0.1.0] - 2026-11-22` headings and all release notes remain intact.

Drops: none

Tests:
  - Verified by `[POST_GATE]` exact line checks for both `[Unreleased]:` and `[0.1.0]:` link definitions alongside the full workspace test suite.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE '^\[Unreleased\]: https://github\.com/TheInfoMoose/Scriptui/compare/v0\.1\.0\.\.\.HEAD$' CHANGELOG.md && grep -qE '^\[0\.1\.0\]: https://github\.com/TheInfoMoose/Scriptui/releases/tag/v0\.1\.0$' CHANGELOG.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 23 Step Blocks

### STEP 23A: Cursor-Aware Bracketed Paste & `FindBarState` Cursor Reset in `app.rs`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 23A: Insert bracketed paste at the active overlay char cursor in Find/Replace, Command Palette, and File Prompt, and reset `FindBarState` cursors on overlay/buffer transitions in `app.rs` (Advances: BUG-0052, BUG-0053).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/app.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/src/app.rs:236-255 (`sync_find_bar_state`)
  - crates/scriptui-tui/src/app.rs:340-361 (`OpenFind`, `OpenReplace`, buffer switch actions)
  - crates/scriptui-tui/src/app.rs:442-494 (`handle_paste_event`)
  - crates/scriptui-tui/src/find_bar.rs:19-33 (`FindBarState`, `char_to_byte_idx`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not change `EditorState` public fields or keymap bindings.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Pasting text while a Find/Replace, Command Palette, or File Prompt overlay is open inserts at the current cursor position and advances that cursor; switching overlays or buffers via pass-through shortcuts resets both `FindBarState` cursors so reopening Find/Replace starts typing at the end.

Contract & Behavior:
  1. `TuiApp::handle_paste_event` (`crates/scriptui-tui/src/app.rs`):
     - Keep existing line-ending normalization (`\r\n` and `\r` -> `\n`) and single-line flattening (`\n` -> `" "`) for overlays.
     - For `OverlayMode::Find` (target `find_replace.query.pattern`, cursor `find_bar.query_cursor`), `OverlayMode::Replace` with `FindFocus::Query` (same), `OverlayMode::Replace` with `FindFocus::Replacement` (target `find_replace.replacement`, cursor `find_bar.replacement_cursor`), `OverlayMode::CommandPalette` (target `palette.query`, cursor `palette.query_cursor`), and `OverlayMode::OpenFilePrompt | OverlayMode::SaveAsPrompt` (target `file_prompt_input`, cursor `file_prompt_cursor`):
       - Interpret cursor `None` as end of string (`len = target.chars().count()`), and `Some(idx)` clamped to `idx.min(len)`.
       - Insert `single_line` at the UTF-8 byte boundary corresponding to that char index (never slicing inside a multi-byte scalar).
       - Advance the cursor by `single_line.chars().count()`; store `None` if the new position equals the updated char length, otherwise `Some(new_pos)`.
       - When `single_line` is empty, leave the string unchanged and normalize/clamp the cursor (`None` if at end).
     - Keep `update_find_matches()` and `InvalidRegex` status handling for Find and Replace-Query pastes, and keep `palette.selected_index = 0` for Command Palette pastes.
  2. `TuiApp::sync_find_bar_state` and `TuiApp::handle_key_event` (`crates/scriptui-tui/src/app.rs`):
     - Whenever `self.find_bar.focus` is reset to `FindFocus::Query` on overlay change, buffer switch (`NextBuffer`, `PrevBuffer`, `CloseBuffer`, `NewBuffer`, or mouse tab switch via `sync_find_bar_state`), or `Action::OpenFind | Action::OpenReplace`, also reset `self.find_bar.query_cursor = None` and `self.find_bar.replacement_cursor = None`.

Must still work:
  - Pasting into `OverlayMode::None` still inserts multi-line normalized text into the active document and sets `follow_cursor = true`.
  - Pasting into `SpellQuickFix`, `ConfirmQuit`, and `ConfirmCloseBuffer` remains a no-op.
  - Existing Find/Replace regex error reporting on paste and Command Palette selection reset remain intact.

Drops: none

Tests:
  - `paste_inserts_at_overlay_cursor_and_advances_cursor`: in `app.rs`, open Find (`"abcd"`, `query_cursor = Some(2)`), paste `"XY"` -> pattern is `"abXYcd"`, `query_cursor == Some(4)`; switch to Replace with `FindFocus::Replacement` (`"café"`, `replacement_cursor = Some(2)`), paste `"1\r\n2"` -> replacement is `"ca1 2fé"`, `replacement_cursor == Some(5)`; open Command Palette (`"abcd"`, `query_cursor = Some(1)`), paste `"Z"` -> query is `"aZbcd"`, `query_cursor == Some(2)`, `selected_index == 0`; open OpenFilePrompt (`"abcd"`, `file_prompt_cursor = Some(2)`), paste `"XY"` -> input is `"abXYcd"`, `file_prompt_cursor == Some(4)`; pasting with cursor `None` appends at end and keeps cursor `None`.
  - `find_bar_cursors_reset_on_passthrough_overlay_and_buffer_switch`: in `app.rs`, open Replace, set `query_cursor = Some(1)` and `replacement_cursor = Some(1)`, trigger pass-through `Ctrl+P` (`OpenCommandPalette`), then `Esc`, then `Ctrl+F` (`OpenFind`) -> both `query_cursor` and `replacement_cursor` are `None` and typing appends to the end; repeat with `Ctrl+O` (`OpenFilePrompt`) and with two buffers switching via `Ctrl+PageDown` (`NextBuffer`) -> both cursors reset to `None`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn paste_inserts_at_overlay_cursor_and_advances_cursor' crates/scriptui-tui/src/app.rs && grep -qE 'fn find_bar_cursors_reset_on_passthrough_overlay_and_buffer_switch' crates/scriptui-tui/src/app.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 23B: Display-Width Input Scrolling & Visual Cursor Indicator in `modals.rs` and `palette.rs`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 23B: Scroll File Prompt and Command Palette inputs by terminal display width (fixing CJK/wide clipping) and render a visible cursor highlight cell in `modals.rs` and `palette.rs` (Advances: BUG-0054, BUG-0055).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/modals.rs
  - crates/scriptui-tui/src/palette.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/src/chrome.rs:47-61 (`truncate_to_width` display-width pattern)
  - crates/scriptui-tui/src/viewport.rs:406-441 (`palette.cursor_fg` / `palette.cursor_bg` cursor styling)
  - crates/scriptui-tui/src/modals.rs:244-302 (`visible_input_slice`, `render_file_prompt`)
  - crates/scriptui-tui/src/palette.rs:203-288 (`visible_input_slice`, `render_command_palette`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not add new crate dependencies to `Cargo.toml`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: File Prompt and Command Palette inputs scroll by terminal display columns so double-width CJK/wide characters never clip the cursor or tail, and both render a theme-colored cursor cell at the current insertion point.

Contract & Behavior:
  1. Display-width-aware horizontal windowing (`modals.rs::render_file_prompt` and `palette.rs::render_command_palette`):
     - Measure each sanitized character's terminal column width using display width (e.g., `scriptui_core::char_display_width(ch, 0, 1)` or `Span::raw(ch_str).width()`, consistent with `chrome.rs::truncate_to_width`), never `chars().count()`.
     - Available column budget is `usize::from(inner.width)` for File Prompt and `usize::from(inner.width.saturating_sub(2))` (after `"> "`) for Command Palette.
     - Compute the visible window `[start..end]` so that:
       - The cursor position (`cursor.map_or(len, |i| i.min(len))`) is always included in the visible window.
       - The total rendered display width of the visible text plus the trailing 1-column cursor cell (when `cursor_pos == len`) does not exceed `max_cols`.
       - When `cursor_pos < len`, the character at `cursor_pos` fits inside `max_cols` (unless that single character's width exceeds `max_cols`, in which case render safely without panic or overflow).
       - When `max_cols == 0`, render empty input without panicking.
  2. Visual cursor rendering (`modals.rs` and `palette.rs`):
     - Style the cursor cell using `Style::default().fg(rgb_to_color(palette.cursor_fg)).bg(rgb_to_color(palette.cursor_bg))`.
     - When `cursor_pos < len` (mid-string): split the visible slice into up to three spans — prefix (`base_style`), the single character at `cursor_pos` (`cursor_style`), and suffix (`base_style`).
     - When `cursor_pos == len` (at end): render the visible slice with `base_style` followed by a `" "` span with `cursor_style` (when `max_cols >= 1`).

Must still work:
  - ASCII horizontal scrolling in `file_prompt_supports_cursor_editing_and_horizontal_scroll` (`"tail.md"` visible in 20x5) and `palette_supports_cursor_editing_and_horizontal_scroll` (`"omega"` visible in 20x6).
  - Control character sanitization via `sanitize_control_chars` and palette entry filtering/selection rendering.
  - Zero-size and ultra-narrow terminals `(0, 0)`, `(1, 1)`, `(3, 3)` render without panicking.

Drops: none

Tests:
  - `file_prompt_display_width_scroll_and_cursor_highlight` (`modals.rs`):
    1. Render `OpenFilePrompt` in a `20x5` `TestBackend` (`inner.width == 18`) with 14 double-width CJK chars ending in `'終'` (28 display cols) and `file_prompt_cursor = None` -> `'終'` is visible inside the inner row, the cell immediately after `'終'` has `bg == rgb_to_color(palette.cursor_bg)` and `fg == rgb_to_color(palette.cursor_fg)`, and the right border cell at `x = 19` is intact.
    2. Render `OpenFilePrompt` with `"abcde"` and `file_prompt_cursor = Some(2)` -> cell showing `'c'` has `cursor_bg`/`cursor_fg`, while `'b'` and `'d'` keep `base_style` (`bg == rgb_to_color(palette.surface)`).
    3. Render CJK input at `(0, 0)`, `(1, 1)`, and `(3, 3)` without panic.
  - `palette_display_width_scroll_and_cursor_highlight` (`palette.rs`):
    1. Render `CommandPalette` in a `20x6` `TestBackend` (`inner.width == 18`, input budget `16` after `"> "`) with 14 double-width CJK chars ending in `'終'` and `query_cursor = None` -> `'終'` is visible on the prompt row, the trailing cursor cell has `cursor_bg`/`cursor_fg`, and the right border cell at `x = 19` is intact.
    2. Render `CommandPalette` with `"theme"` and `query_cursor = Some(2)` -> cell showing `'e'` (at index 2) has `cursor_bg`/`cursor_fg`, while adjacent chars keep `base_style`.
    3. Render CJK query at `(0, 0)`, `(3, 3)`, and `(20, 5)` without panic.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn file_prompt_display_width_scroll_and_cursor_highlight' crates/scriptui-tui/src/modals.rs && grep -qE 'fn palette_display_width_scroll_and_cursor_highlight' crates/scriptui-tui/src/palette.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 23C: Display-Width Input Scrolling & Focused Cursor Indicator in `find_bar.rs`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 23C: Scroll Find/Replace query and replacement inputs by terminal display width so CJK/wide inputs never push badges off-screen, and render a visual cursor indicator on the focused field in `find_bar.rs` (Advances: BUG-0054, BUG-0055).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/find_bar.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/src/chrome.rs:47-61 (`truncate_to_width` display-width pattern)
  - crates/scriptui-tui/src/viewport.rs:406-441 (`palette.cursor_fg` / `palette.cursor_bg` cursor styling)
  - crates/scriptui-tui/src/find_bar.rs:34-168 (`visible_input_slice`, `available_input_width`, `render_find_bar`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not add new crate dependencies to `Cargo.toml`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Find and Replace input fields scroll by terminal display columns so double-width CJK/wide text never overflows into or clips the match counter and toggle badges, and the currently focused input field renders a theme-colored cursor highlight cell.

Contract & Behavior:
  1. Display-width-aware horizontal windowing (`find_bar.rs::render_find_bar`):
     - Measure sanitized character widths by terminal display columns (e.g., `scriptui_core::char_display_width(ch, 0, 1)` or `Span::raw(ch_str).width()`), not `chars().count()`.
     - Keep `query_input_width` and `replace_input_width` budgets from `available_input_width`.
     - Ensure the visible slice for each field — including the 1-column trailing cursor space when that field is focused and its cursor is at the end — never exceeds its column budget in total display width, and always keeps the active cursor position visible.
     - When `max_cols == 0` or the single cursor char is wider than `max_cols`, render safely without panic or overflow.
  2. Focused-only visual cursor rendering (`find_bar.rs::render_find_bar`):
     - Define `cursor_style = Style::default().fg(rgb_to_color(palette.cursor_fg)).bg(rgb_to_color(palette.cursor_bg))`.
     - Render the cursor highlight ONLY on the focused field:
       - Query field is focused when `state.overlay == OverlayMode::Find || bar_state.focus == FindFocus::Query`.
       - Replacement field is focused when `state.overlay == OverlayMode::Replace && bar_state.focus == FindFocus::Replacement`.
     - For the focused field: when `cursor_pos < len`, style the character at `cursor_pos` with `cursor_style` and surrounding text with the field's active style (`query_style` / `replace_style`); when `cursor_pos == len`, append a `" "` span styled with `cursor_style` (if `max_cols >= 1`).
     - For the unfocused field (e.g., query row while editing replacement, or replacement row while editing query): render the visible slice with `base_style` and NO cursor highlight cell.

Must still work:
  - Existing ASCII horizontal scroll test in `find_bar_supports_cursor_editing_and_horizontal_scroll` (`"needle"` visible at width 30).
  - Match counter (`0/0`, `1/2`), toggle badges (`[Aa]`, `[W]`, `[.*]`, `[Alt+Enter: All]`), and Replace hints (`[Enter: Replace] [Ctrl+Enter: All]`).
  - Zero-size and narrow areas `(0, 0)`, `(1, 1)`, `(20, 2)` render without panic.

Drops: none

Tests:
  - `find_bar_display_width_scroll_preserves_badges_and_highlights_focused_cursor`:
    1. Render `OverlayMode::Find` in a `70x2` `TestBackend` with 18 double-width CJK chars ending in `'終'` (36 display cols) and `query_cursor = None` -> row 0 contains `'終'`, `"0/0"`, `"[Aa]"`, `"[W]"`, `"[.*]"`, and `"[Alt+Enter: All]"`, and the trailing cursor cell after `'終'` has `cursor_bg`/`cursor_fg`.
    2. Render `OverlayMode::Replace` in a `70x2` `TestBackend` with `query.pattern = "abcde"`, `query_cursor = Some(2)`, `replacement = "vwxyz"`, `replacement_cursor = Some(1)`, `focus = FindFocus::Query` -> row 0 highlights `'c'` with `cursor_bg`/`cursor_fg` while row 1 has NO cell with `cursor_bg`.
    3. Switch `focus = FindFocus::Replacement` -> row 1 highlights `'w'` with `cursor_bg`/`cursor_fg` while row 0 has NO cell with `cursor_bg`.
    4. Render CJK query and replacement at `(0, 0)`, `(1, 1)`, `(8, 2)`, and `(20, 2)` without panic.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn find_bar_display_width_scroll_preserves_badges_and_highlights_focused_cursor' crates/scriptui-tui/src/find_bar.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 24 Step Blocks

### STEP 24A: Unify `visible_input_spans` with Grapheme-Cluster Width & Cursor Rendering (`BUG-0056`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 24A: Unify `visible_input_spans` in `modals.rs` and upgrade overlay input windowing and cursor highlighting to operate on Unicode extended grapheme clusters across File Prompt, Command Palette, and Find/Replace (Advances: BUG-0056).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/modals.rs
  - crates/scriptui-tui/src/palette.rs
  - crates/scriptui-tui/src/find_bar.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/src/modals.rs:244-373 (`char_display_width`, `visible_input_spans`, `render_file_prompt`)
  - crates/scriptui-tui/src/palette.rs:17,264-276 (`render_command_palette` call site)
  - crates/scriptui-tui/src/find_bar.rs:7-138,202-267 (duplicate `visible_input_spans` and `render_find_bar` call sites)
  - crates/scriptui-tui/src/chrome.rs:10-23 (`sanitize_control_chars`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not add new crate dependencies to `Cargo.toml` or modify `Cargo.lock` (use Ratatui's built-in grapheme segmentation and width methods, e.g. `Span::styled_graphemes` and `Span::width`).

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Overlay text fields (File Prompt, Command Palette, Find, and Replace) share a single `visible_input_spans` helper that keeps combining marks attached to their base characters during scrolling and cursor highlighting and accounts for the true rendered display width of VS16/multi-codepoint emoji clusters without clipping borders or badges.

Contract & Behavior:
  1. `crates/scriptui-tui/src/modals.rs`:
     - Update `pub(crate) fn visible_input_spans` to the unified signature:
       `pub(crate) fn visible_input_spans(sanitized: &str, cursor: Option<usize>, max_cols: usize, focused: bool, text_style: Style, cursor_style: Style) -> Vec<Span<'static>>`
     - Segment `sanitized` into Unicode extended grapheme clusters (matching Ratatui's renderer, e.g. via `Span::raw(sanitized).styled_graphemes(Style::default())`) and measure each cluster's display width as a whole cluster string (`Span::raw(cluster).width()` under `unicode-width 0.2.0`), not as a sum of per-`char` widths.
     - Track each cluster's scalar `char` range `[char_start, char_end)` so the caller's scalar `char` cursor (`cursor: Option<usize>`, where `None` or any `idx >= char_len` means end-of-input) maps cleanly to the containing grapheme cluster `cursor_cluster` whenever `cursor_pos < char_len`.
     - Windowing rules (always in terminal display columns and strictly on whole grapheme cluster boundaries, never slicing between a base char and its combining mark):
       - When `max_cols == 0`: return `Vec::new()`.
       - End-of-input (`cursor_pos == char_len`):
         - When `focused == true`: reserve 1 column for trailing `" "` (`cursor_style`); fill `text_budget = max_cols - 1` backward by whole clusters while `used + w <= text_budget`; emit prefix (if non-empty) in `text_style` followed by `" "` in `cursor_style`.
         - When `focused == false`: fill up to `max_cols` backward by whole clusters; emit the visible slice (if non-empty) in `text_style` with no cursor span.
       - Mid-string (`cursor_pos < char_len`, cluster `cursor_cluster` of width `w_c`):
         - If `w_c > max_cols`: return `Vec::new()`.
         - Initialize visible cluster range `[cursor_cluster, cursor_cluster + 1)` with `used = w_c`; expand left by whole clusters while `used + w <= max_cols`, then expand right by whole clusters while `used + w <= max_cols`.
         - When `focused == false`: emit one `Span` for the visible slice in `text_style`.
         - When `focused == true`: emit prefix before `cursor_cluster` (`text_style`, if non-empty), the entire `cursor_cluster` intact in one `Span` (`cursor_style`), and suffix after `cursor_cluster` (`text_style`, if non-empty).
     - Update `render_file_prompt` to pass `focused = true`, and remove the unused single-char `char_display_width` helper if no longer referenced in `modals.rs`.
  2. `crates/scriptui-tui/src/palette.rs`:
     - Update `render_command_palette` to call `visible_input_spans` with `focused = true`.
  3. `crates/scriptui-tui/src/find_bar.rs`:
     - Delete the duplicate local `fn visible_input_spans` and remove the unused `scriptui_core::char_display_width` import.
     - Import `crate::modals::visible_input_spans` and call it for the Find row (`focused = query_focused`) and Replace row (`focused = replace_focused`).

Must still work:
  - All existing ASCII and double-width CJK display-width scroll, right-border preservation, Find/Replace badge preservation, and focused-only cursor highlight tests in `modals.rs`, `palette.rs`, and `find_bar.rs`.
  - Narrow and zero-sized terminal renders `(0, 0)`, `(1, 1)`, `(3, 3)`, `(8, 2)`, `(20, 5)` never panic.
  - All overlay cursor key handling (`Left`, `Right`, `Home`, `End`, `Backspace`, `Delete`, bracketed paste) remains unchanged.

Drops: none

Tests:
  - `modals::tests::visible_input_spans_handles_combining_marks_and_vs16_emoji` (`crates/scriptui-tui/src/modals.rs`):
    1. Render `render_file_prompt` (`20x5` `TestBackend`, `inner.width = 18`) with NFD `"e\u{0301}x"` and `file_prompt_cursor = Some(0)` and separately `Some(1)` -> inner row cell has symbol `"e\u{0301}"` with `cursor_bg`/`cursor_fg`, followed by `"x"` with `surface` bg.
    2. Render `render_file_prompt` (`20x5`) with 10 VS16 heart clusters (`"\u{2764}\u{FE0F}".repeat(10) + "Z"`, 21 display cols) and `file_prompt_cursor = None` -> `"Z"` and its trailing cursor cell (`cursor_bg`/`cursor_fg`) appear inside `1..19` and right border `(19, inner_y)` remains `"│"`.
    3. Call `visible_input_spans("a\u{0301}b", None, 1, false, base_style, cursor_style)` and `visible_input_spans("a\u{0301}b", None, 2, true, base_style, cursor_style)` -> emitted text contains `"b"` and contains no orphaned `"\u{0301}"`.
    4. Render `"e\u{0301}x"` and `"\u{2764}\u{FE0F}"` at `(0, 0)`, `(1, 1)`, `(3, 3)` for cursors `None`, `Some(0)`, `Some(1)` without panic.
  - `palette::tests::palette_handles_combining_marks_and_vs16_emoji` (`crates/scriptui-tui/src/palette.rs`):
    1. Render `render_command_palette` (`20x6` `TestBackend`) with `"e\u{0301}x"` and `query_cursor = Some(1)` -> prompt row cell has symbol `"e\u{0301}"` with `cursor_bg`/`cursor_fg`.
    2. Render `render_command_palette` (`20x6`) with 10 `"\u{2764}\u{FE0F}"` + `"Z"` and `query_cursor = None` -> `"Z"` and trailing cursor cell appear inside `3..19` and right border `(19, 1)` remains `"│"`.
  - `find_bar::tests::find_bar_handles_combining_marks_and_vs16_emoji` (`crates/scriptui-tui/src/find_bar.rs`):
    1. Render `render_find_bar` (`70x2` `TestBackend`, `OverlayMode::Find`) with `"\u{2764}\u{FE0F}".repeat(16) + "Z"` (33 display cols) and `query_cursor = None` -> row 0 contains `"Z"`, `"0/0"`, `"[Aa]"`, `"[W]"`, `"[.*]"`, `"[Alt+Enter: All]"` without clipping, and trailing cursor cell after `"Z"` has `cursor_bg`/`cursor_fg`.
    2. Render `render_find_bar` (`70x2`, `OverlayMode::Replace`) with query `"e\u{0301}x"`, `query_cursor = Some(1)`, `focus = FindFocus::Query` -> row 0 has cell `"e\u{0301}"` with `cursor_bg`/`cursor_fg` and row 1 has no `cursor_bg`.
    3. Render combining marks and VS16 emoji at `(0, 0)`, `(1, 1)`, `(8, 2)` without panic.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE '^pub\(crate\) fn visible_input_spans' crates/scriptui-tui/src/modals.rs && grep -qE 'use crate::modals::visible_input_spans;' crates/scriptui-tui/src/find_bar.rs && grep -qE 'fn visible_input_spans_handles_combining_marks_and_vs16_emoji' crates/scriptui-tui/src/modals.rs && grep -qE 'fn palette_handles_combining_marks_and_vs16_emoji' crates/scriptui-tui/src/palette.rs && grep -qE 'fn find_bar_handles_combining_marks_and_vs16_emoji' crates/scriptui-tui/src/find_bar.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 24B: Fix Failing GitHub Actions CI & Release Workflows (`macos-15` & Node.js 24 Actions)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 24B: Replace retired `macos-14` runner with `macos-15` and upgrade Node.js 20 GitHub Actions (`checkout`, `upload-artifact`, `download-artifact`) to Node.js 24 versions in `.github/workflows/ci.yml` and `.github/workflows/release.yml`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/ci.yml
  - .github/workflows/release.yml
READ_ONLY_REFS:
  - .github/workflows/ci.yml:1-41
  - .github/workflows/release.yml:1-82
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not remove the `macos-test` job, `cargo-deny-action`, `aarch64-apple-darwin` release target, or `workflow_dispatch` dry-run support.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: GitHub Actions CI (`check` + `macos-test`) and Release (`x86_64-unknown-linux-gnu` + `aarch64-apple-darwin`) workflows run on supported GitHub-hosted runners (`macos-15` for Apple Silicon ARM64) and Node.js 24 actions without startup failures or Node.js 20 deprecation warnings.

Contract & Behavior:
  1. `.github/workflows/ci.yml`:
     - Update `jobs.macos-test.runs-on` from `macos-14` to `macos-15`.
     - Update `actions/checkout@v4` to `actions/checkout@v7` in both `check` and `macos-test` jobs.
     - Preserve all triggers (`push`/`pull_request` on `master`), permissions (`contents: read`), Rust toolchain/cache steps, `cargo fmt`, `cargo clippy`, `cargo test`, `EmbarkStudios/cargo-deny-action@v2`, and `cargo build --release --locked`.
  2. `.github/workflows/release.yml`:
     - Update the `aarch64-apple-darwin` matrix entry's `os` from `macos-14` to `macos-15`.
     - Update Node.js 20 actions to Node.js 24 major versions:
       - `actions/checkout@v4` -> `actions/checkout@v7`
       - `actions/upload-artifact@v4` -> `actions/upload-artifact@v7`
       - `actions/download-artifact@v4` -> `actions/download-artifact@v8`
     - Preserve all triggers (`tags: ["v*.*.*"]`, `workflow_dispatch`), permissions, matrix targets, tarball/SHA256 packaging script, artifact inputs (`name`, `path`, `if-no-files-found`, `merge-multiple`), and `softprops/action-gh-release@v2`.

Must still work:
  - Both workflow files remain valid YAML with unchanged job graphs (`check`, `macos-test`; `build`, `publish`) and release packaging/checksum behavior.

Drops: none

Tests:
  - Static YAML and structural verification via `python3` (`yaml.safe_load`) in `POST_GATE` asserting `macos-15` in both workflows, `actions/checkout@v7`, `actions/upload-artifact@v7`, `actions/download-artifact@v8`, and zero remaining `macos-14` references in either workflow file.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 -c "import yaml; ci=yaml.safe_load(open('.github/workflows/ci.yml')); rel=yaml.safe_load(open('.github/workflows/release.yml')); assert ci['jobs']['macos-test']['runs-on']=='macos-15'; assert all(any(s.get('uses')=='actions/checkout@v7' for s in j['steps']) for j in ci['jobs'].values()); assert any(m['os']=='macos-15' and m['target']=='aarch64-apple-darwin' for m in rel['jobs']['build']['strategy']['matrix']['include']); assert any(s.get('uses')=='actions/checkout@v7' for s in rel['jobs']['build']['steps']); assert any(s.get('uses')=='actions/upload-artifact@v7' for s in rel['jobs']['build']['steps']); assert any(s.get('uses')=='actions/download-artifact@v8' for s in rel['jobs']['publish']['steps']); assert 'macos-14' not in open('.github/workflows/ci.yml').read() and 'macos-14' not in open('.github/workflows/release.yml').read()"

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 24C: `v0.1.0` Release-Cut Prep (`CHANGELOG.md`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 24C: Re-stamp `CHANGELOG.md` `[0.1.0]` release date to `2026-12-01` and update its `### Added` summary to cover all shipped v0.1.0 features and hardening landed through Phase 24.

[SCOPE_LOCK]
ALLOWED_FILES:
  - CHANGELOG.md
READ_ONLY_REFS:
  - CHANGELOG.md:1-25
  - Cargo.toml:5-15 (workspace package version and repository)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not bump Cargo.toml version past `0.1.0` or alter Keep a Changelog footer reference links.
  - Do not include local filesystem paths, hostnames, or internal tracker/step IDs in `CHANGELOG.md`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `CHANGELOG.md` is ready for the `v0.1.0` tag and GitHub Release, with the current release date (`2026-12-01`) and an accurate Keep a Changelog summary of all shipped `v0.1.0` capabilities.

Contract & Behavior:
  1. `CHANGELOG.md`:
     - Preserve the Keep a Changelog 1.1.0 / SemVer 2.0.0 preamble, the empty `## [Unreleased]` heading, and the two footer reference links (`[Unreleased]: https://github.com/TheInfoMoose/Scriptui/compare/v0.1.0...HEAD` and `[0.1.0]: https://github.com/TheInfoMoose/Scriptui/releases/tag/v0.1.0`).
     - Update the release section heading from `## [0.1.0] - 2026-11-22` to `## [0.1.0] - 2026-12-01`.
     - Preserve all existing `### Added` capabilities and update/extend the bullets so `v0.1.0` accurately covers:
       - Clean-point undo `dirty` state tracking and atomic `O_EXCL` file saves.
       - Active-tab horizontal scrolling with overflow indicators and `Ctrl+Shift+L` select-all-occurrences seeding from the active selection or word under cursor.
       - Inline cursor editing, cursor-aware bracketed paste, grapheme-cluster-safe display-width horizontal scrolling, and visual cursor highlighting across Find/Replace, Command Palette, and File Prompt overlays.
       - CommonMark paragraph reflow and hard/soft line-break rendering in the live Markdown preview, plus expanded `en_US` contraction coverage and curly-apostrophe normalization in spellcheck.
       - Unix signal handling (`SIGTERM`, `SIGHUP`, `SIGTSTP`) with guaranteed terminal state restoration and clean exit error reporting outside the alternate screen.

Must still work:
  - Keep a Changelog heading hierarchy, SemVer links, and footer compare/release links remain intact.
  - Release build (`cargo build --release --locked`) succeeds cleanly and prints `scriptui 0.1.0` for `--version`.

Drops: none

Tests:
  - Static assertions in `POST_GATE` checking `## [Unreleased]`, `## [0.1.0] - 2026-12-01`, both footer reference links, and locked release binary `--version` output (`scriptui 0.1.0`).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE '^## \[Unreleased\]$' CHANGELOG.md && grep -qE '^## \[0\.1\.0\] - 2026-12-01$' CHANGELOG.md && grep -qE '^\[Unreleased\]: https://github\.com/TheInfoMoose/Scriptui/compare/v0\.1\.0\.\.\.HEAD$' CHANGELOG.md && grep -qE '^\[0\.1\.0\]: https://github\.com/TheInfoMoose/Scriptui/releases/tag/v0\.1\.0$' CHANGELOG.md && cargo build --release --locked && "${CARGO_TARGET_DIR:-target}/release/scriptui" --version | grep -qE '^scriptui 0\.1\.0$'

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 25 Step Blocks

### STEP 25A: Upgrade Release Publish Action to `softprops/action-gh-release@v3` (`BUG-0057`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 25A: Upgrade `softprops/action-gh-release@v2` (Node 20) to `softprops/action-gh-release@v3` (Node 24) in `.github/workflows/release.yml` so tag-triggered `v*.*.*` release publication runs cleanly on GitHub-hosted runners (Advances: BUG-0057).

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/release.yml
READ_ONLY_REFS:
  - .github/workflows/release.yml:64-82 (publish job and Publish GitHub Release step)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not alter triggers, permissions, build matrix targets, packaging/checksum steps, `publish.if` tag gating, or `Publish GitHub Release` inputs (`generate_release_notes`, `files`).

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: The tag-triggered `publish` job in `.github/workflows/release.yml` runs exclusively on Node.js 24 actions (`actions/download-artifact@v8` and `softprops/action-gh-release@v3`) with no deprecated Node 20 action pins remaining.

Contract & Behavior:
  1. `.github/workflows/release.yml`:
     - In `jobs.publish.steps`, replace `uses: softprops/action-gh-release@v2` with `uses: softprops/action-gh-release@v3`.
     - Preserve the step name (`Publish GitHub Release`), `with.generate_release_notes: true`, and `with.files` (`dist/*.tar.gz` and `dist/*.tar.gz.sha256`).
     - Keep all other jobs, steps, triggers (`push.tags: ["v*.*.*"]`, `workflow_dispatch`), permissions, `macos-15`/`ubuntu-latest` matrix entries, `actions/checkout@v7`, `actions/upload-artifact@v7`, and `actions/download-artifact@v8` unchanged.

Must still work:
  - `.github/workflows/release.yml` parses as valid YAML with unchanged `build` -> `publish` dependency graph, `workflow_dispatch` dry-run skip on `publish`, and tarball + `.sha256` artifact layout.
  - Workspace formatting, clippy, and test suite pass unchanged.

Drops: none

Tests:
  - Static YAML and structural verification via `python3` (`yaml.safe_load`) in `POST_GATE` asserting `jobs.publish.steps` uses `softprops/action-gh-release@v3` with `generate_release_notes: true` and both `dist/*.tar.gz` and `dist/*.tar.gz.sha256` in `files`, preserves `actions/download-artifact@v8`, `actions/checkout@v7`, `actions/upload-artifact@v7`, and `macos-15`, and contains zero `action-gh-release@v2` references.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 -c "import yaml; rel=yaml.safe_load(open('.github/workflows/release.yml')); pub=rel['jobs']['publish']['steps']; gh=[s for s in pub if s.get('uses')=='softprops/action-gh-release@v3']; assert len(gh)==1 and gh[0]['with']['generate_release_notes'] is True and 'dist/*.tar.gz' in gh[0]['with']['files'] and 'dist/*.tar.gz.sha256' in gh[0]['with']['files']; assert any(s.get('uses')=='actions/download-artifact@v8' for s in pub); assert any(s.get('uses')=='actions/checkout@v7' for s in rel['jobs']['build']['steps']); assert any(s.get('uses')=='actions/upload-artifact@v7' for s in rel['jobs']['build']['steps']); assert any(m['os']=='macos-15' and m['target']=='aarch64-apple-darwin' for m in rel['jobs']['build']['strategy']['matrix']['include']); assert 'action-gh-release@v2' not in open('.github/workflows/release.yml').read()"

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 25B: Measure Tab Bar Truncation by Unicode Grapheme Clusters (`BUG-0058`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 25B: Update `truncate_to_width` in `crates/scriptui-tui/src/chrome.rs` to truncate and measure display width by whole Unicode grapheme clusters so VS16 emoji and combining marks never overflow the tab bar, clip `›`, or misalign `TabHitbox` coordinates (Advances: BUG-0058).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/chrome.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/src/chrome.rs:47-61 (truncate_to_width)
  - crates/scriptui-tui/src/chrome.rs:143-211 (render_tab_bar label measurement, truncation, hitboxes, overflow indicators)
  - crates/scriptui-tui/src/modals.rs:263-278 (Span::styled_graphemes + Span::raw(grapheme.symbol).width() convention)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not change the public signatures of `render_tab_bar`, `TabHitbox`, `render_status_bar`, `render_preview_edge_tab`, or `render_split_divider`.
  - Do not add new crate dependencies.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Truncating long tab labels containing multi-scalar Unicode grapheme clusters (such as VS16-widened emoji `"\u{2764}\u{FE0F}"` or NFD combining marks `"e\u{0301}"`) never splits a cluster, never exceeds `remaining` display columns, preserves the right overflow indicator (`›`), and keeps every `TabHitbox` aligned with its rendered tab cells.

Contract & Behavior:
  1. `crates/scriptui-tui/src/chrome.rs` (`fn truncate_to_width(text: &str, max_width: usize) -> (String, usize)`):
     - If `max_width == 0`, return `(String::new(), 0)`.
     - Iterate whole extended grapheme clusters using Ratatui's `Span::raw(text).styled_graphemes(Style::default())` and measure each cluster's display width via `Span::raw(grapheme.symbol).width()`.
     - Stop before pushing a cluster if `width.saturating_add(cluster_width) > max_width`; otherwise append the entire cluster (`grapheme.symbol`) to the output string and add `cluster_width` to `width`.
     - Returned `(out, width)` must satisfy `width <= max_width` and `width == Span::raw(&out).width()`, with no split grapheme clusters and no orphaned combining marks.
  2. `render_tab_bar`:
     - Uses `truncate_to_width(full_label, remaining)` when `*full_width > remaining` so rendered tab spans never exceed `inner_end_x`, the `›` overflow indicator remains visible at `area.right() - 1` when `show_right` is true, and each `TabHitbox` rect width equals the exact rendered cell width of its tab without overlapping `‹` or `›`.

Must still work:
  - `tab_bar_scrolls_to_active_tab_with_overflow_indicators_and_valid_hitboxes` (ASCII and multi-byte/CJK active-tab scrolling, `‹`/`›` indicators, non-overlapping hitboxes, and ultra-narrow widths `0, 1, 2, 3`).
  - `chrome_sanitizes_control_chars_in_tabs_and_status_bar` and `chrome_renders_tabs_edge_handle_and_telemetry_status_bar`.
  - All existing workspace tests including mouse tab-click routing in `mouse.rs` and `tui_integration.rs`.

Drops: none

Tests:
  - `chrome::tests::tab_bar_truncates_vs16_emoji_and_combining_marks_by_grapheme_width` (`crates/scriptui-tui/src/chrome.rs`):
    1. Direct `truncate_to_width` checks:
       - `truncate_to_width(" \u{2764}\u{FE0F}\u{2764}\u{FE0F}\u{2764}\u{FE0F} ", 5)` -> `(" \u{2764}\u{FE0F}\u{2764}\u{FE0F}", 5)` with `Span::raw(&out).width() == 5`.
       - `truncate_to_width(" \u{2764}\u{FE0F}\u{2764}\u{FE0F} ", 4)` -> `(" \u{2764}\u{FE0F}", 3)` with `Span::raw(&out).width() == 3`.
       - `truncate_to_width("\u{2764}\u{FE0F}a", 1)` -> `("", 0)` and `truncate_to_width("\u{2764}\u{FE0F}a", 0)` -> `("", 0)`.
       - `truncate_to_width("e\u{0301}e\u{0301}x", 2)` -> `("e\u{0301}e\u{0301}", 2)`.
    2. Real `render_tab_bar` render via `TestBackend` with buffer 0 (active) = `"\u{2764}\u{FE0F}".repeat(6) + ".md"` and buffer 1 = `"next.md"`:
       - At `Rect::new(0, 0, 12, 1)`: cell `(11, 0)` symbol is `"›"`, and the sole `TabHitbox` is `buffer_index == 0` with `rect == Rect::new(0, 0, 11, 1)`.
       - At `Rect::new(0, 0, 11, 1)`: cell `(10, 0)` symbol is `"›"`, and the sole `TabHitbox` is `buffer_index == 0` with `rect == Rect::new(0, 0, 9, 1)` (leaving padding at `(9, 0)` and non-overlapping `"›"` at `(10, 0)`).
    3. Real `render_tab_bar` render via `TestBackend` with buffer 0 (active) = `"e\u{0301}".repeat(8) + ".md"` and buffer 1 = `"b.md"` at `Rect::new(0, 0, 10, 1)`:
       - Cell `(9, 0)` symbol is `"›"`, active `TabHitbox` fits within `0..9`, and rendered cells in `1..9` contain `"e\u{0301}"` with no cell equal to orphaned `"\u{0301}"`.
    4. Narrow widths `0, 1, 2, 3` with both the VS16 emoji and NFD combining-mark active filenames render without panic; for widths `2` and `3`, cell `(width - 1, 0)` is `"›"` and every returned `TabHitbox` satisfies `hb.rect.right() < width`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn tab_bar_truncates_vs16_emoji_and_combining_marks_by_grapheme_width' crates/scriptui-tui/src/chrome.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 26 Step Blocks

### STEP 26A: Measure Status Bar by Grapheme Width & Strengthen Tab Bar Grapheme Tests (`BUG-0059`, `TASK-0120`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 26A: Update `render_status_bar` in `crates/scriptui-tui/src/chrome.rs` to measure and truncate by Unicode grapheme display width via `Span::width` and `truncate_to_width`, and strengthen the tab-bar grapheme truncation test for leading zero-width and multi-scalar regional indicator flag graphemes (Advances: BUG-0059, TASK-0120).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/chrome.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/src/chrome.rs:47-63 (truncate_to_width)
  - crates/scriptui-tui/src/chrome.rs:310-405 (render_status_bar)
  - crates/scriptui-tui/src/chrome.rs:668-790 (tab_bar_truncates_vs16_emoji_and_combining_marks_by_grapheme_width)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not change the public signatures of `render_status_bar`, `render_tab_bar`, `TabHitbox`, `render_preview_edge_tab`, or `render_split_divider`.
  - Do not alter status bar field order, separators (` │ `), styling, or dirty marker (`*`).
  - Do not add new crate dependencies.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Wide CJK characters, VS16 emoji, regional indicator flags, and NFD combining marks in the status bar filename, status message, locale, or theme name never miscompute padding, clip right-side telemetry off-screen, or split grapheme clusters on truncation; and the tab-bar truncation test explicitly exercises the `max_width == 0` zero-width guard and multi-scalar non-zero-width graphemes.

Contract & Behavior:
  1. `crates/scriptui-tui/src/chrome.rs` (`render_status_bar`):
     - Measure `right_width` via `Span::raw(&right_text).width()` and `left_full_width` via `Span::raw(&left_name).width().saturating_add(Span::raw(&status_msg).width())` instead of `.chars().count()`.
     - Full-fit branch (`left_full_width.saturating_add(1).saturating_add(right_width) <= total_width`):
       - Emit `left_name`, optional `status_msg`, `" ".repeat(total_width.saturating_sub(left_full_width + right_width))`, and the existing right-side styled spans so right-side telemetry remains flush-right inside `area`.
     - Left-truncation branch (`right_width <= total_width`):
       - Compute `left_budget = total_width.saturating_sub(right_width.saturating_add(1))`, build `left_combined = format!("{left_name}{status_msg}")`, and truncate with `truncate_to_width(&left_combined, left_budget)` to get `(truncated_left, left_used)`.
       - Emit `truncated_left` (when non-empty), `" ".repeat(total_width.saturating_sub(left_used.saturating_add(right_width)))`, and `right_text`.
       - Never exceed `left_budget`, never split a grapheme cluster, and never clip `right_text` off-screen.
     - Narrow right-truncation branch (`right_width > total_width`):
       - Truncate `right_text` via `truncate_to_width(&right_text, total_width)` and emit the truncated string (when non-empty) so rendered columns never exceed `total_width` and never split grapheme clusters.
  2. `crates/scriptui-tui/src/chrome.rs` (`chrome::tests::tab_bar_truncates_vs16_emoji_and_combining_marks_by_grapheme_width`):
     - Retain all existing assertions and add:
       - `truncate_to_width("\u{0301}a", 0) == ("", 0)` (leading zero-width combining mark at `max_width == 0`).
       - `truncate_to_width("\u{1F1FA}\u{1F1F8}x", 1) == ("", 0)` and `truncate_to_width("\u{1F1FA}\u{1F1F8}\u{1F1FA}\u{1F1F8}", 3) == ("\u{1F1FA}\u{1F1F8}", 2)` with `Span::raw(&out).width() == 2`.
       - Real `render_tab_bar` render via `TestBackend` at `Rect::new(0, 0, 11, 1)` with active buffer `"\u{1F1FA}\u{1F1F8}".repeat(6) + ".md"` and second buffer `"next.md"`, asserting cell `(10, 0)` is `"›"`, cell `(9, 0)` is `" "`, sole `TabHitbox` is `Rect::new(0, 0, 9, 1)` (`buffer_index == 0`), and no cell in `0..10` contains an isolated half-flag (`"\u{1F1FA}"` or `"\u{1F1F8}"`).

Must still work:
  - `chrome_renders_tabs_edge_handle_and_telemetry_status_bar`, `chrome_sanitizes_control_chars_in_tabs_and_status_bar`, and `tab_bar_scrolls_to_active_tab_with_overflow_indicators_and_valid_hitboxes`.
  - All existing `scriptui-tui` unit and integration tests.

Drops: none

Tests:
  - `chrome::tests::tab_bar_truncates_vs16_emoji_and_combining_marks_by_grapheme_width` (strengthened per Contract item 2 above).
  - `chrome::tests::status_bar_measures_and_truncates_wide_and_grapheme_text` (`crates/scriptui-tui/src/chrome.rs`):
    1. Full-fit wide CJK + emoji status bar: default `EditorState` with active filename `"日本語.md"`, `status_message = Some("保存🔥".to_string())`, rendered via `render_status_bar` into `Rect::new(0, 0, 68, 1)` -> cells `21..68` equal `"Ln 1, Col 1 │ WRAP │ SPC 4 │ en_US │ crt_amber "` (flush-right, zero clipping) and cells `0..21` contain `"日"`, `"本"`, `"語"`, `"保"`, `"存"`, `"🔥"`.
    2. Left-truncation with VS16 emoji + regional indicator flags: active filename `"\u{2764}\u{FE0F}\u{1F1FA}\u{1F1F8}".repeat(4) + ".md"`, `status_message = None`, rendered into `Rect::new(0, 0, 56, 1)` -> cells `9..56` equal `"Ln 1, Col 1 │ WRAP │ SPC 4 │ en_US │ crt_amber "`, cells `0..9` contain `"\u{2764}\u{FE0F}"` and `"\u{1F1FA}\u{1F1F8}"`, and zero cells equal isolated `"\u{1F1FA}"`, `"\u{1F1F8}"`, `"\u{2764}"`, or `"\u{FE0F}"`.
    3. Left-truncation with NFD combining marks: active filename `"e\u{0301}".repeat(10) + ".md"`, `status_message = None`, rendered into `Rect::new(0, 0, 54, 1)` -> cells `7..54` equal `"Ln 1, Col 1 │ WRAP │ SPC 4 │ en_US │ crt_amber "`, cells `0..7` contain `"e\u{0301}"`, and zero cells equal orphaned `"\u{0301}"`.
    4. Narrow right-truncation and ultra-narrow widths: set `state.theme.name = "\u{1F1FA}\u{1F1F8}\u{2764}\u{FE0F}テーマ".to_string()` and render `render_status_bar` at `Rect::new(0, 0, 38, 1)` (boundary inside flag) and `Rect::new(0, 0, 40, 1)` (boundary inside VS16 heart) -> zero cells equal isolated `"\u{1F1FA}"`, `"\u{1F1F8}"`, `"\u{2764}"`, or `"\u{FE0F}"`; also render at widths `0, 1, 2, 3` without panic.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn status_bar_measures_and_truncates_wide_and_grapheme_text' crates/scriptui-tui/src/chrome.rs && grep -qE 'fn tab_bar_truncates_vs16_emoji_and_combining_marks_by_grapheme_width' crates/scriptui-tui/src/chrome.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 26B: Measure Preview Wrapping & Table Truncation by Unicode Grapheme Clusters (`BUG-0060`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 26B: Upgrade `wrap_segments` hard-break and `truncate_segments` in `crates/scriptui-core/src/preview.rs` to iterate extended Unicode grapheme clusters measured with `UnicodeWidthStr::width` so VS16 emoji, flags, and combining marks never overflow preview widths or split mid-grapheme (Advances: BUG-0060).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/Cargo.toml
  - Cargo.lock
  - crates/scriptui-core/src/preview.rs
READ_ONLY_REFS:
  - crates/scriptui-core/Cargo.toml:13-23 (scriptui-core dependencies)
  - crates/scriptui-core/src/preview.rs:1-4 (unicode_width imports)
  - crates/scriptui-core/src/preview.rs:765-805 (table row rendering using truncate_segments and segments_char_width)
  - crates/scriptui-core/src/preview.rs:1108-1172 (wrap_segments)
  - crates/scriptui-core/src/preview.rs:1208-1249 (segments_char_width, truncate_segments)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not change public signatures of `build_preview`, `PreviewDocument`, or `PreviewLine`.
  - Do not edit `deny.toml` or introduce any crate not already present in `Cargo.lock` (`unicode-segmentation = "1"` resolves to existing `1.13.3`).

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Markdown preview hard-wrapping of long unbreakable tokens and table-cell truncation measure whole extended Unicode grapheme clusters consistently with `UnicodeWidthStr::width`, keeping table borders aligned and never splitting VS16 emoji, regional indicator flags, or NFD combining sequences across lines or at truncation boundaries.

Contract & Behavior:
  1. `crates/scriptui-core/Cargo.toml` and `Cargo.lock`:
     - Add `unicode-segmentation = "1"` to `[dependencies]` of `scriptui-core` (resolving against the `unicode-segmentation 1.13.3` entry already in `Cargo.lock` with `cargo deny check licenses bans sources` passing).
  2. `crates/scriptui-core/src/preview.rs`:
     - Replace `UnicodeWidthChar` usage with `unicode_segmentation::UnicodeSegmentation` and `UnicodeWidthStr::width`, removing the now-unused `UnicodeWidthChar` import.
     - In `wrap_segments` (hard-break branch when `piece_width > max_width`):
       - Iterate extended grapheme clusters via `piece.graphemes(true)` and measure each cluster with `UnicodeWidthStr::width(grapheme)`.
       - Flush the accumulated `chunk` to `lines` whenever `chunk_w > 0 && chunk_w.saturating_add(grapheme_w) > max_width`, then append `grapheme` to `chunk` and add `grapheme_w` to `chunk_w`.
       - Never split a multi-scalar grapheme cluster; if a single grapheme is wider than `max_width` (e.g., width 2 when `max_width == 1`), emit that grapheme intact on its own line rather than splitting or looping.
     - In `truncate_segments`:
       - Preserve `remaining == 0` early break so `max_width == 0` returns an empty `Vec` even for leading zero-width graphemes (e.g., `"\u{0301}a"`).
       - When `seg_w > remaining`, iterate `seg.text.graphemes(true)` with `UnicodeWidthStr::width(grapheme)`, stopping before appending any grapheme where `used.saturating_add(grapheme_w) > remaining`.
       - Returned segments always satisfy `segments_char_width(&out) <= max_width` with zero split grapheme clusters.

Must still work:
  - `wide_table_shrinks_and_measures_display_width`, `preview_plain_paragraph_reflows_soft_breaks_and_honors_explicit_hard_breaks`, `setext_multiline_heading_underline_has_monotonic_source_lines`, and all existing `scriptui-core` / `scriptui-tui` preview tests.
  - `cargo deny check licenses bans sources` exits 0 with no new policy violations.

Drops: none

Tests:
  - `preview::tests::preview_wraps_and_truncates_grapheme_clusters_without_splitting` (`crates/scriptui-core/src/preview.rs`):
    1. Direct `wrap_segments`:
       - Single segment `"\u{2764}\u{FE0F}".repeat(12)` at `max_width = 10` -> 3 lines (widths 10, 10, 4); every line has `UnicodeWidthStr::width <= 10`, joining all lines equals the original string, and no line contains an unpaired `'\u{2764}'` or `'\u{FE0F}'`.
       - Single segment `"\u{1F1FA}\u{1F1F8}".repeat(6)` at odd `max_width = 5` -> 3 lines of 2 intact flags each (width 4 each); no line contains an unpaired `'\u{1F1FA}'` or `'\u{1F1F8}'`.
       - Single segment `"\u{1F1FA}\u{1F1F8}a"` at `max_width = 1` -> 2 lines (`"\u{1F1FA}\u{1F1F8}"`, `"a"`), keeping the wide grapheme intact.
    2. Direct `truncate_segments`:
       - `"\u{2764}\u{FE0F}".repeat(10)` at `max_width = 5` -> `"\u{2764}\u{FE0F}\u{2764}\u{FE0F}"` (`segments_char_width == 4 <= 5`).
       - `"\u{1F1FA}\u{1F1F8}".repeat(6)` at odd `max_width = 5` -> `"\u{1F1FA}\u{1F1F8}\u{1F1FA}\u{1F1F8}"` (`segments_char_width == 4 <= 5`, no split flag).
       - `"\u{0301}a"` at `max_width = 0` -> empty `Vec`.
    3. End-to-end `build_preview` at `width = 24` on Markdown containing an unbreakable paragraph of `"\u{2764}\u{FE0F}".repeat(12)` + `"\u{1F1FA}\u{1F1F8}".repeat(8)` and a 2-column GFM table with 2 data rows putting `"\u{2764}\u{FE0F}".repeat(10)` and `"\u{1F1FA}\u{1F1F8}".repeat(8)` in both column positions -> every line in `doc.plain_lines()` has `UnicodeWidthStr::width <= 24`, every table border/row line (`┌`, `├`, `└`, `│`) has identical display width equal to the top border, and zero lines contain split VS16 hearts or unpaired regional indicators.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo deny check licenses bans sources && grep -qE '^unicode-segmentation\s*=' crates/scriptui-core/Cargo.toml && grep -qE 'fn preview_wraps_and_truncates_grapheme_clusters_without_splitting' crates/scriptui-core/src/preview.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 26C: Size Spell Popup & Confirm Modal by Unicode Display Width (`BUG-0061`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 26C: Compute `desired_width` in `render_spell_quick_fix` and `render_confirm_modal` (`crates/scriptui-tui/src/modals.rs`) from Unicode display width (`Span::width`) via a shared helper so wide CJK/emoji words, titles, and suggestions are never clipped by undersized modal boxes (Advances: BUG-0061).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/modals.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/src/modals.rs:14-106 (centered_rect, render_spell_quick_fix)
  - crates/scriptui-tui/src/modals.rs:157-201 (render_confirm_modal)
  - crates/scriptui-tui/src/modals.rs:564-635 (spell_popup_confirm_modal_and_save_as_prompt_roundtrip)
  - crates/scriptui-tui/src/modals.rs:718-755 (SpellQuickFixState test construction pattern)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not change the public signatures of `centered_rect`, `render_spell_quick_fix`, `handle_spell_quick_fix_key`, `render_confirm_modal`, `handle_confirm_modal_key`, `render_file_prompt`, or `handle_file_prompt_key`.
  - Do not change modal title, body, or action wording.
  - Do not add new crate dependencies.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Both `render_spell_quick_fix` and `render_confirm_modal` calculate their modal width from rendered Unicode display columns rather than scalar `.chars().count()`, fitting wide CJK/emoji words and suggestions cleanly inside the modal borders while still clamping safely at narrow terminal sizes.

Contract & Behavior:
  1. `crates/scriptui-tui/src/modals.rs`:
     - Introduce a private helper `fn modal_desired_width(title: &str, lines: &[&str], min_width: u16) -> u16` (or generic `impl IntoIterator<Item = impl AsRef<str>>`) that computes the maximum `Span::raw(...).width()` across `title` and every line in `lines`, converts with `u16::try_from(...).unwrap_or(u16::MAX)`, adds `4` via `.saturating_add(4)`, and clamps with `.max(min_width)`.
     - Update `render_spell_quick_fix` to compute `desired_width` via `modal_desired_width(&title, ..., 40)` instead of `.chars().count()`.
     - Update `render_confirm_modal` to compute `desired_width` via `modal_desired_width(title, &[body], 0)` instead of `.chars().count()`.
     - Preserve `centered_rect(area, desired_width, desired_height)` clamping so narrow and zero-sized terminal areas render safely without panic.

Must still work:
  - `spell_popup_confirm_modal_and_save_as_prompt_roundtrip`, `modals_sanitize_control_chars_in_spell_and_file_prompts`, and all existing `modals.rs` and `tui_integration.rs` tests.
  - Confirm modal rendered widths for ASCII/em-dash copy remain `50` (`ConfirmQuit`) and `51` (`ConfirmCloseBuffer`).

Drops: none

Tests:
  - `modals::tests::spell_popup_and_confirm_modal_size_by_unicode_display_width` (`crates/scriptui-tui/src/modals.rs`):
    1. Direct `modal_desired_width` checks:
       - Wide CJK line (`"日".repeat(25)`, 50 display cols) with `title = " Spellcheck: test "` and `min_width = 40` -> `54`.
       - Wide emoji title (`format!("{} ", " 🔥".repeat(12))`, 37 display cols) with `lines = &["ok"]` and `min_width = 0` -> `41`.
       - NFD combining-mark line (`"e\u{0301}".repeat(30)`, 30 display cols, 60 chars) with `title = " T "` and `min_width = 0` -> `34`.
    2. Real `render_spell_quick_fix` render via `TestBackend` (`80x16`) with `OverlayMode::SpellQuickFix`, misspelled word `"日本語テスト漢字単語文字列"` (13 CJK chars = 26 cols), and suggestion `"提案候補".repeat(7)` (28 CJK chars = 56 cols):
       - Inspect the top border row containing `'┌'` and `'┐'`: rendered modal width equals `60` (`56 + 4`).
       - Verify inside the modal inner rows (`x` strictly between `'│'` borders) that both the full wide suggestion (`"提案候補".repeat(7)`) and `"Add '日本語テスト漢字単語文字列' to Personal Dictionary"` appear complete without clipping into the right border `'│'`.
    3. Real `render_confirm_modal` render via `TestBackend` (`70x16`) for `OverlayMode::ConfirmQuit` (box width `50`, full quit prompt inside borders) and `OverlayMode::ConfirmCloseBuffer` (box width `51`, full close prompt inside borders).
    4. Narrow and zero-sized renders (`(0, 0)`, `(1, 1)`, `(3, 3)`, `(12, 5)`) for both `render_spell_quick_fix` (with the wide CJK word/suggestion) and `render_confirm_modal` complete without panic, and at `(12, 5)` borders (`┌`, `┐`, `└`, `┘`) appear at the clamped modal corners.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn modal_desired_width' crates/scriptui-tui/src/modals.rs && grep -qE 'fn spell_popup_and_confirm_modal_size_by_unicode_display_width' crates/scriptui-tui/src/modals.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 27 Step Blocks

### STEP 27A: Grapheme-Cluster Width, Wrapping & Cell Mapping in Editor Layout (`BUG-0062`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 27A: Upgrade `scriptui-core::layout` soft-wrapping, line width measurement, and logical/display cell mapping to extended Unicode grapheme clusters (`unicode-segmentation` + `UnicodeWidthStr`) while preserving `char`-indexed `Position` and `VisualLine` boundaries (Advances: BUG-0062).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/layout.rs
  - crates/scriptui-core/src/lib.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/layout.rs:1-275 (VisualLine, WrappedLayout, char_display_width, line_display_width, logical_col_to_display_col, display_col_to_logical_col, compute_wrapped_layout)
  - crates/scriptui-core/src/lib.rs:35-38 (layout re-exports)
  - crates/scriptui-core/Cargo.toml:22-23 (unicode-segmentation and unicode-width dependencies)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not remove or change the signature of `char_display_width`, `compute_indent_guides`, `compute_wrapped_layout`, `display_col_to_logical_col`, `line_display_width`, `logical_col_to_display_col`, `VisualLine`, or `WrappedLayout`.
  - Do not modify `Cargo.toml` or `Cargo.lock`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Editor line display-width calculation, soft-wrap boundary selection, and bidirectional `Position` <-> display-cell mapping operate on whole extended Unicode grapheme clusters so VS16 emoji, regional indicator flags, ZWJ sequences, and combining-mark clusters have accurate terminal cell widths and never split across wrapped `VisualLine`s or mid-cluster mouse clicks.

Contract & Behavior:
  1. `crates/scriptui-core/src/layout.rs` and `crates/scriptui-core/src/lib.rs`:
     - Retain `pub fn char_display_width(ch: char, col_cells: usize, tab_width: usize) -> usize` unchanged for callers expecting single-`char` width.
     - Add `pub fn grapheme_display_width(grapheme: &str, col_cells: usize, tab_width: usize) -> usize` and re-export it from `crates/scriptui-core/src/lib.rs`:
       - When `grapheme == "\t"`, return `step - (col_cells % step)` where `step = tab_width.max(1)`.
       - When `grapheme.is_empty()` or `grapheme.chars().any(char::is_control)`, return `0`.
       - Otherwise return `unicode_width::UnicodeWidthStr::width(grapheme)`.
     - Add `pub fn line_graphemes(line: &str) -> impl Iterator<Item = (usize, usize, &str)> + '_` and re-export it from `crates/scriptui-core/src/lib.rs`:
       - Iterate extended grapheme clusters via `unicode_segmentation::UnicodeSegmentation::graphemes(line, true)`, yielding `(char_start, char_end, grapheme)` in scalar `char` coordinates (`0..=line.chars().count()`).
     - Update `line_display_width(line: &str, tab_width: usize) -> usize` to accumulate `grapheme_display_width(g, col, tab_width)` across `line_graphemes(line)`.
     - Update `logical_col_to_display_col(line: &str, char_start: usize, logical_col: usize, tab_width: usize) -> usize`:
       - Return `0` when `logical_col <= char_start`.
       - Slice `line` starting at scalar `char` index `char_start` (clamped to `line.chars().count()`), let `target_rel = logical_col - char_start`, and iterate `(rel_start, rel_end, g)` in `line_graphemes(slice)`:
         - Break when `rel_start >= target_rel`.
         - Break without adding `g`'s width when `target_rel < rel_end` so an interior scalar `char` offset maps to the start display column of its enclosing grapheme cluster.
         - Otherwise advance `col += grapheme_display_width(g, col, tab_width)`.
     - Update `display_col_to_logical_col(line: &str, char_start: usize, char_end: usize, target_cell_col: usize, tab_width: usize) -> usize`:
       - Return `char_end` when `char_end <= char_start`.
       - Slice `line` over scalar `char` range `char_start..char_end` (clamped to `line.chars().count()`) and iterate `(rel_start, _rel_end, g)` in `line_graphemes(slice)`:
         - Let `w = grapheme_display_width(g, cell_col, tab_width)`.
         - When `target_cell_col < cell_col + w`, return `char_start + rel_start` (never an interior `char` offset inside a multi-`char` grapheme).
         - Advance `cell_col += w`, returning `char_end` if `target_cell_col >= cell_col`.
     - Update `compute_wrapped_layout(buf: &DocumentBuffer, viewport_width: usize, soft_wrap: bool, tab_width: usize) -> WrappedLayout`:
       - Collect extended graphemes `graphemes: Vec<(usize, usize, &str)> = line_graphemes(&line).collect()` with `total_chars = graphemes.last().map_or(0, |&(_, end, _)| end)`.
       - When `!soft_wrap || line_display_width(&line, tab_width) <= width`, emit a single `VisualLine` covering `0..total_chars`.
       - Otherwise wrap across grapheme indices `start_g..graphemes.len()`:
         - Advance `g_idx` while `cell_width + grapheme_display_width(g, cell_width, tab_width) <= width`; when the first grapheme at `g_idx == start_g` exceeds `width`, include that whole grapheme (`g_idx += 1`) before breaking so wide graphemes at `viewport_width == 1` stay intact and progress terminates.
         - Prefer breaking after the last plain ASCII space or tab grapheme (`g == " " || g == "\t"`) in `start_g..max_end_g` (`ws_g + 1`) when `max_end_g < graphemes.len()`, so whitespace + combining-mark clusters (e.g., `" \u{0301}"`) are not treated as plain breakable whitespace and are never split; otherwise hard-break at `max_end_g`.
         - Emit `VisualLine` with `char_start = graphemes[start_g].0` and `char_end = graphemes[end_g - 1].1`.

Must still work:
  - `soft_wrap_breaks_on_word_boundaries_and_hard_breaks_long_words`, `no_wrap_mode_preserves_one_visual_line_per_logical_line`, `logical_visual_roundtrip_and_indent_guides`, `soft_wrap_accounts_for_cjk_wide_chars_and_tab_stops`, `display_cell_mapping_handles_tabs_and_cjk_wide_chars`, and `soft_wrap_layout_spell_quick_fix_and_preview_sync`.
  - All existing `scriptui-core` and `scriptui-tui` tests.

Drops: none

Tests:
  - `layout::tests::grapheme_layout_wraps_and_maps_vs16_flags_zwj_and_combining_marks` (`crates/scriptui-core/src/layout.rs`):
    1. `grapheme_display_width` and `line_display_width`:
       - `grapheme_display_width("\u{2764}\u{FE0F}", 0, 4) == 2`, `grapheme_display_width("\u{1F1FA}\u{1F1F8}", 0, 4) == 2`, `grapheme_display_width("e\u{0301}", 0, 4) == 1`, `grapheme_display_width("\u{0301}", 0, 4) == 0`, `grapheme_display_width("\t", 1, 4) == 3`, `grapheme_display_width("\u{0007}", 0, 4) == 0`.
       - `line_display_width("\u{2764}\u{FE0F}\u{1F1FA}\u{1F1F8}e\u{0301}", 4) == 5`.
    2. Soft-wrap on VS16 hearts (`"\u{2764}\u{FE0F}".repeat(4)`, 8 chars, 8 display cols) at `viewport_width = 5` -> 2 `VisualLine`s with `(char_start, char_end)` equal to `(0, 4)` and `(4, 8)`.
    3. Multi-scalar grapheme preservation at odd widths and `viewport_width = 1`:
       - `"\u{1F1FA}\u{1F1F8}".repeat(3)` at `viewport_width = 5` -> 2 `VisualLine`s `(0, 4)` and `(4, 6)`.
       - `"\u{1F1FA}\u{1F1F8}\u{1F469}\u{200D}\u{1F4BB}a"` (flag `0..2`, ZWJ technologist `2..5`, `'a'` `5..6`) at `viewport_width = 1` -> 3 `VisualLine`s `(0, 2)`, `(2, 5)`, `(5, 6)`.
       - `"alpha \u{0301}beta"` (`" \u{0301}"` at `5..7`) at `viewport_width = 7` -> no `VisualLine` boundary lands at `col == 6`.
    4. Bidirectional cell mapping on `"\u{2764}\u{FE0F}\u{1F1FA}\u{1F1F8}e\u{0301}x"` at `viewport_width = 20`:
       - `logical_to_visual_cells` maps `col 0` and `col 1` -> `(0, 0)`, `col 2` and `col 3` -> `(0, 2)`, `col 4` and `col 5` -> `(0, 4)`, `col 6` -> `(0, 5)`, `col 7` -> `(0, 6)`.
       - `visual_cells_to_logical` maps cells `0, 1 -> col 0`, cells `2, 3 -> col 2`, cell `4 -> col 4`, cell `5 -> col 6`, cell `99 -> col 7`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn grapheme_display_width\(' crates/scriptui-core/src/layout.rs && grep -qE 'pub fn line_graphemes\(' crates/scriptui-core/src/layout.rs && grep -qE 'grapheme_display_width' crates/scriptui-core/src/lib.rs && grep -qE 'line_graphemes' crates/scriptui-core/src/lib.rs && grep -qE 'fn grapheme_layout_wraps_and_maps_vs16_flags_zwj_and_combining_marks' crates/scriptui-core/src/layout.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 27B: Render Grapheme Clusters & Wide Grapheme Cursors in Editor Viewport (`BUG-0062`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 27B: Upgrade `render_editor_viewport` in `crates/scriptui-tui/src/viewport.rs` to render extended Unicode grapheme clusters and size multi-cell grapheme cursors via `line_graphemes` and `grapheme_display_width` so VS16 emoji, flags, ZWJ clusters, and combining marks align with Ratatui cells and edge clipping (Advances: BUG-0062).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/viewport.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/layout.rs:140-220 (grapheme_display_width, line_graphemes)
  - crates/scriptui-tui/src/viewport.rs:1-25 (imports, ViewportMetrics)
  - crates/scriptui-tui/src/viewport.rs:290-445 (line rendering and cursor overlay in render_editor_viewport)
  - crates/scriptui-tui/src/viewport.rs:572-736 (existing CJK, tab, combining mark, and narrow straddle tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not change the public signatures of `ViewportMetrics`, `compute_gutter_width`, `ensure_cursor_visible`, or `render_editor_viewport`.
  - Do not modify `Cargo.toml` or `Cargo.lock`.

[PRE_GATE]
grep -qE 'pub fn grapheme_display_width\(' crates/scriptui-core/src/layout.rs && grep -qE 'pub fn line_graphemes\(' crates/scriptui-core/src/layout.rs

[MUTATION_SPEC]
Goal: The editor viewport renders each extended Unicode grapheme cluster as one intact Ratatui cell symbol with matching continuation-cell clearing, left/right horizontal-scroll straddle blanking, and full-width cursor highlighting across VS16 emoji, regional indicator flags, ZWJ sequences, tabs, and combining marks.

Contract & Behavior:
  1. `crates/scriptui-tui/src/viewport.rs`:
     - Import `grapheme_display_width` and `line_graphemes` from `scriptui_core` instead of `char_display_width`.
     - In `render_editor_viewport` per-row text rendering:
       - Build per-`char` `Style`s (`Vec<Style>`, length `line_char_len`) from `highlight_editor_line` `segments` (applying `.bg(bg_color)` when `seg.bg.is_none()`).
       - Slice `line_text` over scalar `char` range `slice_start..slice_end` (`vl.char_start.min(line_char_len)..vl.char_end.min(line_char_len)`) and iterate `(rel_char_start, _rel_char_end, grapheme)` in `line_graphemes(visual_text_slice)`, using `style = char_styles.get(slice_start + rel_char_start).copied().unwrap_or(base_style)` and `w = grapheme_display_width(grapheme, display_col, tab_width)`:
         - Zero-width cluster (`w == 0`): if `!grapheme.chars().any(char::is_control)`, append `grapheme` to `last_cell` when `Some(pos)`; `continue`.
         - Past right edge (`display_col >= right_edge`): `break`.
         - Tab (`grapheme == "\t"`): preserve `0..w` cell expansion and `vl.wrap_index == 0` `'│'` indent guides, updating `last_cell`.
         - Fully visible grapheme (`display_col >= h_scroll && display_col.saturating_add(w) <= right_edge`):
           - Preserve `'│'` indent guide rendering when `grapheme == " " && vl.wrap_index == 0 && vl.indent_guides.contains(&display_col)`.
           - Otherwise set the leading cell symbol to `grapheme` with `style` and set continuation cells `1..w` to `""` with `style`, updating `last_cell`.
         - Right-edge straddle (`w >= 2 && display_col >= h_scroll && display_col < right_edge && display_col.saturating_add(w) > right_edge`): fill visible cells `display_col..right_edge` with `" "` and `style`, setting `last_cell = None`.
         - Left-edge straddle (`w >= 2 && display_col < h_scroll && display_col.saturating_add(w) > h_scroll`): fill visible cells `h_scroll..display_col.saturating_add(w).min(right_edge)` with `" "` and `style`, setting `last_cell = None`.
         - Otherwise set `last_cell = None`, then advance `display_col += w`.
     - In `render_editor_viewport` cursor overlay rendering:
       - Resolve the grapheme in `line_graphemes(&line)` containing `head_pos.col` (`g_start <= head_pos.col && head_pos.col < g_end`) and compute `cursor_w` as `1` when `g != "\t" && g.chars().any(char::is_control)`, else `grapheme_display_width(g, vis_col, tab_width).max(1)` (defaulting to `1` at end-of-line).

Must still work:
  - `viewport_renders_gutter_gfm_heading_and_indent_guides`, `viewport_renders_multi_cursor_and_clamps_scroll`, `viewport_preserves_manual_scroll_when_follow_cursor_is_false`, `viewport_expands_tabs_and_aligns_cjk_wide_chars_and_cursor`, and `viewport_attaches_combining_marks_and_styles_wide_char_cursor_cells`.
  - All existing `mouse.rs` and `tui_integration.rs` tests.

Drops: none

Tests:
  - `viewport::tests::viewport_renders_and_wraps_vs16_emoji_flags_and_zwj_graphemes` (`crates/scriptui-tui/src/viewport.rs`):
    1. Full-fit rendering & 2-cell cursor styling (`line_numbers = false`, `soft_wrap = true`) in `TestBackend::new(12, 3)` on `"\u{2764}\u{FE0F}\u{1F1FA}\u{1F1F8}a"`:
       - `buf[(0, 0)].symbol() == "\u{2764}\u{FE0F}"`, `buf[(2, 0)].symbol() == "\u{1F1FA}\u{1F1F8}"`, `buf[(4, 0)].symbol() == "a"`.
       - Cursor at `col 0` styles `(0, 0)` and `(1, 0)` with `cursor_bg` (and not `(2, 0)`); cursor at `col 2` styles `(2, 0)` and `(3, 0)` with `cursor_bg` (and not `(0, 0)` or `(4, 0)`); cursor at `col 4` styles `(4, 0)` with `cursor_bg`.
    2. Intact ZWJ cluster symbol & subsequent cell alignment (`line_numbers = false`) in `TestBackend::new(12, 2)` on `"\u{1F469}\u{200D}\u{1F4BB}Z"` with cursor at `col 3` (`'Z'`):
       - `buf[(0, 0)].symbol() == "\u{1F469}\u{200D}\u{1F4BB}"`, and at `z_x = grapheme_display_width("\u{1F469}\u{200D}\u{1F4BB}", 0, 4) as u16`, `buf[(z_x, 0)].symbol() == "Z"` with `bg == cursor_bg`.
    3. Soft-wrap at narrow `TestBackend::new(5, 4)` (`line_numbers = false`, `soft_wrap = true`) on `"\u{2764}\u{FE0F}\u{1F1FA}\u{1F1F8}\u{2764}\u{FE0F}x"`:
       - Row 0 has `buf[(0, 0)].symbol() == "\u{2764}\u{FE0F}"`, `buf[(2, 0)].symbol() == "\u{1F1FA}\u{1F1F8}"`, `buf[(4, 0)].symbol() == " "`.
       - Row 1 has `buf[(0, 1)].symbol() == "\u{2764}\u{FE0F}"`, `buf[(2, 1)].symbol() == "x"`.
       - Zero cells in the buffer equal split fragments `"\u{2764}"`, `"\u{FE0F}"`, `"\u{1F1FA}"`, or `"\u{1F1F8}"`.
    4. Left- and right-edge horizontal-scroll straddle in `soft_wrap = false`, `line_numbers = false` mode at `TestBackend::new(3, 2)` on `"\u{1F1FA}\u{1F1F8}\u{2764}\u{FE0F}"` (`follow_cursor = false`):
       - At `scroll_col = 0`: `buf[(0, 0)].symbol() == "\u{1F1FA}\u{1F1F8}"` and `buf[(2, 0)].symbol() == " "` (right-edge straddle blanked).
       - At `scroll_col = 1`: `buf[(0, 0)].symbol() == " "` (left-edge straddle blanked) and `buf[(1, 0)].symbol() == "\u{2764}\u{FE0F}"`.
       - `TestBackend::new(1, 1)` and `Rect::new(0, 0, 0, 0)` renders complete without panic.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'grapheme_display_width' crates/scriptui-tui/src/viewport.rs && grep -qE 'line_graphemes' crates/scriptui-tui/src/viewport.rs && grep -qE 'fn viewport_renders_and_wraps_vs16_emoji_flags_and_zwj_graphemes' crates/scriptui-tui/src/viewport.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 27C: Preserve Whitespace + Combining-Mark Grapheme Clusters in Preview Word Splitting (`BUG-0063`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 27C: Partition `split_word_pieces` in `crates/scriptui-core/src/preview.rs` on extended Unicode grapheme cluster boundaries so whitespace + combining-mark clusters (`" \u{0301}"`) stay intact and never leave orphaned leading combining marks when wrapping Markdown text (Advances: BUG-0063).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/preview.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/preview.rs:1109-1208 (wrap_segments, split_word_pieces, trim_trailing_whitespace)
  - crates/scriptui-core/src/preview.rs:1570-1688 (preview_wraps_and_truncates_grapheme_clusters_without_splitting)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not change public signatures of `build_preview`, `PreviewDocument`, or `PreviewLine`.
  - Do not modify `Cargo.toml` or `Cargo.lock`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Markdown preview paragraph word splitting keeps extended Unicode grapheme clusters consisting of a whitespace character plus combining mark(s) (such as `" \u{0301}"`) together as non-whitespace grapheme units so `wrap_segments` never strips the base space and leaves an orphaned combining mark at line start.

Contract & Behavior:
  1. `crates/scriptui-core/src/preview.rs` (`split_word_pieces`):
     - Iterate extended grapheme clusters with byte offsets via `text.grapheme_indices(true)` (`unicode_segmentation::UnicodeSegmentation`) instead of `text.char_indices()`.
     - Classify each grapheme cluster `g` as collapsible whitespace iff `g.chars().all(char::is_whitespace)`.
     - Coalesce consecutive grapheme clusters sharing the same `in_ws` boolean into contiguous `&text[start..idx]` slices, returning empty `Vec` on empty `text`.
     - Because `" \u{0301}"` contains non-whitespace `'\u{0301}'`, `g.chars().all(char::is_whitespace)` evaluates to `false`: plain spaces before or after `" \u{0301}"` split cleanly into separate whitespace pieces, while `" \u{0301}"` remains attached to its base space and is not dropped when `current_width == 0` in `wrap_segments`.

Must still work:
  - `preview_wraps_and_truncates_grapheme_clusters_without_splitting`, `preview_plain_paragraph_reflows_soft_breaks_and_honors_explicit_hard_breaks`, `preview_soft_break_in_blockquote_and_bullet_renders_on_new_lines`, `wide_table_shrinks_and_measures_display_width`, and all existing `scriptui-core` / `scriptui-tui` tests.

Drops: none

Tests:
  - `preview::tests::preview_keeps_whitespace_combining_mark_graphemes_intact` (`crates/scriptui-core/src/preview.rs`):
    1. Direct `split_word_pieces`:
       - `split_word_pieces(" \u{0301}word") == vec![" \u{0301}word"]`.
       - `split_word_pieces("alpha  \u{0301} beta") == vec!["alpha", " ", " \u{0301}", " ", "beta"]`.
       - `split_word_pieces("alpha  \t beta") == vec!["alpha", "  \t ", "beta"]` and `split_word_pieces("").is_empty()`.
    2. Direct `wrap_segments`:
       - Single segment `" \u{0301}word"` at `max_width = 10` -> `vec![" \u{0301}word"]` (base space preserved; line does not start with `'\u{0301}'`).
       - Single segment `"alpha  \u{0301}beta"` at `max_width = 6` -> `vec!["alpha", " \u{0301}beta"]`.
       - Single segment `" \u{0301}"` at `max_width = 1` -> `vec![" \u{0301}"]`.
    3. End-to-end `build_preview`:
       - `build_preview("**alpha** \u{0301}beta\n", &theme, 5).plain_lines() == vec!["alpha", " \u{0301}beta"]`.
       - `build_preview("alpha  \u{0301}beta\n", &theme, 6).plain_lines() == vec!["alpha", " \u{0301}beta"]`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'grapheme_indices\(true\)' crates/scriptui-core/src/preview.rs && grep -qE 'fn preview_keeps_whitespace_combining_mark_graphemes_intact' crates/scriptui-core/src/preview.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 27D: Positive Content Assertions in Narrow Status-Bar Right-Truncation Test (`TASK-0124`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 27D: Strengthen `status_bar_measures_and_truncates_wide_and_grapheme_text` subtest #4 in `crates/scriptui-tui/src/chrome.rs` with positive rendered-cell assertions across widths `38`, `40`, `41`, and `0..=3` so an empty right-truncation branch cannot pass (Advances: TASK-0124).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/chrome.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/src/chrome.rs:358-412 (render_status_bar right_width > total_width branch)
  - crates/scriptui-tui/src/chrome.rs:839-940 (status_bar_measures_and_truncates_wide_and_grapheme_text)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not weaken or remove any existing assertions in `chrome.rs`.
  - Do not change production `render_tab_bar` or `render_status_bar` behavior.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Subtest #4 of `status_bar_measures_and_truncates_wide_and_grapheme_text` positively verifies the exact truncated telemetry prefix and intact emoji/flag grapheme cells rendered by the `right_width > total_width` branch across narrow and ultra-narrow widths, ensuring an empty or blank status bar fails the test.

Contract & Behavior:
  1. `crates/scriptui-tui/src/chrome.rs` (`chrome::tests::status_bar_measures_and_truncates_wide_and_grapheme_text`, subtest #4):
     - Keep `narrow_state` configured with `theme.name = "\u{1F1FA}\u{1F1F8}\u{2764}\u{FE0F}テーマ".to_string()` (`right_text` prefix `"Ln 1, Col 1 │ WRAP │ SPC 4 │ en_US │ "` = 37 cols, flag = 2 cols at `37..39`, VS16 heart = 2 cols at `39..41`, total `right_width == 48`) and retain the negative split-grapheme checks (`"\u{1F1FA}"`, `"\u{1F1F8}"`, `"\u{2764}"`, `"\u{FE0F}"`) across narrow renders.
     - Add positive cell assertions for:
       - `Rect::new(0, 0, 38, 1)` (truncation boundary inside the 2-column flag): cells `0..37` concatenate to `"Ln 1, Col 1 │ WRAP │ SPC 4 │ en_US │ "` and cell `37` equals `" "`.
       - `Rect::new(0, 0, 40, 1)` (flag fits in `37..39`, truncation boundary inside the 2-column VS16 heart): cells `0..37` concatenate to `"Ln 1, Col 1 │ WRAP │ SPC 4 │ en_US │ "`, cell `37` equals `"\u{1F1FA}\u{1F1F8}"`, and cell `39` equals `" "`.
       - `Rect::new(0, 0, 41, 1)` (both flag and VS16 heart fit): cells `0..37` concatenate to `"Ln 1, Col 1 │ WRAP │ SPC 4 │ en_US │ "`, cell `37` equals `"\u{1F1FA}\u{1F1F8}"`, and cell `39` equals `"\u{2764}\u{FE0F}"`.
       - Ultra-narrow widths `0, 1, 2, 3`: width `0` returns empty `Vec`, width `1` renders `vec!["L"]`, width `2` concatenates to `"Ln"`, and width `3` concatenates to `"Ln "`.

Must still work:
  - Subtests #1–#3 of `status_bar_measures_and_truncates_wide_and_grapheme_text` and all other `chrome.rs` tests.

Drops: none

Tests:
  - `chrome::tests::status_bar_measures_and_truncates_wide_and_grapheme_text` (`crates/scriptui-tui/src/chrome.rs`): subtest #4 verifies both positive rendered content and absence of split grapheme fragments at widths `38`, `40`, `41`, and `0..=3`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn status_bar_measures_and_truncates_wide_and_grapheme_text' crates/scriptui-tui/src/chrome.rs && grep -qE 'Rect::new\(0, 0, 41, 1\)' crates/scriptui-tui/src/chrome.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 27E: Re-Stamp `CHANGELOG.md` `[0.1.0]` Date to `2026-12-02` & Record Grapheme Alignment

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 27E: Re-stamp `CHANGELOG.md` `[0.1.0]` release date to `2026-12-02` and update the `0.1.0` `### Added` summary to reflect extended Unicode grapheme-cluster display-width handling across editor layout/viewport, chrome, preview, and modals.

[SCOPE_LOCK]
ALLOWED_FILES:
  - CHANGELOG.md
READ_ONLY_REFS:
  - CHANGELOG.md:1-26 (Keep a Changelog structure, [Unreleased], [0.1.0], and footer links)
  - README.md:1-220 (user-facing documented features)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not remove `## [Unreleased]`, `[Unreleased]` / `[0.1.0]` comparison links, or any documented feature bullet in `CHANGELOG.md`.
  - Do not claim any feature not documented in `README.md` or implemented in the workspace.

[PRE_GATE]
grep -qE '^## \[0\.1\.0\] - ' CHANGELOG.md

[MUTATION_SPEC]
Goal: `CHANGELOG.md` carries the `2026-12-02` release date on `## [0.1.0]` and accurately summarizes `v0.1.0`'s extended Unicode grapheme-cluster display-width wrapping, truncation, and sizing across the editor, chrome, preview, and overlays.

Contract & Behavior:
  1. `CHANGELOG.md`:
     - Update line `## [0.1.0] - 2026-12-01` to exact heading `## [0.1.0] - 2026-12-02`.
     - Under `### Added` in `[0.1.0]`, refine the existing bullets so extended Unicode grapheme-cluster display-width handling is explicitly noted across:
       - editor soft word wrapping, cell mapping, and viewport rendering,
       - tab bar and status bar truncation/padding,
       - live GFM preview wrapping and table truncation, and
       - inline overlays plus spellcheck/confirm modal sizing.
     - Keep `# Changelog`, `## [Unreleased]`, `### Added`, all remaining `[0.1.0]` feature bullets, and the `[Unreleased]` / `[0.1.0]` link reference definitions intact.

Must still work:
  - Keep a Changelog 1.1.0 and Semantic Versioning 2.0.0 structure (`# Changelog`, `## [Unreleased]`, `## [0.1.0] - 2026-12-02`, `### Added`, footer comparison links).
  - Workspace base gate passes cleanly.

Drops: none

Tests:
  - Docs-only step; `POST_GATE` verifies exact headings, `2026-12-02` release date, grapheme-cluster wording, and comparison links alongside the workspace base gate.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qx '# Changelog' CHANGELOG.md && grep -qx '## \[Unreleased\]' CHANGELOG.md && grep -qx '## \[0.1.0\] - 2026-12-02' CHANGELOG.md && grep -qx '### Added' CHANGELOG.md && grep -qE 'grapheme-cluster' CHANGELOG.md && grep -qE '^\[0\.1\.0\]: https://github\.com/TheInfoMoose/Scriptui/releases/tag/v0\.1\.0$' CHANGELOG.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 28 Step Blocks

### STEP 28A: Preserve Whitespace + Combining-Mark Grapheme Clusters in Preview Word Splitting (`BUG-0063`, `TASK-0130`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 28A: Partition `split_word_pieces` in `crates/scriptui-core/src/preview.rs` on extended Unicode grapheme cluster boundaries so whitespace + combining-mark clusters (`" \u{0301}"`) stay intact and verify end-to-end `build_preview` wrapping at `width = 20` (Advances: BUG-0063, TASK-0127, TASK-0130).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/preview.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/preview.rs:55-79 (build_preview effective_width = width.max(20))
  - crates/scriptui-core/src/preview.rs:1109-1208 (wrap_segments, split_word_pieces, trim_trailing_whitespace)
  - crates/scriptui-core/src/preview.rs:1568-1688 (preview_wraps_and_truncates_grapheme_clusters_without_splitting)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not change `build_preview`'s `width.max(20)` clamp or public signatures of `build_preview`, `PreviewDocument`, or `PreviewLine`.
  - Do not modify `Cargo.toml` or `Cargo.lock`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Markdown preview paragraph word splitting keeps extended Unicode grapheme clusters consisting of a whitespace character plus combining mark(s) (such as `" \u{0301}"`) together as non-whitespace grapheme units so `wrap_segments` never strips the base space and leaves an orphaned combining mark at line start, verified end-to-end through `build_preview` under its `width.max(20)` floor.

Contract & Behavior:
  1. `crates/scriptui-core/src/preview.rs` (`split_word_pieces`):
     - Iterate extended grapheme clusters with byte offsets via `text.grapheme_indices(true)` (`unicode_segmentation::UnicodeSegmentation`) instead of `text.char_indices()`.
     - Classify each grapheme cluster `g` as collapsible whitespace iff `g.chars().all(char::is_whitespace)`.
     - Coalesce consecutive grapheme clusters sharing the same `in_ws` boolean into contiguous `&text[start..idx]` slices, returning an empty `Vec` on empty `text`.
     - Because `" \u{0301}"` contains non-whitespace `'\u{0301}'`, `g.chars().all(char::is_whitespace)` evaluates to `false`: plain spaces before or after `" \u{0301}"` split cleanly into separate whitespace pieces, while `" \u{0301}"` remains attached to its base space and is not dropped when `current_width == 0` in `wrap_segments`.

Must still work:
  - `build_preview` keeps `let effective_width = width.max(20);` unchanged.
  - `preview_wraps_and_truncates_grapheme_clusters_without_splitting`, `preview_plain_paragraph_reflows_soft_breaks_and_honors_explicit_hard_breaks`, `preview_soft_break_in_blockquote_and_bullet_renders_on_new_lines`, `wide_table_shrinks_and_measures_display_width`, and all existing `scriptui-core` / `scriptui-tui` tests.

Drops: none

Tests:
  - `preview::tests::preview_keeps_whitespace_combining_mark_graphemes_intact` (`crates/scriptui-core/src/preview.rs`):
    1. Direct `split_word_pieces`:
       - `split_word_pieces(" \u{0301}word") == vec![" \u{0301}word"]`.
       - `split_word_pieces("alpha  \u{0301} beta") == vec!["alpha", " ", " \u{0301}", " ", "beta"]`.
       - `split_word_pieces("alpha  \t beta") == vec!["alpha", "  \t ", "beta"]` and `split_word_pieces("").is_empty()`.
    2. Direct `wrap_segments`:
       - Single segment `" \u{0301}word"` at `max_width = 10` -> `vec![" \u{0301}word"]` (base space preserved; line does not start with `'\u{0301}'`).
       - Single segment `"alpha  \u{0301}beta"` at `max_width = 6` -> `vec!["alpha", " \u{0301}beta"]`.
       - Single segment `" \u{0301}"` at `max_width = 1` -> `vec![" \u{0301}"]`.
    3. End-to-end `build_preview` at `width = 20` (respecting `width.max(20)` clamp with an 18-column prefix so wrapping triggers on the 5-column `" \u{0301}beta"` piece):
       - `build_preview("**abcdefghij01234567** \u{0301}beta\n", &theme, 20).plain_lines() == vec!["abcdefghij01234567", " \u{0301}beta"]`.
       - `build_preview("abcdefghij01234567  \u{0301}beta\n", &theme, 20).plain_lines() == vec!["abcdefghij01234567", " \u{0301}beta"]`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'grapheme_indices\(true\)' crates/scriptui-core/src/preview.rs && grep -qE 'fn preview_keeps_whitespace_combining_mark_graphemes_intact' crates/scriptui-core/src/preview.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 28B: Re-Stamp `CHANGELOG.md` `[0.1.0]` Date to `2026-12-03`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 28B: Re-stamp `CHANGELOG.md` `[0.1.0]` release date from `2026-12-02` to `2026-12-03` to match the post-Phase-28 `v0.1.0` release cut.

[SCOPE_LOCK]
ALLOWED_FILES:
  - CHANGELOG.md
READ_ONLY_REFS:
  - CHANGELOG.md:1-26 (Keep a Changelog headings, [0.1.0] entry, and footer links)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not remove or alter `## [Unreleased]`, `### Added`, any existing feature bullet, or the `[Unreleased]` / `[0.1.0]` comparison links.

[PRE_GATE]
grep -qE 'grapheme_indices\(true\)' crates/scriptui-core/src/preview.rs && grep -qE '^## \[0\.1\.0\] - ' CHANGELOG.md

[MUTATION_SPEC]
Goal: `CHANGELOG.md` carries the exact `2026-12-03` release date on `## [0.1.0]` so the changelog matches the `v0.1.0` tag date after STEP 28A lands.

Contract & Behavior:
  1. `CHANGELOG.md`:
     - Update heading `## [0.1.0] - 2026-12-02` to exact line `## [0.1.0] - 2026-12-03`.
     - Preserve all other lines (`# Changelog`, `## [Unreleased]`, `### Added`, all `[0.1.0]` bullets, and footer reference links) unchanged.

Must still work:
  - Keep a Changelog 1.1.0 and Semantic Versioning 2.0.0 structure (`# Changelog`, `## [Unreleased]`, `## [0.1.0] - 2026-12-03`, `### Added`, footer comparison links).
  - Workspace base gate passes cleanly.

Drops: none

Tests:
  - Docs-only step; `POST_GATE` verifies exact headings, `2026-12-03` release date, grapheme-cluster wording, and comparison links alongside the workspace base gate.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qx '# Changelog' CHANGELOG.md && grep -qx '## \[Unreleased\]' CHANGELOG.md && grep -qx '## \[0\.1\.0\] - 2026-12-03' CHANGELOG.md && grep -qx '### Added' CHANGELOG.md && grep -qE 'grapheme-cluster' CHANGELOG.md && grep -qE '^\[0\.1\.0\]: https://github\.com/TheInfoMoose/Scriptui/releases/tag/v0\.1\.0$' CHANGELOG.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 29 Step Blocks

### STEP 29A: Re-Stamp `CHANGELOG.md` `[0.1.0]` Date to `2026-12-04`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 29A: Re-stamp `CHANGELOG.md` `[0.1.0]` release date from `2026-12-03` to `2026-12-04` to match the `v0.1.0` release cut date.

[SCOPE_LOCK]
ALLOWED_FILES:
  - CHANGELOG.md
READ_ONLY_REFS:
  - CHANGELOG.md:1-26 (Keep a Changelog headings, [0.1.0] entry, and footer links)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not remove or alter `## [Unreleased]`, `### Added`, any existing feature bullet, or the `[Unreleased]` / `[0.1.0]` comparison links.

[PRE_GATE]
grep -qx '## \[0\.1\.0\] - 2026-12-03' CHANGELOG.md

[MUTATION_SPEC]
Goal: `CHANGELOG.md` carries the exact `2026-12-04` release date on `## [0.1.0]` so the changelog matches the `v0.1.0` annotated tag date.

Contract & Behavior:
  1. `CHANGELOG.md`:
     - Update heading `## [0.1.0] - 2026-12-03` to exact line `## [0.1.0] - 2026-12-04`.
     - Preserve all other lines (`# Changelog`, `## [Unreleased]`, `### Added`, all `[0.1.0]` bullets, and footer reference links) unchanged.

Must still work:
  - Keep a Changelog 1.1.0 and Semantic Versioning 2.0.0 structure (`# Changelog`, `## [Unreleased]`, `## [0.1.0] - 2026-12-04`, `### Added`, footer comparison links).
  - Workspace base gate passes cleanly.

Drops: none

Tests:
  - Docs-only step; `POST_GATE` verifies exact headings, `2026-12-04` release date, grapheme-cluster wording, and comparison links alongside the workspace base gate.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qx '# Changelog' CHANGELOG.md && grep -qx '## \[Unreleased\]' CHANGELOG.md && grep -qx '## \[0\.1\.0\] - 2026-12-04' CHANGELOG.md && grep -qx '### Added' CHANGELOG.md && grep -qE 'grapheme-cluster' CHANGELOG.md && grep -qE '^\[0\.1\.0\]: https://github\.com/TheInfoMoose/Scriptui/releases/tag/v0\.1\.0$' CHANGELOG.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### [USER] 29B: Push `master`, Tag `v0.1.0`, and Verify GitHub Release Assets

Operator action after `STEP 29A` is committed:
1. Optional pre-tag real-terminal verification (`TASK-0064`): run the 5 checks in `docs/functional-verification-matrix.md` (`## 5. [USER] Real-Terminal Checklist`).
2. Push `master` and verify GitHub Actions `CI` (`.github/workflows/ci.yml`) is green.
3. Create and push the annotated release tag:
   ```bash
   git tag -a v0.1.0 -m "ScripTUI v0.1.0"
   git push origin v0.1.0
   ```
4. Confirm `.github/workflows/release.yml` publishes the `v0.1.0` GitHub Release with both `x86_64-unknown-linux-gnu` and `aarch64-apple-darwin` tarballs and matching `.sha256` checksum files.

---

## Phase 30 Step Blocks

### STEP 30A: Add Literal ZWJ Display-Width Assertions in Core Layout Tests (`TASK-0131`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 30A: Add literal width-2 assertions for ZWJ grapheme cluster `"\u{1F469}\u{200D}\u{1F4BB}"` in `crates/scriptui-core/src/layout.rs` unit tests so any regression to width 4 fails `cargo test` (Advances: TASK-0131).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-core/src/layout.rs
READ_ONLY_REFS:
  - crates/scriptui-core/src/layout.rs:152-186 (grapheme_display_width, line_graphemes, line_display_width)
  - crates/scriptui-core/src/layout.rs:526-642 (grapheme_layout_wraps_and_maps_vs16_flags_zwj_and_combining_marks)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not modify production layout functions or public signatures in `crates/scriptui-core/src/layout.rs` (test-only step).

[PRE_GATE]
grep -qE 'fn grapheme_layout_wraps_and_maps_vs16_flags_zwj_and_combining_marks' crates/scriptui-core/src/layout.rs

[MUTATION_SPEC]
Goal: `scriptui-core` layout unit tests assert literal display width `2` for ZWJ emoji clusters (`"\u{1F469}\u{200D}\u{1F4BB}"`) in width measurement, soft-wrapping, and bidirectional cell mapping so a regression to width `4` fails tests directly.

Contract & Behavior:
  1. `crates/scriptui-core/src/layout.rs` (`mod tests`, Advances `TASK-0131`):
     - In `grapheme_layout_wraps_and_maps_vs16_flags_zwj_and_combining_marks`, add a literal assertion that `grapheme_display_width("\u{1F469}\u{200D}\u{1F4BB}", 0, 4)` equals `2`.
     - Add unit test `zwj_grapheme_has_literal_width_two_in_layout` verifying:
       - `grapheme_display_width("\u{1F469}\u{200D}\u{1F4BB}", 0, 4) == 2` and `line_display_width("\u{1F469}\u{200D}\u{1F4BB}Z", 4) == 3`.
       - `compute_wrapped_layout` on `"\u{1F469}\u{200D}\u{1F4BB}Z"` (`soft_wrap = true`, `tab_width = 4`) produces `1` visual line `(char_start = 0, char_end = 4)` at `viewport_width = 3`, and `2` visual lines `(0, 3)` and `(3, 4)` at `viewport_width = 2`.
       - On that `viewport_width = 3` layout, `logical_to_visual_cells` maps `Position { line: 0, col: 3 }` (`'Z'`) to literal `(0, 2)`, and `visual_cells_to_logical` maps `(0, 0)` and `(0, 1)` to `col == 0` and `(0, 2)` to `col == 3`.
     - Keep all production code in `crates/scriptui-core/src/layout.rs` unchanged.

Must still work:
  - All existing assertions in `grapheme_layout_wraps_and_maps_vs16_flags_zwj_and_combining_marks` and all other `scriptui-core` / `scriptui-tui` tests pass without modification.

Drops: none

Tests:
  - `grapheme_layout_wraps_and_maps_vs16_flags_zwj_and_combining_marks`: adds literal `grapheme_display_width("\u{1F469}\u{200D}\u{1F4BB}", 0, 4) == 2` check -> passes under `unicode-width 0.2.0` and fails on width regression.
  - `zwj_grapheme_has_literal_width_two_in_layout`: exercises `grapheme_display_width`, `line_display_width`, `compute_wrapped_layout` (widths `3` and `2`), `logical_to_visual_cells`, and `visual_cells_to_logical` on `"\u{1F469}\u{200D}\u{1F4BB}Z"` -> asserts literal width `2`, line width `3`, 1-line fit at width `3`, 2-line wrap at width `2`, and literal cell column `2` for `'Z'`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn zwj_grapheme_has_literal_width_two_in_layout' crates/scriptui-core/src/layout.rs && grep -qE 'grapheme_display_width\("\\u\{1F469\}\\u\{200D\}\\u\{1F4BB\}", 0, 4\)' crates/scriptui-core/src/layout.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 30B: Wide-Grapheme Right-Edge `NOWRAP` Scroll & Viewport Test Hardening (`BUG-0064`, `TASK-0131`, `TASK-0132`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 30B: Account for wide grapheme cursor width at the right viewport edge in `NOWRAP` horizontal scrolling (`BUG-0064`), assert literal column `2` for ZWJ rendering (`TASK-0131`), and assert styled straddle cell backgrounds in horizontal-scroll tests (`TASK-0132`) in `crates/scriptui-tui/src/viewport.rs` (Advances: BUG-0064, TASK-0131, TASK-0132).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/scriptui-tui/src/viewport.rs
READ_ONLY_REFS:
  - crates/scriptui-tui/src/lib.rs:33-35 (re-export of ensure_cursor_visible)
  - crates/scriptui-tui/src/viewport.rs:28-60 (ensure_cursor_visible)
  - crates/scriptui-tui/src/viewport.rs:126-160 (render_editor_viewport follow_cursor horizontal scroll call)
  - crates/scriptui-tui/src/viewport.rs:398-466 (right/left horizontal-scroll straddle branches and cursor styling)
  - crates/scriptui-tui/src/viewport.rs:762-904 (viewport_renders_and_wraps_vs16_emoji_flags_and_zwj_graphemes)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not change the signature or width-1 semantics of `pub fn ensure_cursor_visible` (re-exported by `crates/scriptui-tui/src/lib.rs:34`).
  - Do not alter `follow_cursor = false` horizontal-scroll behavior or `soft_wrap = true` scroll reset (`scroll_col = 0`).

[PRE_GATE]
grep -qE 'pub fn ensure_cursor_visible' crates/scriptui-tui/src/viewport.rs && grep -qE 'fn viewport_renders_and_wraps_vs16_emoji_flags_and_zwj_graphemes' crates/scriptui-tui/src/viewport.rs

[MUTATION_SPEC]
Goal: When `soft_wrap = false` and `follow_cursor = true`, placing the cursor on a wide grapheme (`cursor_w >= 2`) at the rightmost visible column scrolls the viewport right so the full grapheme renders intact under the cursor instead of straddling into a blank `" "` cell (`BUG-0064`); viewport tests assert literal column `2` for ZWJ width (`TASK-0131`) and non-default selection background on left- and right-edge horizontal-scroll straddle cells (`TASK-0132`).

Contract & Behavior:
  1. `crates/scriptui-tui/src/viewport.rs` (Advances `BUG-0064`):
     - Keep `pub fn ensure_cursor_visible(scroll_line: &mut usize, scroll_col: &mut usize, cursor_visual: (usize, usize), viewport_size: (usize, usize), total_visual_lines: usize, soft_wrap: bool)` with its exact signature, delegating to `pub fn ensure_cursor_visible_with_width(scroll_line: &mut usize, scroll_col: &mut usize, cursor_visual: (usize, usize), cursor_width: usize, viewport_size: (usize, usize), total_visual_lines: usize, soft_wrap: bool)` with `cursor_width = 1`.
     - In `ensure_cursor_visible_with_width`:
       - Preserve vertical clamping and scrolling (`*scroll_line`) and `if soft_wrap { *scroll_col = 0; }` unchanged.
       - When `soft_wrap == false`, compute `width = viewport_width.max(1)` and `effective_cursor_w = cursor_width.max(1).min(width)`.
       - If `cursor_visual_col < *scroll_col`, set `*scroll_col = cursor_visual_col`.
       - Else if `cursor_visual_col.saturating_add(effective_cursor_w) > scroll_col.saturating_add(width)`, set `*scroll_col = cursor_visual_col.saturating_add(effective_cursor_w).saturating_sub(width)`.
       - Clamping `effective_cursor_w` to `width` guarantees `*scroll_col <= cursor_visual_col` even when a width-2 grapheme is viewed in a 1-column viewport (no overshoot or oscillation).
     - In `render_editor_viewport`, when `follow_cursor == true`, compute the primary cursor's grapheme display width `cursor_w` using the same rule used for cursor cell styling (`1` for EOL/missing line or non-tab control chars; otherwise `grapheme_display_width(g, cursor_visual.1, tab_width).max(1)`) and pass it to `ensure_cursor_visible_with_width`.
  2. `crates/scriptui-tui/src/viewport.rs` (`viewport_renders_and_wraps_vs16_emoji_flags_and_zwj_graphemes`, Advances `TASK-0131`):
     - In subtest #2 (`"\u{1F469}\u{200D}\u{1F4BB}Z"`), remove the tautological `grapheme_display_width(...)` calculation for `z_x` and assert literal column `2`: `zwj_buf[(0, 0)].symbol() == "\u{1F469}\u{200D}\u{1F4BB}"`, `zwj_buf[(2, 0)].symbol() == "Z"`, and `zwj_buf[(2, 0)].bg == zwj_cursor_bg`.
  3. `crates/scriptui-tui/src/viewport.rs` (`viewport_renders_and_wraps_vs16_emoji_flags_and_zwj_graphemes`, Advances `TASK-0132`):
     - In subtest #4 (`"\u{1F1FA}\u{1F1F8}\u{2764}\u{FE0F}"` at width `3` with `follow_cursor = false`), apply a full-line selection (`Selection::new(0, 4)` via `SelectionSet::from_ranges` so `head = 4` sits outside visible columns `0..3` and `1..4` and does not overwrite selection background with cursor background).
     - Assert `selection_bg != base_bg`, where `selection_bg = rgb_to_color(hscroll_state.theme.palette.selection_bg)` and `base_bg = rgb_to_color(hscroll_state.theme.palette.background)`.
     - At `scroll_col = 0`: assert `buf0[(0, 0)].symbol() == "\u{1F1FA}\u{1F1F8}"`, `buf0[(2, 0)].symbol() == " "`, and `buf0[(2, 0)].bg == selection_bg`.
     - At `scroll_col = 1`: assert `buf1[(0, 0)].symbol() == " "`, `buf1[(0, 0)].bg == selection_bg`, and `buf1[(1, 0)].symbol() == "\u{2764}\u{FE0F}"`.

Must still work:
  - `pub fn ensure_cursor_visible` keeps its existing public signature and width-1 behavior.
  - `viewport_attaches_combining_marks_and_styles_wide_char_cursor_cells` (`follow_cursor = false` right-edge straddle), `viewport_preserves_manual_scroll_when_follow_cursor_is_false`, `1x1` and `0x0` degenerate renders, and all existing `scriptui-tui` tests pass unchanged.

Drops: none

Tests:
  - `nowrap_wide_cursor_at_right_edge_scrolls_to_keep_full_grapheme_visible`:
    1. `render_editor_viewport` with `soft_wrap = false`, `line_numbers = false`, `follow_cursor = true`, `TestBackend::new(3, 2)` on `"ab\u{2764}\u{FE0F}"` with cursor at `col = 2` -> `scroll_col == 1`, `buf[(0, 0)].symbol() == "b"`, `buf[(1, 0)].symbol() == "\u{2764}\u{FE0F}"`, and both `buf[(1, 0)].bg` and `buf[(2, 0)].bg` equal `cursor_bg`.
    2. Same `3x2` `NOWRAP` right-edge check for CJK `"ab漢"` (cursor at `col = 2`) and ZWJ `"ab\u{1F469}\u{200D}\u{1F4BB}"` (cursor at `col = 2`) -> `scroll_col == 1`, intact grapheme at `(1, 0)`, and both cursor cells `(1, 0)` and `(2, 0)` styled with `cursor_bg`.
    3. Narrowest degenerate size `TestBackend::new(1, 1)` on `"ab\u{2764}\u{FE0F}"` with cursor at `col = 2` -> `scroll_col == 2` (clamped width-1 rule never overshoots past `cursor_visual_col`) and renders without panic.
    4. Long-line horizontal scroll on `"abcdefghij\u{1F1FA}\u{1F1F8}xyz"` in `TestBackend::new(5, 2)` with cursor on `"\u{1F1FA}\u{1F1F8}"` (`col = 10`, `vis_col = 10`) -> `scroll_col == 7` (flag occupies cols `10..12` inside visible `7..12`), `buf[(3, 0)].symbol() == "\u{1F1FA}\u{1F1F8}"`, and `buf[(3, 0)].bg == cursor_bg` and `buf[(4, 0)].bg == cursor_bg`.
  - `viewport_renders_and_wraps_vs16_emoji_flags_and_zwj_graphemes` (updated): literal `(2, 0)` assertion for `'Z'` after ZWJ cluster and `selection_bg` assertions on `buf0[(2, 0)].bg` and `buf1[(0, 0)].bg` with `selection_bg != base_bg`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn ensure_cursor_visible_with_width' crates/scriptui-tui/src/viewport.rs && grep -qE 'fn nowrap_wide_cursor_at_right_edge_scrolls_to_keep_full_grapheme_visible' crates/scriptui-tui/src/viewport.rs && grep -qE 'zwj_buf\[\(2, 0\)\]' crates/scriptui-tui/src/viewport.rs && grep -qE 'buf1\[\(0, 0\)\]\.bg' crates/scriptui-tui/src/viewport.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 30C: Update `README.md` Release Binary Notice & Re-Stamp `CHANGELOG.md` `[0.1.0]` Date to `2026-12-05` (`BUG-0065`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 30C: Update `README.md:29` to point to GitHub Releases for `x86_64-unknown-linux-gnu` and `aarch64-apple-darwin` prebuilt tarballs and `.sha256` checksums (`BUG-0065`), and re-stamp `CHANGELOG.md` `[0.1.0]` release date from `2026-12-04` to `2026-12-05` (Advances: BUG-0065).

[SCOPE_LOCK]
ALLOWED_FILES:
  - README.md
  - CHANGELOG.md
READ_ONLY_REFS:
  - README.md:14-35 (Installation section and prebuilt binary notice)
  - CHANGELOG.md:1-26 (Keep a Changelog headings, [0.1.0] entry, and footer links)
  - .github/workflows/release.yml:16-82 (release target triples and .tar.gz / .sha256 artifact names)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not modify any Rust source files, `Cargo.toml`, or `.github/workflows/*`.
  - Do not remove or alter `## [Unreleased]`, `### Added`, any existing `[0.1.0]` feature bullet, or the `[Unreleased]` / `[0.1.0]` comparison links in `CHANGELOG.md`.

[PRE_GATE]
grep -qE 'not yet available' README.md && grep -qx '## \[0\.1\.0\] - 2026-12-04' CHANGELOG.md

[MUTATION_SPEC]
Goal: `README.md` (including the copy bundled inside `v0.1.0` tarballs by `.github/workflows/release.yml:45`) accurately links to GitHub Releases for prebuilt `x86_64-unknown-linux-gnu` and `aarch64-apple-darwin` tarballs and `.sha256` checksums (`BUG-0065`), and `CHANGELOG.md` carries the exact `2026-12-05` release date on `## [0.1.0]`.

Contract & Behavior:
  1. `README.md` (Advances `BUG-0065`):
     - Replace line 29 (`Prebuilt binaries for Linux x86_64 (\`x86_64-unknown-linux-gnu\`) and macOS Apple Silicon (\`aarch64-apple-darwin\`) are planned for future GitHub releases and are not yet available.`) with a sentence stating that prebuilt `.tar.gz` tarballs and `.sha256` checksums for Linux x86_64 (`x86_64-unknown-linux-gnu`) and macOS Apple Silicon (`aarch64-apple-darwin`) are published on `[GitHub Releases](https://github.com/TheInfoMoose/Scriptui/releases)`.
     - Preserve all other sections of `README.md` unchanged.
  2. `CHANGELOG.md`:
     - Update heading `## [0.1.0] - 2026-12-04` to exact line `## [0.1.0] - 2026-12-05`.
     - Preserve all other lines (`# Changelog`, `## [Unreleased]`, `### Added`, all `[0.1.0]` bullets, and footer reference links) unchanged.

Must still work:
  - `README.md` source-build instructions (`cargo install --path crates/scriptui-tui --locked`), CLI flags, keybindings, themes, and architecture table remain intact.
  - Keep a Changelog 1.1.0 and Semantic Versioning 2.0.0 structure (`# Changelog`, `## [Unreleased]`, `## [0.1.0] - 2026-12-05`, `### Added`, footer comparison links) remains intact.
  - Workspace base gate passes cleanly.

Drops: none

Tests:
  - Docs-only step; `POST_GATE` verifies the GitHub Releases URL, both target triples, `.sha256` mention, removal of the stale `"not yet available"` text in `README.md`, exact `CHANGELOG.md` headings and `2026-12-05` release date, and the workspace base gate.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'https://github\.com/TheInfoMoose/Scriptui/releases' README.md && grep -qE 'x86_64-unknown-linux-gnu' README.md && grep -qE 'aarch64-apple-darwin' README.md && grep -qE '\.sha256' README.md && ! grep -qi 'not yet available' README.md && grep -qx '# Changelog' CHANGELOG.md && grep -qx '## \[Unreleased\]' CHANGELOG.md && grep -qx '## \[0\.1\.0\] - 2026-12-05' CHANGELOG.md && grep -qx '### Added' CHANGELOG.md && grep -qE '^\[0\.1\.0\]: https://github\.com/TheInfoMoose/Scriptui/releases/tag/v0\.1\.0$' CHANGELOG.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### [USER] 30D: Push `master`, Tag `v0.1.0`, and Verify GitHub Release Assets

Operator action after `STEP 30A`, `STEP 30B`, and `STEP 30C` are committed:
1. Optional pre-tag real-terminal verification (`TASK-0064`): run the 5 checks in `docs/functional-verification-matrix.md` (`## 5. [USER] Real-Terminal Checklist`).
2. Push `master` and verify GitHub Actions `CI` (`.github/workflows/ci.yml`) is green.
3. Create and push the annotated release tag:
   ```bash
   git tag -a v0.1.0 -m "ScripTUI v0.1.0"
   git push origin v0.1.0
   ```
4. Confirm `.github/workflows/release.yml` publishes the `v0.1.0` GitHub Release with both `x86_64-unknown-linux-gnu` and `aarch64-apple-darwin` tarballs and matching `.sha256` checksum files.
