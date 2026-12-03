## Problem Description
In crates/scriptui-core/src/preview.rs:1175-1193, split_word_pieces partitions text on char::is_whitespace rather than extended grapheme cluster boundaries. A space followed by a combining mark (' \u{0301}') is split across pieces, and when dropped at line start (current_width == 0) in wrap_segments it leaves an orphaned combining mark.

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
