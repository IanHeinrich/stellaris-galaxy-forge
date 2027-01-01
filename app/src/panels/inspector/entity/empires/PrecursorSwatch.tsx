import { toCss } from "../../../../lib/visual/color";
import { precursorColor } from "../../../../lib/visual/precursorColors";

/** The colour the map shows a precursor's region in. */
export function PrecursorSwatch({ index }: { index: number }) {
  return <span className="swatch" style={{ background: toCss(precursorColor(index)) }} />;
}
