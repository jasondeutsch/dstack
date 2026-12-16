---
name: pr-author
description: Write, draft, open, or update pull requests in the standard AI Platform format. Use for PR descriptions, requests like "push this up", "make a PR", or "write up this change", and implementation handoffs where a PR is the natural next step, including Inference Gateway and other PIE services.
---

# PR Author

Produce a pull request title and body a reviewer can trust. Ground code claims in the candidate diff, verification claims in actual command results, and scope in the available ticket, spec, or plan.

## Workflow

1. **Gather context.** Run `git status`. For an existing PR, use its target branch. Otherwise use the assigned base or the repository's default branch. Resolve the base and candidate SHAs and inspect the commit log, full `base...HEAD` diff, and diff stat. Check generated paths in the diff before making claims about them. Report in-scope staged, unstaged, or untracked work separately from the committed PR and identify when it prevents a reliable write-up. Find the ticket ID (for example, PIEAI-1234) in the branch name, commits, or conversation. If no ticket is found, ask once. Read the available ticket, spec, or plan and compare it with the candidate.
2. **Verify before writing.** Use the repository's documented build, test, race, integration, and lint commands as applicable. Look in the Makefile or CI configuration for the exact commands. Record which candidate was checked, what ran, and the actual results. Recheck affected claims and checks when the candidate changes. For checks that cannot run, say "not run" and explain why. Do not claim a pass in this session for an earlier run or for a different candidate.
3. **Write the body.** Use the template below and keep detailed design history in the task artifacts. Use the actual PR base and candidate when describing what ships.
4. **Deliver.** Save the body to a file such as `pr-body.md`, under the existing canonical task directory when one is assigned, and show the title and body. Push or create or update a remote PR only when the user authorizes that action. When opening a PR, prefer `gh pr create --draft --base "<base branch>" --title "<title>" --body-file "<body path>"` unless the user asks for a ready PR.

## Title

Use `<TICKET>: <imperative summary>`, for example `PIEAI-1442: Support /v1/responses for OpenAI, Fireworks, and Dashi`. Keep it under 80 characters, with no trailing period. Omit the ticket prefix only if there is no ticket.

## Body template

Use this structure exactly. Omit a subsection only when it is genuinely empty, and never pad.

```markdown
### Short Summary

<One to three sentences. What ships, for which components, and the key constraint or scope limit. Plain language, no section references.>

<details>
<summary>Details produced by <agent name> (<workflow>: <stages>, <TICKET>)</summary>

## Motivation

<What was missing or broken, grounded in the code. State what already existed and what the gap was.>

## Design decisions

- **<Short decision name>.** <What was decided, where it lives (file and identifier in backticks), and why. Include only decisions a reviewer might question or need to understand.>

## Changes by area

| Area | Change |
|---|---|
| `<path or package>` | <What changed. Mark "Tests only" or "Generated" where true.> |

## Testing

- `<test file>`: <what it covers>
- Commands run and results: <build, unit, race, integration, lint, with actual outcomes>
- Not run: <anything skipped and why, or omit if nothing>

## Compatibility and rollout

- <Breaking changes, new values downstream consumers will see, config or flag changes, migration steps, and how to roll back. Write "None" if none.>

## Deviations from the ticket

- <Anything in the ticket or spec that was implemented differently, deferred, or dropped, with the reason. Omit if the implementation matches.>

## Notes for reviewers

- <Where to focus, generated files to skip, follow-up work and the seams left for it, and risks.>

</details>
```

Name only the agent and workflow actually used. Omit missing details, including a missing ticket, without leaving placeholders. If the PR was written by hand, use `<summary>Details</summary>`.

## Rules

1. Keep the Short Summary outside the details block so it shows when collapsed. Put approval-relevant risks, breaking changes, and ticket deviations in the summary or a visible line above the details block.
2. Ground code claims in the diff. Use real file paths, package names, and identifiers in backticks. Describe only behavior implemented by the candidate.
3. Name what the tests cover and the commands actually run. Distinguish tests added in this PR from existing tests.
4. Call out generated changes, such as regenerated OpenAPI types, so reviewers can distinguish them from hand-written changes.
5. Mention changed values downstream consumers will observe, such as event types, resource type strings, metrics, or log fields.
6. State scope limits and applicable follow-ups, including any extension point left for later work.
7. Compare against the ticket or spec when available. Describe deviations and their reasons in the corresponding section.
8. For API changes, include an example request and response or a curl command in Notes for reviewers when it would help verify behavior.
9. Keep the prose plain, factual, and concise. Use commas, colons, or hyphens in place of em dashes and en dashes. Use arrows only for workflow stage lists.
10. For a large or mixed diff, suggest a split or a review order.
