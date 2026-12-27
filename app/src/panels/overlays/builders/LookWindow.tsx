import { useEffect, useState } from "react";
import type { DocumentKind } from "../../../generated/DocumentKind";
import type { PlanetLook } from "../../../lib/details/picker";
import { useT } from "../../../store/app/languageStore";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { usePlanetLookStore } from "../../../store/pickers/planetLookStore";
import { BuilderDialog } from "../../browseDialog/BuilderDialog";
import { WindowFoot } from "../../browseDialog/WindowFoot";
import { BODY_SOURCES, type BodyRead } from "../../inspector/entity/bodies/bodySources";
import { lookOf, useBodyOffers } from "../../inspector/entity/bodies/bodyOffers";
import { useListed } from "../../inspector/entity/bodies/useListed";
import { LookPanes } from "./LookPanes";
import { LookResult } from "./LookResult";
import { RaysNote } from "./RaysNote";
import { StarPicture } from "./StarPicture";

/** `draft` with `part` chosen, less what is as `current` has it. */
function chosen(
  draft: Partial<PlanetLook>,
  part: Partial<PlanetLook>,
  current: PlanetLook,
): Partial<PlanetLook> {
  const next = { ...draft, ...part };
  for (const key of ["model", "landscape", "ring"] as const) {
    if (next[key] === current[key]) delete next[key];
  }
  return next;
}

/**
 * The window on the planet of `read`, as it is now with what the player has chosen over it, so an
 * edit made meanwhile shows and Save sends the choices alone. It stays open where they are refused.
 */
function Shown({ read, onClose }: { read: BodyRead; onClose: () => void }) {
  const t = useT();
  const { name, star, offers } = useBodyOffers(read);
  const [draft, setDraft] = useState<Partial<PlanetLook>>({});
  const [saving, setSaving] = useState(false);
  const look = lookOf(read, offers);
  if (look === null) return null;
  const { parts, current } = look;
  const unchanged = Object.keys(chosen({}, draft, current)).length === 0;
  const save = async () => {
    if (unchanged || saving) return;
    setSaving(true);
    if (await read.target.edits.setLook(name, draft, current)) onClose();
    else setSaving(false);
  };
  const shown = {
    planet: read.summary,
    parts,
    value: { ...current, ...draft },
    onChange: (part: Partial<PlanetLook>) => setDraft((held) => chosen(held, part, current)),
  };
  const { model } = shown.value;
  const picture = star ? (
    <StarPicture details={read.details} star={read.summary} model={model} />
  ) : undefined;
  const note = star ? <RaysNote planetClass={read.summary.class} model={model} /> : undefined;
  return (
    <BuilderDialog
      title={t("entity.look.title", { name })}
      className="look-window"
      onClose={onClose}
      onSubmit={() => void save()}
      choices={<LookPanes {...shown} star={star} own={current} />}
      result={<LookResult {...shown} picture={picture} note={note} />}
      foot={
        <WindowFoot
          action={t("entity.look.save")}
          disabled={unchanged || saving}
          blocked={unchanged ? t("entity.look.unchanged") : null}
          onCancel={onClose}
        />
      }
    />
  );
}

/** The window on body `id` of `system`, which closes once the document has no such planet to read. */
function OnPlanet({ kind, system, id }: { kind: DocumentKind; system: number; id: number }) {
  const close = usePlanetLookStore((s) => s.close);
  const answer = BODY_SOURCES[kind].useRead(system, id, useListed(system, id));
  const gone = !("read" in answer || "waiting" in answer);
  useEffect(() => {
    if (gone) close();
  }, [gone, close]);
  return "read" in answer ? <Shown read={answer.read} onClose={close} /> : null;
}

/** The window that changes how a planet or a star looks, over the map. */
export function LookWindow() {
  const planet = usePlanetLookStore((s) => s.planet);
  const kind = useFileSessionStore((s) => s.kind);
  if (planet === null || kind === null) return null;
  return <OnPlanet key={`${planet.system}:${planet.id}`} kind={kind} {...planet} />;
}
