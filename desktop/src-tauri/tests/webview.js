/* global smokeConfig */
document.addEventListener("DOMContentLoaded", () => {
  const check = (condition, message) => {
    if (!condition) throw new Error(message);
  };

  async function waitFor(predicate, description) {
    for (let attempt = 0; attempt < 200; attempt++) {
      if (predicate()) return;
      await new Promise((resolve) => setTimeout(resolve, 25));
    }
    throw new Error(description);
  }

  function sameJson(actual, expected) {
    if (Object.is(actual, expected)) return true;
    if (!actual || !expected || typeof actual !== "object" || typeof expected !== "object") return false;
    const keys = Object.keys(expected);
    return Object.keys(actual).length === keys.length &&
      keys.every((key) => Object.hasOwn(actual, key) && sameJson(actual[key], expected[key]));
  }

  const call = (command, args) => window.__TAURI_INTERNALS__.invoke(command, args);
  const invoke = () => call("get_library");
  const listed = () => Array.from(document.querySelectorAll("[data-game-id]"), (item) =>
    [item.dataset.gameId, item.querySelector("span").textContent],
  );

  function typeText(input, text) {
    const setValue = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set;
    setValue.call(input, text);
    input.dispatchEvent(new Event("input", { bubbles: true }));
  }

  async function button(action, scope = document) {
    return waitFor(() => {
      const candidate = scope.querySelector('[data-action="' + action + '"]');
      if (!candidate || candidate.disabled || candidate.getAttribute("aria-disabled") === "true") return false;
      candidate.click();
      return true;
    }, "missing enabled action " + action);
  }

  async function nativeLibrary(scenario) {
    const loaded = () => call("get_profile").then((result) => result.profile);
    const favorites = () => document.querySelector('[data-filter="favorites"]');
    if (scenario === "nativeReopen") {
      const profile = await loaded();
      const lunar = profile.games.find((record) => record.name === "Órbita Lunar");
      const station = profile.games.find((record) => record.name === "Orbit Station");
      check(profile.games.length === 6 && !lunar.isFavorite && station.isFavorite,
        "persisted library differs after reopening");
      await waitFor(() => favorites()?.checked && document.documentElement.lang === "pt-BR",
        "imported language or favorites preference was lost on reopening");
      await button("remove", document.querySelector('[data-game-key="' + station.key + '"]'));
      await button("cancel", document.querySelector('dialog[data-dialog="remove"]'));
      check((await loaded()).revision === profile.revision, "cancel on reopening changed the revision");
      favorites().click();
      await waitFor(() => document.querySelectorAll("[data-game-key]").length === 5,
        "reopening did not restore the unfiltered view");
      return;
    }

    check((await call("get_profile")).kind === "needsImport", "new native profile unexpectedly exists");
    await button("import-default");
    await waitFor(() => favorites()?.checked && listed().length === 2, "native import did not restore favorites");
    const before = await loaded();
    check(document.documentElement.lang === "pt-BR" && before.importSummary.profiles === 1 &&
      before.importSummary.media === 1 && before.importSummary.pendingCredentials === 1 &&
      document.querySelector("[data-legacy-plaintext]"), "wrong import summary or locale");
    const lunar = before.games.find((record) => record.name === "Órbita Lunar");
    const station = before.games.find((record) => record.name === "Orbit Station");
    check(before.games.length === 6 && lunar.isFavorite && station.isFavorite &&
      lunar.frameGenerationSettings.dynamicTargetFps === 72, "native import changed the historical facts");

    const search = document.querySelector('form[role="search"] input');
    check(search instanceof HTMLInputElement, "missing native search field");
    const row = (key) => document.querySelector('[data-game-key="' + key + '"]');
    typeText(search, "Órbita");
    await waitFor(() => document.querySelectorAll("[data-game-key]").length === 1 && row(lunar.key),
      "favorite search did not isolate the intended row");
    await button("favorite", row(lunar.key));
    await waitFor(() => document.querySelector('[data-empty="results"]'), "unfavorited game stayed in the filter");
    const unfavorited = await loaded();
    check(unfavorited.games.length === 6 &&
      unfavorited.games.find((game) => game.key === station.key).isFavorite,
    "editing a favorite changed records outside the filter");
    const conflict = await call("change_library", {
      revision: before.revision, change: { kind: "remove", key: station.key },
    }).then(() => null, (error) => error);
    check(conflict?.code === "conflict" && conflict.revision === unfavorited.revision,
      "stale revision was allowed to change the native library");

    favorites().click();
    await button("add");
    const dialog = document.querySelector('dialog[data-dialog="add"]');
    check(dialog instanceof HTMLDialogElement, "missing add dialog");
    await button("choose-game-executable", dialog);
    await waitFor(() => !document.querySelector('dialog[data-dialog="add"]'), "addition did not finish");
    check(listed().length === 1 && listed()[0][1] === "Órbita Lunar", "addition ignored the active search");
    typeText(search, "Smoke added");
    await waitFor(() => listed().length === 1 && listed()[0][1] === "Smoke added",
      "new matching game did not appear in the filter");
    const added = await loaded();
    const newGame = added.games.find((record) => record.name === "Smoke added");
    check(added.games.length === 7 && newGame?.executablePath.endsWith("Smoke added.exe"),
      "manual addition changed existing entries or lost the executable");

    await button("remove", row(newGame.key));
    await button("cancel", document.querySelector('dialog[data-dialog="remove"]'));
    check((await loaded()).revision === added.revision, "cancel changed the native revision");
    await button("remove", row(newGame.key));
    await button("confirm-remove", document.querySelector('dialog[data-dialog="remove"]'));
    await waitFor(() => document.querySelector('[data-empty="results"]'), "removed game stayed in the filtered view");
    const changed = await loaded();
    check(changed.games.length === 6 && !changed.games.some(({ key }) => key === newGame.key) &&
      changed.games.some(({ key }) => key === station.key), "removal changed the wrong record");
  }

  async function run() {
    if (smokeConfig === null) {
      for (const [command, args] of [
        ["get_library", {}], ["get_profile", {}], ["import_profile", { chooseSource: false }],
        ["change_library", { revision: "invalid", change: { kind: "reorder", keys: [] } }],
      ]) {
        const denial = await call(command, args).then(() => "", (error) => error);
        check(typeof denial === "string" && denial.includes(command) && /not allowed/i.test(denial),
          "expected the Tauri ACL to deny " + command);
      }
      return;
    }

    const [scenario, snapshot, errors, externalUrl] = smokeConfig;
    if (scenario === "nativeImport" || scenario === "nativeReopen") {
      await nativeLibrary(scenario);
      return;
    }
    if (scenario === "empty") {
      const result = await invoke();
      check(result.games.length === 0 && result.warnings.length === 0, "invalid empty snapshot");
      await waitFor(() => document.querySelector('[data-empty="library"]'), "missing empty-library UI");
      return;
    }
    if (scenario !== "populated") {
      const code = scenario.split(":")[0];
      const expected = JSON.parse(errors).find((error) => error.code === code);
      const error = await invoke().then(() => null, (rejection) => rejection);
      check(expected && sameJson(error, expected), "wrong public error envelope");
      await waitFor(() => document.querySelector('[role="alert"][data-error="' + code + '"]'),
        "missing library error UI");
      return;
    }

    const result = await invoke();
    check(sameJson(result, JSON.parse(snapshot)), "wrong historical snapshot DTO");
    const visible = [1, 2, 0, 4, 5].map((index) => [result.games[index].id, result.games[index].name]);
    await waitFor(() => sameJson(listed(), visible), "wrong initial order, IDs or names");
    check(!document.querySelector("main img"), "the game name was interpreted as HTML");

    const search = document.querySelector('input[aria-label]');
    check(search instanceof HTMLInputElement, "missing accessible search input");
    search.focus();
    check(document.activeElement === search, "search cannot receive focus");
    typeText(search, "ÓRBITA");
    await waitFor(() => sameJson(listed(), visible.slice(0, 1)), "accented search did not filter");
    document.querySelector('form button[type="button"]').click();
    await waitFor(() => search.value === "" && sameJson(listed(), visible), "clear did not restore library");
    check(document.activeElement === search, "clear did not return focus to search");

    typeText(search, "no such game");
    await waitFor(() => document.querySelector('[data-empty="results"]'), "missing no-results UI");
    search.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    await waitFor(() => search.value === "" && sameJson(listed(), visible), "Escape did not clear search");

    window.location.assign(externalUrl);
    await new Promise((resolve) => setTimeout(resolve, 300));
    check(sameJson(listed(), visible), "external navigation replaced the library");
  }

  void run().then(
    () => { document.title = "Smoke: ok"; },
    (error) => { document.title = "Smoke: " + error.message; },
  );
}, { once: true });
