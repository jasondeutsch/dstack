import { execFile } from "node:child_process";
import { createHash } from "node:crypto";
import { basename, dirname, isAbsolute } from "node:path";

export function traceTags(fields: Record<string, string | undefined>) {
  return Object.fromEntries(Object.entries(fields).flatMap(([key, value]) =>
    value ? [[`mlflow.traceTag.pi.${key}`, JSON.stringify(value)]] : []));
}

function label(value: string) {
  return value.replace(/[^\p{L}\p{N} ._@+-]/gu, "_").trim().slice(0, 128) || "workspace";
}

function git(cwd: string, args: string[]) {
  return new Promise<string>(resolve => {
    execFile("git", args, { cwd, timeout: 500, maxBuffer: 8192, encoding: "utf8" }, (error, stdout) => {
      resolve(error ? "" : stdout.replace(/\r?\n$/, ""));
    });
  });
}

function githubRepository(remote: string) {
  try {
    const url = new URL(remote.replace(/^(?:[^@/:]+@)?github\.com:\/?/i, "ssh://github.com/"));
    const isGitHub = url.hostname === "github.com" ||
      (url.hostname === "ssh.github.com" && url.protocol === "ssh:");
    if (!isGitHub || !["https:", "http:", "ssh:", "git:"].includes(url.protocol)) return undefined;
    return url.pathname.match(/^\/[A-Za-z0-9_.-]+\/([A-Za-z0-9_.-]+)\/?$/)?.[1].replace(/\.git$/, "");
  } catch {
    return undefined;
  }
}

async function gitWorkspace(cwd: string) {
  const paths = await git(cwd, ["rev-parse", "--path-format=absolute", "--show-toplevel", "--git-common-dir"]);
  const [worktree, commonDir, extra] = paths.split("\n");
  if (!worktree || !commonDir || extra !== undefined || !isAbsolute(worktree) || !isAbsolute(commonDir)) {
    return undefined;
  }
  return {
    worktree, commonDir,
    name: label(basename(commonDir) === ".git" ? basename(dirname(commonDir)) : basename(worktree)),
  };
}

export async function traceExperimentName(cwd: string, override?: string) {
  const explicit = override?.trim();
  if (explicit && !/^default$/i.test(explicit)) return explicit;
  const checkout = await gitWorkspace(cwd);
  if (!checkout) return `workspace/${label(basename(cwd))}`;
  const [origin, branch] = await Promise.all([
    git(cwd, ["config", "--get", "remote.origin.url"]),
    git(cwd, ["branch", "--show-current"]),
  ]);
  const repo = githubRepository(origin) ?? checkout.name;
  const ref = branch || await git(cwd, ["rev-parse", "--short", "HEAD"]);
  return ref ? `${repo}/${ref}` : repo;
}

export async function traceWorkspace(cwd: unknown) {
  if (typeof cwd !== "string" || !isAbsolute(cwd) || cwd.includes("\0")) {
    return { name: "unknown workspace", tags: {} };
  }
  const checkout = await gitWorkspace(cwd);
  if (!checkout) {
    const name = label(basename(cwd));
    return { name, tags: traceTags({ workspace: name }) };
  }
  const { name, commonDir, worktree } = checkout;
  const repoId = createHash("sha256").update(commonDir).digest("hex").slice(0, 16);
  return { name, tags: traceTags({ repo: name, repo_id: repoId, worktree: label(basename(worktree)) }) };
}

export function conversationRole(systemPrompt: string) {
  // pi-subagents 0.90.0 gives both local launch modes an active_agent marker.
  // Read only the profile identifier, since the rest is prompt content.
  const role = systemPrompt.match(/^<active_agent name="([a-z0-9][a-z0-9._-]{0,127})"\/>$/im)?.[1];
  return role ?? (process.env.PI_SUBAGENT_CHILD === "1" ? "child" : "parent");
}
