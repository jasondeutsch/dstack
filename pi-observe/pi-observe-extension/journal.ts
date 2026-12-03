import { createHmac, randomBytes, randomUUID } from "node:crypto";
import { constants } from "node:fs";
import { link, lstat, mkdir, open, rename, unlink, writeFile } from "node:fs/promises";
import { join } from "node:path";

const MAX_RECORD = 128 * 1024;
const MAX_QUEUE = 4 * 1024 * 1024;
const SEGMENT_SIZE = 8 * 1024 * 1024;

export const secureFlags = constants.O_NOFOLLOW;
export type Fields = Record<string, unknown>;

async function privateDirectory(path: string) {
  await mkdir(path, { mode: 0o700, recursive: true });
  const stat = await lstat(path);
  if (!stat.isDirectory() || (stat.mode & 0o077) !== 0) throw new Error("directory");
}

async function fingerprintKey(root: string): Promise<Buffer> {
  const path = join(root, "fingerprint.key");
  const temporary = join(root, `.key-${randomUUID()}`);
  try {
    await writeFile(temporary, randomBytes(32), { mode: 0o600, flag: "wx" });
    await link(temporary, path);
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
  } finally {
    await unlink(temporary).catch(() => {});
  }
  const file = await open(path, constants.O_RDONLY | secureFlags);
  try {
    const stat = await file.stat();
    if (!stat.isFile() || stat.size !== 32 || (stat.mode & 0o077) !== 0) throw new Error("key");
    return await file.readFile();
  } finally {
    await file.close();
  }
}

export class Journal {
  readonly id = randomUUID();
  private sequence = 0;
  private segment = 0;
  private size = 0;
  private queued = 0;
  private dropped = 0;
  private disabled = false;
  private queue: Buffer[] = [];
  private writing?: Promise<void>;
  private file?: Awaited<ReturnType<typeof open>>;
  private directory: string;
  private started = performance.now();
  private key?: Buffer;
  private lastDiagnostic = -Infinity;
  private heartbeat?: ReturnType<typeof setInterval>;

  constructor(private root: string, private manifest: Fields, private diagnostic: () => void) {
    this.directory = join(root, "producers", this.id);
    this.heartbeat = setInterval(() => this.emit("producer.heartbeat", {}, {}, true), 5000);
    this.heartbeat.unref?.();
  }

  fingerprint(value: string): string | null {
    return this.key ? createHmac("sha256", this.key).update(value).digest("hex") : null;
  }

  private async initialize() {
    await privateDirectory(this.root);
    this.key ??= await fingerprintKey(this.root);
    await privateDirectory(join(this.root, "producers"));
    await mkdir(this.directory, { mode: 0o700 });
    const temporary = join(this.directory, ".manifest");
    await writeFile(temporary, JSON.stringify({
      ...this.manifest, schema_version: 1, producer_id: this.id, created_at: new Date().toISOString(),
    }), { mode: 0o600, flag: "wx" });
    await rename(temporary, join(this.directory, "manifest.json"));
  }

  private record(type: string, ids: Fields, payload: Fields) {
    this.sequence++;
    return Buffer.from(JSON.stringify({
      schema_version: 1, event_id: `${this.id}:${this.sequence}`, producer_id: this.id,
      sequence: this.sequence, occurred_at: new Date().toISOString(),
      monotonic_ms: Math.round(performance.now() - this.started), type, ...ids, payload,
    }) + "\n");
  }

  emit(type: string, ids: Fields, payload: Fields, important = false) {
    if (this.disabled) return;
    const line = this.record(type, ids, payload);
    if (line.length > MAX_RECORD || this.queued + line.length > MAX_QUEUE * (important ? 1 : 0.75)) {
      this.dropped++;
      this.schedule();
      return;
    }
    this.queue.push(line);
    this.queued += line.length;
    this.schedule();
  }

  private schedule() {
    if (this.writing || this.disabled) return;
    this.writing = this.drain().catch(async () => {
      this.disabled = true;
      this.queue = [];
      this.queued = 0;
      clearInterval(this.heartbeat);
      await this.file?.close().catch(() => {});
      this.warn();
    }).finally(() => {
      this.writing = undefined;
      if (this.queue.length) this.schedule();
    });
  }

  warn() {
    const now = performance.now();
    if (now - this.lastDiagnostic < 30_000) return;
    this.lastDiagnostic = now;
    try { this.diagnostic(); } catch { /* A diagnostic cannot affect Pi. */ }
  }

  private async drain() {
    if (this.segment === 0) await this.initialize();
    while (this.queue.length || this.dropped) {
      const batch = this.queue;
      this.queue = [];
      this.queued = 0;
      if (this.dropped) {
        batch.push(this.record("producer.loss", {}, { count: this.dropped }));
        this.dropped = 0;
      }
      let index = 0;
      while (index < batch.length) {
        if (!this.file || this.size + batch[index].length > SEGMENT_SIZE) {
          await this.file?.close();
          this.file = undefined;
          this.segment++;
          const name = `events-${String(this.segment).padStart(6, "0")}.jsonl`;
          this.file = await open(join(this.directory, name), "ax", 0o600);
          this.size = 0;
        }
        let end = index;
        let bytes = 0;
        while (end < batch.length && this.size + bytes + batch[end].length <= SEGMENT_SIZE) {
          bytes += batch[end++].length;
        }
        const data = Buffer.concat(batch.slice(index, end), bytes);
        let offset = 0;
        while (offset < data.length) {
          const { bytesWritten } = await this.file.write(data, offset, data.length - offset);
          if (!bytesWritten) throw new Error("write");
          offset += bytesWritten;
        }
        this.size += data.length;
        if (process.env.PI_OBSERVE_FSYNC === "1") await this.file.sync();
        index = end;
      }
    }
  }

  async ready() {
    await this.writing;
  }

  async close() {
    clearInterval(this.heartbeat);
    this.emit("producer.stopped", {}, {}, true);
    const finish = async () => {
      while (this.writing) await this.writing;
      if (!this.disabled) await this.file?.close();
    };
    let timeout: ReturnType<typeof setTimeout> | undefined;
    try {
      await Promise.race([finish(), new Promise<void>(resolve => { timeout = setTimeout(resolve, 750); })]);
    } catch {
      this.warn();
    } finally {
      clearTimeout(timeout);
    }
  }
}
