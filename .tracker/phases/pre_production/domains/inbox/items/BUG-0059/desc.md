## Problem Description
crates/scriptui-tui/src/chrome.rs:364-401: render_status_bar computes right_len, left_full_len, and left_used via .chars().count() and truncates with .chars().take(...). Wide characters (CJK/emoji) undercount display columns (over-padding and clipping right-side telemetry off-screen), and .chars().take(...) can split combining marks or VS16 emoji sequences at the truncation boundary.

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
