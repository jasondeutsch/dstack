import {spawn} from 'node:child_process';
import {fileURLToPath} from 'node:url';
import {claudeEnvironment} from './mlflow.ts';

const root = fileURLToPath(new URL('../', import.meta.url));
const env = await claudeEnvironment(process.cwd(), process.env.DSTACK_CLAUDE_ROLE || 'parent');
// Preserve the watcher's inherited worktree lock through the launcher.
const stdio = env.DSTACK_CLAUDE_INHERIT_LOCK === '1'
  ? ['inherit', 'inherit', 'inherit', 3] as const : 'inherit';
delete env.DSTACK_CLAUDE_INHERIT_LOCK;
const child = spawn('claude', ['--plugin-dir', root, ...process.argv.slice(2)], {
  env, stdio: stdio === 'inherit' ? stdio : [...stdio],
});
for (const signal of ['SIGINT', 'SIGTERM'] as const) {
  process.once(signal, () => child.kill(signal));
}
child.once('error', error => {
  console.error(error.message);
  process.exitCode = 1;
});
child.once('close', (code, signal) => {
  process.exitCode = code ?? (signal === 'SIGINT' ? 130 : 1);
});
