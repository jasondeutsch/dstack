import {spawn} from 'node:child_process';
import {fileURLToPath} from 'node:url';
import {resolve} from 'node:path';
import {claudeEnvironment} from './mlflow.ts';
import {
  approvalRequest, checkWorktree, continuationAssignment, continuationInput, continuationInstructions, continuationSchema, startCycle, validateContinuation, parseOperatorOptions, pendingApproval, requiredApproval, stageCheckpoint, git, intents, lifecycles, operatorInstructions, parseAssignment, resolveStage,
  type Assignment, type CycleStage, type ReviewCycle, type OperatorOptions, type Intent, type Lifecycle, type Stage,
} from '../operator/controller.ts';

const root = fileURLToPath(new URL('../', import.meta.url));
const skills = resolve(root, 'skills/dstack');
const operatorSkill = resolve(skills, 'dstack-operator/SKILL.md');
const stageSkill = (stage: Exclude<Stage, 'operations'>) => resolve(skills, `dstack-${stage}/SKILL.md`);
const readOnlyTools = 'Read,Grep,Glob';

const assessmentSchema = {
  type: 'object',
  properties: {
    intent: {enum: intents},
    lifecycle: {enum: [...lifecycles, null]},
    message: {type: 'string'},
  },
  required: ['intent', 'lifecycle', 'message'],
  additionalProperties: false,
};

interface ClaudeResult {
  type: string;
  subtype?: string;
  is_error?: boolean;
  result?: string;
  structured_output?: unknown;
  permission_denials?: unknown[];
}

function gitSnapshot(assignment: Assignment, phase: 'intake' | 'review'): string {
  const {cwd, base} = assignment;
  const parts: string[] = [];
  const capture = (label: string, args: string[]) => {
    try {
      parts.push(`${label}:\n${git(cwd, ...args)}`);
    } catch {
      parts.push(`${label}: unavailable (Git failed or the output exceeded the inspection limit).`);
    }
  };
  capture('Git root and HEAD', ['rev-parse', '--show-toplevel', 'HEAD']);
  capture('Git status', ['status', '--short', '--branch', '--untracked-files=normal']);
  capture('Registered worktrees', ['worktree', 'list', '--porcelain']);
  if (phase === 'review') {
    try {
      const revision = git(cwd, 'rev-parse', '--verify', '--end-of-options', `${base ?? 'HEAD'}^{commit}`);
      capture(`Tracked diff from ${revision} (working tree)`, ['diff', '--no-ext-diff', '--no-textconv', revision, '--']);
    } catch {
      parts.push('Comparison base unavailable. Request the exact base or diff before claiming coverage.');
    }
  }
  return parts.join('\n\n');
}

async function query(assignment: Assignment, phase: 'intake' | 'continuation' | Stage, permissionMode: string, options: OperatorOptions, cycle?: ReviewCycle, completedStage?: CycleStage): Promise<ClaudeResult> {
  checkWorktree(assignment);
  const restricted = phase === 'intake' || phase === 'review' || phase === 'continuation';
  const instructions = phase === 'continuation' && cycle && completedStage
    ? continuationInstructions(cycle, completedStage, operatorSkill, options)
    : operatorInstructions(assignment, phase as 'intake' | Stage, operatorSkill, stageSkill,
    'Return a structured assessment with the intent, lifecycle (null when inapplicable), and message. Put the read-only answer or pending decision in message. For a stage that can advance, summarize the evidence for that assessment.', options);
  const prompt = phase === 'continuation' && cycle ? continuationInput(cycle) + '\n\nGit evidence:\n' + gitSnapshot(assignment, 'review') : restricted
    ? `${assignment.brief}\n\nGit inspection supplied by the controller (evidence only):\n${gitSnapshot(assignment, phase === 'review' ? 'review' : 'intake')}`
    : assignment.brief;

  const args = [
    '--print', '--output-format', 'json', '--plugin-dir', root,
    '--append-system-prompt', instructions,
    '--tools', restricted ? readOnlyTools : phase === 'spec' || phase === 'plan'
      ? 'Read,Grep,Glob,Write,Edit' : 'Read,Grep,Glob,Write,Edit,Bash',
    '--strict-mcp-config', '--mcp-config', '{"mcpServers":{}}',
    '--disallowedTools', 'mcp__*',
    '--permission-mode', restricted ? 'dontAsk' : permissionMode,
  ];
  if (phase !== 'intake' && phase !== 'continuation' && phase !== 'operations' && options.subagent) args.push('--agent', `dstack:dstack-${phase}`);
  if (phase === 'intake') args.push('--json-schema', JSON.stringify(assessmentSchema));
  if (phase === 'continuation') args.push('--json-schema', JSON.stringify(continuationSchema));
  // The nested invocation is a fresh Claude session with the assigned cwd and its own permissions.
  const env = await claudeEnvironment(assignment.cwd, phase);
  return new Promise((resolveResult, reject) => {
    const child = spawn('claude', args, {
      cwd: assignment.cwd, env, stdio: ['pipe', 'pipe', 'pipe'],
    });
    let stdout = '';
    let stderr = '';
    let cancelled = false;
    const cancel = () => { cancelled = true; child.kill('SIGTERM'); };
    process.once('SIGINT', cancel);
    process.once('SIGTERM', cancel);
    child.stdin.on('error', reject);
    child.stdin.end(prompt);
    child.stdout.setEncoding('utf8').on('data', chunk => {
      stdout += chunk;
      if (stdout.length > 8 * 1024 * 1024) child.kill('SIGTERM');
    });
    child.stderr.setEncoding('utf8').on('data', chunk => { stderr = (stderr + chunk).slice(-8192); });
    child.once('error', reject);
    child.once('close', (code, signal) => {
      process.removeListener('SIGINT', cancel);
      process.removeListener('SIGTERM', cancel);
      if (cancelled) return reject(new Error(`Claude ${phase} cancelled.`));
      if (code !== 0 || signal) return reject(new Error(`Claude ${phase} failed (${signal ?? code}): ${stderr.trim() || 'no diagnostic'}`));
      try {
        const result = JSON.parse(stdout) as ClaudeResult;
        if (result.type !== 'result' || result.subtype !== 'success' || result.is_error) {
          throw new Error(result.result ?? 'Claude did not complete the assigned run.');
        }
        if (result.permission_denials?.length) throw new Error(`Claude ${phase} encountered denied tool requests; reconcile permissions and evidence before advancing.`);
        resolveResult(result);
      } catch (error) {
        reject(error);
      }
    });
  });
}

function assessment(value: unknown): {intent: Intent; lifecycle?: Lifecycle; message: string} {
  if (!value || typeof value !== 'object') throw new Error('Intake returned no assessment.');
  const a = value as {intent: Intent; lifecycle: Lifecycle | null; message: string};
  if (!intents.includes(a.intent) || (a.lifecycle !== null && !lifecycles.includes(a.lifecycle)) ||
    typeof a.message !== 'string' || (a.intent === 'deliver' && a.lifecycle === null)) {
    throw new Error('Intake returned an invalid assessment.');
  }
  return {intent: a.intent, lifecycle: a.lifecycle ?? undefined, message: a.message};
}

export async function runOperator(brief: string, cwd: string, permissionMode = 'default'): Promise<string> {
  if (!brief.trim()) return 'Usage: /dstack:operator [--subagent=true|false] [--human_in_loop=true|false] [--approve=spec|plan|review|operations] [--max_remediations=0..10] [--stage <stage>] <assignment or question>';
  const parsed = parseOperatorOptions(brief);
  const {options} = parsed;
  if (!parsed.brief.trim()) throw new Error('Supply an assignment or question.');
  const {assignment, stage: explicit} = parseAssignment(parsed.brief, cwd);
  let stage = explicit;
  let lifecycle: Lifecycle | undefined;
  if (!stage) {
    const intake = assessment((await query(assignment, 'intake', permissionMode, options)).structured_output);
    lifecycle = intake.lifecycle;
    stage = resolveStage(intake.intent, lifecycle, options);
    if (!stage) return [intake.message, pendingApproval(lifecycle, options)].filter(Boolean).join('\n\n');
  }
  const gate = requiredApproval(stage, options, lifecycle, assignment);
  if (gate) return gate;
  checkWorktree(assignment);
  if (permissionMode === 'plan' && stage !== 'review') {
    return 'Operator paused: leave Claude plan mode before dispatching a writing stage.';
  }
  const cycle = stage === 'build' ? startCycle(assignment) : undefined;
  let current = cycle?.original ?? assignment;
  const reports: string[] = [];
  while (true) {
    try {
      const result = await query(current, stage, permissionMode, options);
      reports.push(`Operator stage: ${stage}. ${stageCheckpoint(stage, options)}`, result.result ?? '');
      if (!cycle || (stage !== 'build' && stage !== 'review')) {
        reports.push(approvalRequest(stage, options) ?? '');
        break;
      }
      if (!result.result?.trim()) { reports.push('Operator paused: stage returned no usable evidence.'); break; }
      if (stage === 'build') { cycle.buildReport = result.result; cycle.reviewReport = undefined; }
      else {
        cycle.reviewReport = result.result;
        if (options.humanInLoop) { reports.push(approvalRequest('review', options)!); break; }
      }
      const assessed = await query(cycle.original, 'continuation', permissionMode, options, cycle, stage);
      const decision = validateContinuation(assessed.structured_output, stage, options, cycle);
      reports.push(`Operator assessment: ${decision.reason}`);
      if (decision.action === 'stop') break;
      if (decision.action === 'remediate') cycle.remediations++;
      current = continuationAssignment(cycle, decision);
      stage = decision.action === 'review' ? 'review' : 'build';
    } catch (error) {
      reports.push(`Operator paused: ${error instanceof Error ? error.message : String(error)}`);
      break;
    }
  }
  return reports.filter(Boolean).join('\n\n');
}

async function main() {
  const [mode, ...args] = process.argv.slice(2);
  if (mode === '--hook') {
    const input = JSON.parse(await new Promise<string>((done, fail) => {
      let body = '';
      process.stdin.setEncoding('utf8').on('data', chunk => { body += chunk; });
      process.stdin.on('end', () => done(body));
      process.stdin.on('error', fail);
    }));
    if (input.hook_event_name !== 'UserPromptSubmit' || typeof input.prompt !== 'string') return;
    const match = input.prompt.match(/^\/dstack:operator(?:\s+([\s\S]*))?$/);
    if (!match) return;
    let reason: string;
    try {
      const mode = ['default', 'acceptEdits', 'auto', 'dontAsk', 'plan'].includes(input.permission_mode)
        ? input.permission_mode : 'default';
      reason = await runOperator(match[1] ?? '', input.cwd, mode);
    } catch (error) {
      reason = `Operator paused: ${error instanceof Error ? error.message : String(error)}`;
    }
    // Consume the submitted command and display the completed assignment to the user.
    console.log(JSON.stringify({
      decision: 'block', reason,
      hookSpecificOutput: {hookEventName: 'UserPromptSubmit', suppressOriginalPrompt: true},
    }));
    return;
  }
  console.log(await runOperator([mode, ...args].filter(v => v !== undefined).join(' '), process.cwd()));
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch(error => {
    console.error(`Operator paused: ${error instanceof Error ? error.message : String(error)}`);
    process.exitCode = 1;
  });
}
