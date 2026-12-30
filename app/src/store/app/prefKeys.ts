/**
 * Every `localStorage` key the app writes, so no two features can collide on one.
 *
 * The rule for what earns a key: a toggle, slider or pick the user set by hand persists
 * per machine; a value the open document or the app itself decides does not. The exceptions are
 * `noticedUpdate`, the last version a background check stopped to announce, and `uncheckedGame`,
 * the Stellaris version whose notice was last dismissed, so each is announced once.
 */
export const PREF_KEYS = {
  shownKinds: "sgf.layers.shownKinds",
  layers: "sgf.layers.visible",
  sceneLayers: "sgf.scene.layers",
  installPath: "sgf.installPath",
  userDir: "sgf.userDir",
  autoLoad: "sgf.gameData.autoLoad",
  inspectorSections: "sgf.inspector.sections",
  dockWidth: "sgf.dock.width",
  dockCollapsed: "sgf.dock.collapsed",
  recents: "sgf.recents",
  initializerPins: "sgf.initializers.pinned",
  initializerRecent: "sgf.initializers.recent",
  initializerDefault: "sgf.initializers.default",
  initializerGroup: "sgf.initializers.group",
  specialPins: "sgf.special.pinned",
  specialRecent: "sgf.special.recent",
  specialExtras: "sgf.special.extras",
  specialJoin: "sgf.special.join",
  addSystemGroup: "sgf.addSystem.group",
  addBodyRecent: "sgf.addBody.recent",
  starBuilderLast: "sgf.starBuilder.chosen",
  starBuilderNoPlanets: "sgf.starBuilder.noPlanets",
  nebulaRadius: "sgf.nebula.radius",
  /** Read only to carry a setting from before `laneDensity` over. */
  meshBeta: "sgf.mesh.beta",
  laneDensity: "sgf.lanes.density",
  laneIslands: "sgf.lanes.islands",
  brushSize: "sgf.brush.size",
  brushSpacing: "sgf.brush.spacing",
  brushLaneMode: "sgf.brush.laneMode",
  eraseTarget: "sgf.brush.eraseTarget",
  eraseSpecials: "sgf.brush.eraseSpecials",
  spreadSpecials: "sgf.brush.spreadSpecials",
  symmetry: "sgf.brush.symmetry",
  symmetryLast: "sgf.brush.symmetryLast",
  shapeMemory: "sgf.shape.memory",
  skippedUpdate: "sgf.update.skipped",
  noticedUpdate: "sgf.update.noticed",
  checkAtStart: "sgf.update.checkAtStart",
  uncheckedGame: "sgf.knownProblems.uncheckedGame",
  paintProfile: "sgf.paint.profile",
  preparePreset: "sgf.prepare.preset",
  prepareClearAroundSeats: "sgf.prepare.clearAroundSeats",
  paintNoticeDismissed: "sgf.paint.noticeDismissed",
  warnNotForPaint: "sgf.paint.warnNotForPaint",
  watchlist: "sgf.search.watchlist",
  scriptEditor: "sgf.scriptEditor",
  language: "sgf.language",
} as const;

/** The collapse memory of one browser list, which keys on the list's name. */
export function browserCollapseKey(list: string): `sgf.browser.${string}.flipped` {
  return `sgf.browser.${list}.flipped`;
}

export type PrefKey =
  (typeof PREF_KEYS)[keyof typeof PREF_KEYS] | ReturnType<typeof browserCollapseKey>;
