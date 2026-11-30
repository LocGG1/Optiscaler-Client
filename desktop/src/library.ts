export type Platform =
  | "steam" | "epic" | "gog" | "xbox" | "ea" | "battleNet" | "ubisoft"
  | "lutris" | "manual" | "custom" | "unknown";

interface FrameGenerationSettings {
  route: number;
  output: number;
  multiFrameMode: number;
  advancedMode: boolean;
  dynamicTargetFps: number | null;
  appliedAtUtc: string | null;
  nvngxReplacement: number;
  dlssEnablerVersion: string | null;
  streamlineVersion: string | null;
}

export interface Game {
  id: string;
  name: string;
  platform: Platform;
  legacyPlatform: number;
  installPath: string;
  executablePath: string;
  coverImageUrl: string | null;
  iconImagePath: string | null;
  isHidden: boolean;
  isFavorite: boolean;
  displayOrder: number;
  frameGenerationSettings: FrameGenerationSettings | null;
  upscalingQualitySettings: {
    preset: number;
    customRatio: number;
    appliedAtUtc: string | null;
  } | null;
  outputUpscalerSettings: { backend: number; appliedAtUtc: string | null } | null;
  historicalOptiscalerInstalled: boolean;
}

export interface LibrarySnapshot {
  revision: string;
  games: Game[];
  warnings: { code: "unknownPlatform" | "duplicateId" | "missingId"; recordIndex: number }[];
}

export const libraryErrorCodes = [
  "sourceRequired", "invalidSource", "notFound", "accessDenied",
  "invalidJson", "invalidRecord", "tooLarge", "unavailable",
] as const;

export type LibraryErrorCode = (typeof libraryErrorCodes)[number];

export type LibraryError =
  | { code: "sourceRequired" | "invalidSource"; phase: "selectSource"; recoveryAction: "selectCopy" }
  | { code: "notFound" | "unavailable"; phase: "read"; recoveryAction: "retry" }
  | { code: "accessDenied"; phase: "read"; recoveryAction: "checkAccess" }
  | { code: "tooLarge"; phase: "read"; recoveryAction: "selectCopy" }
  | { code: "invalidJson" | "invalidRecord"; phase: "decode"; recoveryAction: "selectCopy" };

export function errorCode(error: unknown): LibraryErrorCode {
  if (error && typeof error === "object" && "code" in error) {
    return libraryErrorCodes.find((code) => code === error.code) ?? "unavailable";
  }
  return "unavailable";
}

// Case-map each code point without expansion, as in the legacy ordinal search.
// Greek letters with prosgegrammeni expand in uppercase but share a lowercase form.
function ordinalCase(value: string) {
  return Array.from(value, (letter) => {
    if (letter === "ı" || letter === "ſ") return letter;
    const upper = letter.toUpperCase();
    if ([...upper].length === 1) return upper;
    return letter.toLowerCase();
  }).join("");
}

export function visibleGames<T extends Game>(
  games: readonly T[], search: string, { favoritesOnly = false, showHidden = false } = {},
) {
  const query = /^\p{White_Space}*$/u.test(search) ? "" : ordinalCase(search);
  return games.map((game, index) => ({ game, index }))
    .filter(({ game }) => (showHidden || !game.isHidden) && (!favoritesOnly || game.isFavorite)
      && (!query || ordinalCase(game.name).includes(query)))
    .sort((a, b) => a.game.displayOrder - b.game.displayOrder || a.index - b.index);
}
