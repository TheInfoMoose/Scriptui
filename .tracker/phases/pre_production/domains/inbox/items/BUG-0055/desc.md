## Problem Description
In crates/scriptui-tui/src/find_bar.rs:124-164, modals.rs:293-301, and palette.rs:276-288, overlay input renderers draw the visible slice as a single uniformly styled Span without highlighting the cursor cell or positioning the terminal cursor, leaving users editing blind after Left/Right/Home.

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
