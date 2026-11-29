# Package utilities

`npm run check` calls `check-package.mjs` to verify vendored checksums, bundled roles, skill metadata, duplicate names, execution limits, and portability. `npm pack` invokes the same check. It performs no installation, model calls, or remote requests.

This is an operator/package utility, not an agent method. Agent-called helpers are bundled inside their owning skill. The subagent runner is extension implementation under `extensions/subagents/`.

`npm run setup:subagents` explicitly fetches the reviewed badlogic source into the ignored local dependency directory; `npm run check:subagents` verifies its hashes and tmux availability. Neither changes global Pi settings. The agent-facing role-aware CLI is bundled in `skills/pi-delegation/scripts/`, rather than this operator directory.
