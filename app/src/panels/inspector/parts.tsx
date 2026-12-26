import { useEffect, useRef, type MouseEvent, type ReactNode } from "react";
import type { CapabilityFlag } from "../../lib/capabilities";
import { documentCapabilities, supports } from "../../lib/capabilities";
import { useEditorStore } from "../../store/editorStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { refKey, useInspectorStore } from "../../store/inspectorStore";
import { useT } from "../../store/app/languageStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import {
  SECTION_SOURCES,
  UNFOLDED_SECTIONS,
  groupState,
  splitsBySource,
} from "../../lib/visual/layerGroups";
import { ENTER, SPACE } from "../keys";
import { LockGlyph } from "../Glyph";
import { Twisty } from "../Twisty";
import { Icon, SourceChip } from "../parts";
import { useTextureFailed } from "../useTextureUrl";
import { useOwnerCss } from "./ownerCss";
import { Hinted } from "./states";

/** The one colour that stands for a country, as the legend and the map labels use it. */
export function Swatch({ owner }: { owner: number | null }) {
  const css = useOwnerCss(owner);
  if (css === null) return null;
  return <span className="swatch dot" style={{ background: css }} />;
}

/** A section's or a group's title, with its card on hover where it has a `hint`. */
function HeadTitle({ title, hint }: { title: string; hint?: ReactNode }) {
  if (hint === undefined) return <>{title}</>;
  return (
    <Hinted label={title} hint={hint} focusable={false}>
      {title}
    </Hinted>
  );
}

/**
 * A collapsible section; `count`, `summary`, `aside` and `action` stay visible when it is closed.
 * A section follows the source that fills it, so a group with nothing left drawing folds its
 * sections away too.
 */
export function Section({
  id,
  title,
  hint,
  count,
  summary,
  aside,
  startClosed = false,
  action,
  children,
}: {
  id: string;
  title: string;
  /** What the title says in its card on hover. */
  hint?: ReactNode;
  count?: number;
  summary?: ReactNode;
  /** A line of its own at the header's right, in sentence case, cut short where it runs out of room. */
  aside?: string;
  startClosed?: boolean;
  /** A control at the header's right, outside its toggle button. */
  action?: ReactNode;
  children: ReactNode;
}) {
  const kind = useFileSessionStore((s) => s.kind);
  const source = SECTION_SOURCES[id];
  const foldable = !UNFOLDED_SECTIONS.has(id) && splitsBySource(kind);
  const folded = useMapChromeStore(
    (s) => foldable && source !== undefined && groupState(s, kind, source) === "off",
  );
  const fallback = startClosed || folded;
  const collapsed = useInspectorStore((s) => s.sections[id] ?? fallback);
  const toggleSection = useInspectorStore((s) => s.toggleSection);
  const head = useRef<HTMLButtonElement>(null);
  const sought = useInspectorStore((s) => s.reveal === id);
  const revealed = useInspectorStore((s) => s.revealed);
  useEffect(() => {
    if (!sought) return;
    head.current?.scrollIntoView({ block: "start" });
    revealed();
  }, [sought, revealed]);
  const header = (
    <button
      ref={head}
      type="button"
      className="ins-sec"
      aria-expanded={!collapsed}
      onClick={() => toggleSection(id, fallback)}
    >
      <Twisty open={!collapsed} />
      <span className="ins-sec-title">
        <HeadTitle title={title} hint={hint} />
        {count !== undefined && ` · ${count}`}
        {summary && <> · {summary}</>}
      </span>
      {source !== undefined && <SourceChip source={source} />}
      {aside !== undefined && (
        <span className="ins-sec-aside" title={aside}>
          {aside}
        </span>
      )}
    </button>
  );
  return (
    <>
      {action === undefined ? (
        header
      ) : (
        <div className="ins-sec-row">
          {header}
          {action}
        </div>
      )}
      {!collapsed && children}
    </>
  );
}

/**
 * A group inside a section, under a rule: a heading with its caret and, at the right, a short
 * `tail` such as a count. It starts open, or `folded`, on every page, and opening or closing it is
 * remembered for that page alone.
 */
export function Group({
  id,
  title,
  tail,
  hint,
  folded = false,
  children,
}: {
  id: string;
  title: string;
  tail?: string;
  /** What the title says in its card on hover. */
  hint?: ReactNode;
  /** It starts folded until the user opens it. */
  folded?: boolean;
  children: ReactNode;
}) {
  const key = useInspectorStore((s) => `${id}@${refKey(s.stack[s.stack.length - 1].ref)}`);
  const collapsed = useInspectorStore((s) => s.groups[key] ?? folded);
  const toggleGroup = useInspectorStore((s) => s.toggleGroup);
  return (
    <div className="ins-group">
      <button
        type="button"
        className="ins-group-head"
        aria-expanded={!collapsed}
        onClick={() => toggleGroup(key, folded)}
      >
        <Twisty open={!collapsed} />
        <span className="ins-group-title">
          <HeadTitle title={title} hint={hint} />
        </span>
        {tail !== undefined && <span className="ins-group-tail">{tail}</span>}
      </button>
      {!collapsed && <div className="ins-group-body">{children}</div>}
    </div>
  );
}

/** A label, a value and, later, the control the schema decides. */
export function PropertyRow({
  label,
  title,
  children,
  mono,
}: {
  label: string;
  title?: string;
  children: ReactNode;
  mono?: boolean;
}) {
  return (
    <>
      <span className="k" title={title}>
        {label}
      </span>
      <span className={mono ? "mono" : undefined}>{children}</span>
    </>
  );
}

export function Properties({ children, mono }: { children: ReactNode; mono?: boolean }) {
  return <div className={`ins-kv${mono ? " mono" : ""}`}>{children}</div>;
}

/** Whoever a page is about, at the left of its card. */
export interface PagePortrait {
  /** Its texture key. */
  art: string;
  /** What it says on hover. */
  title?: string;
}

/**
 * The card that heads a page, across the width of the pane: what it is about by name and id, any
 * `badges` after them, and `children` under them, over the game's art where the page has some.
 */
export function PageHead({
  name,
  id,
  badges,
  backdrop,
  portrait,
  bar,
  children,
}: {
  name: string;
  id: number;
  badges?: ReactNode;
  /** The texture key of the art behind the card. */
  backdrop?: string | null;
  /** Its room is kept while the picture loads, and given up only when there is none. */
  portrait?: PagePortrait;
  /** The texture key of the strip along its foot. */
  bar?: string | null;
  children?: ReactNode;
}) {
  const missing = useTextureFailed(portrait?.art ?? "");
  const pictured = portrait !== undefined && !missing;
  return (
    <div className={`page-head${backdrop == null ? "" : " art"}${pictured ? " pictured" : ""}`}>
      {backdrop != null && <Icon className="page-head-art" keys={[backdrop]} />}
      {pictured && (
        <Icon
          key={portrait.art}
          className="page-head-portrait"
          keys={[portrait.art]}
          title={portrait.title}
        />
      )}
      <div className="ins-head">
        <span className="name">{name}</span>
        <span className="muted mono">#{id}</span>
        {badges}
      </div>
      {children !== undefined && <div className="page-head-lines">{children}</div>}
      {bar != null && <Icon className="page-head-bar" keys={[bar]} />}
    </div>
  );
}

export function Empty({ children }: { children: ReactNode }) {
  return <div className="muted ins-empty">{children}</div>;
}

/** What a page the open document cannot read says instead of its view. */
export function Placeholder({ children }: { children: ReactNode }) {
  return <div className="muted ins-placeholder">{children}</div>;
}

/**
 * A row that drills into what it names: the whole row is the target, by click or Enter. A row
 * whose entity the open document cannot answer for, or that is `inert`, is plain text instead.
 */
export function DrillRow({
  className = "ins-prow",
  title,
  requires,
  inert = false,
  onOpen,
  onPointerEnter,
  onPointerLeave,
  onContextMenu,
  children,
}: {
  className?: string;
  title?: string;
  requires?: CapabilityFlag;
  /** It opens nothing: its entity has no page that shows more. */
  inert?: boolean;
  onOpen: () => void;
  onPointerEnter?: () => void;
  onPointerLeave?: () => void;
  onContextMenu?: (e: MouseEvent) => void;
  children: ReactNode;
}) {
  const capabilities = useFileSessionStore(documentCapabilities);
  if (inert || !supports(capabilities, requires)) {
    return (
      <div
        className={`${className} static`}
        title={title}
        onPointerEnter={onPointerEnter}
        onPointerLeave={onPointerLeave}
        onContextMenu={onContextMenu}
      >
        {children}
      </div>
    );
  }
  return (
    <div
      className={className}
      role="button"
      tabIndex={0}
      title={title}
      onClick={onOpen}
      onKeyDown={(e) => {
        if (e.target !== e.currentTarget || (e.key !== ENTER && e.key !== SPACE)) return;
        e.preventDefault();
        onOpen();
      }}
      onPointerEnter={onPointerEnter}
      onPointerLeave={onPointerLeave}
      onContextMenu={onContextMenu}
    >
      {children}
    </div>
  );
}

/** The mark an entity or a row carries once an op has rewritten it. */
export function ChangedBadge({ title }: { title?: string }) {
  const t = useT();
  return (
    <span className="ins-badge" title={title ?? t("inspector.parts.changed_by_edit")}>
      ●
    </span>
  );
}

/** A drill that sits inside a value: the arrow says the row opens something. */
export function DrillLink({
  requires,
  title,
  onOpen,
  onHover,
  children,
}: {
  requires?: CapabilityFlag;
  title?: string;
  onOpen: () => void;
  /** Told when the pointer comes onto the link and when it leaves. */
  onHover?: (on: boolean) => void;
  children: ReactNode;
}) {
  const capabilities = useFileSessionStore(documentCapabilities);
  if (!supports(capabilities, requires)) return <span title={title}>{children}</span>;
  return (
    <button
      type="button"
      className="link ins-drill"
      title={title}
      onClick={onOpen}
      onMouseEnter={onHover && (() => onHover(true))}
      onMouseLeave={onHover && (() => onHover(false))}
    >
      {children} ›
    </button>
  );
}

/** A property row whose value opens that entity's own page. */
export function LinkRow({
  label,
  requires,
  title,
  onOpen,
  children,
}: {
  label: string;
  requires?: CapabilityFlag;
  title?: string;
  onOpen: () => void;
  children: ReactNode;
}) {
  return (
    <PropertyRow label={label}>
      <DrillLink requires={requires} title={title} onOpen={onOpen}>
        {children}
      </DrillLink>
    </PropertyRow>
  );
}

/**
 * A property row the user would expect to edit but cannot yet: its value, and a muted lock that
 * says so. Only for such values; the rest of a page's information carries no mark.
 */
export function LockedRow({
  label,
  reason,
  children,
}: {
  label: string;
  /** What the lock says on hover. */
  reason: string;
  children: ReactNode;
}) {
  const t = useT();
  return (
    <PropertyRow label={label}>
      {children}
      <LockedMark reason={reason} text={t("inspector.parts.cant_edit_yet")} />
    </PropertyRow>
  );
}

/** The muted lock after a value that can't be edited, with `text` beside it and why on hover. */
export function LockedMark({ reason, text }: { reason: string; text: string }) {
  return (
    <span className="ins-locked" title={reason}>
      <LockGlyph />
      {text}
    </span>
  );
}

export function FocusButton({ name, system }: { name: string; system: number }) {
  const jumpTo = useEditorStore((s) => s.jumpTo);
  const t = useT();
  return (
    <button
      type="button"
      className="link ins-focus"
      title={t("inspector.parts.focus_system")}
      aria-label={t("inspector.parts.focus_named", { name })}
      onClick={(e) => {
        e.stopPropagation();
        void jumpTo(system);
      }}
    >
      ⌖
    </button>
  );
}

/** The foot of a list that stops at a limit: what is left, and where the rest is. */
export function MoreButton({
  count,
  where,
  onClick,
}: {
  count: number;
  where?: string;
  onClick: () => void;
}) {
  const t = useT();
  return (
    <button type="button" className="link ins-more" onClick={onClick}>
      {where === undefined
        ? t("inspector.parts.show_more", { count: String(count) })
        : t("inspector.parts.show_more_where", { count: String(count), where })}
    </button>
  );
}
