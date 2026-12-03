import { constants } from "node:fs";
import { open } from "node:fs/promises";
import { isAbsolute, join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { identifier, object } from "./metadata.js";
import { type Fields, secureFlags } from "./journal.js";

type EmitLink = (binding: Fields, path: string, run: unknown, tool?: unknown) => void;

// Optional read-only adapter for pi-subagents 0.90.0. Native child profiles load
// the observer explicitly. Only structured launch/result metadata is examined.
export function observeSubagents(
  pi: ExtensionAPI, scope: () => Fields, emit: EmitLink,
  observed: (binding: Fields, run: string, tool?: unknown) => void,
) {
  const watches = new Map<string, {
    directory: string; binding: Fields; tool: unknown; until: number; paths: Set<string>;
  }>();
  let polling = false;
  let stopped = false;
  const timer = setInterval(() => { void poll(); }, 500);
  timer.unref?.();

  function watch(data: unknown, binding: Fields, tool?: unknown) {
    const row = object(data);
    const run = identifier(row.asyncId ?? row.id);
    const directory = row.asyncDir;
    if (!run || typeof directory !== "string" || !isAbsolute(directory)) return;
    const prior = watches.get(run);
    if (prior) {
      prior.tool ??= tool;
      return;
    }
    observed(binding, run, tool);
    if (watches.size >= 64) return;
    watches.set(run, { directory, binding, tool, until: Date.now() + 3_600_000, paths: new Set() });
  }

  function result(data: unknown, binding: Fields, tool?: unknown) {
    const row = object(data);
    const run = identifier(row.runId);
    if (run && typeof row.sessionFile === "string" && isAbsolute(row.sessionFile)) {
      emit(binding, row.sessionFile, run, tool);
    }
    if (run && Array.isArray(row.results)) {
      for (const value of row.results.slice(0, 128)) {
        const child = object(value);
        if (typeof child.sessionFile === "string" && isAbsolute(child.sessionFile)) {
          emit(binding, child.sessionFile, identifier(child.runId) ?? run, tool);
        }
      }
    }
    if (row.asyncId) watch(row, binding, tool);
  }

  async function poll() {
    if (polling || stopped) return;
    polling = true;
    try {
      for (const [run, active] of watches) {
        if (stopped) break;
        if (Date.now() > active.until) {
          watches.delete(run);
          continue;
        }
        try {
          const file = await open(join(active.directory, "status.json"),
            constants.O_RDONLY | constants.O_NONBLOCK | secureFlags);
          try {
            const stat = await file.stat();
            if (!stat.isFile() || stat.size > 512 * 1024) continue;
            const bytes = Buffer.alloc(stat.size + 1);
            const { bytesRead } = await file.read(bytes, 0, bytes.length, 0);
            if (bytesRead > stat.size || !bytesRead) continue;
            const status = object(JSON.parse(bytes.toString("utf8", 0, bytesRead)));
            if (stopped || identifier(status.runId ?? status.id) !== run) continue;
            const steps = Array.isArray(status.steps) ? status.steps.slice(0, 128) : [];
            for (const value of [status, ...steps]) {
              const step = object(value);
              const path = step.sessionFile;
              if (typeof path !== "string" || !isAbsolute(path) || active.paths.has(path)) continue;
              active.paths.add(path);
              emit(active.binding, path, identifier(step.runId) ?? run, active.tool);
            }
            if (["complete", "completed", "failed", "stopped", "cancelled", "timed_out"].includes(String(status.state))) {
              watches.delete(run);
            }
          } finally {
            await file.close();
          }
        } catch { /* A launch can precede an atomic status update. */ }
      }
    } finally {
      polling = false;
    }
  }

  const off = [
    pi.events.on("subagent:async-started", (data) => watch(data, scope(), object(data).toolCallId)),
    pi.events.on("subagent:slash:response", (data) => result(object(object(data).result).details, scope())),
  ];
  return {
    result,
    stop() {
      stopped = true;
      clearInterval(timer);
      watches.clear();
      off.forEach(unsubscribe => unsubscribe());
    },
  };
}
