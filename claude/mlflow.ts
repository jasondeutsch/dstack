import {ensureExperiment, isLoopback} from '../observability/mlflow/pi-tracing-extension/experiment.ts';
import {githubExperimentName} from '../observability/mlflow/pi-tracing-extension/trace-identity.ts';

export async function claudeEnvironment(cwd: string, role: string): Promise<NodeJS.ProcessEnv> {
  const env = {...process.env};
  delete env.CLAUDECODE;
  // Dstack uses native OTLP for Claude; avoid exporting the same session via the MLflow plugin.
  env.MLFLOW_CLAUDE_TRACING_ENABLED = 'false';
  if (env.DSTACK_MLFLOW_ENABLE === '0') {
    env.CLAUDE_CODE_ENABLE_TELEMETRY = '0';
    return env;
  }

  const uri = env.DSTACK_MLFLOW_TRACKING_URI || 'http://127.0.0.1:5500';
  try {
    if (!isLoopback(uri)) throw new Error('Dstack MLflow tracing requires a local HTTP(S) URL.');
    const experiment = env.DSTACK_MLFLOW_EXPERIMENT?.trim() || await githubExperimentName(cwd) || 'Default';
    const localFetch: typeof fetch = (url, options) => fetch(url, {
      ...options, redirect: 'error', signal: AbortSignal.timeout(3000),
    });
    const experimentId = await ensureExperiment(uri, experiment, {}, localFetch);
    const attributes = (env.OTEL_RESOURCE_ATTRIBUTES || '').split(',')
      .filter(value => value && !/^dstack\.(harness|role)=/.test(value));
    Object.assign(env, {
      CLAUDE_CODE_ENABLE_TELEMETRY: '1',
      CLAUDE_CODE_ENHANCED_TELEMETRY_BETA: '1',
      OTEL_TRACES_EXPORTER: 'otlp',
      OTEL_METRICS_EXPORTER: 'none',
      OTEL_LOGS_EXPORTER: 'none',
      OTEL_EXPORTER_OTLP_TRACES_PROTOCOL: 'http/protobuf',
      OTEL_EXPORTER_OTLP_TRACES_ENDPOINT: `${uri.replace(/\/+$/, '')}/v1/traces`,
      OTEL_EXPORTER_OTLP_TRACES_HEADERS: `x-mlflow-experiment-id=${experimentId}`,
      OTEL_RESOURCE_ATTRIBUTES: [...attributes, 'dstack.harness=claude', `dstack.role=${encodeURIComponent(role)}`].join(','),
      OTEL_LOG_USER_PROMPTS: env.DSTACK_MLFLOW_DETAILS === '1' ? '1' : '0',
      OTEL_LOG_TOOL_DETAILS: env.DSTACK_MLFLOW_DETAILS === '1' ? '1' : '0',
      ENABLE_BETA_TRACING_DETAILED: env.DSTACK_MLFLOW_DETAILS === '1' ? '1' : '0',
      BETA_TRACING_ENDPOINT: uri.replace(/\/+$/, ''),
    });
  } catch (error) {
    // The agent still runs if the optional local trace server is unavailable.
    env.CLAUDE_CODE_ENABLE_TELEMETRY = '0';
    process.stderr.write(`MLflow tracing unavailable: ${error instanceof Error ? error.message : String(error)}\n`);
  }
  return env;
}
