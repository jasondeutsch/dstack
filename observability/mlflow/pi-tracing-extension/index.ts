import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { loadConfig, parseBool } from "@desek/pi-mlflow-tracing/src/config.env.ts";
import { MlflowExporter } from "@desek/pi-mlflow-tracing/src/mlflow.exporter.ts";
import { TraceBuilder } from "@desek/pi-mlflow-tracing/src/trace.builder.ts";
import { observeDelegations } from "./delegations.ts";
import { conversationRole, githubExperimentName, traceTags, traceWorkspace } from "./trace-identity.ts";

function isLoopback(value: string) {
  try {
    const url = new URL(value);
    return ["http:", "https:"].includes(url.protocol) &&
      ["127.0.0.1", "localhost", "[::1]"].includes(url.hostname);
  } catch {
    return false;
  }
}

async function ensureExperiment(
  trackingUri: string,
  name: string,
  headers: Record<string, string>,
  localFetch: typeof fetch,
): Promise<string> {
  const api = `${trackingUri.replace(/\/+$/, "")}/api/2.0/mlflow/experiments`;
  const lookupUrl = `${api}/get-by-name?experiment_name=${encodeURIComponent(name)}`;
  const lookup = () => localFetch(lookupUrl, { headers });
  let response = await lookup();
  if (response.status === 404) {
    const missing = await response.json() as { error_code?: string };
    if (missing.error_code === "RESOURCE_DOES_NOT_EXIST") {
      const createHeaders = new Headers(headers);
      createHeaders.set("Content-Type", "application/json");
      const created = await localFetch(`${api}/create`, {
        method: "POST",
        headers: createHeaders,
        body: JSON.stringify({ name }),
      });
      // Resolve the name again in case another Pi process created it first.
      response = await lookup();
      if (!response.ok) {
        throw new Error(`Could not provision experiment "${name}" (HTTP ${created.status}).`);
      }
    }
  }
  if (!response.ok) {
    throw new Error(`Could not look up experiment "${name}" (HTTP ${response.status}).`);
  }
  const { experiment } = await response.json() as {
    experiment?: { experiment_id?: string | number; lifecycle_stage?: string };
  };
  if (experiment?.lifecycle_stage === "deleted") {
    throw new Error(`Experiment "${name}" was deleted. Restore it or use a different name.`);
  }
  const id = experiment?.experiment_id;
  if (id === undefined || !/^\d+$/.test(String(id))) {
    throw new Error(`MLflow returned no usable ID for experiment "${name}".`);
  }
  return String(id);
}

export default function activate(pi: ExtensionAPI) {
  const experiment = process.env.PI_MLFLOW_EXPERIMENT?.trim();
  const enableFlag = process.env.PI_MLFLOW_ENABLE;
  if (enableFlag !== undefined && !parseBool(enableFlag)) return;

  const local = "http://127.0.0.1:5500";
  const configuredTrackingUri = process.env.PI_MLFLOW_TRACKING_URI || local;
  const config = loadConfig({
    ...process.env,
    PI_MLFLOW_TRACKING_URI: configuredTrackingUri,
    PI_MLFLOW_ENDPOINT: process.env.PI_MLFLOW_ENDPOINT || `${configuredTrackingUri.replace(/\/+$/, "")}/v1/traces`,
  });
  if (!config.endpoint || !config.trackingUri ||
      !isLoopback(config.endpoint) || !isLoopback(config.trackingUri)) {
    process.stderr.write("dstack MLflow tracing requires local HTTP(S) URLs.\n");
    return;
  }

  const { endpoint, trackingUri } = config;
  // Resolve lazily so a down server does not delay Pi or child startup. A new
  // loop can try again after a failed lookup, including after starting MLflow.
  const localFetch: typeof fetch = (url, options) => fetch(url, {
    ...options,
    redirect: "error",
    signal: options?.signal ?? AbortSignal.timeout(3000),
  });
  let workspaceDirectory = process.cwd();
  let experimentName: Promise<string> | undefined;
  let connection: Promise<MlflowExporter | undefined> | undefined;
  let lastWarning: string | undefined;
  function connect(notify?: (message: string) => void) {
    experimentName ??= experiment
      ? Promise.resolve(experiment)
      : githubExperimentName(workspaceDirectory).then(name => name ?? "Default");
    connection ??= experimentName
      .then(name => ensureExperiment(trackingUri, name, config.headers, localFetch))
      .then(experimentId => {
        lastWarning = undefined;
        return new MlflowExporter({ endpoint, experimentId, headers: config.headers }, localFetch);
      })
      .catch((error: unknown) => {
        connection = undefined;
        const detail = error instanceof Error ? error.message : "Experiment setup failed.";
        const message = `MLflow tracing: ${detail}`;
        if (message !== lastWarning) {
          lastWarning = message;
          if (notify) notify(message);
          else process.stderr.write(message + "\n");
        }
        return undefined;
      });
    return connection;
  }

  const builder = new TraceBuilder();
  const delegations = observeDelegations(pi, connect);
  const pending = new Set<Promise<void>>();
  let workspace: ReturnType<typeof traceWorkspace> | undefined;
  let role = "parent";
  pi.on("before_agent_start", (event, ctx) => {
    workspaceDirectory = ctx.cwd;
    workspace = traceWorkspace(ctx.cwd);
    role = conversationRole(event.systemPrompt);
    builder.beforeAgentStart(event, ctx.sessionManager.getSessionId());
  });
  pi.on("turn_end", event => builder.turnEnd(event));
  pi.on("tool_execution_start", event => builder.toolExecutionStart(event));
  pi.on("tool_execution_end", event => builder.toolExecutionEnd(event));
  pi.on("agent_end", (_event, ctx) => {
    const trace = builder.agentEnd();
    if (!trace) return;
    const agentRole = role;
    const notify = ctx.hasUI ? (message: string) => ctx.ui.notify(message, "warning") : undefined;
    const delivery = Promise.all([connect(notify), workspace]).then(([exporter, identity]) => {
      if (!exporter || !identity) return;
      trace.root.name = `${identity.name} / ${agentRole}`;
      Object.assign(trace.root.attributes, identity.tags, traceTags({ agent_role: agentRole }));
      exporter.export(trace);
    });
    pending.add(delivery);
    void delivery.finally(() => pending.delete(delivery));
  });
  pi.on("session_shutdown", async event => {
    await delegations.flush(event.reason === "quit");
    await Promise.allSettled(pending);
    await (await connection)?.flush();
  });
}
