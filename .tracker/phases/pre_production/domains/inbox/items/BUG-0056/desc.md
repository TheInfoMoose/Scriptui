## Problem Description
In crates/scriptui-tui/src/modals.rs:250-325 (also used by palette.rs:265) and crates/scriptui-tui/src/find_bar.rs:36-138, visible_input_spans measures width and splits cursor spans per scalar char rather than per Unicode grapheme cluster. On decomposed text (e.g. e + U+0301), placing the cursor on the base char drops the combining accent into a separate Span (skipped by Ratatui), placing the cursor on the combining mark yields a 0-width cursor Span (cursor highlight disappears), and backward scroll loops can stop between a base char and its combining mark. On VS16-widened emoji (e.g. U+2764 + U+FE0F), per-char widths sum to 1 while Ratatui renders 2 columns in unicode-width 0.2.0, overflowing max_cols.

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
