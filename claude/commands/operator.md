---
description: Run one authorized SDLC stage using the dstack operator controller.
---

The dstack operator hook handles this command before the model runs. If the hook is unavailable, report the missing controller and return control. The controller can also be invoked directly from the target worktree using `node "${CLAUDE_PLUGIN_ROOT}/claude/operator.ts" "<assignment>"`.

$ARGUMENTS
