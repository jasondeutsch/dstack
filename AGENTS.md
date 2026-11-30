# Agentic Software Engineering Toolkit

This repository contains reusable engineering methods and workflow scenarios. Start with README.md and preserve the distinction between them.

- Root scripts/ contains documented operator/CI utilities. Keep reusable agent helpers skill-bundled; operator entry points can delegate to the same implementation.
- Shared methods and agent-called helpers belong in skills/<name>/, with scripts bundled beside their owning skill.
- Factory-only configuration, dependencies, agents, hooks, and installers belong in workflows/factory/.
- The paused custom Pi workflow belongs in workflows/zxe/. The portable upstream-based Pi workflow and its vendored resources belong in workflows/sdlc/; interview material belongs in workflows/interview/.
- Use neutral technical language in repository-authored documentation. Name components and responsibilities explicitly; avoid first-person narration ("we", "our") and conversational development history. Preserve upstream wording in vendored sources and first-person wording in quoted user examples where needed.
- Keep one canonical document per purpose. Repair relative links, imports, and skill symlinks when moving files.
- Do not add a repository test suite. Exercise changed helpers in disposable temporary workspaces; check syntax, links, and observable behavior appropriate to the change.
- Preserve source attribution, reviewed revisions, and required license notices for borrowed material.
- Do not install these skills globally, change credentials, start Factory services, or modify another project as a side effect of maintaining this repo.

Workflow AGENTS.md.template files are opt-in target-project examples. They do not define the policy for editing this repository and must not be installed over existing project guidance.
