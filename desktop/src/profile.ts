import { libraryErrorCodes } from "./library.ts";
import type { Game, LibrarySnapshot } from "./library.ts";

export type NativeGame = Game & { key: string };

export const summaryCounts = [
  "games", "profiles", "media", "preferences", "pendingCredentials", "incompatible",
] as const;

export type ImportSummary = Record<(typeof summaryCounts)[number], number> & { legacyPlaintext: boolean };

export interface NativeSnapshot extends LibrarySnapshot {
  games: NativeGame[];
  importSummary: ImportSummary;
  language: string | null;
  showOnlyFavorites: boolean;
}

export type ProfileStatus =
  | { kind: "preview" }
  | { kind: "needsImport" }
  | { kind: "ready"; profile: NativeSnapshot };

export type LibraryChange =
  | { kind: "favorite" | "hidden"; key: string; value: boolean }
  | { kind: "remove"; key: string }
  | { kind: "add"; name: string }
  | { kind: "rename"; key: string; name: string }
  | { kind: "reorder"; keys: string[] };

export const profileErrorCodes = [
  ...libraryErrorCodes, "sourceChanged", "futureVersion", "profileBusy", "conflict",
  "invalidChange", "profileMissing", "alreadyImported", "durabilityUncertain",
] as const;

export type ProfileErrorCode = (typeof profileErrorCodes)[number];

export function profileErrorCode(error: unknown): ProfileErrorCode {
  if (error && typeof error === "object" && "code" in error) {
    return profileErrorCodes.find((code) => code === error.code) ?? "unavailable";
  }
  return "unavailable";
}

export function moveVisibleGame(
  games: readonly { game: NativeGame }[], index: number, step: -1 | 1,
): LibraryChange | undefined {
  const current = games[index];
  const adjacent = games[index + step];
  if (!current || !adjacent) return undefined;
  const keys = games.map(({ game }) => game.key);
  keys[index] = adjacent.game.key;
  keys[index + step] = current.game.key;
  return { kind: "reorder", keys };
}
