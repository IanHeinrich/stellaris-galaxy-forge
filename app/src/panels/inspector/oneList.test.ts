import { resolve } from "node:path";
import { expect, it } from "vitest";
import { readTree } from "../../test/files";

/** What stops a list of its own at a limit, and why it isn't rows. */
const OWN_LIMIT = [
  // Names in one sentence.
  "entity/bodies/rolls/Pools.tsx",
  // Warning lines, with a count of the rest.
  "galaxy/LGateBlock.tsx",
  // Chips that wrap.
  "selection/SelectionView.tsx",
];

it("folds every list of rows through InspectorList", () => {
  const sources = readTree(
    resolve("src/panels/inspector"),
    (path) => /\.tsx?$/.test(path) && !/\.test\.|Fixture/.test(path) && !path.includes("/picker/"),
  );
  const folding = Object.entries(sources)
    .filter(([, text]) => /\.slice\(0, [A-Za-z_.]*[A-Za-z]\)|\bi < limit\b/.test(text))
    .map(([path]) => path)
    .filter((path) => path !== "galaxy/header.ts");
  expect(folding.sort()).toEqual(["InspectorList.tsx", ...OWN_LIMIT].sort());
});
