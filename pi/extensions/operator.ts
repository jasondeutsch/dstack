import {checkpoints, checkWorktree, git, intents, lifecycles, operatorInstructions, parseAssignment, resolveStage, type Assignment, type Stage} from '../../operator/controller.ts';
export {resolveStage} from '../../operator/controller.ts';
import type {ExtensionAPI, ExtensionCommandContext} from '@earendil-works/pi-coding-agent';
import {Type} from 'typebox';

const intakeTool = 'dstack_operator_intake';
const gitTool = 'dstack_operator_git';
const readTools = new Set(['read', 'grep', 'find', 'ls']);

interface Run {
  assignment: Assignment;
  phase: 'intake' | Stage;
  prompt: string;
  originalTools?: string[];
  stage?: Stage;
  assessed?: boolean;
}

export function registerOperator(
  pi: ExtensionAPI,
  operatorSkill: string,
  stageSkill: (stage: Exclude<Stage, 'operations'>) => string,
  report: (message: string) => void,
) {
  let run: Run | undefined;

  function readOnlyTools(active: Run) {
    if (active.phase !== 'intake' && active.phase !== 'review') return;
    return [
      ...active.originalTools!.filter(name => readTools.has(name)),
      gitTool,
      ...(active.phase === 'intake' ? [intakeTool] : []),
    ];
  }

  function clear() {
    const previous = run;
    run = undefined;
    if (previous?.originalTools && readOnlyTools(previous)) pi.setActiveTools(previous.originalTools);
    return previous;
  }

  function dispatch(assignment: Assignment, phase: Run['phase']) {
    const prompt = phase === 'intake' ? assignment.brief
      : `Dstack operator assignment (${phase}):\n\n${assignment.brief}`;
    run = {assignment, phase, prompt};
    try {
      pi.sendUserMessage(prompt, {expandPromptTemplates: false});
    } catch (error) {
      clear();
      throw error;
    }
  }

  pi.registerTool({
    name: intakeTool,
    label: 'Resolve SDLC stage',
    description: 'Submit the observed intent and lifecycle state to the dstack operator controller. Use blocked for unresolved authority or conflicting evidence. Omit lifecycle for intents other than deliver.',
    defaultActive: false,
    parameters: Type.Object({
      intent: Type.Union(intents.map(intent => Type.Literal(intent))),
      lifecycle: Type.Optional(Type.Union(lifecycles.map(lifecycle => Type.Literal(lifecycle)))),
    }),
    async execute(_id, input) {
      if (run?.phase !== 'intake' || !run.originalTools) throw new Error('Operator intake is inactive.');
      if (run.assessed) throw new Error('Operator intake already received an assessment.');
      run.assessed = true;
      const stage = resolveStage(input.intent, input.lifecycle);
      if (!stage) {
        return {content: [{type: 'text', text: 'Return the read-only answer, evidence, or pending decision to the user.'}], details: {}};
      }
      run.stage = stage;
      return {
        content: [{type: 'text', text: `Selected ${stage}. The controller will dispatch it after intake settles.`}],
        details: {}, terminate: true,
      };
    },
  });

  pi.registerTool({
    name: gitTool,
    label: 'Inspect task Git state',
    description: 'Read Git state in the operator workspace. Status includes the worktree root, branch and HEAD. Diff covers tracked changes from HEAD or the specified base. Worktrees lists registered checkouts.',
    defaultActive: false,
    parameters: Type.Object({
      action: Type.Union([Type.Literal('status'), Type.Literal('diff'), Type.Literal('worktrees')]),
      base: Type.Optional(Type.String()),
    }),
    async execute(_id, {action, base}) {
      if (!run?.originalTools || !readOnlyTools(run)) throw new Error('Operator Git inspection is inactive.');
      const {cwd} = run.assignment;
      let output: string;
      if (action === 'worktrees') {
        output = git(cwd, 'worktree', 'list', '--porcelain');
      } else if (action === 'diff') {
        const revision = git(cwd, 'rev-parse', '--verify', '--end-of-options', `${base ?? 'HEAD'}^{commit}`);
        output = git(cwd, 'diff', '--no-ext-diff', '--no-textconv', revision, '--');
      } else {
        output = [
          git(cwd, 'rev-parse', '--show-toplevel', 'HEAD'),
          git(cwd, 'status', '--short', '--branch', '--untracked-files=normal'),
        ].join('\n');
      }
      return {content: [{type: 'text', text: output || '(no changes)'}], details: {}};
    },
  });

  pi.on('before_agent_start', event => {
    if (!run || event.messageType !== 'user' || event.prompt !== run.prompt) return;
    run.originalTools = pi.getActiveTools();
    const tools = readOnlyTools(run);
    if (tools) pi.setActiveTools(tools);
    const {assignment, phase} = run;
    const instructions = operatorInstructions(assignment, phase, operatorSkill, stageSkill,
      `Use ${intakeTool} to submit the assessment. If an executable stage is selected, finish intake immediately. Otherwise answer or return the pending decision.`);
    return {systemPrompt: `${event.systemPrompt}\n\n${instructions}`};
  });

  pi.on('tool_call', event => {
    if (!run?.originalTools) return;
    const tools = readOnlyTools(run);
    if (tools && !tools.includes(event.toolName)) {
      return {block: true, reason: `Operator ${run.phase} permits only read-only inspection tools.`};
    }
  });

  pi.on('agent_settled', (event, ctx) => {
    const completed = clear();
    if (!completed?.originalTools || event.aborted || completed.phase !== 'intake' || ctx.hasPendingMessages()) return;
    if (!completed.assessed) {
      report('Operator intake ended without a stage assessment. No stage was dispatched.');
      return;
    }
    if (!completed.stage) return;
    try {
      checkWorktree(completed.assignment);
      report(`Operator stage: ${completed.stage}. ${checkpoints[completed.stage]}`);
      dispatch(completed.assignment, completed.stage);
    } catch (error) {
      report(`Operator paused: ${error instanceof Error ? error.message : String(error)}`);
    }
  });

  pi.on('session_start', () => { clear(); });
  pi.on('session_shutdown', () => { run = undefined; });

  return (args: string, ctx: ExtensionCommandContext) => {
    if (!ctx.isIdle() || ctx.hasPendingMessages() || run) {
      ctx.ui.notify('Wait for the current run and queued messages to finish.', 'warning');
      return;
    }
    if (!ctx.model) {
      report('Select a Pi model before starting an operator assignment.');
      return;
    }
    try {
      const {assignment, stage} = parseAssignment(args, ctx.cwd);
      dispatch(assignment, stage ?? 'intake');
    } catch (error) {
      report(`Operator paused: ${error instanceof Error ? error.message : String(error)}`);
    }
  };
}
