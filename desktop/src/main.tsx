import { useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import { getLibrary } from "./ipc.ts";
import { errorCode, visibleGames } from "./library.ts";
import type { LibraryErrorCode, LibrarySnapshot, Platform } from "./library.ts";
import { getMessages } from "./locales.ts";
import "./style.css";

type View =
  | { kind: "loading" }
  | { kind: "ready"; library: LibrarySnapshot }
  | { kind: "error"; code: LibraryErrorCode };

const [locale, messages] = getMessages(navigator.languages);
document.documentElement.lang = locale;
const platformNames: Record<Platform, string> = {
  steam: "Steam", epic: "Epic", gog: "GOG", xbox: "Xbox", ea: "EA",
  battleNet: "Battle.net", ubisoft: "Ubisoft", lutris: "Lutris",
  manual: messages.manual, custom: messages.custom, unknown: messages.unknown,
};

function Library() {
  const [view, setView] = useState<View>({ kind: "loading" });
  const [attempt, setAttempt] = useState(0);
  const [search, setSearch] = useState("");
  const searchInput = useRef<HTMLInputElement>(null);

  useEffect(() => {
    let active = true;
    void getLibrary().then(
      (library) => { if (active) setView({ kind: "ready", library }); },
      (error: unknown) => { if (active) setView({ kind: "error", code: errorCode(error) }); },
    );
    return () => { active = false; };
  }, [attempt]);

  const games = view.kind === "ready" ? visibleGames(view.library.games, search) : [];

  function clearSearch() {
    setSearch("");
    searchInput.current?.focus();
  }

  return (
    <main>
      <header>
        <h1>{messages.games}</h1>
        {view.kind === "ready" && (
          <form role="search" onSubmit={(event) => event.preventDefault()}>
            <input
              ref={searchInput}
              type="text"
              inputMode="search"
              aria-label={messages.search}
              placeholder={messages.search}
              value={search}
              onChange={(event) => setSearch(event.currentTarget.value)}
              onKeyDown={(event) => {
                if (event.key === "Escape" && !event.nativeEvent.isComposing) clearSearch();
              }}
            />
            {search && <button type="button" onClick={clearSearch}>{messages.clear}</button>}
          </form>
        )}
      </header>
      {view.kind === "loading" && <p role="status">{messages.loading}</p>}
      {view.kind === "error" && (
        <>
          <p role="alert" data-error={view.code}>{messages.errors[view.code]}</p>
          {["notFound", "accessDenied", "unavailable"].includes(view.code) && (
            <button type="button" onClick={() => {
              setView({ kind: "loading" });
              setAttempt(attempt + 1);
            }}>{messages.retry}</button>
          )}
        </>
      )}
      {view.kind === "ready" && (
        <>
          {view.library.warnings.length > 0 && <p role="status">{messages.warnings}</p>}
          {games.length === 0 ? (
            <p role="status" data-empty={view.library.games.length === 0 ? "library" : "results"}>
              {view.library.games.length === 0 ? messages.empty : messages.noMatches}
            </p>
          ) : (
            <ul aria-label={messages.games}>
              {games.map(({ game, index }) => (
                <li key={index} data-game-id={game.id}>
                  <span>{game.name.trim() ? game.name : game.id || messages.unknown}</span>
                  <small>{platformNames[game.platform]}</small>
                </li>
              ))}
            </ul>
          )}
        </>
      )}
    </main>
  );
}

const root = document.getElementById("root");
if (!root) throw new Error("Missing application root");
createRoot(root).render(<Library />);
