## Problem Description
crates/scriptui-core/src/markdown.rs:558-611 — opening_fence_context uses raw byte length while is_closing_fence only counts ASCII spaces (b' '), so tab-indented closing fences inside list items (e.g. '- item\n\t```rust\n\tlet x = 1;\n\t```') are not recognized as closing fences and remain in CodeBlockRegion.

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
