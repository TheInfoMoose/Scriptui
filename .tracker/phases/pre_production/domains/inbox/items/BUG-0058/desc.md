## Problem Description
In crates/scriptui-tui/src/chrome.rs:47-61, truncate_to_width iterates scalar chars and sums Span::raw(ch_str).width() instead of measuring whole Unicode grapheme clusters. For filenames containing VS16-widened emoji (e.g. U+2764 + U+FE0F), Span::raw(&full_label).width() at chrome.rs:150 counts 2 columns per cluster while truncate_to_width counts 1 (1+0), causing truncated tab labels to overflow remaining width, push the right overflow indicator off-screen, and misalign TabHitbox coordinates. Pre-existing sibling of BUG-0056.

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
