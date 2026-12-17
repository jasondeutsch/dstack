import { constants } from "node:fs";
import { open } from "node:fs/promises";
import { isAbsolute, join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import type { MlflowExporter } from "@desek/pi-mlflow-tracing/src/mlflow.exporter.ts";
import { traceTags, traceWorkspace } from "./trace-identity.ts";

type Owner = { id: string; file?: string };
type Mode = "foreground" | "background";
type Run = { owner: Owner; id: string; mode: Mode; taskId?: string };
type Watch = Run & { directory: string; expiresAt: number; terminalAt?: number };
type Row = Record<string, unknown>;
const terminal = new Set(["complete", "completed", "failed", "stopped", "cancelled", "timed_out"]);

function object(value: unknown): Row {
  return typeof value === "object" && value !== null ? value as Row : {};
}

function id(value: unknown) {
  return typeof value === "string" && /^[a-z0-9][a-z0-9._:+-]{0,127}$/i.test(value) ? value : undefined;
}

function rows(value: unknown) {
  return Array.isArray(value) ? value.slice(0, 128).map(object) : [];
}

async function readRow(path: string, limit: number, headerOnly = false): Promise<Row> {
  try {
    const file = await open(path, constants.O_RDONLY | constants.O_NONBLOCK | constants.O_NOFOLLOW);
    try {
      const stat = await file.stat();
      if (!stat.isFile() || (!headerOnly && stat.size > limit)) return {};
      const buffer = Buffer.alloc(Math.min(stat.size, limit) + 1);
      const { bytesRead } = await file.read(buffer, 0, buffer.length, 0);
      const end = headerOnly ? buffer.subarray(0, bytesRead).indexOf(10) : bytesRead;
      if (end <= 0 || (!headerOnly && bytesRead > limit)) return {};
      return object(JSON.parse(buffer.toString("utf8", 0, end)));
    } finally {
      await file.close();
    }
  } catch {
    return {};
  }
}

export function observeDelegations(pi: ExtensionAPI, connect: (cwd: string) => Promise<MlflowExporter | undefined>) {
  let owner: Owner | undefined;
  const watches = new Map<string, Watch>();
  const emitted = new Set<string>();
  const backgroundRuns = new Set<string>();
  const toolLaunches = new Set<string>();
  const pending = new Set<Promise<void>>();
  let timer: ReturnType<typeof setInterval> | undefined;
  let refresh: Promise<void> | undefined;

  pi.on("session_start", (_, ctx) => {
    owner = { id: ctx.sessionManager.getSessionId(), file: ctx.sessionManager.getSessionFile() };
  });

  function ownedBy(row: Row, parent: Owner) {
    return row.sessionId === undefined || row.sessionId === parent.id || row.sessionId === parent.file;
  }

  async function record(run: Run, row: Row) {
    const path = row.sessionFile ?? row.sessionPath;
    const role = id(row.agent);
    if (!role || typeof path !== "string" || !isAbsolute(path)) return true;
    const header = await readRow(path, 16 * 1024, true);
    const childId = header.type === "session" ? id(header.id) : undefined;
    if (!childId) return false;
    const cwd = header.cwd;
    if (typeof cwd !== "string" || !isAbsolute(cwd) || cwd.includes("\0")) return true;
    const runId = id(row.runId) ?? run.id;
    const key = JSON.stringify([run.owner.id, runId, childId]);
    if (emitted.has(key)) return true;
    const [exporter, identity] = await Promise.all([connect(cwd), traceWorkspace(cwd)]);
    if (!exporter) return false;
    if (emitted.has(key)) return true;
    emitted.add(key);
    if (emitted.size > 4096) emitted.delete(emitted.values().next().value!);

    let mode = run.mode;
    if (typeof row.async === "boolean") mode = row.async ? "background" : "foreground";
    else if (backgroundRuns.has(runId)) mode = "background";

    const fields = {
      parent_session_id: run.owner.id,
      child_session_id: childId,
      run_id: runId,
      agent_role: role,
      execution_mode: mode,
      task_id: id(row.taskId) ?? run.taskId,
    };
    exporter.export({
      sessionId: childId,
      root: {
        name: `${identity.name} / ${role} / delegation`,
        type: "AGENT",
        attributes: {
          "mlflow.spanType": JSON.stringify("AGENT"),
          "session.id": childId,
          ...identity.tags,
          ...traceTags(fields),
        },
        children: [],
      },
    });
    return true;
  }

  async function readStatus(watch: Watch) {
    const status = await readRow(join(watch.directory, "status.json"), 512 * 1024);
    if ((status.runId ?? status.id) !== watch.id || !ownedBy(status, watch.owner)) return;
    // Workflow status mirrors its children's steps. Those rows name the actual
    // child run and its mode, while the enclosing workflow has its own ID.
    const children = rows(status.steps);
    let recorded = true;
    for (const child of children.length ? children : [status]) {
      if (!await record(watch, child)) recorded = false;
    }
    if (terminal.has(String(status.state))) {
      watch.terminalAt ??= Date.now();
      if (recorded || Date.now() - watch.terminalAt > 5000) watches.delete(watch.id);
    }
  }

  function poll() {
    refresh ??= Promise.all([...watches.values()].map(async watch => {
      if (Date.now() >= watch.expiresAt) watches.delete(watch.id);
      else await readStatus(watch);
    })).then(() => undefined).finally(() => {
      refresh = undefined;
      if (!watches.size) {
        clearInterval(timer);
        timer = undefined;
      }
    });
    return refresh;
  }

  function watch(row: Row) {
    const runId = id(row.asyncId ?? row.runId ?? row.id);
    if (!owner || !ownedBy(row, owner) || !runId || typeof row.asyncDir !== "string" ||
        !isAbsolute(row.asyncDir)) return;
    backgroundRuns.add(runId);
    if (backgroundRuns.size > 4096) backgroundRuns.delete(backgroundRuns.values().next().value!);
    if (watches.has(runId) || watches.size >= 64) return;
    watches.set(runId, {
      owner, id: runId, mode: "background", taskId: id(row.taskId),
      directory: row.asyncDir, expiresAt: Date.now() + 3_600_000,
    });
    timer ??= setInterval(() => { void poll(); }, 1000).unref();
  }

  function result(row: Row, mode: Mode) {
    const runId = id(row.runId ?? row.id);
    if (!owner || !ownedBy(row, owner) || !runId) return;
    const run = { owner, id: runId, mode, taskId: id(row.taskId) };
    const children = rows(row.results);
    const delivery = Promise.all((children.length ? children : [row]).map(child => record(run, child)))
      .then(() => undefined, () => undefined);
    pending.add(delivery);
    void delivery.finally(() => pending.delete(delivery));
  }

  pi.events.on("subagent:async-started", data => watch(object(data)));
  pi.events.on("subagent:async-complete", data => {
    watch(object(data));
    if (object(data).mode !== "workflow") result(object(data), "background");
  });
  pi.events.on("subagent:foreground-complete", data => result(object(data), "foreground"));

  function delegationResult(details: unknown) {
    const row = object(details);
    if (row.asyncId) watch(row);
    else result(row, "foreground");
  }

  pi.events.on("subagent:slash:response", data => delegationResult(object(object(data).result).details));
  pi.on("tool_execution_start", event => {
    const action = object(event.args).action;
    if (event.toolName === "subagent" && (action === undefined || action === "resume")) {
      toolLaunches.add(event.toolCallId);
    }
  });
  pi.on("tool_execution_end", event => {
    if (event.toolName === "subagent" && toolLaunches.delete(event.toolCallId)) {
      delegationResult(object(event.result).details);
    }
  });

  return {
    async flush(quit: boolean) {
      if (quit) {
        clearInterval(timer);
        if (watches.size) await poll();
        watches.clear();
      }
      toolLaunches.clear();
      await Promise.allSettled(pending);
    },
  };
}
