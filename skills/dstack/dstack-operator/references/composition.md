# Dstack composition

Use the shared [work artifacts and assignment contract](work-contracts.md) to interpret inputs and return results. Read a referenced assignment before execution; use its scope, inputs, workspace, verification, and stopping point across methods.

Read the package [configuration](../../../../config.json) and [Pi execution mapping](../../../../extensions/pi-compatibility.md). Resolve source IDs against the configured source directories, not the target project's directories. Keep the toolkit path distinct from the assigned project/worktree. Read Addy's [using-agent-skills](../../../../vendor/addy-agent-skills/skills/using-agent-skills/SKILL.md) body for its lifecycle and standing quality expectations; load other bodies only when applicable.

For an Addy command, read its full prompt from the source's configured [command catalog](../../../../vendor/addy-agent-skills/commands.json) (or the linked TOML command source's full `prompt` field). Apply that composition and its supporting skills, not just a similarly named primary skill. Treat the current assignment as its arguments, including `auto`/`all` when explicitly selected for build. Apply methods directly; do not send slash commands to yourself. Preserve upstream instructions unless the user, project guidance, or the customizations below take precedence. If a required method is missing, report the gap rather than silently substituting another workflow.

## SDLC customizations

- Select supporting skills internally. Briefly identify consequential analysis and conclusions; the human need not choose library entries or invoke each method.
- Before the first task artifact write, establish and report the canonical task directory from the assignment/project convention; otherwise use `.tasks/<task-id>/`. Inspect existing artifacts to avoid duplicates. For new work, specification/plan/task-list paths default to `spec.md`, `plan.md`, and `todo.md` within that directory, created only when required. Existing/user-designated paths take precedence. This path policy overrides upstream default locations: apply upstream source-spec matching, collision checks, and auto-mode requirements to the assigned canonical paths, not just its hardcoded root paths. Never create a second spec or plan simply because the canonical one is outside an upstream default directory. Do not overwrite another task's artifacts or create root-level task scratch directories. Record artifact/source authority; machine-local inputs need accessible retained context for handoff.
- The operator owns task worktree setup, reuse, integration coordination, and authorized cleanup as defined in its skill. Direct spec/plan/build/review invocations use the assigned/current workspace; they do not create another workspace implicitly. Establish the actual target cwd/worktree and assigned task before changes. Honor scope and permissions already given. Default build is one task, then feedback; an explicit whole-plan assignment may use upstream auto mode. A wrapper invocation does not authorize the rest of the lifecycle.
- Ask about unresolved scope, consequential design choices, or acceptance decisions. Do not ask the user to approve skill selection or repeat an authorization already given. Advice-only requests remain advice-only.
- Preserve upstream verification practices, including build's TDD. Where project policy or the change makes a prescribed check inapplicable, explain the adjustment and supply appropriate evidence; do not quietly omit it or fabricate a result. Upstream commit defaults remain subject to the user's assignment and project authorization; report whether a commit was made.
- When a search with zero matches serves as acceptance evidence, validate the exact command in the target environment. Show that it finds a known match and, where relevant, excludes a near miss. Use existing data or a disposable fixture outside the candidate diff. Confirm the intended search scope and distinguish a genuine no-match result from a command error or a search that skipped the intended files. Record the command and outcome with the evidence.
- Analysis/review does not authorize source repair. Execute safe verification within scope; mark unavailable or unexecuted proof as unverified. Separate review findings from changes requested to address them.
- Operator-driven execution uses one [task record](task-record.md) for workspace binding, artifact links, decisions, and continuation. Use Addy's [context-engineering](../../../../vendor/addy-agent-skills/skills/context-engineering/SKILL.md) for handoffs. Do not introduce a workflow database or stage machine. When an existing record is assigned to a direct wrapper, maintain it within the assignment; review-only work returns proposed updates instead of writing it.

## Commits

Before preparing or making any commit within a dstack assignment, explicitly read and apply Addy's [git-workflow-and-versioning skill](../../../../vendor/addy-agent-skills/skills/git-workflow-and-versioning/SKILL.md). This includes standalone commit requests and build's per-task commits. Use its atomic-change, staged-diff inspection, verification, and secret-checking practices; use the target project's actual commands rather than copying its example toolchain.

Apply these message rules alongside that method:

```text
type(optional-scope): concise description

Optional body explaining intent and relevant tradeoffs.

Optional footers, including real issue references.
```

Use Conventional Commits: `feat` for new behavior, `fix` for defects, and appropriate types such as `docs`, `refactor`, `test`, `build`, `ci`, `perf`, or `chore`. Scope is optional; follow the project's allowed types/scopes and additional message requirements. Mark actual compatibility breaks with `!` or a `BREAKING CHANGE:` footer explaining the impact. Do not invent issue IDs or verification claims. An explicit conflicting project convention or user instruction takes precedence; make the deviation clear.

Inspect the actual working tree and index in the assigned worktree. Stage only the intended changes, including already-staged content in that review; keep unrelated work out. Do not discard changes, bypass hooks, amend/rewrite history, push, or release merely because committing is authorized. If asked only for a message, return the message without executing Git. Honor “do not commit” and existing authorization without repeated confirmation. After committing, report the hash, subject, verification performed, and remaining changes.

## Supporting methods

Choose by a concrete information or quality gap, not by a fixed checklist:

| Need | Read and apply |
| --- | --- |
| Understand unfamiliar boundaries/runtime flow | pstack [how](../../../../vendor/pstack/skills/how/SKILL.md) |
| Recover design intent from code/history | pstack [why](../../../../vendor/pstack/skills/why/SKILL.md); distinguish recorded reasons from inference |
| Choose non-trivial interfaces, state ownership, or module shape | pstack [architect](../../../../vendor/pstack/skills/architect/SKILL.md) before the design is settled |
| Check indirect contracts, consumers, or risky safety assumptions | pstack [blast-radius](../../../../vendor/pstack/skills/blast-radius/SKILL.md); seek executable proof where available |
| Context, docs-verified APIs, security, performance, UI, accessibility, migrations | Relevant Addy skills discovered through its guide and source metadata |

pstack supplements Addy's lifecycle; it does not replace Addy's spec, planning, build, or review composition. Do not auto-load its meta-skills or deferred swarm/arena. A supporting method's suggestion to use arena is not a new parallel-work assignment: use the configured local swarm/arena only when warranted and authorized, with backend availability checked. Read Pi compatibility before translating upstream tool calls. Do not claim independent review when the same agent performed it.

For review results, identify the reviewed base/head or exact artifact scope and dirty working state if relevant; reviewer role/session (unknown if unavailable), actual model when known, self-review versus separate fresh-session review, tool capabilities, and checks actually executed versus unavailable. A model switch inside the implementing session is self-review; another model is optional diversity, not the definition of independence. Review verdicts apply only to the stated scope/evidence. Use the existing native reviewer launch path when independent review is assigned; no new slash-command flag is required.

Return the assigned artifact/result, relevant evidence, unresolved decisions or limitations, and the next human decision if one is needed. Keep this proportional to the work.
