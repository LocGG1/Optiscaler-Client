import { useLayoutEffect, useRef, useState } from "react";
import type { FormEvent, ReactNode } from "react";
import { summaryCounts } from "./profile.ts";
import type { ImportSummary, NativeGame, ProfileErrorCode } from "./profile.ts";
import type { ProfileCopy } from "./profile-locales.ts";

export function ImportProfile({
  copy, busy, run,
}: { copy: ProfileCopy; busy: boolean; run: (chooseSource: boolean) => void }) {
  return (
    <section aria-labelledby="import-title" className="import-panel">
      <h2 id="import-title">{copy.importTitle}</h2>
      <p>{copy.importPrompt}</p>
      <div className="actions">
        <button type="button" data-action="import-default" aria-disabled={busy} onClick={() => run(false)}>
          {copy.importDefault}
        </button>
        <button type="button" data-action="import-folder" aria-disabled={busy} onClick={() => run(true)}>
          {copy.importFolder}
        </button>
      </div>
    </section>
  );
}

export function ImportResults({
  summary, copy, gamesLabel, locale, expanded,
}: {
  summary: ImportSummary; copy: ProfileCopy; gamesLabel: string; locale: string; expanded: boolean;
}) {
  const format = new Intl.NumberFormat(locale);
  return (
    <details data-import-summary open={expanded || undefined}>
      <summary>{copy.importSummary}</summary>
      <dl className="import-counts">
        {summaryCounts.map((key) => (
          <div key={key}>
            <dt>{key === "games" ? gamesLabel : copy[key]}</dt>
            <dd data-count={key}>{format.format(summary[key])}</dd>
          </div>
        ))}
      </dl>
      {summary.legacyPlaintext && <p data-legacy-plaintext>{copy.credentialNotice}</p>}
    </details>
  );
}

export function GameActions({
  game, name, copy, busy, first, last, act,
}: {
  game: NativeGame; name: string; copy: ProfileCopy; busy: boolean; first: boolean; last: boolean;
  act: (action: "favorite" | "hide" | "move-up" | "move-down" | "remove" | "rename") => void;
}) {
  const label = (action: string) => `${action} (${name})`;
  return (
    <div className="actions game-actions">
      <button type="button" data-action="favorite" aria-disabled={busy}
        aria-label={label(copy.favorite)} title={copy.favorite} aria-pressed={game.isFavorite}
        onClick={() => act("favorite")}>
        <span aria-hidden="true">{game.isFavorite ? "★" : "☆"}</span>
      </button>
      <button type="button" data-action="hide" aria-disabled={busy}
        aria-label={label(game.isHidden ? copy.show : copy.hide)} onClick={() => act("hide")}>
        {game.isHidden ? copy.show : copy.hide}
      </button>
      <button type="button" data-action="move-up" aria-disabled={busy || first}
        aria-label={label(copy.moveUp)} title={copy.moveUp} onClick={() => act("move-up")}>
        <span aria-hidden="true">↑</span>
      </button>
      <button type="button" data-action="move-down" aria-disabled={busy || last}
        aria-label={label(copy.moveDown)} title={copy.moveDown} onClick={() => act("move-down")}>
        <span aria-hidden="true">↓</span>
      </button>
      <button type="button" data-action="rename" aria-disabled={busy}
        aria-label={label(copy.rename)} onClick={() => act("rename")}>
        {copy.rename}
      </button>
      <button type="button" data-action="remove" aria-disabled={busy}
        aria-label={label(copy.remove)} onClick={() => act("remove")}>
        {copy.remove}
      </button>
    </div>
  );
}

function Modal({
  kind, title, close, children,
}: { kind: "add" | "rename" | "remove"; title: string; close: () => void; children: ReactNode }) {
  const dialog = useRef<HTMLDialogElement>(null);

  useLayoutEffect(() => {
    const element = dialog.current;
    if (!element) return;
    element.showModal();
    element.querySelector<HTMLElement>("[data-initial-focus]")?.focus();
    return () => element.close();
  }, []);

  return (
    <dialog ref={dialog} data-dialog={kind} aria-labelledby="dialog-title"
      aria-describedby={kind === "remove" ? "remove-description" : undefined}
      onCancel={(event) => { event.preventDefault(); close(); }}>
      <h2 id="dialog-title">{title}</h2>
      {children}
    </dialog>
  );
}

export function GameNameDialog({
  copy, busy, error, existingName, close, submit,
}: {
  copy: ProfileCopy; busy: boolean; error: { code: ProfileErrorCode; text: string } | undefined;
  existingName: string | undefined; close: () => void; submit: (name: string) => void;
}) {
  const [name, setName] = useState(existingName ?? "");
  const composing = useRef(false);
  const cancel = () => { if (!busy && !composing.current) close(); };
  const rename = existingName !== undefined;
  const trimmed = name.trim();
  const canSubmit = !busy && (!rename || (Boolean(trimmed) && trimmed !== existingName));

  function send(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (canSubmit && !composing.current) submit(trimmed);
  }

  return (
    <Modal kind={rename ? "rename" : "add"} title={rename ? copy.rename : copy.add} close={cancel}>
      <form className="game-name-form" onSubmit={send} onKeyDown={(event) => {
        if ((event.key === "Escape" || event.key === "Enter")
          && (event.nativeEvent.isComposing || composing.current)) event.preventDefault();
      }}>
        <label htmlFor="game-name">{copy.name}</label>
        <input id="game-name" name="name" type="text" data-initial-focus value={name} required={rename} readOnly={busy}
          onChange={(event) => setName(event.currentTarget.value)}
          onCompositionStart={() => { composing.current = true; }}
          onCompositionEnd={() => { composing.current = false; }}
        />
        <div className="actions">
          <button type="submit" data-action={rename ? "confirm-rename" : "choose-game-executable"} aria-disabled={!canSubmit}>
            {rename ? copy.save : copy.chooseGameExecutable}
          </button>
          <button type="button" data-action="cancel" aria-disabled={busy} onClick={cancel}>{copy.cancel}</button>
        </div>
      </form>
      <div role="status">{busy && <p data-operation="change">{copy.saving}</p>}</div>
      {error && <p role="alert" data-error={error.code}>{error.text}</p>}
    </Modal>
  );
}

export function RemoveGame({
  name, copy, close, confirm,
}: { name: string; copy: ProfileCopy; close: () => void; confirm: () => void }) {
  return (
    <Modal kind="remove" title={copy.removeTitle} close={close}>
      <p id="remove-description">{copy.removePrompt.replace("{0}", () => name)}</p>
      <div className="actions">
        <button type="button" data-action="cancel" data-initial-focus onClick={close}>{copy.cancel}</button>
        <button type="button" data-action="confirm-remove" onClick={confirm}>{copy.remove}</button>
      </div>
    </Modal>
  );
}
