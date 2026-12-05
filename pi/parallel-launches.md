# Parallel launches in Pi

Use the installed pi-subagents guide and tool schemas. Activate delegation with `subagents_enable` if that is the available activation tool. Check that selected profiles expose the necessary tools and any explicitly authorized nesting.

Launch independent children before waiting. Use `async: true`, fresh context, explicit `cwd`, and a distinct `output` path for each child. Supply absolute method and assignment paths so the children can read them with skill inheritance disabled.

~~~js
subagent({
  agent: "worker",
  task: "Read /absolute/run/parser-assignment.md and its assigned skill. Implement only that slice.",
  cwd: "/absolute/run/worktrees/parser",
  async: true,
  output: "/absolute/run/reports/parser.md",
  options: { context: "fresh" }
})
~~~

For swarm, give each child its complementary assignment and owned worktree. For arena, give every candidate the same objective, baseline, and criteria with distinct worktree and report paths.

Keep each run ID with its assignment. Observe it through the backend's wait and status controls. Inspect retained reports and worktree state before recovery. Steer a running child or resume a retained run only when its scope and workspace still apply. Confirm a writer has stopped before assigning another writer to that worktree. See [delegated results and recovery](compatibility.md#delegated-results-and-recovery).
