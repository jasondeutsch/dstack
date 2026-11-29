# Package utilities

`npm run check` verifies vendored checksums, skill metadata, duplicate names, and configured command targets. `npm pack` runs the same checks. These commands perform no installation, model calls, or remote requests.

`npm run setup:subagents` fetches reviewed badlogic source into the ignored local dependency directory and links its native CLI locally. `npm run check:subagents` verifies the source, CLI link, and tmux availability. Neither changes global Pi settings. The extension only loads upstream and adds the local CLI directory to Pi's process PATH.

These scripts are operator/package utilities. Agent-called helpers remain bundled with their owning skills. Subagent lifecycle commands are supplied by badlogic, not this scripts directory.
