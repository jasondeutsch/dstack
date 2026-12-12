export function isLoopback(value: string) {
  try {
    const url = new URL(value);
    return ["http:", "https:"].includes(url.protocol) &&
      ["127.0.0.1", "localhost", "[::1]"].includes(url.hostname);
  } catch {
    return false;
  }
}

export async function ensureExperiment(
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
      // Resolve the name again in case another process created it first.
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
