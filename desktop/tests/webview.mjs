import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { createHash } from "node:crypto";
import * as fs from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";

const exec = promisify(execFile);
const isWindows = process.platform === "win32";
const executable = process.argv[2] ?? fileURLToPath(
  new URL("../src-tauri/target/debug/optiscaler-desktop" + (isWindows ? ".exe" : ""), import.meta.url),
);
const root = await fs.mkdtemp(path.join(os.tmpdir(), "optiscaler-webview-"));
const fixture = await fs.readFile(new URL("../src-tauri/tests/fixtures/games.json", import.meta.url));
const hash = (bytes) => createHash("sha256").update(bytes).digest("hex");

async function launch(source, scenario) {
  const profile = await fs.mkdtemp(path.join(root, "webview-"));
  const started = performance.now();
  try {
    await exec(executable, [source, profile, scenario], { timeout: 30000 });
    console.log(scenario, ((performance.now() - started) / 1000).toFixed(3) + " s");
  } catch (error) {
    throw new Error(scenario + " failed (exit " + (error.code ?? error.signal) + ")\n" + error.stderr,
      { cause: error });
  }
}

async function deniedRead(source, test) {
  if (isWindows) {
    const systemRoot = process.env.SystemRoot;
    assert.ok(systemRoot, "missing Windows system directory");
    // Git Bash can put a different whoami.exe before System32 on PATH.
    const system32 = path.join(systemRoot, "System32");
    const whoami = path.join(system32, "whoami.exe");
    const icacls = path.join(system32, "icacls.exe");
    const { stdout } = await exec(whoami, ["/user", "/fo", "csv", "/nh"]);
    const sid = stdout.match(/S-\d+(?:-\d+)+/)?.[0];
    assert.ok(sid, "missing Windows user SID");
    await exec(icacls, [source, "/deny", "*" + sid + ":(R)"]);
    try {
      await test();
    } finally {
      await exec(icacls, [source, "/remove:d", "*" + sid]);
    }
  } else {
    await fs.chmod(source, 0o000);
    try {
      await test();
    } finally {
      await fs.chmod(source, 0o600);
    }
  }
}

try {
  const copy = await fs.mkdtemp(path.join(root, "cópia de testes-"));
  const source = path.join(copy, "games.json");

  await fs.writeFile(source, fixture);
  await launch(source, "populated");
  await launch(source, "populated");
  assert.equal(hash(await fs.readFile(source)), hash(fixture));
  assert.deepEqual(await fs.readdir(copy), ["games.json"]);

  for (const [scenario, data] of [
    ["empty", "[]"], ["invalidJson:zero-bytes", ""], ["invalidJson:truncated", "[{"],
    ["invalidRecord", "null"],
  ]) {
    await fs.writeFile(source, data);
    await launch(source, scenario);
    assert.equal(hash(await fs.readFile(source)), hash(data));
  }

  await fs.writeFile(source, "[]");
  await deniedRead(source, async () => {
    await assert.rejects(fs.readFile(source), { code: /EACCES|EPERM/ });
    await launch(source, "accessDenied");
  });
  assert.equal(hash(await fs.readFile(source)), hash("[]"));

  await launch(path.join(copy, "absent", "games.json"), "notFound");
  assert.deepEqual(await fs.readdir(copy), ["games.json"]);
} finally {
  await fs.rm(root, { recursive: true, force: true, maxRetries: 8, retryDelay: 250 });
}
