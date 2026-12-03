## Problem Description
In crates/scriptui-tui/src/chrome.rs:923-935, subtest #4 of status_bar_measures_and_truncates_wide_and_grapheme_text only asserts absence of split grapheme fragments at widths 38 and 40 (where right_width == 48). Add positive assertions verifying the truncated prefix ('Ln 1, Col 1 │ WRAP │ SPC 4 │ en_US │ ') renders at width 38 and the intact flag ('\u{1F1FA}\u{1F1F8}') renders at width 40 so an empty right-truncation branch cannot pass.

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
