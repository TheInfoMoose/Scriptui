## Problem Description
In .github/workflows/release.yml:77, the tag-triggered publish job still uses softprops/action-gh-release@v2 (Node 20), whereas Node 24 support moved to softprops/action-gh-release@v3 and GitHub hosted runners removed Node 20 in September 2026. Because publish is gated on refs/tags/v*, workflow_dispatch dry runs do not exercise it and pushing v0.1.0 can fail at release publication. Upgrade to softprops/action-gh-release@v3.

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
