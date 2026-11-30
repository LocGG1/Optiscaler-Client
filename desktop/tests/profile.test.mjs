import assert from "node:assert/strict";
import { test } from "node:test";
import { visibleGames } from "../src/library.ts";
import { getProfileCopy, profileErrorMessage } from "../src/profile-locales.ts";
import { moveVisibleGame, profileErrorCode, profileErrorCodes, summaryCounts } from "../src/profile.ts";

test("filtered reorder uses only visible keys even when historical IDs are duplicated", () => {
  const games = [
    { key: "a", id: "duplicate", name: "Orbit", displayOrder: 0, isFavorite: true, isHidden: false },
    { key: "b", id: "hidden", name: "Orbit", displayOrder: 1, isFavorite: true, isHidden: true },
    { key: "c", id: "duplicate", name: "Orbit", displayOrder: 2, isFavorite: true, isHidden: false },
    { key: "d", id: "unmatched", name: "Far away", displayOrder: 3, isFavorite: true, isHidden: false },
    { key: "e", id: "unstarred", name: "Orbit", displayOrder: 4, isFavorite: false, isHidden: false },
  ];
  const original = structuredClone(games);
  const filtered = visibleGames(games, "orbit", { favoritesOnly: true });
  assert.deepEqual(filtered.map(({ game }) => game.key), ["a", "c"]);
  assert.deepEqual(moveVisibleGame(filtered, 1, -1), { kind: "reorder", keys: ["c", "a"] });
  assert.equal(moveVisibleGame(filtered, 1, 1), undefined);
  assert.deepEqual(visibleGames(games, "", { showHidden: true }).map(({ game }) => game.key), ["a", "b", "c", "d", "e"]);
  assert.deepEqual(games, original);
});

test("the import summary and profile errors have copy in each desktop locale", () => {
  for (const locale of ["de", "en", "es", "fr", "it", "ja", "ko", "nl", "pl", "pt-BR", "ru", "tr", "zh-CN", "zh-TW"]) {
    const copy = getProfileCopy(locale);
    for (const key of summaryCounts.filter((key) => key !== "games")) assert.ok(copy[key]);
    for (const code of profileErrorCodes) {
      assert.equal(profileErrorCode({ code }), code);
      assert.ok(profileErrorMessage(code, copy, "read"));
    }
    assert.ok(copy.removePrompt.includes("{0}"));
  }
  assert.equal(profileErrorCode({ code: "unexpected", message: "private" }), "unavailable");
});
