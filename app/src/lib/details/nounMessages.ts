import type { MessageKey } from "../i18n";

/** What a body is called in a sentence: its kind, which picks the message. */
export type BodyNoun = "planet" | "moon" | "asteroid" | "star";

/**
 * The sentences that name a body by its kind, whole for each kind, so a translation can make the
 * words around the noun agree with it.
 */
export const NOUN_MESSAGES = {
  classSuited: {
    planet: "details.spawn.class_suited_hint.planet",
    moon: "details.spawn.class_suited_hint.moon",
    asteroid: "details.spawn.class_suited_hint.asteroid",
    star: "details.spawn.class_suited_hint.star",
  },
  placed: {
    planet: "details.spawn.placed.planet",
    moon: "details.spawn.placed.moon",
    asteroid: "details.spawn.placed.asteroid",
    star: "details.spawn.placed.star",
  },
  someGames: {
    planet: "details.spawn.some_games.planet",
    moon: "details.spawn.some_games.moon",
    asteroid: "details.spawn.some_games.asteroid",
    star: "details.spawn.some_games.star",
  },
  orbitMayLeaveOut: {
    planet: "details.spawn.orbit_may_leave_out.planet",
    moon: "details.spawn.orbit_may_leave_out.moon",
    asteroid: "details.spawn.orbit_may_leave_out.asteroid",
    star: "details.spawn.orbit_may_leave_out.star",
  },
  copyLine: {
    planet: "details.spawn.copy_line.planet",
    moon: "details.spawn.copy_line.moon",
    asteroid: "details.spawn.copy_line.asteroid",
    star: "details.spawn.copy_line.star",
  },
  copyLineNotEvery: {
    planet: "details.spawn.copy_line_not_every.planet",
    moon: "details.spawn.copy_line_not_every.moon",
    asteroid: "details.spawn.copy_line_not_every.asteroid",
    star: "details.spawn.copy_line_not_every.star",
  },
  copyRanged: {
    planet: "details.spawn.copy_hint_ranged.planet",
    moon: "details.spawn.copy_hint_ranged.moon",
    asteroid: "details.spawn.copy_hint_ranged.asteroid",
    star: "details.spawn.copy_hint_ranged.star",
  },
  copyOrbit: {
    planet: "details.spawn.copy_hint_orbit.planet",
    moon: "details.spawn.copy_hint_orbit.moon",
    asteroid: "details.spawn.copy_hint_orbit.asteroid",
    star: "details.spawn.copy_hint_orbit.star",
  },
  copyAlways: {
    planet: "details.spawn.copy_hint_always.planet",
    moon: "details.spawn.copy_hint_always.moon",
    asteroid: "details.spawn.copy_hint_always.asteroid",
    star: "details.spawn.copy_hint_always.star",
  },
  copySome: {
    planet: "details.spawn.copy_hint_some.planet",
    moon: "details.spawn.copy_hint_some.moon",
    asteroid: "details.spawn.copy_hint_some.asteroid",
    star: "details.spawn.copy_hint_some.star",
  },
  neverForParent: {
    planet: "details.spawn.never_parent.planet",
    moon: "details.spawn.never_parent.moon",
    asteroid: "details.spawn.never_parent.asteroid",
    star: "details.spawn.never_parent.star",
  },
  neverForOrbit: {
    planet: "details.spawn.never_orbit.planet",
    moon: "details.spawn.never_orbit.moon",
    asteroid: "details.spawn.never_orbit.asteroid",
    star: "details.spawn.never_orbit.star",
  },
  noOtherFeatures: {
    planet: "details.spawn.features_none_listed.planet",
    moon: "details.spawn.features_none_listed.moon",
    asteroid: "details.spawn.features_none_listed.asteroid",
    star: "details.spawn.features_none_listed.star",
  },
  placedAnomaly: {
    planet: "details.spawn.placed_anomaly.planet",
    moon: "details.spawn.placed_anomaly.moon",
    asteroid: "details.spawn.placed_anomaly.asteroid",
    star: "details.spawn.placed_anomaly.star",
  },
  noBlockers: {
    planet: "details.spawn.stopped_blockers.planet",
    moon: "details.spawn.stopped_blockers.moon",
    asteroid: "details.spawn.stopped_blockers.asteroid",
    star: "details.spawn.stopped_blockers.star",
  },
  noFeatures: {
    planet: "details.spawn.stopped_features.planet",
    moon: "details.spawn.stopped_features.moon",
    asteroid: "details.spawn.stopped_features.asteroid",
    star: "details.spawn.stopped_features.star",
  },
  noAnomaly: {
    planet: "details.spawn.stopped_anomaly_body.planet",
    moon: "details.spawn.stopped_anomaly_body.moon",
    asteroid: "details.spawn.stopped_anomaly_body.asteroid",
    star: "details.spawn.stopped_anomaly_body.star",
  },
  fromScript: {
    planet: "details.spawn.body_from.planet",
    moon: "details.spawn.body_from.moon",
    asteroid: "details.spawn.body_from.asteroid",
    star: "details.spawn.body_from.star",
  },
  rolledName: {
    planet: "details.spawn_name.rolled_why.planet",
    moon: "details.spawn_name.rolled_why.moon",
    asteroid: "details.spawn_name.rolled_why.asteroid",
    star: "details.spawn_name.rolled_why.star",
  },
  namedAfter: {
    planet: "details.spawn_name.after_parent.planet",
    moon: "details.spawn_name.after_parent.moon",
    asteroid: "details.spawn_name.after_parent.asteroid",
    star: "details.spawn_name.after_parent.star",
  },
  parentUnnamed: {
    planet: "details.spawn_name.parent_unnamed_why.planet",
    moon: "details.spawn_name.parent_unnamed_why.moon",
    asteroid: "details.spawn_name.parent_unnamed_why.asteroid",
    star: "details.spawn_name.parent_unnamed_why.star",
  },
} as const satisfies Record<string, Readonly<Record<BodyNoun, MessageKey>>>;
