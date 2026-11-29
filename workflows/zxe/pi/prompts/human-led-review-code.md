---
description: Review the complete selected task change and acceptance evidence without repairing source.
---
Read critical-code-review/SKILL.md under the bundled skill root, the original brief, and the current selected spec, plan, and progress. Read Markdown directly. Use a fresh reviewer session. Establish the actual baseline and scope, including committed, staged, unstaged, and new files; flag unavailable comparisons.

Trace callers, external contracts, failure paths, and consequential safety assumptions beyond the diff. Inspect whether checks establish actual acceptance behavior. Use project verification or performance measurement when relevant and assigned. Existing focused checks may run; do not introduce harness changes or mutate shared services merely to obtain evidence.

Return actionable F- findings with severity, location, triggering scenario, evidence, consequence, and correction needed. Distinguish observed results, reported claims, unverified risks, and preferences. A clean review is valid. Do not edit source or documents, repair findings, approve acceptance, commit, or delegate. Return findings to the human.
