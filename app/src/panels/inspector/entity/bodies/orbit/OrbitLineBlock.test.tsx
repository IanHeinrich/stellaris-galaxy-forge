import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { planetEditAdapterFor } from "../../../../../store/bodies/planetEditAdapter";
import { planetSummary } from "../../../../../test/builders";
import { OrbitLineBlock } from "./OrbitLineBlock";

const NOTE = "Shows only if the body loses its own line.";
const EDITS = planetEditAdapterFor(null, { system: 45, id: 798 });

describe("OrbitLineBlock", () => {
  it("says a kept line shows only once a body whose class has a line loses it", () => {
    const own = planetSummary({ id: 798, orbit: 100, own_line: true, kept_line: 2 });
    expect(renderToStaticMarkup(<OrbitLineBlock body={own} edits={EDITS} />)).toContain(NOTE);
    const none = { ...own, own_line: false };
    expect(renderToStaticMarkup(<OrbitLineBlock body={none} edits={EDITS} />)).not.toContain(NOTE);
  });
});
