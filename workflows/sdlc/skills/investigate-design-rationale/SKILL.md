---
name: investigate-design-rationale
description: Apply pstack's decision-history investigation in Pi for /rationale or an explicit question about why a design, threshold, or tradeoff was chosen.
---

# Investigate design rationale

Read the vendored [why method](../../vendor/pstack/skills/why/SKILL.md). Investigate the relevant local commits, decision records, and available PR discussions using the parent's existing read-capable tools. Keep this in the parent by default; a child restricted to file-inspection tools cannot run Git history commands or query PR discussions.

Cite the record for what authors decided and why. Separate their stated rationale, your inference, and questions the record does not answer. Source structure can explain behavior; it does not prove historical intent. If history or discussions are unavailable, state the gap and base conclusions only on accessible evidence. Do not install tools, configure authentication, or fetch/check out branches just to complete this method.

Return the decision, supporting record, tradeoffs, later changes, and unresolved gaps relevant to the question. Do not redesign or repair the system. Report in chat unless a document is explicitly assigned.

Source: pstack, retained under its [MIT license](../../vendor/pstack/LICENSE). The vendored source is unchanged by this adapter.
