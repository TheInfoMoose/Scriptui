## Problem Description
crates/scriptui-tui/src/chrome.rs:686-693, 745-768: max_width==0 is only tested on VS16 emoji (width 2 > 0), not a leading zero-width grapheme (e.g. '\u{0301}a'), and NFD combining-mark assertions also pass on a per-char width loop. Add direct assertions for leading zero-width at max_width==0 and multi-char non-zero-width graphemes (e.g. regional indicator flags or ZWJ emoji).

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
