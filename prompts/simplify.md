---
description: Simplify the current change while preserving behavior
argument-hint: "simplify"
---

Review the complete diff against the task's base. Apply small simplifications
within the assigned change. Preserve unrelated work, public contracts, and
behavior the task already established.

- Remove dead code and leftovers from abandoned approaches.
- Make known inputs and data shapes explicit where it improves correctness.
- Prefer direct control flow and names that explain intent.
- Consolidate duplicated business rules. Keep similar code separate when it
  serves different rules or changes for different reasons.
- Inline a wrapper when it adds no useful name, boundary, or invariant.
  Keep a helper when it makes the caller easier to understand.

If you find a behavior defect or a larger redesign opportunity, report it
separately. Run the checks affected by your edits and summarize the concrete
simplifications.
