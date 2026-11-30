# Package utilities

`npm run check` verifies vendored checksums, skill metadata, duplicate names, and configured command targets. `npm pack` runs the same checks. These commands perform no installation, model calls, or remote requests.

Subagent execution is supplied by the separately installed `pi-subagents` Pi package. Install it using the native package manager as documented in [setup](../SETUP.md#subagent-setup). This directory provides no subagent loader, CLI shim, or backend installer. Agent-called helpers remain bundled with their owning skills.

`python3 scripts/sync-upstream-commands.py --check` verifies generated command prompts against the vendored TOML (Python 3.11+ for maintainers). Without --check it regenerates commands.json and its checksum after reviewed upstream updates. It never fetches sources or changes prompt content.
