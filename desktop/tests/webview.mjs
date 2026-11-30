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

async function launch(source, scenario, extraArgs = []) {
  const profile = await fs.mkdtemp(path.join(root, "webview-"));
  const started = performance.now();
  try {
    await exec(executable, [source, profile, scenario, ...extraArgs], { timeout: 30000 });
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
  // The native reader reports the IPC error using its own file-open flags.
  await deniedRead(source, () => launch(source, "accessDenied"));
  assert.equal(hash(await fs.readFile(source)), hash("[]"));

  await launch(path.join(copy, "absent", "games.json"), "notFound");
  assert.deepEqual(await fs.readdir(copy), ["games.json"]);

  const historical = path.join(root, "historical-profile");
  const native = path.join(root, "native-profile");
  const game = path.join(root, "installed-game");
  const executable = path.join(game, "Smoke added.exe");
  await fs.mkdir(path.join(historical, "Profiles", "custom"), { recursive: true });
  await fs.mkdir(game);
  const historicalFile = path.join(historical, "games.json");
  const records = JSON.parse(fixture);
  records[0].IsFavorite = true;
  records[0].CoverImageUrl = "chosen.png";
  const files = new Map([
    ["games.json", Buffer.from(JSON.stringify(records))],
    ["config.json", Buffer.from(JSON.stringify({
      Language: "pt-BR", ShowOnlyFavorites: true, DefaultProfileName: "Smoke preset",
      Network: { ProxyHost: "https://fixture-user:fixture-pass@example.invalid", ProxyRequiresAuth: true },
    }))],
    ["Profiles/custom/Smoke.json", Buffer.from('{"Name":"Smoke preset","IniSettings":{"Extra":{"Key":"auto"}}}')],
    ["chosen.png", Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+jR9sAAAAASUVORK5CYII=", "base64")],
  ]);
  for (const [name, content] of files) await fs.writeFile(path.join(historical, name), content);
  await fs.writeFile(path.join(game, "sentinel.txt"), "untouched");
  await fs.writeFile(executable, "inert fixture");
  await launch(historicalFile, "nativeImport", [native, executable]);
  const library = path.join(native, "library.json");
  const persisted = await fs.readFile(library);
  await launch(historicalFile, "nativeReopen", [native, executable]);
  assert.equal(hash(await fs.readFile(library)), hash(persisted));
  for (const [name, content] of files) assert.equal(hash(await fs.readFile(path.join(historical, name))), hash(content));
  const media = JSON.parse(await fs.readFile(path.join(native, "media.json"), "utf8"));
  const chosen = media.entries.find(({ state }) => state === "copiedUserMedia");
  assert.equal(hash(await fs.readFile(path.join(native, chosen.location))), hash(files.get("chosen.png")));
  for (const name of await fs.readdir(native)) {
    assert.ok(!(await fs.readFile(path.join(native, name))).includes("fixture-pass"));
  }
  assert.deepEqual((await fs.readdir(game)).sort(), ["Smoke added.exe", "sentinel.txt"]);
  assert.equal(await fs.readFile(path.join(game, "sentinel.txt"), "utf8"), "untouched");
  assert.equal(await fs.readFile(executable, "utf8"), "inert fixture");
} finally {
  await fs.rm(root, { recursive: true, force: true, maxRetries: 8, retryDelay: 250 });
}
