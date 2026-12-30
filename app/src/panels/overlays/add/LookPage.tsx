import { RANDOM_BODY_LABEL } from "../../../lib/addBody";
import { useT } from "../../../store/app/languageStore";
import { shownPlanet, useAddBodyStore, type ChosenLook } from "../../../store/pickers/addBodyStore";
import { BuilderDialog } from "../../browseDialog/BuilderDialog";
import { WindowFoot } from "../../browseDialog/WindowFoot";
import type { LookParts } from "../builders/look";
import { LookPanes } from "../builders/LookPanes";
import { LookResult } from "../builders/LookResult";

/** Its ring is chosen on the page before. */
const PARTS: LookParts = Object.freeze({ model: true, landscape: true, ring: false });

/**
 * The second page of the window that adds a planet or a moon: how the new `planetClass` body looks,
 * with the choices the window of an existing planet's look has.
 */
export function LookPage({ planetClass, chosen }: { planetClass: string; chosen: ChosenLook }) {
  const t = useT();
  const shown = useAddBodyStore((s) => s.shown);
  const setDraft = useAddBodyStore((s) => s.setDraft);
  const closeLook = useAddBodyStore((s) => s.closeLook);
  const body = shown === null ? undefined : shownPlanet(shown);
  const look = {
    planet: body?.class === planetClass ? body : { id: 0, class: planetClass },
    parts: PARTS,
    value: { ...chosen, ring: body?.ring === true },
    onChange: ({ model, landscape }: Partial<ChosenLook>) =>
      setDraft({
        ...(model === undefined ? {} : { model }),
        ...(landscape === undefined ? {} : { landscape }),
      }),
  };
  return (
    <BuilderDialog
      title={t("edits.add_body.look_title")}
      className="look-window"
      onClose={() => closeLook(false)}
      onSubmit={() => closeLook(true)}
      choices={
        <LookPanes
          {...look}
          own={{ model: null, landscape: null, ring: false }}
          noModel={RANDOM_BODY_LABEL}
        />
      }
      result={<LookResult {...look} />}
      foot={
        <WindowFoot
          cancel={t("edits.add_body.look_back")}
          action={t("edits.add_body.confirm_look")}
          disabled={false}
          onCancel={() => closeLook(false)}
        />
      }
    />
  );
}
