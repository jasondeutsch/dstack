// Shared command descriptions for in-session help and completion hints.
export const promptAliases = [
  {
    name: 'spec', usage: 'spec', prompt: 'human-led-spec',
    summary: 'Investigate and draft the specification; stop for scope review.',
    overview: 'Starts the existing specification prompt for the selected task.',
    details: ['Writes spec.md and recorded investigation progress; does not implement or approve design.'],
    examples: ['spec'],
  },
  {
    name: 'plan', usage: 'plan', prompt: 'human-led-plan',
    summary: 'Draft the design and verifiable implementation tasks.',
    overview: 'Starts the existing planning prompt against the selected specification.',
    details: ['Writes plan.md and updates progress; does not implement, approve design, or start a review.'],
    examples: ['plan'],
  },
  {
    name: 'review-design', usage: 'review-design', prompt: 'human-led-review-design',
    summary: 'Review the specification and plan without editing them.',
    overview: 'Use a fresh reviewer session for independent findings against the original brief.',
    details: ['Returns findings without editing design/source or granting design approval.'],
    examples: ['review-design'],
  },
  {
    name: 'implement', usage: 'implement <P-ID> [direction]', prompt: 'human-led-implement',
    summary: 'Implement one assigned task under your explicitly approved design, then stop.',
    overview: 'Pass a P-ID such as P-001. The prompt preserves the existing approval and one-task feedback rules.',
    details: ['Requires a P-ID. The prompt asks the agent to reconcile explicit design approval and prerequisites, implement that task, verify it, and update progress.md.', 'May edit assigned source and run checks. It does not authorize another task, approve a changed design, commit, or advance automatically. Additional direction is forwarded to the existing prompt.'],
    examples: ['implement P-001', 'implement P-002 preserve existing API behavior'],
  },
  {
    name: 'review-code', usage: 'review-code', prompt: 'human-led-review-code',
    summary: 'Review source changes and acceptance evidence without repairing source.',
    overview: 'Use a fresh reviewer session; the prompt permits relevant assigned checks and returns evidence-backed findings.',
    details: ['Does not repair source, edit task documents, commit, or grant acceptance. Verification commands may have side effects; the prompt is not a sandbox.'],
    examples: ['review-code'],
  },
].map(alias => ({ ...alias, details: [
  'Requires a selected task, an idle session with no queued messages, and a configured model/provider. Provide the original brief before authoring or review.',
  `Starts a model turn through the existing /${alias.prompt} prompt. It is an alias, not a workflow transition.`,
  ...alias.details,
] }));

export const commands = [
  {
    name: 'new',
    usage: 'new <slug> [--base <ref>] [--path <worktree>]',
    summary: 'Create a new task branch, worktree, and Markdown task documents.',
    overview: 'Previews the proposed workspace and asks for confirmation. Then start a fresh Pi session in the printed directory; this session stays where it is.',
    details: [
      'Run from a Git project with a committed starting point. Requires an idle session, no queued messages, and an interactive confirmation.',
      'The slug becomes the task ID and branch name: fix-empty-csv creates task/fix-empty-csv. Use lowercase letters, digits, and hyphens, up to 64 characters.',
      '--base <ref>: starting Git revision; defaults to main. Pass the actual branch if the project uses another base.',
      '--path <worktree>: new worktree directory, relative to the current worktree root or absolute. Defaults to a sibling named <project>-<slug>. Quote paths containing spaces; their parent directory must exist.',
      'Writes a new branch/worktree and docs/tasks/<slug>/spec.md, plan.md, and progress.md. Existing branches/paths are refused. Uncommitted source changes are not copied.',
      'Follow the printed cd/launch instructions, then select the task with open. Creation does not approve a design or begin implementation.',
    ],
    examples: ['new fix-empty-csv', 'new fix-empty-csv --base develop --path "../csv task"'],
  },
  {
    name: 'open',
    usage: 'open [task-id]',
    summary: 'Select an existing task in this session\'s current worktree.',
    overview: 'Reads its spec, plan, and progress, checks the workspace/branch, and supplies task context to later prompts. With no ID, offers a task picker.',
    details: [
      'Start Pi inside the worktree containing docs/tasks/<task-id>/. All three documents must exist: spec.md, plan.md, progress.md.',
      'Requires an idle session with no queued messages. With no ID, interactive mode offers available task directories; otherwise supply the ID explicitly.',
      'Saves only the task selection in the Pi session and shows binding discrepancies. It does not change directories, switch branches, edit task documents, or assign work.',
      'After selection, provide the original brief or your next explicit assignment. Read and reconcile any reported discrepancy before editing.',
    ],
    examples: ['open fix-empty-csv', 'open'],
  },
  {
    name: 'status',
    usage: 'status',
    summary: 'Inspect this checkout and the selected task\'s recorded checkpoint.',
    overview: 'Shows branch, HEAD, local changes, recorded approvals/assignment, and binding warnings. Without a selected task, shows checkout state only.',
    details: [
      'Rereads Git and selected task documents each time. A valid Git worktree is required; task selection is optional.',
      'The checkpoint reports what was recorded, not verified approval, agent liveness, or permission to continue. No model request or task-file write is made.',
    ],
    examples: ['status'],
  },
  {
    name: 'worktrees',
    usage: 'worktrees',
    summary: 'See tasks and local changes across this repository\'s worktrees.',
    overview: 'Shows a read-only snapshot of branches, dirty state, and recorded task checkpoints. It does not switch sessions or choose the next task.',
    details: [
      'Requires Git and Python 3.10+. Select a different Python executable with HUMAN_LED_PYTHON before launching Pi when necessary.',
      'Inspects registered worktrees of the current repository and docs/tasks/*/progress.md. Reports unavailable worktrees, ambiguous checkpoints, and workspace/branch mismatches.',
      'Does not inspect live processes/ports, interview task.md files, or Factory execution state. No model request, workspace mutation, or task authorization is made.',
    ],
    examples: ['worktrees'],
  },
  {
    name: 'checkpoint',
    usage: 'checkpoint',
    summary: 'Ask the agent to update the selected task\'s handoff in progress.md.',
    overview: 'Starts a model turn to reconcile current files with existing evidence. Use before ending a session or handing work to another agent.',
    details: [
      'Requires a selected task with a consistent worktree/branch binding, an idle session, no queued messages, and a configured model/provider.',
      'Asks the agent to update only progress.md: preserve supplied human decisions and useful evidence, record actual changes/results, unresolved findings, and next action.',
      'Unverified claims stay unverified. The request prohibits new implementation, verification runs, requirements changes, commits, or automatic advancement.',
      'Review the resulting handoff yourself. This is an agent assignment, not a deterministic file operation or a new approval.',
    ],
    examples: ['checkpoint'],
  },
  {
    name: 'help',
    usage: 'help [command]',
    summary: 'Explain commands, prerequisites, examples, and side effects.',
    overview: 'Run the namespace alone for this overview, or name a command for full usage. Help does not start an agent run or change files.',
    details: ['Use help <command> or <command> --help to inspect an operation before running it.'],
    examples: ['help new', 'open --help'],
  },
  ...promptAliases,
];

export function commandHelp(namespace, topic) {
  if (topic) {
    const command = commands.find(item => item.name === topic);
    if (!command) throw new Error(`Unknown help topic ${topic}. Use /${namespace} help.`);
    return [
      `## /${namespace} ${command.usage}`,
      command.summary,
      ...command.details.map(text => `- ${text}`),
      '### Examples',
      '```text',
      ...command.examples.map(example => `/${namespace} ${example}`),
      '```',
    ].join('\n\n');
  }
  return [
    '## Tasks, workspaces, and context',
    ...commands.filter(command => !command.prompt).map(command => `### /${namespace} ${command.usage}\n${command.summary}\n\n${command.overview}`),
    '## Start here',
    `For a new task, create its workspace, then launch Pi inside the printed directory and open the task. For existing work, start inside its worktree and use open.`,
    `\`\`\`text\n/${namespace} new fix-empty-csv\n\`\`\``,
    `After starting Pi in the new worktree:\n\n\`\`\`text\n/${namespace} open fix-empty-csv\n\`\`\``,
    '## Engineering prompts',
    'After opening a task and providing the brief, use these prompts or give your own explicit assignment:',
    promptAliases.map(alias => `- \`/${namespace} ${alias.name === 'implement' ? 'implement P-001' : alias.name}\` — ${alias.summary} (also \`/${alias.prompt}${alias.name === 'implement' ? ' P-001' : ''}\`).`).join('\n'),
    'Use a fresh reviewer session for independent review. You supply design approval and decide when work continues; these commands do not run a workflow for you.',
  ].join('\n\n');
}
