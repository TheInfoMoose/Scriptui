## Problem Description
crates/scriptui-core/src/editor.rs:570-582 and crates/scriptui-tui/src/palette.rs:360-361 — When switch_spell_locale fails to load personal.dic after spell_enabled=false startup, it sets state.status_message, which palette.rs:361 immediately overwrites with 'Spell locale: {loc}', hiding the warning.

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
