import { Fragment, useRef, type ReactNode } from "react";
import { useT } from "../../store/app/languageStore";
import { listStep } from "../gridKeys";

/** One group a browser lists down its left edge, with how many entries it holds where that is known. */
export interface TreeGroup {
  id: string;
  label: string;
  /** A sign before the label. */
  icon?: ReactNode;
  count: number | null;
  /** The heading it stands under, drawn above the first of each run. */
  heading?: string;
  /** It is a part of the group before it that isn't one, and sits in from it. */
  part?: boolean;
  /** It starts a new run of groups, set apart from the one before. */
  apart?: boolean;
}

export interface GroupTreeProps {
  /** What the tree is called to a screen reader. */
  label: string;
  groups: readonly TreeGroup[];
  /** How many entries All holds, where that is known. */
  total: number | null;
  selected: string | null;
  onSelect: (id: string | null) => void;
  /** Stands under the groups, always in view however far they scroll. */
  under?: ReactNode;
}

/**
 * The groups a browser lists down its left edge: All first, then the groups it is given. One
 * button is tabbable, and the arrows move between them.
 */
export function GroupTree({ label, groups, total, selected, onSelect, under }: GroupTreeProps) {
  const t = useT();
  const ref = useRef<HTMLDivElement>(null);
  const rows: (Omit<TreeGroup, "id"> & { id: string | null })[] = [
    { id: null, label: t("browser.dialog.all"), count: total },
    ...groups,
  ];
  const at = Math.max(
    0,
    rows.findIndex((row) => row.id === selected),
  );

  const go = (index: number) => {
    const row = rows[Math.min(Math.max(index, 0), rows.length - 1)];
    onSelect(row.id);
    ref.current?.querySelectorAll<HTMLElement>("button")[rows.indexOf(row)]?.focus();
  };

  const tree = (
    <div
      ref={ref}
      className="browse-tree"
      role="listbox"
      aria-label={label}
      onKeyDown={(e) => {
        const move = listStep(e.key, at, rows.length);
        if (move === null) return;
        e.preventDefault();
        e.stopPropagation();
        go(move);
      }}
    >
      {rows.map((row, i) => (
        <Fragment key={row.id ?? "@all"}>
          {row.heading !== undefined && row.heading !== rows[i - 1]?.heading && (
            <div className="browse-section" role="presentation">
              {row.heading}
            </div>
          )}
          <button
            type="button"
            role="option"
            aria-selected={i === at}
            tabIndex={i === at ? 0 : -1}
            className={[
              "browse-group",
              (row.heading || row.part) && "under",
              row.apart && "apart",
              i === at && "active",
            ]
              .filter(Boolean)
              .join(" ")}
            onClick={() => onSelect(row.id)}
          >
            {row.icon}
            <span className="browse-group-label">{row.label}</span>
            {row.count !== null && <span className="browse-count">{row.count}</span>}
          </button>
        </Fragment>
      ))}
    </div>
  );
  if (under === undefined) return tree;
  return (
    <div className="browse-side">
      {tree}
      <div className="browse-side-foot">{under}</div>
    </div>
  );
}
