## Problem Description
README.md:29 states prebuilt binaries for x86_64-unknown-linux-gnu and aarch64-apple-darwin are planned for future GitHub releases and not yet available. .github/workflows/release.yml builds and uploads tarballs and SHA256 checksums on v*.*.* tags and bundles README.md into each release tarball (release.yml:45). Update README.md:29 to point users to https://github.com/TheInfoMoose/Scriptui/releases.

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
