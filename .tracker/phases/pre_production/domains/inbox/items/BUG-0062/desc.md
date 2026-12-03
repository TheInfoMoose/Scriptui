## Problem Description
In crates/scriptui-core/src/layout.rs:142-250 and crates/scriptui-tui/src/viewport.rs:297-328, char_display_width/compute_wrapped_layout/viewport rendering measure and wrap per scalar char via UnicodeWidthChar::width instead of extended Unicode grapheme clusters. Multi-codepoint graphemes like VS16 emoji (\u{2764}\u{FE0F}), regional indicator flags (\u{1F1FA}\u{1F1F8}), and ZWJ sequences have wrong cell widths or split across soft-wrap lines.

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
