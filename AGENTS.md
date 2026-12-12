# dstack

This repository contains the dstack SDLC toolkit and its coding agent integrations. Start with README.md and setup.md. Use the relevant harness guide for installation and execution details.

- Keep the complete local skill library in skills/ and reviewed upstream sources in vendor/. The dstack composition skills remain grouped in skills/dstack/. Maintain one canonical local copy per skill.
- Keep reusable prompt content in prompts/ and the shared source catalog in config/sources.json. Keep harness-specific commands, profiles, configuration, and tool guidance in the corresponding integration directory (pi/ or claude/).
- Place local language skills directly under `skills/coding-<language>-<topic>/`. Use the same `coding-<language>-<topic>` value in `SKILL.md` frontmatter. Use a lowercase language identifier and a hyphenated skill or library name.
- Root scripts/ contains documented operator/CI and package-maintenance utilities. Agent-called helpers belong beside their owning skill.
- Factory and interview workflows live outside this repository. Do not reintroduce scenario directories or their dependencies into dstack.
- Use neutral technical language in repository-authored documentation. Name components and responsibilities explicitly; avoid first-person narration and conversational development history. Preserve upstream wording and necessary quoted user examples.
- Keep one canonical document per purpose. Repair local links, imports, manifest paths, and sibling skill consumers when moving files.
- Do not add a repository test suite. Exercise changed helpers in disposable workspaces and run appropriate syntax, link, package, and Pi-loading checks.
- Preserve source attribution, reviewed revisions, and required license notices.
- Put skill-specific source attribution and resource links in `RESOURCES.md` beside `SKILL.md` when needed. Link to the applicable license notice from that file.
- Do not install globally, change credentials/personal Pi settings, start services, or modify other projects as a maintenance side effect. Explicitly requested moves and updates to their dependent references are within scope.

The target-project template docs/examples/AGENTS.md.template is opt-in guidance.
