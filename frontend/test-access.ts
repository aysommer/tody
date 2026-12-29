import { createHash, randomBytes } from "node:crypto";
import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";

// Workers inherit the test keys from Playwright's parent process.
export const editor = process.env.TEST_EDITOR ??= randomBytes(32).toString("hex");
export const viewer = process.env.TEST_VIEWER ??= randomBytes(32).toString("hex");

export function testConfig(): string {
  const dir = resolve("node_modules/.cache/tody");
  mkdirSync(dir, { recursive: true });
  const path = resolve(dir, "test-access.conf");
  const digest = (key: string) => createHash("sha256").update(key).digest("hex");
  writeFileSync(path, `owner editor ${digest(editor)}\nreader viewer ${digest(viewer)}\n`);
  return path;
}
