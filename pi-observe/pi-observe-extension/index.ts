import { execFile } from "node:child_process";
import { randomUUID } from "node:crypto";
import { homedir } from "node:os";
import { basename, dirname, join, relative, resolve } from "node:path";
import { VERSION, type ExtensionAPI, type ExtensionContext } from "@earendil-works/pi-coding-agent";
import { Journal, type Fields } from "./journal.js";
import { contentSize, count, identifier, jsonBytes, label, object, usage } from "./metadata.js";
import { observeSubagents } from "./subagents.js";

type Run = { id: string; task: string; source: string; phase: string | null; turn: string | null; started: number };
type Skill = { id: string; name: string | null; source: string | null };
const estimator = "utf8-bytes-div-4:v1";
const maximumOccurrences = 384;
const maximumOccurrenceBytes = 112 * 1024;
const maximumFingerprintBytes = 256 * 1024;
const maximumToolOrigins = 2048;

function locationLabel(value: string) {
  const text = value.replace(/[^A-Za-z0-9 ._/@+-]+/g, "_").trim().slice(0, 128);
  return text && !text.startsWith("/") && !text.split("/").includes("..") ? text : null;
}

function git(cwd: string, args: string[]) {
  return new Promise<string | null>(done => {
    execFile("git", args, { cwd, timeout: 350, maxBuffer: 8192, encoding: "utf8" },
      (error, stdout) => done(error ? null : stdout.trim()));
  });
}

async function gitWorkspace(cwd: string): Promise<Fields | null> {
  const [paths, branch] = await Promise.all([
    git(cwd, ["rev-parse", "--show-toplevel", "--git-dir", "--git-common-dir"]),
    git(cwd, ["symbolic-ref", "--quiet", "--short", "HEAD"]),
  ]);
  if (!paths) return null;
  const [root, gitDir, commonDir, extra] = paths.split("\n");
  if (!root || !gitDir || !commonDir || extra !== undefined) return null;
  const common = resolve(cwd, commonDir);
  const subject = branch ?? await git(cwd, ["rev-parse", "--short", "HEAD"]);
  return {
    repo_name: locationLabel(basename(common) === ".git" ? basename(dirname(common)) : basename(root)),
    worktree_name: locationLabel(basename(root)),
    workspace_relative: locationLabel(relative(root, cwd)),
    git_ref: subject ? locationLabel(subject) : null,
    git_detached: !branch && !!subject,
    git_linked_worktree: resolve(cwd, gitDir) !== common,
  };
}

export default function observe(pi: ExtensionAPI) {
  if (process.env.PI_OBSERVE_DISABLED === "1") return;
  const root = resolve(process.env.PI_OBSERVE_ROOT || join(homedir(), ".pi-observe"));
  let journal: Journal | undefined;
  let context: ExtensionContext | undefined;
  let workspaceRefresh: Promise<void> | undefined;
  let workspaceSignature: string | undefined;
  let run: Run | undefined;
  let request: string | null = null;
  let completedRequest: string | null = null;
  let compaction: { id: string; started: number } | undefined;
  let lineage = randomUUID();
  let contextIndex = 0;
  let compactionGeneration = 0;
  const toolOrigins = new Map<string, string>();
  let skillPaths = new Map<string, Skill>();
  let skillCalls = new Map<string, Skill>();
  let skillSelections = new Set<string>();
  let toolOutcomes = new Map<string, string>();
  let metadata: Fields = {};
  let adapter: ReturnType<typeof observeSubagents> | undefined;
  const unsubscribe: Array<() => void> = [];
  const useAdapter = process.env.PI_OBSERVE_PI_SUBAGENTS === "1";

  function scope(): Fields {
    return {
      session_id: context?.sessionManager.getSessionId() ?? null,
      run_id: run?.id ?? null, turn_id: run?.turn ?? null, task_id: run?.task ?? null, phase: run?.phase ?? null,
    };
  }

  function emit(type: string, payload: Fields = {}, important = false) {
    journal?.emit(type, scope(), payload, important);
  }

  function safely(work: () => void) {
    try { work(); } catch { journal?.warn(); }
  }

  function pathId(path: unknown) {
    return typeof path === "string" && path.length <= 8192 ? journal?.fingerprint(resolve(path)) ?? null : null;
  }

  function refreshWorkspace(ctx: ExtensionContext) {
    if (workspaceRefresh || !journal) return;
    const target = journal;
    const ids = { ...scope(), run_id: null, task_id: null, turn_id: null, phase: null };
    workspaceRefresh = gitWorkspace(ctx.cwd).then(workspace => {
      if (!workspace || journal !== target) return;
      const signature = JSON.stringify(workspace);
      if (signature === workspaceSignature) return;
      workspaceSignature = signature;
      target.emit("session.workspace", ids, workspace, true);
    }).catch(() => {}).finally(() => { workspaceRefresh = undefined; });
  }

  function model(ctx: ExtensionContext) {
    return { model: label(ctx.model?.id), provider: label(ctx.model?.provider), context_limit_tokens: count(ctx.model?.contextWindow) };
  }

  function toolResultIdentity(message: Record<string, unknown>) {
    const call = identifier(message.toolCallId);
    const tool = identifier(message.toolName);
    const timestamp = count(message.timestamp);
    const session = context?.sessionManager.getSessionId();
    if (!call || !tool || timestamp === null || !session) return null;
    return journal?.fingerprint(JSON.stringify(["tool-result:v1", session, call, tool, timestamp])) ?? null;
  }

  function toolTextFingerprint(content: unknown, bytes: number) {
    if (bytes > maximumFingerprintBytes || !Array.isArray(content)) return null;
    const blocks = [];
    for (const part of content) {
      if (part?.type !== "text" || typeof part.text !== "string") return null;
      blocks.push(part.text);
    }
    return journal?.fingerprint(JSON.stringify(["tool-result-text:v1", blocks])) ?? null;
  }

  pi.on("session_start", async (event, ctx) => {
    try {
      context = ctx;
      lineage = randomUUID();
      contextIndex = 0;
      compactionGeneration = 0;
      toolOrigins.clear();
      workspaceSignature = undefined;
      journal = new Journal(root, {
        producer_version: "0.1.0", pi_version: VERSION, session_id: ctx.sessionManager.getSessionId(),
        capabilities: {
          context: "pi_transcript_estimate", provider_payload: "hook_seen_only",
          transport_attempts: false, tool_execution_duration: true, skill_evidence: "native_read_and_expanded_selection",
          compaction_usage: "when_present", pi_subagents_adapter: useAdapter,
          context_tool_diffs: "transcript_tool_results_v1",
        },
      }, () => {
        if (ctx.hasUI) ctx.ui.notify("pi-observe: telemetry unavailable or incomplete. Check the journal root.", "warning");
        else process.stderr.write("pi-observe: telemetry unavailable or incomplete.\n");
      });
      emit("producer.started", {}, true);
      // File initialization runs independently of requests. A short wait gives the
      // first session boundary a chance to include its stable file fingerprint.
      const initializing = journal;
      let timer: ReturnType<typeof setTimeout> | undefined;
      await Promise.race([initializing.ready(), new Promise<void>(done => { timer = setTimeout(done, 50); })]);
      clearTimeout(timer);
      if (journal !== initializing) return;
      emit("session.started", {
        reason: event.reason, session_file_id: pathId(ctx.sessionManager.getSessionFile()),
        parent_session_file_id: pathId(ctx.sessionManager.getHeader()?.parentSession),
        workspace_id: pathId(ctx.cwd), workspace_name: locationLabel(basename(ctx.cwd)),
      }, true);
      refreshWorkspace(ctx);
      unsubscribe.push(pi.events.on("pi-observe:metadata:v1", value => safely(() => {
        const candidate = object(value);
        if (candidate.session_id !== ctx.sessionManager.getSessionId()) return;
        metadata = {
          task_id: identifier(candidate.task_id), namespace: identifier(candidate.namespace),
          phase: identifier(candidate.phase), parent_run_id: identifier(candidate.parent_run_id),
          delegation_id: identifier(candidate.delegation_id),
        };
      })));
      unsubscribe.push(pi.events.on("pi-observe:outcome:v1", value => safely(() => {
        const candidate = object(value);
        if (!run || candidate.session_id !== ctx.sessionManager.getSessionId()) return;
        const kind = identifier(candidate.kind);
        const status = identifier(candidate.status);
        if (!kind || !status || !["passed", "failed", "accepted", "rejected", "unknown"].includes(status)) return;
        emit("outcome.recorded", {
          kind, status, passed: count(candidate.passed), failed: count(candidate.failed),
          source: "explicit_local_integration",
        }, true);
      })));
      if (useAdapter) adapter = observeSubagents(pi, scope, (binding, file, id, tool) => safely(() => {
        const child = pathId(file);
        if (child) journal?.emit("delegation.link", binding, {
          child_session_file_id: child, delegation_id: identifier(id), tool_call_id: identifier(tool),
          evidence: "pi_subagents_structured_metadata",
        }, true);
      }), (binding, delegationId, tool) => safely(() => {
        journal?.emit("delegation.observed", binding, {
          delegation_id: identifier(delegationId), tool_call_id: identifier(tool),
          evidence: "pi_subagents_async_started",
        }, true);
      }));
    } catch { journal?.warn(); }
  });

  pi.on("before_agent_start", event => safely(() => {
    skillPaths = new Map();
    skillSelections = new Set();
    for (const skill of event.systemPromptOptions.skills.slice(0, 512)) {
      const path = resolve(skill.filePath);
      const id = pathId(path);
      if (!id) continue;
      skillPaths.set(path, { id, name: identifier(skill.name), source: identifier(skill.sourceInfo.scope) });
    }
    if (event.messageType === "user") {
      // Pi expands native skill commands into a structured wrapper. Match only
      // the opening marker and a path from the actual discovered skill catalog.
      const selection = /^<skill name="([^"\n]{1,128})" location="([^"\n]{1,4096})">/.exec(event.prompt);
      if (selection) {
        const skill = skillPaths.get(resolve(selection[2]));
        if (skill?.name === selection[1]) skillSelections.add(skill.id);
      }
    }
  }));

  pi.on("agent_start", (_event, ctx) => safely(() => {
    context = ctx;
    refreshWorkspace(ctx);
    const id = randomUUID();
    const task = identifier(metadata.task_id ?? process.env.PI_OBSERVE_TASK_ID);
    const namespaceValue = identifier(metadata.namespace ?? process.env.PI_OBSERVE_TASK_NAMESPACE);
    const namespace = namespaceValue?.includes(":") ? null : namespaceValue;
    run = {
      id, task: task && namespace ? `${namespace}:${task}` : id,
      source: task && namespace ? "external_metadata" : "execution_group",
      phase: identifier(metadata.phase ?? process.env.PI_OBSERVE_PHASE),
      turn: null, started: performance.now(),
    };
    request = null;
    completedRequest = null;
    skillCalls.clear();
    toolOutcomes.clear();
    emit("run.started", {
      ...model(ctx), attribution_source: run.source,
      session_file_id: pathId(ctx.sessionManager.getSessionFile()),
      workspace_id: pathId(ctx.cwd),
      parent_run_id: identifier(metadata.parent_run_id),
      delegation_id: identifier(metadata.delegation_id),
    }, true);
    for (const skill of skillPaths.values()) {
      emit("skill.advertised", { ...skill });
      if (skillSelections.has(skill.id)) emit("skill.selected", { ...skill, evidence: "expanded_marker" });
    }
  }));

  pi.on("agent_end", () => safely(() => {
    if (!run) return;
    emit("run.finished", { duration_ms: count(performance.now() - run.started) }, true);
    run = undefined;
    request = null;
  }));

  pi.on("turn_start", event => safely(() => {
    if (!run) return;
    run.turn = randomUUID();
    request = null;
    completedRequest = null;
    emit("turn.started", { index: count(event.turnIndex) }, true);
  }));

  pi.on("turn_end", event => safely(() => {
    if (!run?.turn) return;
    const entry = identifier(event.messageEntryId);
    if (completedRequest && entry) {
      emit("model.transcript", { request_id: completedRequest, native_entry_id: entry }, true);
    }
    emit("turn.finished", { index: count(event.turnIndex), outcome: event.outcome }, true);
    run.turn = null;
    request = null;
    completedRequest = null;
  }));

  pi.on("session_tree", event => safely(() => {
    if (event.oldLeafId !== event.newLeafId) lineage = randomUUID();
  }));

  pi.on("context_with_system", (event, ctx) => safely(() => {
    if (!run) return;
    request = randomUUID();
    const comparisonIndex = ++contextIndex;
    const occurrences: Fields[] = [];
    const duplicateCounts = new Map<string, number>();
    let unidentifiedToolResults = 0;
    let truncated = event.messages.length > maximumOccurrences;
    for (const value of event.messages.slice(-maximumOccurrences)) {
      const message = object(value);
      const role = message.role;
      const call = identifier(message.toolCallId);
      const skill = role === "toolResult" && call ? skillCalls.get(call) : undefined;
      const bucket = skill ? "loaded_skills" :
        role === "system" ? "system" :
        role === "user" ? "user" :
        role === "assistant" ? "assistant" :
        role === "toolResult" && message.toolName === "subagent" ? "delegation_results" :
        role === "toolResult" ? "tool_results" :
        role === "compactionSummary" ? "compaction_summary" : "other";
      const content = message.content ?? message.summary;
      const marker = role === "user" && typeof content === "string"
        ? /^<skill name="([^"\n]{1,128})" location="([^"\n]{1,4096})">[\s\S]*?\n<\/skill>/.exec(content)
        : null;
      const injected = marker ? skillPaths.get(resolve(marker[2])) : undefined;
      if (marker && injected?.name === marker[1] && skillSelections.has(injected.id)) {
        occurrences.push({ bucket: "loaded_skills", ...contentSize(marker[0]), skill_id: injected.id });
        occurrences.push({ bucket: "user", ...contentSize((content as string).slice(marker[0].length)) });
      } else {
        const size = contentSize(content);
        const occurrence: Fields = { bucket, ...size, tool_call_id: call, skill_id: skill?.id ?? null };
        if (role === "toolResult") {
          const identity = toolResultIdentity(message);
          if (identity) {
            const ordinal = (duplicateCounts.get(identity) ?? 0) + 1;
            duplicateCounts.set(identity, ordinal);
            occurrence.tool_result_id = `${identity}:${ordinal}`;
            occurrence.tool_name = identifier(message.toolName);
            occurrence.origin_run_id = toolOrigins.get(identity) ?? null;
            occurrence.text_fingerprint = toolTextFingerprint(content, size.bytes);
          } else {
            unidentifiedToolResults++;
          }
        }
        occurrences.push(occurrence);
      }
      if (role === "system") {
        for (const [name, section] of Object.entries(object(message.sections))) {
          if (typeof section !== "string") continue;
          const bucket = name.includes("skill") ? "skill_catalog" :
            name === "project_context" ? "project_instructions" : "system";
          occurrences.push({ bucket, ...contentSize(section) });
        }
        if (Array.isArray(message.toolsAdded) && message.toolsAdded.length) {
          const bytes = jsonBytes(message.toolsAdded) ?? 0;
          occurrences.push({ bucket: "tool_definitions", bytes, estimated_tokens: Math.ceil(bytes / 4), opaque_blocks: 0 });
        }
      }
      if (occurrences.length >= maximumOccurrences) {
        truncated ||= occurrences.length > maximumOccurrences || event.messages.at(-1) !== value;
        break;
      }
    }
    let occurrenceBytes = 0;
    const bounded = [];
    for (const occurrence of occurrences.slice(0, maximumOccurrences).reverse()) {
      occurrenceBytes += (jsonBytes(occurrence) ?? maximumOccurrenceBytes) + 1;
      if (occurrenceBytes > maximumOccurrenceBytes) {
        truncated = true;
        break;
      }
      bounded.push(occurrence);
    }
    const currentModel = model(ctx);
    emit("model.request", { request_id: request, ...currentModel, purpose: "conversation" }, true);
    emit("context.snapshot", {
      request_id: request, stage: "pi_transcript", estimator, ...currentModel,
      lineage_id: lineage, context_index: comparisonIndex, compaction_generation: compactionGeneration,
      unidentified_tool_results: unidentifiedToolResults,
      reported_message_count: event.messages.length, truncated, occurrences: bounded.reverse(),
    });
  }));

  pi.on("before_provider_request", () => safely(() => {
    if (run && request) emit("model.provider_boundary", { request_id: request, stage: "before_provider_request" });
  }));

  pi.on("model_select", event => safely(() => {
    emit("model.selected", {
      model: label(event.model.id), provider: label(event.model.provider),
      context_limit_tokens: count(event.model.contextWindow), source: event.source,
    });
  }));

  pi.on("message_end", event => safely(() => {
    const message = event.message;
    if (!run) return;
    if (message.role === "toolResult") {
      const call = identifier(message.toolCallId);
      if (call) {
        emit("tool.transcript", {
          call_id: call, native_message_timestamp_ms: count(message.timestamp),
        });
      }
      const identity = toolResultIdentity(object(message));
      if (identity) {
        if (toolOrigins.size >= maximumToolOrigins) {
          const oldest = toolOrigins.keys().next().value;
          if (oldest) toolOrigins.delete(oldest);
        }
        toolOrigins.set(identity, run.id);
      }
      return;
    }
    if (message.role !== "assistant") return;
    const measured = message.stopReason !== "error" && message.stopReason !== "aborted" || message.usage.totalTokens > 0;
    emit("model.usage", {
      request_id: request, model: label(message.model), provider: label(message.provider),
      native_message_timestamp_ms: count(message.timestamp),
      stop_reason: identifier(message.stopReason), usage: measured ? usage(message.usage) : null,
    }, true);
    completedRequest = request;
    request = null;
  }));

  pi.on("tool_execution_start", event => safely(() => {
    if (!run) return;
    emit("tool.requested", {
      call_id: identifier(event.toolCallId), parent_call_id: identifier(event.parentToolCallId),
      tool: identifier(event.toolName), arguments_bytes: jsonBytes(event.args),
    });
    if (event.toolName !== "read") return;
    const path = object(event.args).path;
    if (typeof path !== "string" || !context) return;
    const skill = skillPaths.get(resolve(context.cwd, path));
    const id = identifier(event.toolCallId);
    if (skill && id && skillCalls.size < 2048) skillCalls.set(id, skill);
  }));

  pi.on("tool_result", event => safely(() => {
    const id = identifier(event.toolCallId);
    if (event.toolName === "subagent" && adapter) {
      const action = object(event.input).action;
      if (action === undefined || action === "run") adapter.result(event.details, scope(), id);
    }
    if (!run || !id) return;
    if (event.toolName === "bash" || event.toolName === "powershell") {
      const code = object(event.structuredContent).exit_code ?? object(event.details).exitCode;
      if (typeof code === "number" && Number.isSafeInteger(code) && toolOutcomes.size < 2048) {
        toolOutcomes.set(id, code === 0 ? "success" : "failure");
      }
    }
  }));

  pi.on("tool_execution_end", event => safely(() => {
    if (!run) return;
    const id = identifier(event.toolCallId);
    const duration = count(event.durationMs);
    const result = contentSize(object(event.result).content);
    emit("tool.finished", {
      call_id: id, parent_call_id: identifier(event.parentToolCallId), tool: identifier(event.toolName),
      status: duration === null ? "not_executed" : event.isError ? "error" : "success",
      domain_outcome: id ? toolOutcomes.get(id) ?? null : null,
      duration_ms: duration, result_bytes: result.bytes, result_estimated_tokens: result.estimated_tokens,
      opaque_blocks: result.opaque_blocks,
    }, true);
    if (!id) return;
    toolOutcomes.delete(id);
    const skill = skillCalls.get(id);
    if (!skill) return;
    if (event.isError || duration === null || result.bytes === 0) skillCalls.delete(id);
    else emit("skill.loaded", { ...skill, call_id: id, evidence: "successful_native_read", ...result }, true);
  }));

  pi.on("session_before_compact", event => safely(() => {
    compaction = { id: randomUUID(), started: performance.now() };
    emit("compaction.started", { compaction_id: compaction.id, reason: event.reason }, true);
  }));

  pi.on("session_compact", event => safely(() => {
    compactionGeneration++;
    emit("compaction.finished", {
      compaction_id: compaction?.id ?? null, reason: event.reason, status: "success",
      duration_ms: compaction ? count(performance.now() - compaction.started) : null,
      tokens_before: count(event.compactionEntry.tokensBefore),
      summary_estimated_tokens: contentSize(event.compactionEntry.summary).estimated_tokens,
      usage: usage(event.compactionEntry.usage),
    }, true);
    compaction = undefined;
  }));

  pi.on("session_compact_failed", event => safely(() => {
    emit("compaction.finished", {
      compaction_id: compaction?.id ?? null, reason: event.reason, status: event.aborted ? "aborted" : "error",
      duration_ms: compaction ? count(performance.now() - compaction.started) : null,
    }, true);
    compaction = undefined;
  }));

  pi.on("session_shutdown", async () => {
    adapter?.stop();
    unsubscribe.splice(0).forEach(stop => stop());
    await workspaceRefresh;
    emit("session.finished", {}, true);
    await journal?.close();
    journal = undefined;
    context = undefined;
    run = undefined;
    metadata = {};
  });
}
