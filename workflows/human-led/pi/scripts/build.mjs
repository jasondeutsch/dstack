#!/usr/bin/env node
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const packageRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repository = resolve(packageRoot, '../../..');
const manifest = JSON.parse(readFileSync(join(packageRoot, 'package.json'), 'utf8'));
const skillsRoot = join(repository, 'skills');
if (!existsSync(skillsRoot) || !existsSync(join(packageRoot, '../templates/spec.md'))) {
  throw new Error('Build from the ai-eng source checkout. Installed archives already contain resources and do not need rebuilding.');
}
const pending = join(packageRoot, '.resources-building');
rmSync(pending, { recursive: true, force: true });
mkdirSync(join(pending, 'skills'), { recursive: true });
try {
  for (const name of manifest.humanLed.skillNames) {
    if (!/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(name) || !existsSync(join(skillsRoot, name, 'SKILL.md'))) throw new Error(`Missing/invalid shared skill: ${name}`);
    cpSync(join(skillsRoot, name), join(pending, 'skills', name), { recursive: true, dereference: true, filter: p => !p.split(/[\\/]/).some(s => ['__pycache__', 'node_modules'].includes(s)) });
  }
  // Shared license/source files referenced by the language skills travel with them.
  for (const entry of readdirSync(skillsRoot, { withFileTypes: true })) {
    if (entry.isFile()) cpSync(join(skillsRoot, entry.name), join(pending, 'skills', entry.name));
  }
  cpSync(join(packageRoot, '../templates'), join(pending, 'templates'), { recursive: true, dereference: true });
  const target = join(packageRoot, 'resources');
  rmSync(target, { recursive: true, force: true });
  renameSync(pending, target);
  console.log(`Built ${manifest.humanLed.skillNames.length} shared skills and task templates. Generated resources are not canonical sources.`);
} catch (error) {
  rmSync(pending, { recursive: true, force: true });
  throw error;
}
