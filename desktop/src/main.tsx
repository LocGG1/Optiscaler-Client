import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import { changeLibrary, getLibrary, getProfile, importProfile } from "./ipc.ts";
import { errorCode, visibleGames } from "./library.ts";
import type { LibraryErrorCode, LibrarySnapshot, Platform } from "./library.ts";
import { getMessages } from "./locales.ts";
import { moveVisibleGame, profileErrorCode } from "./profile.ts";
import type { LibraryChange, NativeSnapshot, ProfileErrorCode, ProfileStatus } from "./profile.ts";
import { getProfileCopy, profileErrorMessage } from "./profile-locales.ts";
import { GameActions, GameNameDialog, ImportProfile, ImportResults, RemoveGame } from "./profile-ui.tsx";
import "./style.css";

type Failure =
  | { scope: "preview"; code: LibraryErrorCode }
  | { scope: "profile"; code: ProfileErrorCode };

type View = Exclude<ProfileStatus, { kind: "preview" }>
  | { kind: "loading" }
  | { kind: "preview"; library: LibrarySnapshot }
  | { kind: "error"; failure: Failure };

type Dialog = { kind: "add" } | { kind: "remove" | "rename"; key: string; name: string };
type Operation = "import" | "change";
type OperationFailure = { kind: Operation; code: ProfileErrorCode };

const platformNames = (messages: ReturnType<typeof getMessages>[1]): Record<Platform, string> => ({
  steam: "Steam", epic: "Epic", gog: "GOG", xbox: "Xbox", ea: "EA",
  battleNet: "Battle.net", ubisoft: "Ubisoft", lutris: "Lutris",
  manual: messages.manual, custom: messages.custom, unknown: messages.unknown,
});

async function loadView(): Promise<View> {
  let status: ProfileStatus;
  try {
    status = await getProfile();
  } catch (error) {
    return { kind: "error", failure: { scope: "profile", code: profileErrorCode(error) } };
  }
  if (status.kind !== "preview") return status;
  try {
    return { kind: "preview", library: await getLibrary() };
  } catch (error) {
    return { kind: "error", failure: { scope: "preview", code: errorCode(error) } };
  }
}

function Library() {
  const [view, setView] = useState<View>({ kind: "loading" });
  const [attempt, setAttempt] = useState(0);
  const [search, setSearch] = useState("");
  const [favoritesOverride, setFavoritesOverride] = useState<boolean>();
  const [showHidden, setShowHidden] = useState(false);
  const [dialog, setDialog] = useState<Dialog>();
  const [operation, setOperation] = useState<Operation>();
  const [operationError, setOperationError] = useState<OperationFailure>();
  const [imported, setImported] = useState(false);
  const operationLock = useRef(false);
  const searchComposing = useRef(false);
  const searchInput = useRef<HTMLInputElement>(null);
  const heading = useRef<HTMLHeadingElement>(null);
  const retryButton = useRef<HTMLButtonElement>(null);
  const restoreFocusFrom = useRef<HTMLElement | null | undefined>(undefined);

  useEffect(() => {
    let active = true;
    void loadView().then((loaded) => {
      if (active) setView(loaded);
    });
    return () => { active = false; };
  }, [attempt]);

  useLayoutEffect(() => {
    const previous = restoreFocusFrom.current;
    if (previous === undefined || view.kind === "loading") return;
    restoreFocusFrom.current = undefined;
    if (document.activeElement !== document.body) return;
    const fallback = searchInput.current ?? retryButton.current ?? heading.current;
    (previous?.isConnected ? previous : fallback)?.focus();
  });

  const profile = view.kind === "ready" ? view.profile : undefined;
  const [locale, messages] = getMessages(profile?.language
    ? [profile.language, ...navigator.languages] : navigator.languages);
  const copy = getProfileCopy(locale);
  useLayoutEffect(() => { document.documentElement.lang = locale; }, [locale]);
  const names = platformNames(messages);
  const favoritesOnly = favoritesOverride ?? profile?.showOnlyFavorites ?? false;
  const library = profile ?? (view.kind === "preview" ? view.library : undefined);
  const nativeGames = profile ? visibleGames(profile.games, search, { favoritesOnly, showHidden }) : undefined;
  const games = nativeGames ?? visibleGames(library?.games ?? [], search);
  const busy = operation !== undefined;

  function clearSearch() {
    setSearch("");
    searchInput.current?.focus();
  }

  function retry() {
    restoreFocusFrom.current = null;
    setOperationError(undefined);
    setView({ kind: "loading" });
    setAttempt((value) => value + 1);
  }

  function closeDialog() {
    setDialog(undefined);
    setOperationError(undefined);
  }

  async function run(kind: Operation, work: () => Promise<NativeSnapshot | null>) {
    if (operationLock.current) return;
    operationLock.current = true;
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    setOperation(kind);
    setOperationError(undefined);
    try {
      const snapshot = await work();
      if (snapshot !== null) {
        setView({ kind: "ready", profile: snapshot });
        if (kind === "import") setImported(true);
        setDialog(undefined);
      }
    } catch (error) {
      const code = profileErrorCode(error);
      setOperationError({ kind, code });
      if (["conflict", "alreadyImported", "profileMissing", "durabilityUncertain"].includes(code)) {
        setDialog(undefined);
        const loaded = await loadView();
        setView(loaded);
        if (loaded.kind === "error") setOperationError(undefined);
      }
    } finally {
      restoreFocusFrom.current = previous === document.body ? null : previous;
      operationLock.current = false;
      setOperation(undefined);
    }
  }

  function change(request: LibraryChange) {
    if (profile) void run("change", () => changeLibrary(profile.revision, request));
  }

  function openDialog(value: Dialog) {
    if (operationLock.current) return;
    setOperationError(undefined);
    setDialog(value);
  }

  const error = view.kind === "error" ? view.failure : undefined;
  const actionError = operationError && {
    code: operationError.code,
    text: profileErrorMessage(operationError.code, copy, operationError.kind),
  };
  const retryable = error?.scope === "profile"
    ? error.code !== "futureVersion"
    : error && ["notFound", "accessDenied", "unavailable"].includes(error.code);

  return (
    <main>
      <header>
        <h1 ref={heading} tabIndex={-1}>{messages.games}</h1>
        {library && (
          <form role="search" onSubmit={(event) => event.preventDefault()}>
            <input
              ref={searchInput}
              type="text"
              inputMode="search"
              aria-label={messages.search}
              placeholder={messages.search}
              value={search}
              onChange={(event) => setSearch(event.currentTarget.value)}
              onCompositionStart={() => { searchComposing.current = true; }}
              onCompositionEnd={() => { searchComposing.current = false; }}
              onKeyDown={(event) => {
                if (event.key === "Escape" && !event.nativeEvent.isComposing && !searchComposing.current) {
                  event.preventDefault();
                  clearSearch();
                }
              }}
            />
            {search && <button type="button" onClick={clearSearch}>{messages.clear}</button>}
          </form>
        )}
      </header>
      <div role="status">
        {view.kind === "loading" && <p>{messages.loading}</p>}
        {operation && !dialog && <p data-operation={operation}>{operation === "import" ? copy.importing : copy.saving}</p>}
      </div>
      {error && (
        <>
          <p role="alert" data-error={error.code}>
            {error.scope === "preview" ? messages.errors[error.code] : profileErrorMessage(error.code, copy, "read")}
          </p>
          {retryable && <button ref={retryButton} type="button" onClick={retry}>{messages.retry}</button>}
        </>
      )}
      {actionError && !dialog && (
        <p role="alert" data-error={actionError.code}>{actionError.text}</p>
      )}
      {view.kind === "needsImport" && (
        <ImportProfile copy={copy} busy={busy} run={(choose) => void run("import", () => importProfile(choose))} />
      )}
      {profile && (
        <>
          <ImportResults copy={copy} summary={profile.importSummary} gamesLabel={messages.games}
            locale={locale} expanded={imported} />
          <div className="actions library-tools">
            <button type="button" data-action="add" aria-disabled={busy} onClick={() => openDialog({ kind: "add" })}>
              {copy.add}
            </button>
            <label>
              <input type="checkbox" data-filter="favorites" checked={favoritesOnly}
                onChange={(event) => setFavoritesOverride(event.currentTarget.checked)} />
              {copy.favorites}
            </label>
            <label>
              <input type="checkbox" data-filter="hidden" checked={showHidden}
                onChange={(event) => setShowHidden(event.currentTarget.checked)} />
              {copy.showHidden}
            </label>
          </div>
        </>
      )}
      {library && (
        <>
          {library.warnings.length > 0 && <p role="status">{messages.warnings}</p>}
          {games.length === 0 ? (
            <p role="status" data-empty={library.games.length === 0 ? "library" : "results"}>
              {library.games.length === 0 ? messages.empty : messages.noMatches}
            </p>
          ) : (
            <ul aria-label={messages.games}>
              {games.map(({ game, index }, position) => {
                const native = nativeGames?.[position]?.game;
                const name = game.name.trim() ? game.name : game.id || messages.unknown;
                return (
                  <li key={native?.key ?? index} data-game-id={game.id} data-game-key={native?.key}
                    className={native ? "editable-game" : undefined}>
                    <div>
                      <span>{name}</span>
                      {native?.historicalOptiscalerInstalled && (
                        <small className="historical-install">{copy.installationPending}</small>
                      )}
                    </div>
                    <small>{names[game.platform]}</small>
                    {native && nativeGames && (
                      <GameActions game={native} name={name} copy={copy} busy={busy}
                        first={position === 0} last={position === nativeGames.length - 1}
                        act={(action) => {
                          if (action === "favorite") change({ kind: "favorite", key: native.key, value: !native.isFavorite });
                          else if (action === "hide") change({ kind: "hidden", key: native.key, value: !native.isHidden });
                          else if (action === "remove") openDialog({ kind: "remove", key: native.key, name });
                          else if (action === "rename") openDialog({ kind: "rename", key: native.key, name: native.name });
                          else {
                            const request = moveVisibleGame(nativeGames, position, action === "move-up" ? -1 : 1);
                            if (request) change(request);
                          }
                        }}
                      />
                    )}
                  </li>
                );
              })}
            </ul>
          )}
        </>
      )}
      {dialog && dialog.kind !== "remove" && (
        <GameNameDialog copy={copy} busy={busy} close={closeDialog} error={actionError}
          existingName={dialog.kind === "rename" ? dialog.name : undefined}
          submit={(name) => change(dialog.kind === "rename"
            ? { kind: "rename", key: dialog.key, name } : { kind: "add", name })} />
      )}
      {dialog?.kind === "remove" && (
        <RemoveGame copy={copy} name={dialog.name} close={closeDialog} confirm={() => {
          closeDialog();
          change({ kind: "remove", key: dialog.key });
        }} />
      )}
    </main>
  );
}

const root = document.getElementById("root");
if (!root) throw new Error("Missing application root");
createRoot(root).render(<Library />);
