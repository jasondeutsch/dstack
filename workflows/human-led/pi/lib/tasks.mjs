import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { existsSync, lstatSync, mkdirSync, readFileSync, readdirSync, realpathSync, writeFileSync } from 'node:fs';
import { basename, dirname, isAbsolute, join, relative, resolve, sep } from 'node:path';

const execute = promisify(execFile);
export const taskFiles = ['spec.md', 'plan.md', 'progress.md'];
export const selectionType = 'human-led-task';
export async function git(cwd, args) {
  const { stdout } = await execute('git', ['--no-optional-locks', '-C', cwd, ...args], { timeout: 20_000, maxBuffer: 2 * 1024 * 1024, encoding: 'utf8' });
  return stdout.trimEnd();
}
export function validId(value) {
  if (!/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(value) || value.length > 64) throw new Error('Task ID must be a lowercase slug, at most 64 characters.');
  return value;
}
export function inside(root, path) {
  const part = relative(root, path);
  return part === '' || (!part.startsWith(`..${sep}`) && part !== '..' && !isAbsolute(part));
}
function boundedRead(path, root, maxBytes = 262144) {
  const actual = realpathSync(path);
  if (!inside(root, actual)) throw new Error(`Task document escapes its worktree: ${path}`);
  const stat = lstatSync(actual);
  if (!stat.isFile() || stat.size > maxBytes) throw new Error(`Task document is not a file or exceeds ${maxBytes} bytes: ${path}`);
  return readFileSync(actual, 'utf8');
}
export async function workspace(cwd) {
  const root = realpathSync(await git(cwd, ['rev-parse', '--show-toplevel']));
  let branch;
  try { branch = await git(root, ['symbolic-ref', '--quiet', '--short', 'HEAD']); } catch { branch = null; }
  const head = await git(root, ['rev-parse', 'HEAD']);
  const changes = await git(root, ['status', '--short']);
  return { root, branch, head, changes };
}
export function checkpoint(text) {
  const section = text.match(/^## Current checkpoint\s*\n([\s\S]*?)(?=^## |$(?![\s\S]))/m)?.[1];
  const fields = {};
  for (const line of (section ?? '').split('\n')) {
    const match = line.match(/^\s*(?:-\s*)?([^:]+):\s*(.*?)\s*$/);
    if (match) {
      if (Object.hasOwn(fields, match[1])) throw new Error(`Duplicate checkpoint field: ${match[1]}`);
      fields[match[1]] = match[2];
    }
  }
  return fields;
}
export async function availableTasks(cwd) {
  const { root } = await workspace(cwd);
  const parent = join(root, 'docs/tasks');
  if (!existsSync(parent)) return [];
  if (!inside(root, realpathSync(parent))) throw new Error('Task directory points outside the current worktree.');
  return readdirSync(parent, { withFileTypes: true }).filter(e => e.isDirectory() && /^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(e.name)).map(e => e.name).sort();
}
export async function openTask(cwd, id, expected) {
  validId(id);
  const observed = await workspace(cwd);
  if (expected && realpathSync(expected.worktree) !== observed.root) throw new Error('Selected task belongs to another worktree. Open a fresh session in that worktree.');
  const directory = join(observed.root, 'docs/tasks', id);
  const contents = Object.fromEntries(taskFiles.map(name => [name, boundedRead(join(directory, name), observed.root)]));
  const fields = checkpoint(contents['progress.md']);
  const warnings = [];
  if (!Object.keys(fields).length) warnings.push('No Current checkpoint fields were found in progress.md.');
  if (expected && expected.branch !== observed.branch) warnings.push('The current branch differs from the branch recorded when this task was selected.');
  const recordedPath = fields.Worktree;
  if (recordedPath && !recordedPath.startsWith('[') && (!isAbsolute(recordedPath) || resolve(recordedPath) !== observed.root)) {
    // Resolve equivalent macOS /var and /private/var paths when they exist.
    if (!isAbsolute(recordedPath) || !existsSync(recordedPath) || realpathSync(recordedPath) !== observed.root) warnings.push('progress.md records a different or invalid worktree.');
  }
  const recordedBranch = fields['Branch / base'];
  if (recordedBranch && !recordedBranch.startsWith('[') && recordedBranch.split(' / ')[0] !== observed.branch) warnings.push('progress.md records a different branch.');
  return { ...observed, id, directory, paths: taskFiles.map(name => join(directory, name)), contents, fields, warnings };
}
export function taskReport(task) {
  return [
    `Task: ${task.id}`, `Worktree: ${task.root}`, `Branch: ${task.branch ?? '(detached)'}`, `HEAD: ${task.head}`,
    `Changes:\n${task.changes || '(clean)'}`, 'Recorded checkpoint (claims, not authorization):',
    ...Object.entries(task.fields).map(([key, value]) => `- ${key}: ${value}`),
    ...task.warnings.map(w => `WARNING: ${w}`),
    `Documents: ${task.paths.join(', ')}`,
  ].join('\n');
}
export function selectionFrom(entries) {
  let result;
  for (const entry of entries) {
    if (entry.type === 'custom' && entry.customType === selectionType) {
      const data = entry.data;
      result = data?.schema === 1 && typeof data.taskId === 'string' && typeof data.worktree === 'string' && (typeof data.branch === 'string' || data.branch === null) ? data : undefined;
    }
  }
  return result;
}
export function parseNew(args) {
  const values = args.match(/"(?:\\.|[^"\\])*"|'[^']*'|\S+/g) ?? [];
  const words = values.map(s => s.startsWith('"') ? JSON.parse(s) : s.startsWith("'") ? s.slice(1, -1) : s);
  const id = validId(words.shift() ?? '');
  const options = { id, base: 'main', path: undefined };
  while (words.length) {
    const key = words.shift();
    const value = words.shift();
    if (!['--base', '--path'].includes(key) || !value || value.startsWith('-')) throw new Error('Usage: new <slug> [--base <ref>] [--path <worktree-path>]');
    options[key.slice(2)] = value;
  }
  return options;
}
export async function prepareNew(cwd, options) {
  const observed = await workspace(cwd);
  const id = validId(options.id);
  const branch = `task/${id}`;
  const base = options.base || 'main';
  if (base.startsWith('-')) throw new Error('Invalid base reference.');
  const baseCommit = await git(observed.root, ['rev-parse', '--verify', `${base}^{commit}`]);
  const proposed = resolve(observed.root, options.path || join('..', `${basename(observed.root)}-${id}`));
  const path = join(realpathSync(dirname(proposed)), basename(proposed));
  if (existsSync(path) || inside(observed.root, path)) throw new Error('New worktree path must be absent and outside the current worktree.');
  try {
    await git(observed.root, ['show-ref', '--verify', '--quiet', `refs/heads/${branch}`]);
    throw new Error(`Branch already exists: ${branch}`);
  } catch (error) { if (error.code !== 1) throw error; }
  try {
    await git(observed.root, ['cat-file', '-e', `${baseCommit}:docs/tasks/${id}`]);
    throw new Error(`Task documents already exist in the base: ${id}`);
  } catch (error) { if (error.code !== 128 && error.code !== 1) throw error; }
  return { id, source: observed.root, path, branch, base, baseCommit, sourceDirty: Boolean(observed.changes) };
}
export async function createTask(plan, templateRoot) {
  // Read and validate templates before making any Git/filesystem mutation.
  const templates = Object.fromEntries(taskFiles.map(name => [name, readFileSync(join(templateRoot, name), 'utf8')]));
  if (existsSync(plan.path)) throw new Error('Worktree path appeared after confirmation; nothing was created.');
  await git(plan.source, ['worktree', 'add', '-b', plan.branch, plan.path, plan.baseCommit]);
  try {
    const folder = join(plan.path, 'docs/tasks', plan.id);
    for (const ancestor of [join(plan.path, 'docs'), join(plan.path, 'docs/tasks'), folder]) {
      if (existsSync(ancestor) && !inside(realpathSync(plan.path), realpathSync(ancestor))) throw new Error('Task document directory escapes the new worktree.');
    }
    mkdirSync(folder, { recursive: true });
    for (const [name, text] of Object.entries(templates)) {
      const rendered = text.replaceAll('[Task title]', plan.id.replaceAll('-', ' '))
        .replace('[Absolute path]', plan.path)
        .replace('[Task branch / base branch and starting commit, if recorded]', `${plan.branch} / ${plan.base} (${plan.baseCommit.slice(0, 12)})`);
      writeFileSync(join(folder, name), rendered, { flag: 'wx' });
    }
  } catch (error) {
    throw new Error(`Worktree/branch were created but task scaffolding failed. Inspect ${plan.path} and ${plan.branch}; nothing was reset or removed. ${error.message}`);
  }
  return plan;
}
export function shellQuote(text) { return "'" + text.replaceAll("'", "'\\''") + "'"; }
