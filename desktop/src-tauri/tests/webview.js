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

  const invoke = () => window.__TAURI_INTERNALS__.invoke("get_library");
  const listed = () => Array.from(document.querySelectorAll("[data-game-id]"), (item) =>
    [item.dataset.gameId, item.querySelector("span").textContent],
  );

  async function run() {
    if (smokeConfig === null) {
      const denial = await invoke().then(() => "", (error) => error);
      check(typeof denial === "string" && /get_library.*not allowed/i.test(denial),
        "expected the Tauri ACL to deny get_library");
      return;
    }

    const [scenario, snapshot, errors, externalUrl] = smokeConfig;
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
    const setValue = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set;
    function typeSearch(text) {
      setValue.call(search, text);
      search.dispatchEvent(new Event("input", { bubbles: true }));
    }
    typeSearch("ÓRBITA");
    await waitFor(() => sameJson(listed(), visible.slice(0, 1)), "accented search did not filter");
    document.querySelector('form button[type="button"]').click();
    await waitFor(() => search.value === "" && sameJson(listed(), visible), "clear did not restore library");
    check(document.activeElement === search, "clear did not return focus to search");

    typeSearch("no such game");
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
