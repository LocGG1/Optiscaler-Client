import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { errorCode, libraryErrorCodes, visibleGames } from "../src/library.ts";
import { getMessages } from "../src/locales.ts";

const fixtureDirectory = new URL("../src-tauri/tests/fixtures/", import.meta.url);
const snapshot = JSON.parse(readFileSync(new URL("snapshot.json", fixtureDirectory), "utf8"));
const errors = JSON.parse(readFileSync(new URL("errors.json", fixtureDirectory), "utf8"));
const indices = (search) => visibleGames(snapshot.games, search).map(({ index }) => index);

test("search is a projection ordered as in Avalonia with stable ties and hidden rows excluded", () => {
  const original = structuredClone(snapshot);
  assert.deepEqual(indices(""), [1, 2, 0, 4, 5]);
  assert.deepEqual(indices("orBIT"), [2, 0, 5]);
  assert.deepEqual(indices("ÓRBITA"), [1]);
  assert.deepEqual(indices(" Orbit"), []);
  assert.deepEqual(indices("   "), [1, 2, 0, 4, 5]);
  assert.deepEqual(indices("\u0085"), [1, 2, 0, 4, 5]);
  assert.deepEqual(indices("\ufeff"), []);
  assert.deepEqual(indices("not in the copy"), []);
  assert.deepEqual(indices(""), [1, 2, 0, 4, 5]);
  assert.deepEqual(snapshot, original);
});

test("matching is case-insensitive without accent removal or multi-character expansion", () => {
  const games = ["Şehir", "Laß", "Işık", "Kelvin", "𐐀", "ᾀ", "ſong"].map((name) => ({
    name, isHidden: false, displayOrder: 0,
  }));
  const match = (query) => visibleGames(games, query).map(({ game }) => game.name);
  assert.deepEqual(match("şehir"), ["Şehir"]);
  assert.deepEqual(match("sehir"), []);
  assert.deepEqual(match("lass"), []);
  assert.deepEqual(match("ışık"), []);
  assert.deepEqual(match("kelvin"), []);
  assert.deepEqual(match("𐐨"), ["𐐀"]);
  assert.deepEqual(match("ᾈ"), ["ᾀ"]);
  assert.deepEqual(match("song"), []);
});

test("the frontend recognizes every shared error code and provides a safe fallback", () => {
  assert.deepEqual(errors.map(({ code }) => code), [...libraryErrorCodes]);
  for (const shared of errors) assert.equal(errorCode(shared), shared.code);
  for (const unknown of [null, "private", { code: "unexpected", path: "private" }]) {
    assert.equal(errorCode(unknown), "unavailable");
  }
});

test("all Avalonia languages cover every public error and respect language preference order", () => {
  const supported = ["de", "en", "es", "fr", "it", "ja", "ko", "nl", "pl", "pt-BR", "ru", "tr", "zh-CN", "zh-TW"];
  for (const tag of supported) {
    const [locale, messages] = getMessages([tag]);
    assert.equal(locale, tag);
    assert.deepEqual(Object.keys(messages.errors), [...libraryErrorCodes]);
    assert.ok(Object.values(messages.errors).every(Boolean));
  }
  assert.equal(getMessages(["xx", "fr-CA"])[0], "fr");
  assert.equal(getMessages(["zh-Hant-HK"])[0], "zh-TW");
  assert.equal(getMessages(["pt-PT"])[0], "pt-BR");
  assert.equal(getMessages(["constructor"])[0], "en");
});
