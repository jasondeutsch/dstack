# Sources and maintenance

[Machine-readable source records](vendor/sources.json) contain reviewed commits, included paths, omitted upstream tests/fixtures, and patches. [Vendor checksums](vendor/manifest.json) detect accidental changes after review.

| Source | Included | Runtime use |
| --- | --- | --- |
| [Addy Osmani agent-skills](https://github.com/addyosmani/agent-skills) | All 26 skills and 10 command sources; helpers/references, persona files, and MIT license | Default engineering methods; persona files available through native --file. |
| [pstack](https://github.com/cursor/plugins/tree/main/pstack) | All 59 skill directories with runtime resources and MIT license | Dstack-selected supplements and explicit reference selection; original swarm/arena entries deferred. No plugin hooks, automations, or global setup. |

Addy and pstack versions are recorded internally for reproducibility. Users install this package normally; setup never asks them to check out those commits.

The pstack help skill's links to omitted product documentation point to the reviewed upstream revision. Its show-me-your-work example uses an explicit project path so an illustrative script is not mistaken for a missing bundled helper. Other vendored skill bodies are unchanged. Upstream tests/fixtures are omitted; no repository test suite is added. These are source bundles, not claims that every upstream tool integration works in Pi.

Our worktree-status, project-verification, ci-diagnostics, and performance-measurement bundles are portable copies of this repository's shared skills, including their original notices/resources. Shared root skills remain canonical. Refresh these copies deliberately after changes; do not replace them with links outside this package.

Dstack's wrappers read Addy's complete command compositions from the configured command catalog; they are not reconstructed from their primary skills. Users can also invoke individual Addy skills using Pi’s native skill commands. `commands.json` is generated from those sources by `scripts/sync-upstream-commands.py`; --check verifies exact parsed prompt equality. Runtime uses JSON and needs no TOML package. Direct dispatch adds argument expansion and a shared Pi execution note. Dstack adds the local composition and scope customizations documented in its shared policy; vendored prompts remain unchanged. Command generation is a maintainer operation requiring Python 3.11+, not a setup prerequisite.

The pstack architecture, impact, explanation, and rationale skills are loaded directly by Pi for native `/skill:<name>` invocation. The former rewritten local adapters were removed. The shared `extensions/pi-compatibility.md` translates harness operations while leaving source methods unchanged.

## Update deliberately

1. Fetch the chosen upstream revision in a separate checkout; inspect changes before copying.
2. Copy the listed resource paths, retaining licenses and excluding upstream test suites/fixtures. Preserve helper permissions. Follow any new referenced resources.
3. Review naming, context cost, scripts, permissions, tools, and platform assumptions. Keep Addy as the default; do not automatically advertise pstack's meta-skills.
4. Reapply only the documented compatibility patches. Update sources.json and regenerate vendor/manifest.json with SHA-256 for each vendored file except the manifest itself.
5. Run `npm run check`, load the package through Pi, and exercise changed behavior in disposable workspaces before accepting the update. Installation and startup never update upstream automatically.

The skill catalog offers explicit access to pstack methods but does not translate its entire Cursor harness. Cloud agent behavior, Cursor model rules, Claude Agent Teams, and browser MCP are not implemented in this pass.

## Fetched persistent backend

[badlogic/pi-subagent](https://github.com/badlogic/pi-subagent) is recorded separately in [dependencies.json](dependencies.json), with reviewed revision and source hashes. It is fetched into ignored `.dependencies/pi-subagent` by an explicit setup command. It is not part of vendor/manifest.json or npm archives: no license file or package license declaration was present at the reviewed revision.

The adapter loads upstream without patching its files. Its lifecycle UI and control bridge remain upstream behavior. A local symlink exposes upstream's native CLI. SDLC adds no role registry, tool policy wrapper, or execution runner. Command/source configuration lives in config.json; skill names and descriptions are read from the skill metadata.

For updates, inspect upstream changes and licensing, update dependencies.json from the reviewed source, then explicitly replace the local checkout. Recheck CLI flags, metadata, lifecycle, and Pi loading. Startup never fetches or updates this dependency.

## Our swarm and arena methods

SDLC owns the local swarm/arena skills and their engineering coordination instructions. pstack's [swarm](https://github.com/cursor/plugins/tree/main/pstack/skills/swarm) and [arena](https://github.com/cursor/plugins/tree/main/pstack/skills/arena) are prior art for parallel contributions and competing-candidate synthesis. These local implementations do not load the upstream skill bodies. The unchanged vendored originals remain reference material, with their existing source/license records.

The workspace helper is bundled with swarm and shared by arena within this package. It provisions comparable Git workspaces and captures source evidence; badlogic remains the only subagent execution backend. No additional extension-specific routing is required: direct command bindings are configuration.

## Dstack composition

The original wrappers live together in [skills/dstack](skills/dstack). They share [one composition policy](skills/dstack/dstack-operator/references/composition.md) and read the installed Addy/pstack methods on demand. The shared commit policy explicitly composes Addy's Git skill with our Conventional Commits requirements. Upstream files and checksum records are unchanged. The former standalone `sdlc-operator` is replaced by `dstack-operator`; use `/operator` or `/skill:dstack-operator`.

When updating upstream, check both the catalog's prompt fidelity and the wrappers' assumptions: command names/modes, supporting skill names, artifact defaults, and permissions. Refresh the composition only where upstream changes require it. Pi discovers the nested skill directories through the existing `./skills` manifest entry; the dstack source in config makes them independently searchable and addressable without installing a second copy.
