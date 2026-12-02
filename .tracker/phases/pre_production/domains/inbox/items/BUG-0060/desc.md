## Problem Description
crates/scriptui-core/src/preview.rs:1146-1157, 1229-1236: Whole-segment widths use UnicodeWidthStr::width, while hard-breaking and table-cell truncation iterate chars() with UnicodeWidthChar::width(ch). VS16 emoji (width 2 as str vs 1+0 as chars) and multi-char wide graphemes (flags, ZWJ sequences) undercount columns (misaligning table borders) and can split mid-grapheme.

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
