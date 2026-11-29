# Human-led Pi package

Task context and shared engineering skills for human-directed Pi sessions. The command name defaults to `zxe`; the implementation does not depend on that branding. No Factory/Fabric service is required.

## Build and load

From this source directory:

```sh
npm run build
```

The build copies the configured shared root skills and human-led templates into ignored `resources/`. Root skills and workflow templates remain canonical; do not edit generated copies. Rebuild after changing them. No runtime npm dependencies or npm install are needed; Pi supplies its extension API.

Configure the package once for automatic loading:

```sh
pi install /absolute/ai-eng/workflows/zxe/pi
pi list
```

This operator command adds one entry to personal Pi settings (normally `~/.pi/agent/settings.json`), preserving existing configuration. From any project or worktree, launch plain `pi`; `/zxe help`, prompt shortcuts, and packaged skills are available without `-e` or individual skill flags. Restart existing sessions or use `/reload` after installation.

Keep the checkout at the installed absolute path. Use `pi remove /absolute/ai-eng/workflows/zxe/pi` to remove the entry; if the checkout moves, remove the old path and install the new one. Reuse existing credentials; the package never configures providers or models. An uncommitted project-local `.pi/settings.json` does not travel into a new worktree, so personal installation is the default for this workflow.

For a single invocation without persisting configuration:

```sh
pi -e /absolute/ai-eng/workflows/zxe/pi
```

Skills, scripts, assets, references, notices, prompts, and task templates are included in the package. `npm pack` rebuilds resources and creates a self-contained archive; it does not publish it. Archives can be unpacked and loaded as local Pi packages outside this checkout. The package is private while naming/distribution is unsettled. Source-build scripts intentionally require the source checkout; installed archives already have their resources.

Validated with Pi 1.0.3. Check your installed version's help before using a different release. Node 22.19+ is required. Worktree overview uses Python 3.10+; set `HUMAN_LED_PYTHON` if its executable is not `python3`. CI diagnostics additionally needs operator-provisioned GitHub CLI/authentication. Existing project tools remain project prerequisites.

## Commands

| Command | Effect |
| --- | --- |
| `/zxe new fix-empty-csv` | Preview and confirm a new `task/fix-empty-csv` branch, sibling worktree, and `docs/tasks/fix-empty-csv/{spec.md,plan.md,progress.md}`. Defaults to base `main`; accepts `--base <ref>` and `--path <path>`. |
| `/zxe open fix-empty-csv` | Select documents in the current worktree and record only the selection in the Pi session. With no ID, offer existing task directories. Does not switch cwd. |
| `/zxe status` | Reread selected documents and show actual Git state alongside recorded checkpoint claims and binding discrepancies. Without selection, show checkout state. |
| `/zxe worktrees` | Run the bundled read-only worktree-status helper and display its JSON snapshot. Does not switch sessions or select a task. |
| `/zxe checkpoint` | When idle with no queued messages, ask the agent to reconcile current files/evidence and update only the selected progress.md. This starts a model turn; it does not run new checks, declare completion, or authorize continuation. |
| `/zxe help [command]` | Show the overview or detailed usage, prerequisites, side effects, and examples for a command. |

Run `/zxe` alone for a described command overview and a first-task walkthrough. Use `/zxe help new` (or `/zxe new --help`) for a specific command's options, prerequisites, and side effects without running it. Completion suggestions include short descriptions.

`new`, `open`, and `checkpoint` require an idle session with no queued work. Creation requires an interactive confirmation; cancelling makes no workspace changes. Paths/branches are never adopted, reset, or force-reused. If scaffolding fails after Git creates the branch/worktree, the error reports what remains for inspection rather than deleting it automatically.

After `new`, start a fresh Pi session inside the new worktree, then `open` its task and supply the original brief. The original session stays in its original working directory. Local changes in the source checkout are not copied. New task scaffolding leaves design approval and task authorization unset.

## Prompt shortcuts

After opening a task, invoke the appropriate prompt or give your own assignment:

```text
/zxe spec
/zxe plan
/zxe review-design
/zxe implement P-001
/zxe review-code
```

These subcommands forward to the existing `/human-led-spec`, `/human-led-plan`, `/human-led-review-design`, `/human-led-implement`, and `/human-led-review-code` prompts respectively; the standalone prompt names remain available. Arguments to `implement` are passed through, including the P-ID and optional direction. The other aliases take no arguments. All require a selected task and an idle session; help remains read-only.

These are prompts, not stage transitions. They request reading the relevant skill methods and use Markdown in place of the shared authoring skills' HTML presentation defaults. No method is selected based on the model/provider. Use a fresh session for independent review, open the same task there, and pause the author yourself. The package does not restrict tools or schedule reviewers.

Before implementation, give explicit approval of the applicable spec/plan revisions. The implementation prompt assigns only its named P-ID under that approval, requires actual evidence, and stops for feedback. Prompt instructions are not deterministic enforcement or a filesystem sandbox.

Pi advertises the package's skills by metadata and loads full bodies on demand. Go guidance is included but relevant only to Go work. Project-specific verification skills remain in the target project, not in this package. A global package install makes methods available; it does not inject human-led task instructions into sessions without a selected task.

## Context and persistence

The footer shows the selected task. Selection stores only task ID, absolute worktree path, and branch in the Pi session. On session restoration/tree navigation, the extension revalidates that selection. Before each agent run, it adds fresh paths and a compact checkpoint summary; full design documents must be read when relevant. Status reports remain in the transcript without repeatedly accumulating in model context.

Spec, plan, and progress remain the task's durable records. Recorded approval, authorization, and session names are claims to reconcile, not verified execution state. There is no stage machine, dependency scheduler, approval ledger, automatic advancement, pause/resume controller, or cross-session writer lock. The extension does not enforce worktree boundaries for Bash or other tools.

Set `HUMAN_LED_COMMAND` before launching Pi to change the namespace, or change `humanLed.command` in package.json. Session-entry identity and standalone prompt names stay stable across that rename; aliases follow the configured namespace.

```sh
HUMAN_LED_COMMAND=myname pi
```

The package is implemented against Pi's [extension](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/extensions.md), [package](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/packages.md), and [skill](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/skills.md) interfaces. Borrowed skill methods and scripts retain their own source records and license notices inside resources/skills.
