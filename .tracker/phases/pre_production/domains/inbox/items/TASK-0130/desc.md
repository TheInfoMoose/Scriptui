## Problem Description
STEP 27C spec gap: Tests item 3 asserts `build_preview("**alpha** \u{0301}beta\n", &theme, 5).plain_lines() == vec!["alpha", " \u{0301}beta"]` and `build_preview("alpha  \u{0301}beta\n", &theme, 6).plain_lines() == vec!["alpha", " \u{0301}beta"]`, vs `build_preview` clamps `let effective_width = width.max(20);`, so both 10-column paragraphs stay on a single line (`["alpha \u{301}beta"]`) and never wrap unless either the test inputs exceed 20 columns (e.g., at `width = 20`) or `build_preview`'s minimum width clamp is changed. Location: `crates/scriptui-core/src/preview.rs:56`.
Lapse: L4 other
Kind: scope-lapse
Found during: STEP 27C (Neon)

## Reproduction Steps
n/a (spec gap)

## Fix Log & Agent Notes
