import { Buffer } from "node:buffer";

export function object(value: unknown): Record<string, unknown> {
  return value !== null && typeof value === "object" ? value as Record<string, unknown> : {};
}

export function identifier(value: unknown): string | null {
  return typeof value === "string" && /^[A-Za-z0-9][A-Za-z0-9_.:-]{0,127}$/.test(value) ? value : null;
}

export function label(value: unknown): string | null {
  return typeof value === "string" && /^[A-Za-z0-9][A-Za-z0-9_.:/+@-]{0,127}$/.test(value)
    && !value.includes("//") && !value.includes("..") ? value : null;
}

export function count(value: unknown): number | null {
  return typeof value === "number" && Number.isFinite(value) && value >= 0 &&
    value <= Number.MAX_SAFE_INTEGER ? Math.round(value) : null;
}

export function jsonBytes(value: unknown): number | null {
  try {
    const json = JSON.stringify(value);
    return json === undefined ? null : Buffer.byteLength(json);
  } catch {
    return null;
  }
}

export function contentSize(content: unknown) {
  if (typeof content === "string") {
    const bytes = Buffer.byteLength(content);
    return { bytes, estimated_tokens: Math.ceil(bytes / 4), opaque_blocks: 0 };
  }
  let bytes = 0;
  let opaque = 0;
  for (const part of Array.isArray(content) ? content : []) {
    if (typeof part?.text === "string") bytes += Buffer.byteLength(part.text);
    else if (part?.type === "thinking" && typeof part.thinking === "string") bytes += Buffer.byteLength(part.thinking);
    else if (part?.type === "toolCall") bytes += jsonBytes(part.arguments) ?? 0;
    else opaque++;
  }
  return { bytes, estimated_tokens: Math.ceil(bytes / 4), opaque_blocks: opaque };
}

export function usage(value: unknown) {
  const raw = object(value);
  const input = count(raw.input);
  const cacheRead = count(raw.cacheRead);
  const cacheWrite = count(raw.cacheWrite);
  const cost = object(raw.cost);
  const costMicros = typeof cost.total === "number" ? count(cost.total * 1_000_000) : null;
  const output = count(raw.output);
  if (input === null || output === null) return null;
  return {
    input_tokens: cacheRead === null || cacheWrite === null ? null : count(input + cacheRead + cacheWrite),
    uncached_input_tokens: input, output_tokens: output, cache_read_tokens: cacheRead,
    cache_write_tokens: cacheWrite, reasoning_tokens: count(raw.reasoning),
    cost_usd_micros: costMicros, cost_kind: costMicros === null ? null : cost.totalFromProvider === true ? "billed" : "estimated",
    source: "pi_usage",
  };
}
