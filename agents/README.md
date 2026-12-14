# Configurable SDLC execution profiles

**Status: design proposal.** This document does not introduce a profile resolver, change existing agent definitions, or alter the SDLC.

## Objective

Specialize the execution of an SDLC stage without creating an independently maintained agent for every combination of stage, technology, project, and harness.

Support Go, Rust, TypeScript (Node.js), and TypeScript (React) initially. Each stage has a configurable pool of eligible execution profiles. The user or coordinating LLM selects from that pool. A lightweight classifier (System 1) may eventually replace model-based selection without changing the profile format or execution contract.

The proposed pattern is inspired by [LangChain Deep Agents harness profiles](https://docs.langchain.com/oss/python/deepagents/profiles): reusable base configurations, explicit overrides, and deterministic field-by-field merging. Deep Agents resolves profiles by model/provider; dstack would resolve them by stage and engineering assignment.

## Preserve the existing layering

The operator and SDLC skills remain the authoritative workflow. Profiles are configuration overlays, not agents with independent methodologies or replacements for the stage skills.

```text
Operator (controller + operator skill)
  |
  +-- Shared SDLC composition and lifecycle guidance
       |
       +-- Canonical stage skill (spec | plan | build | review)
            |
            +-- Selected execution profile
                 |
                 +-- Specialist skills, permitted tools, verification
```

The layering describes responsibilities, not separate mandatory model calls. Profile resolution occurs in the controller or execution entry point before dispatch; the resulting agent applies the existing method and its specialization.

| Layer | Responsibility |
| --- | --- |
| [Operator controller](../operator/controller.ts) | Select the next authorized stage, validate the workspace, dispatch execution, and enforce stopping points. |
| [Operator skill](../skills/dstack/dstack-operator/SKILL.md) | Manage task context, worktrees, artifacts, and handoffs. |
| SDLC skill layer | Retain the shared [composition guidance](../skills/dstack/dstack-operator/references/composition.md) and the existing specification, planning, build, and review methods. No new umbrella skill is required. |
| Execution profile | Supplement a stage with domain expertise and execution configuration. |
| Harness adapter | Translate the resolved configuration into the active harness's native mechanisms. |

The [build](../skills/dstack/dstack-build/SKILL.md) and [review](../skills/dstack/dstack-review/SKILL.md) skills continue to define their respective methods. A profile cannot bypass the stage, remove mandatory instructions, authorize a subsequent stage, or turn review into source repair. Generic workflows and direct skill invocation remain supported without a specialization.

## Proposed structure

```text
agents/
  README.md
  stages/                  # Shared base stage configurations
    spec.yaml
    plan.yaml
    build.yaml
    review.yaml
  profiles/                # Portable specialization overlays
    general.yaml
    go.yaml
    rust.yaml
    typescript-node.yaml
    typescript-react.yaml
  catalog.yaml             # Profile IDs and stage eligibility

pi/                        # Existing Pi adapter and native profiles
claude/                    # Existing Claude adapter and native agents
skills/                    # Canonical local skills
vendor/                    # Canonical reviewed upstream skills
```

These paths are illustrative, not implemented. Shared configuration contains no Pi or Claude-specific tool names, paths, commands, or model IDs. Harness-specific bindings remain in their respective integration directories. Reference existing skills by stable source-qualified IDs from the [source catalog](../config/sources.json); do not duplicate their content in profile files.

The [capability plugin proposal](../plugins/README.md) remains a separate design exploration. Agent Plugins may be useful later as a distribution mechanism, but profile resolution does not require a plugin runtime, package installation, or dynamic plugin activation.

## Configuration examples

All examples below are illustrative. The schema and configuration file discovery rules require an explicit implementation decision.

### Base stage

```yaml
id: build
required_skills:
  - dstack:dstack-build
  - addy:incremental-implementation
  - addy:test-driven-development
  - local:project-verification
tools: [read, search, edit, shell]
```

These fields represent the generic method and its baseline capabilities. The existing stage skill remains the source of truth for required engineering behavior; configuration references it instead of copying its instructions.

### Specialization overlay

```yaml
id: typescript-react
description: React and TypeScript UI implementation and verification.
stages:
  build:
    add_skills:
      - addy:frontend-ui-engineering
    add_tools: [browser, visual-evaluation]
    verification:
      - project-checks
      - browser-render
  review:
    add_skills:
      - addy:accessibility-engineering
      - addy:browser-testing-with-devtools
    add_tools: [browser]
    verification:
      - browser-interaction
      - accessibility
```

A profile can specialize multiple stages, but only the selected stage's configuration is applied. Profiles may introduce task-specific optional capabilities, such as visual comparison when an approved reference is present. Requirements that cannot be executed must be surfaced rather than reported as passing.

### Project-selected pools

```yaml
stages:
  spec:
    profiles: [general]
    default: general
  plan:
    profiles: [general, typescript-react]
    default: general
  build:
    profiles: [general, go, rust, typescript-node, typescript-react]
    default: general
  review:
    profiles: [general, go, rust, typescript-node, typescript-react]
    default: general
```

Projects may restrict the available pool or choose a default. The project configuration cannot weaken mandatory SDLC or harness permission requirements. Use a single selected specialization per execution initially. For mixed-language tasks, select the appropriate profile per scoped assignment or use the general profile with relevant specialist skills. Composition of several overlays can be considered after practical use demonstrates the need.

## Selection and resolution

1. The controller determines the authorized stage using the existing lifecycle rules; readiness questions and pending approvals remain read-only.
2. Construct the eligible pool from the catalog, stage and project configuration. Provide short descriptors (ID, description, applicable stages and capabilities) to the selector, not full skill bodies.
3. Accept an explicit user selection first, otherwise allow the coordinator to propose a profile from the pool. Use the configured default when appropriate; surface ambiguous or invalid selections rather than silently changing scope.
4. Validate the selection and resolve the base stage, selected overlay and project configuration into a single immutable execution configuration. Resolve canonical skill references and logical tool requirements.
5. Translate the configuration through the active harness adapter; confirm required capabilities and authority before starting. Preserve workspace, task record, and approval checkpoint.
6. Record the selected profile and configuration revision, effective capabilities, harness, model when known, and verification evidence in the task record.

The selector may be probabilistic; selection validation, merge behavior, provisioning decisions, and stage progression remain deterministic. A future classifier consumes the same compact catalog and assignment context and returns the same profile ID. It does not acquire permission to execute work.

### Merge semantics

| Field | Proposed rule |
| --- | --- |
| Mandatory stage skills and instructions | Preserved and applied before specialist guidance; cannot be removed. |
| Additional skills | Union, deduplicate by canonical ID. |
| Specialist instructions | Append to the stage method; cannot override its constraints. |
| Requested tools | Union, then intersect with authorized stage, project and harness capabilities. |
| Denied tools | Union; denial takes precedence. |
| Model preference | Project override, then profile preference, then base default; resolve via harness bindings. |
| Verification requirements | Union; preserve applicable mandatory checks and report missing evidence. |
| Execution limits | Most restrictive applicable bound wins. |
| Conflicting or unknown values | Reject or pause for reconciliation; never silently ignore a required capability. |

A configuration request is not a permission grant. Project or profile settings cannot broaden authority beyond the assignment or bypass review restrictions. Model tool restrictions are not a replacement for process or filesystem isolation.

A shared interface can be introduced without coupling to either harness:

```typescript
selectableProfiles(stage, projectConfig): ProfileDescriptor[]
resolveProfile(stage, profileId, projectConfig): ResolvedStageConfig
```

Profile selection and configuration resolution are separate from dispatch. Do not persist mutable run state inside a reusable profile or change global configuration as a side effect of selecting it.

## Pi and Claude portability

Both adapters consume the same resolved profile. The portable format describes intent and required capabilities; only adapters understand how to provision tools and skills.

| Requirement | Pi | Claude Code |
| --- | --- | --- |
| Preserve stage entry point | Existing SDLC extension and stage profile | Existing operator hook, launcher and native stage agent |
| Specialist context | Resolve selected canonical skill paths and configure the stage session or subagent | Resolve the same canonical paths and supply the selected stage instructions/resources |
| Read/search/edit | Map logical capabilities to Pi's native tool names | Map to Claude's native tool names |
| Browser or evaluator | Provision explicitly approved local tools or MCP adapter configuration | Provision explicitly approved MCP servers and scoped tool allowances |
| Model selection | Resolve an optional portable model alias through Pi provider configuration | Resolve the alias through Claude-supported model configuration |
| Review isolation | Preserve independent review where required and restrict source writes | Preserve fresh read-only review and restrict source writes |

The [Pi profiles](../pi/profiles/) already include static skill and tool lists. In particular, the build profile currently lists multiple Go skills. A later implementation can move language-specific choices into the Go overlay while preserving the generic stage skill and non-language-specific methods.

The [Claude agents](../claude/agents/) already reference canonical stage skills and declare native tools. Claude's controlled child execution excludes MCP by default. A profile that requests browser capabilities would require a narrowly authorized stage-specific MCP configuration, not a blanket removal of restrictions.

Prefer provisioning the resolved configuration before a fresh stage session starts. Where Pi executes a stage inside an existing session, verify that context and tool restrictions can be applied and restored safely; otherwise use an appropriately configured fresh session. Neither harness should require dynamically changing installed plugins or editing persistent user settings. Verify the actual CLI/extension capabilities before choosing concrete adapter APIs. If a required capability is unavailable in a harness, stop or report an evidence gap according to the stage policy.

Both adapters should preserve direct stage invocation and existing controller behavior with the general profile. Native definitions remain harness-specific representations of the same stage contract, not independently authored domain alternatives.

## Initial implementation sequence

1. Define a small portable schema, profile catalog, stage pools, and deterministic resolver. Establish a general profile that reproduces existing behavior.
2. Implement explicit profile selection and coordinator selection from compact descriptors. Validate selection against the stage pool; defer a separate classifier.
3. Pilot Go using existing Go skills and structural-search rules. Verify that selecting another profile does not unconditionally load Go-specific instructions.
4. Integrate both Pi and Claude adapters and exercise direct, operator-controlled, and independent-review execution in disposable workspaces. Verify permission preservation and task continuation across harnesses.
5. Add Rust, Node.js and React profiles incrementally, reusing existing methods and project-native verification. Add specialized browser and visual refinement only after scoped provisioning works.

Acceptance: identical shared input produces the same resolved profile on both harnesses; each adapter applies the existing stage method, loads the selected specialist context, grants only authorized tools, and returns evidence at the existing checkpoint. Adding a new domain profile should not require controller changes.
