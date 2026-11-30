import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";

const root = new URL("../src-tauri/", import.meta.url);
const read = (name) => readFileSync(new URL(name, root), "utf8");

test("registry, app manifest, IPC client and grants expose the same local commands", () => {
  const registry = read("src/commands.in").match(/^library_commands!\(([a-z_,\s]+)\);\s*$/);
  assert.ok(registry);
  const commands = registry[1].split(",").map((value) => value.trim()).filter(Boolean);
  assert.deepEqual(commands, ["get_library", "get_profile", "import_profile", "change_library"]);
  const main = read("src/main.rs");
  assert.deepEqual([...main.matchAll(/\.invoke_handler\(/g)].length, 1);
  assert.match(main, /generate_handler!\[\$\(\$command\),\+\]/);
  assert.match(main, /include!\("commands\.in"\)/);
  const build = read("build.rs");
  assert.match(build, /AppManifest::new\(\)\.commands\(COMMANDS\)/);
  assert.match(build, /include!\("src\/commands\.in"\)/);
  const client = [...read("../src/ipc.ts").matchAll(/invoke<[^>]+>\("([a-z_]+)"/g)];
  assert.deepEqual(client.map((match) => match[1]), commands);

  const { app } = JSON.parse(read("tauri.conf.json"));
  assert.deepEqual(app.windows.map(({ label }) => label), ["main"]);
  assert.deepEqual(app.security.capabilities, ["library-main"]);
  assert.deepEqual(readdirSync(new URL("capabilities/", root)), ["library-main.json"]);
  const capability = JSON.parse(read("capabilities/library-main.json"));
  assert.equal(capability.identifier, "library-main");
  assert.equal(capability.local, true);
  assert.equal(capability.remote, undefined);
  assert.equal(capability.windows, undefined);
  assert.deepEqual(capability.webviews, ["main"]);
  assert.deepEqual(capability.permissions, commands.map((name) => "allow-" + name.replaceAll("_", "-")));
  assert.equal(app.withGlobalTauri, undefined);
  assert.equal(app.security.assetProtocol, undefined);
  assert.match(app.security.csp, /default-src 'none'/);
  assert.match(app.security.csp, /connect-src ipc: http:\/\/ipc\.localhost;/);
});
