import type { FormEvent, ReactNode } from "react";
import { useT } from "../../store/app/languageStore";
import { Dialog } from "../Dialog";
import "./browse.css";
import { useBrowserKeys, type BrowserKeys } from "./useBrowserKeys";

/**
 * Where a large window sits over the map: centred on a scrim, whose press closes it, or filling the
 * map, where only its buttons and Escape close it, so a stray press loses no choices. Neither can be
 * dragged.
 */
export type WindowPlace = "centre" | "fill";

/**
 * What the keyboard does in a window besides `Dialog`'s Escape and Tab: moves over and picks from
 * its list, by `useBrowserKeys`, or, in a form, presses its submit button with Enter.
 */
export type WindowKeys<K extends string> =
  { kind: "list"; list: BrowserKeys<K> } | { kind: "form"; onSubmit: () => void };

/** The search in a window's head. */
export interface WindowSearch {
  /** The field's label, and its placeholder where `placeholder` is left out. */
  label: string;
  placeholder?: string;
  query: string;
  onQuery: (query: string) => void;
}

const NO_LIST: BrowserKeys<never> = {
  keys: [],
  highlighted: null,
  onHighlight: () => undefined,
  onChoose: () => undefined,
};

const CLASSES: Record<WindowPlace, string> = {
  centre: "browse",
  fill: "browse browse-fill",
};

/**
 * The frame of every large window over the map: its title, a search with a hint under it and ×
 * across the top, what `children` draws, and a foot of actions.
 */
export function WindowFrame<K extends string = never>({
  title,
  className,
  place,
  onClose,
  onEscape,
  search,
  hint,
  keyboard,
  foot,
  children,
}: {
  title: string;
  /** A class of the caller's own beside the window's. */
  className?: string;
  place: WindowPlace;
  onClose: () => void;
  /** What Escape does in place of `onClose`. */
  onEscape?: () => void;
  search?: WindowSearch;
  hint?: ReactNode;
  keyboard: WindowKeys<K>;
  foot: ReactNode;
  children: ReactNode;
}) {
  const t = useT();
  const form = keyboard.kind === "form";
  const { search: searchRef, onKeyDown } = useBrowserKeys<K>(
    keyboard.kind === "list" ? keyboard.list : NO_LIST,
  );

  const content = (
    <>
      <div className="browse-head">
        <h1>{title}</h1>
        {search && (
          <input
            ref={searchRef}
            type="search"
            className="browse-search"
            aria-label={search.label}
            placeholder={search.placeholder ?? search.label}
            autoComplete="off"
            autoFocus
            value={search.query}
            onChange={(e) => search.onQuery(e.currentTarget.value)}
          />
        )}
        <button
          type="button"
          className="link browse-close"
          onClick={onClose}
          title={t("browser.dialog.close_titled", { key: "Esc" })}
          aria-label={t("browser.dialog.close")}
        >
          ×
        </button>
        {hint !== undefined && <div className="muted browse-hint">{hint}</div>}
      </div>
      {children}
      <div className="browse-foot">{foot}</div>
    </>
  );
  const dialog = (
    <Dialog
      className={className === undefined ? CLASSES[place] : `${CLASSES[place]} ${className}`}
      scrim="browse-scrim"
      label={title}
      onClose={onClose}
      onEscape={onEscape}
      onDismiss={place === "centre" ? onClose : undefined}
      onKeyDown={form ? undefined : onKeyDown}
    >
      <div className="browse-inner">
        {form ? (
          <form
            className="browse-form"
            onSubmit={(e: FormEvent) => {
              e.preventDefault();
              keyboard.onSubmit();
            }}
          >
            {content}
          </form>
        ) : (
          content
        )}
      </div>
    </Dialog>
  );
  return place === "fill" ? <div className="browse-scrim">{dialog}</div> : dialog;
}
