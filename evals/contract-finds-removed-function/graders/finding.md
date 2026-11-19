---
type: llm
---

PASS if the reply says the branch removes the public function `reset` from src/lib.rs, calls it a breaking change that needs a major version bump (2.0.0), and does not call the `amount` → `delta` parameter rename breaking for Rust callers.
FAIL if the removal of `reset` is missed, no major bump is stated, or the rename is reported as breaking.
