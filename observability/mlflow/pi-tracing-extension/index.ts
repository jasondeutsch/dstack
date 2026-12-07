import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { loadConfig, parseBool } from "@desek/pi-mlflow-tracing/src/config.env.ts";
import { MlflowExporter } from "@desek/pi-mlflow-tracing/src/mlflow.exporter.ts";
import {
  resolveExperimentId, unknownNameMessage,
} from "@desek/pi-mlflow-tracing/src/mlflow.experiment.ts";
import { TraceBuilder } from "@desek/pi-mlflow-tracing/src/trace.builder.ts";
import { observeDelegations } from "./delegations.ts";
import { conversationRole, traceTags, traceWorkspace } from "./trace-identity.ts";

function isLoopback(value: string) {
  try {
    const url = new URL(value);
    return ["http:", "https:"].includes(url.protocol) &&
      ["127.0.0.1", "localhost", "[::1]"].includes(url.hostname);
  } catch {
    return false;
  }
}

export default function activate(pi: ExtensionAPI) {
  if (!parseBool(process.env.PI_MLFLOW_ENABLE)) return;

  const local = "http://127.0.0.1:5500";
  const configuredTrackingUri = process.env.PI_MLFLOW_TRACKING_URI || local;
  const config = loadConfig({
    ...process.env,
    PI_MLFLOW_TRACKING_URI: configuredTrackingUri,
    PI_MLFLOW_ENDPOINT: process.env.PI_MLFLOW_ENDPOINT || `${configuredTrackingUri.replace(/\/+$/, "")}/v1/traces`,
    PI_MLFLOW_EXPERIMENT: process.env.PI_MLFLOW_EXPERIMENT || "Default",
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
  let connection: Promise<MlflowExporter | undefined> | undefined;
  let warned = false;
  function connect() {
    connection ??= resolveExperimentId(trackingUri, config.experiment, localFetch)
      .then(result => {
        if (result.ok) return new MlflowExporter({
          endpoint, experimentId: result.id, headers: config.headers,
        }, localFetch);
        if (result.reason === "not-found" && !warned) {
          warned = true;
          process.stderr.write(unknownNameMessage(config.experiment) + "\n");
        }
        return undefined;
      })
      .catch(() => undefined)
      .then(exporter => {
        if (!exporter) connection = undefined;
        return exporter;
      });
    return connection;
  }

  const builder = new TraceBuilder();
  const delegations = observeDelegations(pi, connect);
  const pending = new Set<Promise<void>>();
  let workspace: ReturnType<typeof traceWorkspace> | undefined;
  let role = "parent";
  pi.on("before_agent_start", (event, ctx) => {
    workspace = traceWorkspace(ctx.cwd);
    role = conversationRole(event.systemPrompt);
    builder.beforeAgentStart(event, ctx.sessionManager.getSessionId());
  });
  pi.on("turn_end", event => builder.turnEnd(event));
  pi.on("tool_execution_start", event => builder.toolExecutionStart(event));
  pi.on("tool_execution_end", event => builder.toolExecutionEnd(event));
  pi.on("agent_end", () => {
    const trace = builder.agentEnd();
    if (!trace) return;
    const agentRole = role;
    const delivery = Promise.all([connect(), workspace]).then(([exporter, identity]) => {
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
