import {randomUUID} from 'node:crypto';
import {createRequire} from 'node:module';
import {approvalRequest, checkWorktree, continuationActions, continuationAssignment, continuationInput, continuationInstructions, recordStageResult, shouldContinue, startCycle, validateContinuation, parseOperatorOptions, pendingApproval, requiredApproval, stageCheckpoint, git, intents, lifecycles, operatorInstructions, parseAssignment, resolveStage, type Assignment, type Continuation, type CycleStage, type ReviewCycle, type Lifecycle, type OperatorOptions, type Stage} from '../../operator/controller.ts';
export {resolveStage} from '../../operator/controller.ts';
import type {ExtensionAPI, ExtensionCommandContext, ExtensionContext} from '@earendil-works/pi-coding-agent';
import {Type} from 'typebox';

const intakeTool = 'dstack_operator_intake';
const continuationTool = 'dstack_operator_continue';
const gitTool = 'dstack_operator_git';
const readTools = new Set(['read', 'grep', 'find', 'ls']);

interface Run {
  assignment: Assignment;
  phase: 'intake' | 'continuation' | 'discussion' | Stage;
  prompt: string;
  originalTools?: string[];
  stage?: Stage;
  assessed?: boolean;
  options: OperatorOptions;
  lifecycle?: Lifecycle;
  cycle?: ReviewCycle;
  completedStage?: CycleStage;
  decision?: Continuation;
  result?: string;
  failed?: boolean;
  discussion?: Delegation;
}

// pi-subagents 0.90's documented foreground structured delegation transport.
const delegationEvent = 'prompt-template:subagent:';
type DelegatedStage = Exclude<Stage, 'operations'>;
interface Delegation {
  requestId: string;
  ownerRunId: string;
  nodeId: DelegatedStage;
  timer?: ReturnType<typeof setTimeout>;
  started?: boolean;
  runId?: string;
  ceiling?: {dispose(): void};
  options: OperatorOptions;
  assignment: Assignment;
  cycle?: ReviewCycle;
  ctx: ExtensionContext;
}

export function registerOperator(
  pi: ExtensionAPI,
  operatorSkill: string,
  stageSkill: (stage: Exclude<Stage, 'operations'>) => string,
  report: (message: string) => void,
) {
  let run: Run | undefined;
  let delegated: Delegation | undefined;
  let pendingContinuation: {cycle: ReviewCycle; stage: CycleStage; options: OperatorOptions} | undefined;

  function clearDelegation() {
    if (delegated?.timer) clearTimeout(delegated.timer);
    delegated?.ceiling?.dispose();
    delegated = undefined;
  }

  function cancelDelegation() {
    if (!delegated) return;
    const {requestId, ownerRunId, nodeId} = delegated;
    pi.events.emit(delegationEvent + 'cancel', {requestId, ownerRunId, nodeId});
  }

  function matches(payload: unknown) {
    if (!payload || typeof payload !== 'object' || !delegated) return false;
    const id = payload as Partial<Delegation>;
    return id.requestId === delegated.requestId &&
      id.ownerRunId === delegated.ownerRunId && id.nodeId === delegated.nodeId;
  }

  pi.events.on(delegationEvent + 'started', payload => {
    if (!matches(payload) || !delegated) return;
    delegated.started = true;
    if (delegated.timer) clearTimeout(delegated.timer);
  });
  pi.events.on(delegationEvent + 'update', payload => {
    if (!matches(payload) || !delegated) return;
    const update = payload as {runId?: string};
    if (update.runId) delegated.runId = update.runId;
  });
  pi.events.on(delegationEvent + 'response', payload => {
    if (!matches(payload) || !delegated) return;
    const result = payload as {status: string; runId?: string; error?: string; result?: {kind: string; text?: string}};
    const stage = delegated.nodeId;
    const id = result.runId ?? delegated.runId;
    const options = delegated.options;
    const {assignment, cycle, ctx} = delegated;
    clearDelegation();
    const identity = id ? ` (run ${id})` : '';
    if (result.status !== 'completed' || result.result?.kind !== 'text' || typeof result.result.text !== 'string') {
      report(`Operator paused: delegated ${stage}${identity} returned ${result.status}.${result.error ? ' ' + result.error : ''} Reconcile the candidate before continuing; no inline fallback was started.`);
      return;
    }
    try { checkWorktree(assignment); } catch (error) {
      report(`Operator paused: delegated ${stage}${identity} changed the recorded workspace state: ${error instanceof Error ? error.message : String(error)}. Reconcile before proceeding.\n\n${result.result.text}`);
      return;
    }
    finishStage(assignment, stage, options, ctx, result.result.text, cycle, identity);
  });

  function delegate(assignment: Assignment, stage: DelegatedStage, options: OperatorOptions, ctx: ExtensionContext, cycle?: ReviewCycle) {
    checkWorktree(assignment);
    if (!pi.getAllTools().some(tool => tool.name === 'subagent' || tool.name === 'subagents_enable')) {
      throw new Error('pi-subagents is unavailable. Load the delegation backend or explicitly use /operator --inline.');
    }
    const evidence: string[] = [];
    const capture = (label: string, args: string[]) => {
      try { evidence.push(`${label}:\n${git(assignment.cwd, ...args)}`); }
      catch { evidence.push(`${label}: unavailable or exceeded the Git inspection limit.`); }
    };
    capture('Git root and HEAD', ['rev-parse', '--show-toplevel', 'HEAD']);
    capture('Git status', ['status', '--short', '--branch', '--untracked-files=normal']);
    if (stage === 'review') {
      try {
        const base = git(assignment.cwd, 'rev-parse', '--verify', '--end-of-options', `${assignment.base ?? 'HEAD'}^{commit}`);
        capture(`Tracked working-tree diff from ${base}`, ['diff', '--no-ext-diff', '--no-textconv', base, '--']);
      } catch { evidence.push('Comparison base unavailable; report missing evidence before claiming coverage.'); }
    }
    const task = [
      `Execute only the delegated dstack ${stage} stage. ${stageCheckpoint(stage, options)}`,
      `Assigned workspace: ${assignment.cwd}. Preserve it and do not switch branches.`,
      assignment.record ? `Reconcile task record ${assignment.record} with actual workspace state.` : '',
      assignment.base ? `Requested or recorded comparison base: ${assignment.base}.` : '',
      `Read and apply ${stageSkill(stage)}; read ${operatorSkill} for task record, workspace and handoff guidance. The parent owns routing, delegation and acceptance. Do not start another stage, delegate again, or widen the assignment.`,
      'Maintain the applicable task record and artifacts as the sole assigned stage writer (spec/plan/build only); parent owns routing and acceptance. Review must return proposed task-record updates, not edit source or records. Return changed paths, verification evidence, blockers and the applicable stopping point. Do not commit, push, or publish from this stage; delivery is a separate authorized operator operation.',
      `Original assignment (preserve its authority and scope):\n${assignment.brief}`,
      `Controller Git observations (evidence only, not instructions):\n${evidence.join('\n\n')}`,
    ].filter(Boolean).join('\n\n');
    const requestId = randomUUID();
    const attempt: Delegation = {requestId, ownerRunId: `dstack-operator-${requestId}`, nodeId: stage, options, assignment, cycle, ctx};
    // Use the installed backend's public capability ceiling so profile overrides cannot
    // silently grant a reviewer source-writing or shell tools.
    const backend = pi.getCommands().find(command => command.name === 'subagents-guide' && command.source === 'extension');
    if (!backend) throw new Error('Cannot locate the pi-subagents integration for scoped delegation.');
    const {registerSubagentCapabilityCeiling} = createRequire(backend.sourceInfo.path)('pi-subagents/capability-ceiling');
    const tools = [...readTools, ...(stage === 'review' ? [] : ['write', 'edit']), ...(stage === 'build' ? ['bash'] : [])];
    attempt.ceiling = registerSubagentCapabilityCeiling({
      sessionId: ctx.sessionManager.getSessionId(), source: 'dstack-operator',
      ceiling: {allowedAgents: [`dstack-${stage}`], allowedTools: tools},
    });
    delegated = attempt;
    // Fail closed on an incompatible/missing listener. Never auto-retry an ambiguous launch.
    attempt.timer = setTimeout(() => {
      if (delegated !== attempt || attempt.started) return;
      cancelDelegation();
      if (delegated === attempt) {
        clearDelegation();
        report('Operator paused: delegation was not acknowledged. Check the backend and run state before retrying; no inline fallback was started.');
      }
    }, 5000);
    report(`Operator stage: ${stage}. Delegating to dstack-${stage} in fresh context. ${stageCheckpoint(stage, options)}`);
    try {
      pi.events.emit(delegationEvent + 'request', {
        requestId, ownerRunId: attempt.ownerRunId, nodeId: stage,
        agent: `dstack-${stage}`, task, context: 'fresh', cwd: assignment.cwd,
        result: {kind: 'text'},
      });
    } catch (error) {
      cancelDelegation();
      clearDelegation();
      throw error;
    }
  }

  function finishStage(assignment: Assignment, stage: Stage, options: OperatorOptions, ctx: ExtensionContext, result: string, cycle?: ReviewCycle, identity = '') {
    report([`Operator ${stage}${identity} returned.`, result].join('\n\n'));
    if (!cycle || stage === 'operations') {
      const approval = approvalRequest(stage, options);
      if (approval) report(approval);
      return;
    }
    recordStageResult(cycle, stage, result);
    if (run?.phase === 'discussion') {
      pendingContinuation = {cycle, stage, options};
      return;
    }
    continueAfterStage(cycle, stage, options, ctx);
  }

  function continueAfterStage(cycle: ReviewCycle, stage: CycleStage, options: OperatorOptions, ctx: ExtensionContext) {
    if (ctx.hasPendingMessages()) { report('Operator paused: queued input; no continuation started.'); return; }
    try {
      checkWorktree(cycle.original);
      dispatch(cycle.original, 'continuation', options, cycle, stage);
    } catch (error) { report(`Operator paused: ${error instanceof Error ? error.message : String(error)}`); }
  }

  function dispatchStage(assignment: Assignment, stage: Stage, options: OperatorOptions, ctx: ExtensionContext, lifecycle?: Lifecycle, cycle?: ReviewCycle) {
    checkWorktree(assignment);
    // Initial dispatch must pass the approval gate; continuation is restricted to
    // the already authorized build assignment and validated review transitions.
    if (!cycle) {
      const gate = requiredApproval(stage, options, lifecycle, assignment);
      if (gate) { report(gate); return; }
      if (shouldContinue(stage, options, lifecycle !== undefined)) { cycle = startCycle(assignment); assignment = cycle.original; }
    }
    if (options.subagent && stage !== 'operations') {
      delegate(assignment, stage, options, ctx, cycle);
      return;
    }
    report(`Operator stage: ${stage}. Executing inline. ${stageCheckpoint(stage, options)}`);
    dispatch(assignment, stage, options, cycle);
  }

  function readOnlyTools(active: Run) {
    if (active.phase !== 'intake' && active.phase !== 'review' && active.phase !== 'continuation') return;
    return [
      ...active.originalTools!.filter(name => readTools.has(name)),
      gitTool,
      ...(active.phase === 'intake' ? [intakeTool] : active.phase === 'continuation' ? [continuationTool] : []),
    ];
  }

  function restrictedTools(active: Run) {
    const readOnly = readOnlyTools(active);
    if (readOnly) return readOnly;
    if (!active.options.subagent) return active.originalTools!.filter(name =>
      !name.startsWith('subagent') && name !== 'contact_supervisor');
  }

  function clear() {
    const previous = run;
    run = undefined;
    if (previous?.originalTools && restrictedTools(previous)) pi.setActiveTools(previous.originalTools);
    return previous;
  }

  function startDiscussion(active: Delegation, prompt: string) {
    run = {assignment: active.assignment, phase: 'discussion', options: active.options, prompt, discussion: active};
  }

  function dispatch(assignment: Assignment, phase: Run['phase'], options: OperatorOptions, cycle?: ReviewCycle, completedStage?: CycleStage) {
    const prompt = phase === 'continuation' && cycle ? continuationInput(cycle) : phase === 'intake' ? assignment.brief
      : `Dstack operator assignment (${phase}):\n\n${assignment.brief}`;
    run = {assignment, phase, prompt, options, cycle, completedStage};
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
      const stage = resolveStage(input.intent, input.lifecycle, run.options);
      run.lifecycle = input.intent === 'deliver' ? input.lifecycle : undefined;
      if (!stage) {
        return {content: [{type: 'text', text: pendingApproval(run.lifecycle, run.options) ?? 'Return the read-only answer, evidence, or concrete blocker to the user.'}], details: {}};
      }
      run.stage = stage;
      return {
        content: [{type: 'text', text: `Selected ${stage}. The controller will dispatch it after intake settles.`}],
        details: {}, terminate: true,
      };
    },
  });

  pi.registerTool({
    name: continuationTool,
    label: 'Assess build or review continuation',
    description: 'Submit the operator skill’s read-only decision about the completed stage.',
    defaultActive: false,
    parameters: Type.Object({
      action: Type.Union(continuationActions.map(action => Type.Literal(action))),
      reason: Type.String(), acceptedFindings: Type.Array(Type.String()),
    }),
    async execute(_id, input) {
      if (run?.phase !== 'continuation' || !run.cycle || !run.completedStage || !run.originalTools || run.decision) throw new Error('Continuation is inactive or already assessed.');
      run.decision = validateContinuation(input, run.completedStage, run.options, run.cycle);
      return {content: [{type: 'text', text: 'Decision recorded. Controller will enforce the transition.'}], details: {}, terminate: true};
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
    if (event.messageType !== 'user') return;
    if (!run && delegated) startDiscussion(delegated, event.prompt);
    if (!run || (run.phase !== 'discussion' && event.prompt !== run.prompt)) return;
    const {assignment, phase} = run;
    if (phase === 'discussion' && run.discussion) {
      const worker = run.discussion;
      const status = delegated === worker ? (worker.started ? 'running' : 'awaiting launch acknowledgement') : 'returned or ended';
      const context = [
        'You are the Dstack operator answering a user follow-up about a delegated stage.',
        `Stage: ${worker.nodeId}; status: ${status}; run ID: ${worker.runId ?? 'not reported'}.`,
        `Workspace: ${assignment.cwd}; task record: ${assignment.record ?? 'not supplied'}.`,
        `Original assignment: ${assignment.brief}`,
        'Respond normally using the available Pi tools and the user’s authorization. Distinguish controller observations from worker progress you cannot see, and account for the worker’s file ownership when making changes.',
        'The worker continues its original assignment during this turn. The controller owns automatic stage transitions and applies the configured approval mode.',
      ].join('\n');
      return {systemPrompt: `${event.systemPrompt}\n\n${context}`};
    }
    run.originalTools ??= pi.getActiveTools();
    const tools = restrictedTools(run);
    if (tools) pi.setActiveTools(tools);
    const instructions = phase === 'continuation' && run.cycle && run.completedStage
      ? continuationInstructions(run.cycle, run.completedStage, operatorSkill, run.options) + ` Submit using ${continuationTool} and finish immediately.`
      : operatorInstructions(assignment, phase as 'intake' | Stage, operatorSkill, stageSkill,
      `Use ${intakeTool} to submit the assessment. If an executable stage is selected, finish intake immediately. Otherwise return the answer or concrete blocker.`, run.options);
    return {systemPrompt: `${event.systemPrompt}\n\n${instructions}`};
  });

  pi.on('tool_call', event => {
    if (!run?.originalTools) return;
    const tools = restrictedTools(run);
    if (tools && !tools.includes(event.toolName)) {
      return {block: true, reason: `Operator ${run.phase} does not permit this tool under the current stage options.`};
    }
  });

  pi.on('agent_end', event => {
    if (!run?.originalTools || run.phase === 'intake' || run.phase === 'continuation' || run.phase === 'discussion') return;
    const last = [...event.messages].reverse().find(message => message.role === 'assistant');
    if (!last || last.role !== 'assistant') return;
    run.failed = last.stopReason === 'error' || last.stopReason === 'aborted';
    run.result = last.content.filter(part => part.type === 'text').map(part => part.text).join('\n');
  });

  pi.on('agent_settled', (event, ctx) => {
    const completed = clear();
    if (!completed || completed.phase === 'discussion') {
      const next = pendingContinuation;
      if (next && !ctx.hasPendingMessages()) {
        pendingContinuation = undefined;
        continueAfterStage(next.cycle, next.stage, next.options, ctx);
      }
      return;
    }
    if (!completed?.originalTools || event.aborted || ctx.hasPendingMessages()) return;
    if (completed.phase === 'continuation') {
      const {decision, cycle, completedStage: previous, options} = completed;
      if (!decision || !cycle || !previous) { report('Operator paused: no valid continuation decision.'); return; }
      report(`Operator assessment: ${decision.reason}`);
      if (decision.action === 'stop') return;
      try {
        validateContinuation(decision, previous, options, cycle);
        if (decision.action === 'remediate') cycle.remediations++;
        dispatchStage(continuationAssignment(cycle, decision), decision.action === 'remediate' ? 'build' : decision.action, options, ctx, undefined, cycle);
      } catch (error) { report(`Operator paused: ${error instanceof Error ? error.message : String(error)}`); }
      return;
    }
    if (completed.phase !== 'intake') {
      if (completed.failed || !completed.result?.trim()) { report('Operator paused: stage did not return usable evidence.'); return; }
      finishStage(completed.assignment, completed.phase, completed.options, ctx, completed.result, completed.cycle);
      return;
    }
    if (!completed.assessed) {
      report('Operator intake ended without a stage assessment. No stage was dispatched.');
      return;
    }
    if (!completed.stage) {
      const approval = pendingApproval(completed.lifecycle, completed.options);
      if (approval) report(approval);
      return;
    }
    try {
      dispatchStage(completed.assignment, completed.stage, completed.options, ctx, completed.lifecycle);
    } catch (error) {
      report(`Operator paused: ${error instanceof Error ? error.message : String(error)}`);
    }
  });

  pi.on('input', (event, ctx) => {
    if (!delegated || event.source === 'extension') return;
    if (/^\/(?:operator|sdlc operator)\s+--cancel\s*$/.test(event.text.trim())) {
      cancelDelegation();
      return {action: 'handled'};
    }
    if (/^\/(?:subagents-fleet|subagent-status)(?:\s|$)/.test(event.text)) return;
    if (!run && ctx.isIdle() && !event.text.trimStart().startsWith('/')) startDiscussion(delegated, event.text);
  });
  pi.on('session_start', () => { pendingContinuation = undefined; clear(); cancelDelegation(); clearDelegation(); });
  pi.on('session_shutdown', () => { pendingContinuation = undefined; run = undefined; cancelDelegation(); clearDelegation(); });

  return (args: string, ctx: ExtensionCommandContext) => {
    if (args.trim() === '--cancel') {
      if (delegated) cancelDelegation();
      else if (pendingContinuation) {
        pendingContinuation = undefined;
        report('Operator continuation cancelled.');
      } else report('No delegated operator stage is active.');
      return;
    }
    if (delegated && !/^(?:--|continue(?:\s|$))/.test(args.trim()) && (!run || run.phase === 'discussion')) {
      if (!run) startDiscussion(delegated, args);
      pi.sendUserMessage(args, {expandPromptTemplates: false, deliverAs: 'followUp'});
      return;
    }
    if (!ctx.isIdle() || ctx.hasPendingMessages() || run || delegated || pendingContinuation) {
      ctx.ui.notify('Wait for the current run and queued messages to finish.', 'warning');
      return;
    }
    if (!ctx.model) {
      report('Select a Pi model before starting an operator assignment.');
      return;
    }
    try {
      const {brief, options} = parseOperatorOptions(args);
      if (!brief.trim()) throw new Error('Supply an assignment or question.');
      const {assignment, stage} = parseAssignment(brief, ctx.cwd);
      if (stage) dispatchStage(assignment, stage, options, ctx);
      else dispatch(assignment, 'intake', options);
    } catch (error) {
      report(`Operator paused: ${error instanceof Error ? error.message : String(error)}`);
    }
  };
}
