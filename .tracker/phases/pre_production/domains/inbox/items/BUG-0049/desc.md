## Problem Description
crates/scriptui-core/src/editor.rs:390-394,441-443,712,746,752,762,768 — Public getters cached_active_analysis() and cached_wrapped_layout() return Some(...) without validating doc_id/buffer_index/doc_revision/spell_revision freshness, and layout_cache is not cleared on NewBuffer/CloseBuffer/NextBuffer/PrevBuffer/ConfirmCloseBuffer (only on open_file).

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
