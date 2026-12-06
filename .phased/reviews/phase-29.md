# Phase 29 review

**Range:** `663a90cf579fe552fb4aaf358400f1ae0d24db18..3f0e8ef386cde9370bea4e14d489d598427f5cfc`

## Independent pass

### Diff & verification traced
- Changed non-tracker file in range: `CHANGELOG.md` only (1 line changed at `CHANGELOG.md:9`, updating `## [0.1.0] - 2026-12-03` to `## [0.1.0] - 2026-12-04`). Zero Rust source, test, Cargo manifest, or workflow files changed.
- Verified `CHANGELOG.md` (lines 1–26) against `Cargo.toml`, `crates/scriptui-core/Cargo.toml`, `crates/scriptui-tui/Cargo.toml`, `README.md`, `LICENSE`, `THIRD_PARTY_LICENSES.md`, and `.github/workflows/{ci,release}.yml`:
  - Version (`0.1.0`), repository URL (`https://github.com/TheInfoMoose/Scriptui`), binary name (`scriptui`), CLI flags, built-in palette names, signal handling, and feature bullets align with workspace metadata and tested behavior.
  - No sensitive data (private IPs, credentials, emails, tokens, or internal paths) present in `CHANGELOG.md`.
- Verified static and test gates at `HEAD`: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` (94 `scriptui-core` unit + 62 `scriptui-tui` unit + 14 `tui_integration` = 170 tests) all exit `0`.
- Checked local git refs (`git show-ref`): `refs/heads/master`, `refs/remotes/origin/HEAD`, and `refs/remotes/origin/master` all point to `3f0e8ef386cde9370bea4e14d489d598427f5cfc`; no local `v0.1.0` tag exists.

### Findings

1. **`README.md:29` — Prebuilt binary availability notice contradicts `v0.1.0` release automation**
   - **Class:** `old bug`
   - **Trigger:** Cutting and publishing the `v0.1.0` GitHub Release via `.github/workflows/release.yml` (which builds and attaches `scriptui-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`, `scriptui-v0.1.0-aarch64-apple-darwin.tar.gz`, and `.sha256` checksums on `refs/tags/v*.*.*`).
   - **Effect:** `README.md:29` still states that prebuilt binaries for `x86_64-unknown-linux-gnu` and `aarch64-apple-darwin` "are planned for future GitHub releases and are not yet available," which contradicts a published `v0.1.0` release (and is also packaged inside the `v0.1.0` release tarball itself by `.github/workflows/release.yml:45`).

2. **`CHANGELOG.md:25-26` — `v0.1.0` release/compare links reference a tag not present in local refs**
   - **Class:** `old bug`
   - **Trigger:** Inspecting local repository refs (`git show-ref`) at `3f0e8ef386cde9370bea4e14d489d598427f5cfc`.
   - **Effect:** `CHANGELOG.md:25-26` links `[Unreleased]` to `.../compare/v0.1.0...HEAD` and `[0.1.0]` to `.../releases/tag/v0.1.0`, and line 9 dates `[0.1.0]` as `2026-12-04`, but no `v0.1.0` tag exists in local git refs (if not yet pushed or created remotely, both URLs return 404).

### Not checked
- Remote GitHub repository state (`git ls-remote --tags`, GitHub Actions CI/Release workflow runs, published GitHub Release `v0.1.0`, and downloadable release tarballs/checksums) — unavailable in offline sandbox.
- `cargo deny check` and `cargo build --release --locked` — not run locally in this pass.
- Runtime TUI interaction in a live terminal or macOS (`aarch64-apple-darwin`) build/test execution.

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step audit
- **STEP 29A (`TASK-0135`, commit `f06e70a`, closed in `3f0e8ef`):**
  - `Contract & Behavior`: **Met.** `CHANGELOG.md:9` changed from `## [0.1.0] - 2026-12-03` to `## [0.1.0] - 2026-12-04`; all other lines (`# Changelog`, `## [Unreleased]`, `### Added`, feature bullets, and comparison links) preserved unchanged.
  - `Must still work`: **Met.** Keep a Changelog 1.1.0 / SemVer 2.0.0 structure intact; workspace base gate (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`) exits `0` (170 tests pass).
  - Scope / validator / process: Strictly inside `ALLOWED_FILES` (`CHANGELOG.md`); zero unrequested changes, zero deferrals, zero amendments.
- **`[USER] 29B` (Operator action: push `master`, tag `v0.1.0`, verify GitHub Release assets):**
  - Item 2 (`push master`): `origin/master` is at `3f0e8ef` (matches `HEAD`); GitHub Actions `CI` status could not be checked remotely (`github-mcp-server` returned `401 Bad credentials`).
  - Items 3–4 (annotated tag `v0.1.0`, push tag, verify GitHub Release tarballs + `.sha256`): **Unmet / unverified in local repo state.** `git show-ref` contains no `v0.1.0` tag, and remote GitHub release/tag inspection failed (`401 Bad credentials`). If `v0.1.0` is tagged after `2026-12-04` (current date is `2026-12-05`), `CHANGELOG.md:9` (`2026-12-04`) will also lag the tag date by 1+ days unless re-stamped or accepted as-is.
- **`Advances:` items:** None declared on `STEP 29A` (`TASK-0135` already closed in `3f0e8ef`). `TASK-0064` (referenced as optional in `[USER] 29B` item 1) remains `pending` unless the operator confirms all 5 real-terminal checks were completed.

### Origin mapping for Independent pass findings
- **Independent Finding 1 (`README.md:29`):** `pre-existing` — `README.md` predates Phase 29 and was outside `STEP 29A`'s `ALLOWED_FILES` (`CHANGELOG.md`).
- **Independent Finding 2 (`CHANGELOG.md:25-26`):** `plan` — Phase 29 intentionally split `STEP 29A` (changelog re-stamp) from `[USER] 29B` (manual tag creation and push); kept active (not withdrawn) because local refs still lack `v0.1.0`.

## Finding Triage Cards

### Card 1 — Missing local `v0.1.0` tag / `[USER] 29B` release cut unverified (Independent Finding 2)
- **Class:** `contract gap` (links to Independent Finding 2, `old bug`)
- **Origin:** `plan`
- **Location:** `.rocket/` component `docs` — `CHANGELOG.md:9,25-26`, `.github/workflows/release.yml:1-82`, local git tags (`refs/tags/v0.1.0` absent)
- **Impact:** Concrete release/documentation impact — if `v0.1.0` has not yet been tagged and pushed, `CHANGELOG.md:25-26` links (`/releases/tag/v0.1.0`, `/compare/v0.1.0...HEAD`) 404 and the `v0.1.0` GitHub Release is not yet published. (If already tagged remotely on GitHub, local clone only needs `git fetch --tags`.)
- **Fix sketch:** Operator completes `[USER] 29B` (`git tag -a v0.1.0 -m "ScripTUI v0.1.0" && git push origin v0.1.0` and verify `.github/workflows/release.yml` assets) or runs `git fetch --tags` if tagged remotely; zero repository code changes required unless re-stamping `CHANGELOG.md:9` to the actual tag date. Blast radius: `0` files (or `1` file `CHANGELOG.md` if date re-stamped).
- **Recommended disposition:** `[drop]` — operator action (`[USER] 29B`), not a code defect; no `neb` bug needed if you have already tagged remotely or will run `[USER] 29B` directly. Override to `[next-phase]` if you want a tracked follow-up phase (e.g., to bundle `README.md:29` + date re-stamp before tagging `v0.1.0`).

### Card 2 — `README.md:29` claims prebuilt binaries are "not yet available" (Independent Finding 1)
- **Class:** `old bug`
- **Origin:** `pre-existing`
- **Location:** `.rocket/` component `docs` — `README.md:29` (also packaged into release tarballs by `.github/workflows/release.yml:45`)
- **Impact:** Concrete user-facing documentation impact — once `v0.1.0` is published via `.github/workflows/release.yml`, both the repo landing page and the `README.md` bundled inside the `v0.1.0` prebuilt tarballs will falsely state that prebuilt binaries for `x86_64-unknown-linux-gnu` and `aarch64-apple-darwin` "are planned for future GitHub releases and are not yet available."
- **Fix sketch:** Update `README.md:29` to point users to the GitHub Releases page (`https://github.com/TheInfoMoose/Scriptui/releases`) for prebuilt `x86_64-unknown-linux-gnu` and `aarch64-apple-darwin` tarballs + `.sha256` checksums. Blast radius: `1` file (`README.md`).
- **Recommended disposition:** `[backlog]` (if `v0.1.0` is already tagged/published remotely) OR `[next-phase]` (if `v0.1.0` has NOT been tagged yet and you want the shipped `v0.1.0` tarball `README.md` to be accurate). No duplicate found in `neb list --json`.

## Handoff

- **Verdict:** PASS for `STEP 29A` (`TASK-0135`, commit `f06e70a`; workspace fmt/clippy/170 tests green). `[USER] 29B` (`v0.1.0` tag & GitHub Release verification) could not be verified locally (`refs/tags/v0.1.0` absent; remote API unauthorized).
- **Filed (`next-phase`):** none.
- **Filed (`backlog`):**
  - `BUG-0065` (`low`, `backlog/inbox`): Update `README.md:29` prebuilt binary availability notice to link to GitHub Releases for `x86_64-unknown-linux-gnu` and `aarch64-apple-darwin` tarballs.
- **Closed `Advances:` items:** none (`TASK-0135` already closed in `3f0e8ef`).
- **Deferred steps to re-split:** none.
- **Decisions for operator:**
  1. Complete `[USER] 29B` (`git tag -a v0.1.0 -m "ScripTUI v0.1.0" && git push origin v0.1.0` and verify Release assets) or run `git fetch --tags` if tagged remotely.
  2. `TASK-0064` (optional real-terminal checklist in `docs/functional-verification-matrix.md`) remains `pending` in `pre_production/inbox`.
  3. Next work is post-`v0.1.0` / backlog triage (`BUG-0064`, `BUG-0065`, `TASK-0131`, `TASK-0132`).


