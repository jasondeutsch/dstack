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

export async function traceWorkspace(cwd: unknown) {
  if (typeof cwd !== "string" || !isAbsolute(cwd) || cwd.includes("\0")) {
    return { name: "unknown workspace", tags: {} };
  }

  const paths = await new Promise<string>(resolve => {
    execFile("git", ["rev-parse", "--path-format=absolute", "--show-toplevel", "--git-common-dir"], {
      cwd, timeout: 500, maxBuffer: 8192, encoding: "utf8",
    }, (error, stdout) => resolve(error ? "" : stdout.replace(/\r?\n$/, "")));
  });
  const [worktree, commonDir, extra] = paths.split("\n");
  if (!worktree || !commonDir || extra !== undefined || !isAbsolute(worktree) || !isAbsolute(commonDir)) {
    const name = label(basename(cwd));
    return { name, tags: traceTags({ workspace: name }) };
  }

  const name = label(basename(commonDir) === ".git" ? basename(dirname(commonDir)) : basename(worktree));
  const repoId = createHash("sha256").update(commonDir).digest("hex").slice(0, 16);
  return { name, tags: traceTags({ repo: name, repo_id: repoId, worktree: label(basename(worktree)) }) };
}

export function conversationRole(systemPrompt: string) {
  // pi-subagents 0.90.0 gives both local launch modes an active_agent marker.
  // Read only the profile identifier, since the rest is prompt content.
  const role = systemPrompt.match(/^<active_agent name="([a-z0-9][a-z0-9._-]{0,127})"\/>$/im)?.[1];
  return role ?? (process.env.PI_SUBAGENT_CHILD === "1" ? "child" : "parent");
}
