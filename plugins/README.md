# Dstack capability plugins

**Status: proposal only.** No plugin loader, resolver, package migration, or harness changes are implemented by this document.

## Objective

Keep dstack's specification, planning, build, and review lifecycle consistent while adapting the engineering skills, tools, and verification requirements to the assigned task. A Go backend change, React interface, database migration, or security-sensitive change may require different capabilities. A mixed assignment may require several.

Use the [Agent Plugins 1.0 specification](https://agent-plugins.org/specification) as the portable package format rather than inventing a replacement for Agent Skills or MCP. Dstack adds lifecycle-aware selection, stage-specific permissions, and evidence requirements. Keep the existing [shared operator controller](../operator/controller.ts) and harness integrations.

## Prior art

| Reference | Relevant pattern |
| --- | --- |
| [Agent Plugins](https://agent-plugins.org/) | Portable plugin metadata, Agent Skills, and MCP server configuration; client-specific behavior remains outside the portable core. |
| [Kiro Powers](https://kiro.dev/docs/powers/) | Packages relevant instructions and tools for on-demand activation rather than loading every available tool. |
| [OpenHands skill triggers](https://github.com/OpenHands/software-agent-sdk/blob/main/openhands-sdk/openhands/sdk/skills/trigger.py) | Keyword, task, and file-path triggers for selecting context. |
| [GitHub Spec Kit customization](https://github.com/github/spec-kit/blob/main/docs/how-to/customization.md) | Composable extensions, presets, and workflow steps. |
| [pi-agent-plugins](https://github.com/BlockedPath/pi-agent-plugins) | Community Agent Plugins 1.0 loader for Pi, with MCP integration through [pi-mcp-adapter](https://github.com/nicopreme/pi-mcp-adapter). |

The Agent Plugins specification does not prescribe automatic activation, build loops, or SDLC gates. Kiro implements its own activation behavior, and the Pi community loader documents explicit enablement and reload. Neither mechanism should be assumed to provide dstack's per-task provisioning or review policies.

## Architecture

```text
Assignment, acceptance criteria, planned or changed files
                          |
                  Capability resolver
                          |
          Selected plugin IDs + versions + reasons
                          |
                  Shared SDLC controller
                   /                    \
           Build capabilities      Review capabilities
                   \                    /
               Harness-specific provisioning
                   /                    \
                  Pi                 Claude Code
```

A capability plugin is a reusable domain bundle, not a separate SDLC agent or competing lifecycle. Plugins compose additively. The existing build and review methods remain responsible for their generic responsibilities, including scope, correctness, verification, and stopping points.

### Package layout

A future package may have this structure:

```text
plugins/
  go/
    plugin.json
    skills/
    mcp.json             # optional
    dstack.json         # proposed dstack-specific lifecycle policy
  react/
  browser/
  visual-fidelity/
  accessibility/
```

The portable distribution uses the standard root `plugin.json`, immediate `skills/<name>/SKILL.md` directories, and optional root `mcp.json`. A separate dstack-specific policy file avoids assigning unsupported semantics to standard manifest fields. Its format and validation remain to be designed.

Canonical skill sources remain in [skills/](../skills/) and [vendor/](../vendor/). Package assembly should include the required skill files, supporting references, attribution, and licenses without maintaining independently edited copies or using links that escape a distributable package. A portable client can consume the skills and MCP servers without implementing dstack's additional policies.

### Capability resolution

Resolve plugins for the assignment, not the entire repository. Consider:

- Requested outcome and accepted specification or plan.
- Target files and actual changed paths, project manifests, and relevant dependency boundaries.
- Acceptance criteria, such as matching a mockup, exercising browser interactions, or validating migration recovery.
- Project-selected capabilities, available tools, trust decisions, and execution authorization.

The model can propose task classifications or additional capabilities. A deterministic resolver validates them against the catalog and project policy; keyword matches alone do not establish applicability or authority. For example, a Go and React monorepo does not require Go-specific checks for a CSS-only assignment.

Resolve an initial set before implementation, record selected plugin IDs, revisions, reasons, and required evidence in the task record, and reassess when affected files or risks change. Review reconciles the actual candidate against that recorded set and adds applicable checks; it must not silently drop a required gate. A missing required tool or unresolved scope is an evidence gap or blocker, not a passing result.

Plugins may declare dependencies and conflicts. Compose skills and authorized capabilities without duplicating them, apply the more restrictive permission when policies overlap, and report incompatible requirements before dispatch. Additional capabilities must not grant authority to advance another SDLC stage.

### Stage-specific policy

The following is an illustrative policy, not a committed schema or executable configuration:

```json
{
  "id": "visual-fidelity",
  "activation": {
    "requires": ["ui-change", "reference-mockup"]
  },
  "build": {
    "capabilities": ["browser-render", "screenshot", "visual-evaluation"],
    "workflow": "visual-refinement",
    "maxIterations": 5
  },
  "review": {
    "capabilities": ["browser-test", "screenshot", "visual-evaluation"],
    "requiredEvidence": ["reference", "rendered-image", "comparison", "interaction-tests"]
  }
}
```

A selected capability is not itself a permission grant. The adapter must provision only the tools authorized for the role and assignment, subject to project/harness restrictions. Model tool allowlists are not operating-system isolation. Required commands or services run only with the applicable execution permissions and scoped workspace/runtime resources.

## Example: React UI from a reference mockup

The resolver selects React, browser, visual-fidelity, and accessibility capabilities. The planning stage records the reference, page states, acceptance criteria, viewport sizes, test data, and relevant visual tolerances.

Build uses the project's own framework and test commands, applies frontend skills, and performs a bounded refinement loop:

1. Implement the assigned UI using the project's components and design tokens.
2. Start the application in an isolated test environment using approved fixtures.
3. Render the defined page states and capture screenshots at the required viewport sizes.
4. Compare against the approved reference using deterministic geometry/image checks where appropriate and a vision-capable evaluator for design and semantic fidelity. Evaluate JEV only if the selected endpoint supports the required image inputs and meaningful structured results.
5. Correct the discrepancies and repeat until criteria pass or the iteration budget is exhausted. Preserve evidence; report unresolved differences rather than claiming pixel-perfect fidelity.

A screenshot regression baseline is distinct from an approved mockup. Do not update a baseline merely to make a failing check pass. Use stable layout, fonts, data, animation settings, and viewport conditions where reproducibility is required.

Independent review receives the exact candidate, reference, rendering conditions, and build evidence. It performs or requests independent browser interaction tests, responsive checks, accessibility inspection, console/network error checks, and visual comparison as applicable. Browser tests may interact with disposable application state but must not repair source or modify production data. When a read-only reviewer cannot execute a required check, arrange a separately authorized verification run or report the gap.

Existing upstream skills include [frontend UI engineering](../vendor/addy-agent-skills/skills/frontend-ui-engineering/SKILL.md), [browser testing](../vendor/addy-agent-skills/skills/browser-testing-with-devtools/SKILL.md), and [accessibility engineering](../vendor/addy-agent-skills/skills/accessibility-engineering/SKILL.md). Reuse them rather than rewriting equivalent methods.

## Harness integration

| Component | Proposed change |
| --- | --- |
| Shared operator/controller | Add capability resolution and evidence gates while retaining existing stage selection, workspace checks, and approval checkpoints. |
| Pi SDLC extension and subagents | Retain their orchestration and profiles; evaluate the community plugin loader and its MCP adapter as provisioning mechanisms. Verify that child sessions receive only the selected capabilities. Explicit reload and persistent MCP configuration are not sufficient for deterministic scoped execution. |
| Claude Code plugin and controller | Retain the [existing Claude integration](../claude/README.md), native packaging, hooks, agents, and launcher. Translate the selected portable plugin components to Claude's native skills and MCP configuration; replace the blanket child MCP exclusion only with a narrowly scoped allowlist where required. |
| Linear watcher | Reuse the resolver and stage policy for unattended build and review, preserving its authorization and candidate integrity checks. |
| MLflow | Retain the shared trace backend; consider recording selected plugin IDs, revisions, verification outcomes, and refinement iteration counts for evaluation. |

The Agent Plugins project's [compatible-client list](https://agent-plugins.org/compatible-clients) documents portable support in clients including Kiro, Codex, Cursor, VS Code, and OpenHands. Pi's cited loader is a community implementation; Claude Code uses its own plugin format. Neither requires replacing the current dstack integration packages.

MCP servers are executable dependencies or remote services. Discovery must not imply trust, installation, or unrestricted execution. Pin reviewed plugin revisions, validate manifests and containment, avoid persistent mutation of personal or project settings during task resolution, isolate browser/session data, and preserve existing permission decisions.

## Incremental implementation proposal

1. **Define the contracts:** plugin catalog, dstack policy metadata, resolution inputs and output, composition rules, and evidence requirements. Keep the portable manifest compliant with the standard.
2. **Pilot Go:** package existing Go skills and structural analysis/rules. Demonstrate that a Go-only task activates Go checks while an unrelated UI task does not.
3. **Pilot React and browser:** reuse existing frontend and accessibility skills and project-owned tests. Verify scoped browser provisioning in both build and review.
4. **Add visual fidelity:** implement the bounded render/evaluate/refine loop and independent visual and interaction verification. Assess evaluator capabilities and reproducible evidence before adopting an evaluator.
5. **Validate portability:** exercise direct and controller-owned stage execution, fresh subagents, Pi/Claude task continuation, Linear delivery, missing tools, and conflicting plugin policies. Confirm no unexpected MCP launches, unrelated domain context, or source changes during review.

No existing dstack extensions, profiles, manifests, skills, settings, or controller behavior change until an implementation is explicitly approved.
