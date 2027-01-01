import {
  memo,
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type CSSProperties,
  type PointerEvent,
} from "react";
import type { ResearchArea } from "../../../generated/ResearchArea";
import type { TierView } from "../../../generated/TierView";
import { AREA_NAMES, AREAS, type TechnologyRow } from "../../../lib/technologies/technologies";
import {
  atStart,
  CARD,
  centred,
  chainOf,
  fitted,
  held,
  laneInSight,
  technologyTree,
  wayTo,
  zoomed,
  type Chain,
  type Size,
  type TechnologyTree as Tree,
  type TreeNode,
  type TreeView,
} from "../../../lib/technologies/tree";
import { useT } from "../../../store/app/languageStore";
import { CategoryIcon } from "../CategoryIcon";
import { TechnologyIcon } from "../Row";
import { StandingMark } from "../StandingMark";
// First, so that the tree's own rules win where the two tie.
import "../technologies.css";
import "./tree.css";

/** Below this zoom a card is a block of colour, and below the next it has a name alone. */
const BLOCKS = 0.45;
const NAMES = 0.8;
/** How far the pointer moves before a press is a drag. */
const DRAG = 4;
const STEP = 1.35;

const Card = memo(function Card({
  node,
  look,
  onChoose,
}: {
  node: TreeNode;
  look: string;
  onChoose: (key: string) => void;
}) {
  const t = useT();
  const { def, standing } = node.row;
  const needs = node.elsewhere.map((row) =>
    t("technologies.tree.elsewhere", { name: row.def.name, category: row.def.category }),
  );
  return (
    <button
      type="button"
      tabIndex={-1}
      className={`tree-card ${standing?.status ?? ""} ${look}`}
      style={{ left: node.x, top: node.y, width: CARD.width, height: CARD.height }}
      title={[def.name, ...needs].join("\n")}
      onClick={() => onChoose(def.key)}
    >
      <TechnologyIcon def={def} />
      <span className="tree-name">{def.name}</span>
      <StandingMark row={node.row} said />
      {node.elsewhere.length > 0 && (
        <span className={`tree-elsewhere ${node.elsewhere[0].def.area}`} aria-hidden="true" />
      )}
    </button>
  );
});

/** The bands, the lanes, the lines and the cards, which stay as they are while the tree moves. */
const World = memo(function World({
  tree,
  chosen,
  way,
  chain,
  lit,
  onChoose,
}: {
  tree: Tree;
  chosen: string | null;
  way: ReadonlySet<string>;
  chain: Chain | null;
  lit: ReadonlySet<string> | null;
  onChoose: (key: string) => void;
}) {
  const chained = (key: string) =>
    key === chosen || chain === null || chain.before.has(key) || chain.after.has(key);
  const look = (key: string) =>
    [
      key === chosen && "chosen",
      chain !== null && chained(key) && "chained",
      way.has(key) && "way",
      // Where the list is narrowed, what it still has stands out as the chain does.
      (chain === null || !chained(key)) &&
        (lit === null ? chain !== null && "faded" : !lit.has(key) && "dim"),
    ]
      .filter(Boolean)
      .join(" ");
  const lines = tree.links.flatMap(({ from, to, path, main }) => {
    const own = to === chosen || from === chosen;
    const on = own || (chain !== null && chain.before.has(from) && chain.before.has(to));
    if (!main && !on) return [];
    const look = way.has(from) && way.has(to) ? "way" : on ? "own" : chain && "faded";
    return [{ key: `${from}:${to}`, path, look: look ?? undefined, on }];
  });
  const drawn = (on: boolean) => (
    <svg className={on ? "chain" : undefined} aria-hidden="true">
      {lines
        .filter((line) => line.on === on)
        .map(({ key, path, look }) => (
          <path key={key} d={path} className={look} />
        ))}
    </svg>
  );

  return (
    <>
      {tree.tiers.map(({ tier, left, width }, i) => (
        <div
          key={tier}
          className={i % 2 === 0 ? "tree-band" : "tree-band odd"}
          style={{ left: left - 24, width }}
        />
      ))}
      {tree.categories.map(({ name, top, height }) => (
        <div key={name} className="tree-category" style={{ top, height }} />
      ))}
      {drawn(false)}
      {drawn(true)}
      {[...tree.nodes].map(([key, node]) => (
        <Card key={key} node={node} look={look(key)} onChoose={onChoose} />
      ))}
    </>
  );
});

/** The size of the element `ref` is on, as it changes. */
function usePaneSize() {
  const ref = useRef<HTMLDivElement>(null);
  const [size, setSize] = useState<Size | null>(null);
  useLayoutEffect(() => {
    const pane = ref.current;
    if (pane === null) return;
    const measure = () => setSize({ width: pane.clientWidth, height: pane.clientHeight });
    measure();
    const watch = new ResizeObserver(measure);
    watch.observe(pane);
    return () => watch.disconnect();
  }, []);
  return [ref, size] as const;
}

/**
 * The technologies of one area as a tree, to drag about and zoom. It opens around `chosen`, whose
 * chain stands out from the rest; `lit` are the others in full colour, where the list is narrowed.
 */
export function TechnologyTree({
  rows,
  byKey,
  tiers,
  chosen,
  lit,
  onChoose,
}: {
  rows: readonly TechnologyRow[];
  byKey: ReadonlyMap<string, TechnologyRow>;
  tiers: readonly TierView[];
  chosen: string | null;
  lit: ReadonlySet<string> | null;
  onChoose: (key: string) => void;
}) {
  const t = useT();
  const [pane, size] = usePaneSize();
  const own = (chosen === null ? undefined : byKey.get(chosen))?.def.area;
  const [at, setAt] = useState<{ area: ResearchArea; chosen: string | null }>({
    area: own ?? "physics",
    chosen,
  });
  // A technology chosen brings its area with it. With none, the tree stays on the area it shows.
  if (at.chosen !== chosen) setAt({ area: own ?? at.area, chosen });
  const area = at.area;
  const tree = useMemo(() => technologyTree(area, byKey), [area, byKey]);
  const way = useMemo(
    () => (chosen === null ? new Set<string>() : wayTo(chosen, rows)),
    [chosen, rows],
  );
  const chain = useMemo(
    () => (chosen === null ? null : chainOf(chosen, byKey, way)),
    [chosen, byKey, way],
  );

  const [view, setView] = useState<TreeView | null>(null);
  const shown = view ?? { x: 0, y: 0, zoom: 1 };
  const move = useCallback(
    (to: (view: TreeView) => TreeView) => {
      if (size !== null) setView((now) => (now === null ? now : held(to(now), tree, size)));
    },
    [size, tree],
  );

  // A technology chosen outside the tree, or hidden past its edge, comes to the middle. The details
  // that open for it can cover it too.
  const settled = useRef<string | null>(null);
  const width = useRef(0);
  useLayoutEffect(() => {
    if (size === null || size.width === 0) return;
    const now = `${area}:${chosen ?? ""}`;
    const narrower = size.width < width.current;
    width.current = size.width;
    if (settled.current === now && !narrower) return;
    const before = settled.current?.split(":")[0];
    settled.current = now;
    const node = chosen === null ? undefined : tree.nodes.get(chosen);
    setView((view) => {
      if (node === undefined) return view === null || before !== area ? atStart(tree, size) : view;
      if (view !== null && before === area) {
        const [x, y] = [view.x + node.x * view.zoom, view.y + node.y * view.zoom];
        const inside =
          x >= 0 &&
          y >= 40 &&
          x + CARD.width * view.zoom <= size.width &&
          y + CARD.height * view.zoom <= size.height;
        if (inside) return view;
      }
      return held(centred(node, size, view?.zoom ?? 0), tree, size);
    });
  }, [area, chosen, tree, size]);

  // React listens to the wheel passively, and the window would scroll with it.
  useEffect(() => {
    const element = pane.current;
    if (element === null) return;
    const wheel = (e: WheelEvent) => {
      e.preventDefault();
      const box = element.getBoundingClientRect();
      const lines = e.deltaMode === WheelEvent.DOM_DELTA_LINE ? 30 : 1;
      const by = Math.exp(-Math.max(-150, Math.min(150, e.deltaY * lines)) * 0.0016);
      move((now) => zoomed(now, by, e.clientX - box.left, e.clientY - box.top));
    };
    element.addEventListener("wheel", wheel, { passive: false });
    return () => element.removeEventListener("wheel", wheel);
  }, [pane, move]);

  const drag = useRef<{ x: number; y: number; moved: boolean } | null>(null);
  const [dragging, setDragging] = useState(false);
  const press = (e: PointerEvent) => {
    if (e.button === 0) drag.current = { x: e.clientX, y: e.clientY, moved: false };
  };
  const slide = (e: PointerEvent<HTMLDivElement>) => {
    const from = drag.current;
    if (from === null) return;
    const [dx, dy] = [e.clientX - from.x, e.clientY - from.y];
    if (!from.moved && Math.hypot(dx, dy) < DRAG) return;
    if (!from.moved) {
      e.currentTarget.setPointerCapture(e.pointerId);
      setDragging(true);
    }
    drag.current = { x: e.clientX, y: e.clientY, moved: true };
    move((now) => ({ ...now, x: now.x + dx, y: now.y + dy }));
  };
  const release = () => {
    drag.current = null;
    setDragging(false);
  };

  const step = (by: number) => {
    if (size !== null) move((now) => zoomed(now, by, size.width / 2, size.height / 2));
  };
  const scale = shown.zoom < BLOCKS ? "blocks" : shown.zoom < NAMES ? "names" : "full";
  return (
    <div className="tree-view">
      <div className="tree-bar">
        <span className="tree-areas" role="group" aria-label={t("technologies.tree.areas")}>
          {AREAS.map((each) => (
            <button
              key={each}
              type="button"
              className={`tech-area ${each}`}
              aria-pressed={each === area}
              onClick={() => setAt({ area: each, chosen })}
            >
              {t(AREA_NAMES[each])}
            </button>
          ))}
        </span>
        <span className="tree-zoom">
          <button
            type="button"
            aria-label={t("technologies.tree.zoom_out")}
            title={t("technologies.tree.zoom_out")}
            onClick={() => step(1 / STEP)}
          >
            −
          </button>
          <button
            type="button"
            aria-label={t("technologies.tree.zoom_in")}
            title={t("technologies.tree.zoom_in")}
            onClick={() => step(STEP)}
          >
            +
          </button>
          <button
            type="button"
            title={t("technologies.tree.fit_hint")}
            onClick={() => size !== null && setView(fitted(tree, size))}
          >
            {t("technologies.tree.fit")}
          </button>
        </span>
      </div>
      <div className="tree-stage">
        <div className="tree-rail">
          {view !== null &&
            size !== null &&
            tree.categories.map((lane) => {
              const place = laneInSight(lane, view, size);
              return (
                place && (
                  <div key={lane.name} className={`tree-lane ${area}`} style={place}>
                    <CategoryIcon icon={lane.icon} />
                    {lane.name}
                  </div>
                )
              );
            })}
        </div>
        <div
          ref={pane}
          className={`tree-pane ${scale} ${dragging ? "dragging" : ""}`}
          role="group"
          aria-label={t("technologies.tree.label", { area: t(AREA_NAMES[area]) })}
          onPointerDown={press}
          onPointerMove={slide}
          onPointerUp={release}
          onPointerCancel={release}
        >
          <div
            className="tree-world"
            style={
              {
                width: tree.width,
                height: tree.height,
                transform: `translate(${shown.x}px, ${shown.y}px) scale(${shown.zoom})`,
                "--zoom": shown.zoom,
                visibility: view === null ? "hidden" : undefined,
              } as CSSProperties
            }
          >
            <World
              tree={tree}
              chosen={chosen}
              way={way}
              chain={chain}
              lit={lit}
              onChoose={onChoose}
            />
          </div>
          {view !== null &&
            tree.tiers.map(({ tier, left, width }) => {
              const gate = tiers.find((each) => each.area === area && each.tier === tier);
              const locked = gate !== undefined && gate.has < gate.needs;
              const start = Math.max(0, shown.x + (left - 24) * shown.zoom);
              const end = shown.x + (left - 24 + width) * shown.zoom;
              const room = Math.min(size?.width ?? 0, end) - start;
              if (room < 34) return null;
              return (
                <div
                  key={tier}
                  className="tree-tier"
                  style={{ left: start, width: room }}
                  title={
                    locked
                      ? t("technologies.tree.tier_locked", {
                          needs: gate.needs,
                          tier: String(tier - 1),
                          has: gate.has,
                        })
                      : undefined
                  }
                >
                  <span>{t("technologies.list.tier", { tier: String(tier) })}</span>
                  {locked && room > 110 && (
                    <span className="muted">
                      {t("technologies.detail.tier_count", { has: gate.has, needs: gate.needs })}
                    </span>
                  )}
                </div>
              );
            })}
        </div>
      </div>
    </div>
  );
}
