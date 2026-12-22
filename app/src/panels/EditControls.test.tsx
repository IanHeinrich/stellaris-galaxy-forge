import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/ipc");
vi.mock("../api/events");
vi.mock("zustand", () => import("../test/zustandSnapshot"));

import type { Op } from "../generated/Op";
import { msg } from "../lib/i18n";
import { armSession, resetStores } from "../store/storeFixture";
import { useGameDataStore } from "../store/gameDataStore";
import { useKnownProblemsStore } from "../store/knownProblemsStore";
import { knownProblem } from "../test/builders";
import { mockedIpc } from "../test/ipc";
import { until } from "../test/wait";
import { EditButton } from "./EditControls";
import { TextField } from "./EditField";
import { AddMegastructureItem } from "./overlays/contextMenu/AddMegastructureItem";
import { MenuItem } from "./overlays/contextMenu/MenuItem";

const OFF = "Turned off for Stellaris 4.7. This edit can make the save crash when it loads.";
const WARNING = "This edit may not work properly in Stellaris 4.7.";

const WARNED = knownProblem({
  level: "warn",
  message: msg("errors.op.warned.game", { version: "4.7" }),
});

const button = (op?: Op) =>
  renderToStaticMarkup(
    <EditButton sends="DeleteMegastructure" op={op} title="Delete it">
      Delete
    </EditButton>,
  );

beforeEach(() => {
  resetStores();
  armSession();
});

describe("a control whose edit is known to be broken", () => {
  it("is disabled and says why while the edit is off", () => {
    useKnownProblemsStore.setState({ problems: [knownProblem()] });
    expect(button()).toContain("disabled");
    expect(button()).toContain(OFF);
    expect(button()).not.toContain("Delete it");
  });

  it("stays enabled and shows a warning", () => {
    useKnownProblemsStore.setState({ problems: [WARNED] });
    expect(button()).not.toContain("disabled");
    expect(button()).toContain(WARNING);
  });

  it("is untouched by a problem with another edit", () => {
    useKnownProblemsStore.setState({ problems: [knownProblem({ ops: ["RenameEmpire"] })] });
    expect(button()).toBe('<button type="button" title="Delete it">Delete</button>');
  });

  it("takes the first problem of the core's list, with any op of one press", () => {
    useKnownProblemsStore.setState({ problems: [knownProblem({ ops: ["AddLanes"] }), WARNED] });
    const both = renderToStaticMarkup(
      <EditButton sends={["DeleteMegastructure", "AddLanes"]}>Delete</EditButton>,
    );
    expect(both).toContain(OFF);
  });

  it("keeps the name of a control with no text above the reason or the warning", () => {
    const icon = (title?: string) =>
      renderToStaticMarkup(
        <EditButton sends="DeleteMegastructure" aria-label="Delete the ring" title={title}>
          ×
        </EditButton>,
      );
    useKnownProblemsStore.setState({ problems: [knownProblem()] });
    expect(icon()).toContain(`title="Delete the ring\n${OFF}"`);
    expect(icon("Delete it (Del)")).toContain(`title="Delete it (Del)\n${OFF}"`);
    useKnownProblemsStore.setState({ problems: [WARNED] });
    expect(icon()).toContain(`title="Delete the ring\n${WARNING}"`);
  });

  it("covers a field and a menu item too", () => {
    useKnownProblemsStore.setState({ problems: [knownProblem()] });
    const field = renderToStaticMarkup(
      <TextField
        kind="text"
        sends="DeleteMegastructure"
        label="Name"
        value="Sol"
        onCommit={() => undefined}
      />,
    );
    const item = renderToStaticMarkup(
      <MenuItem sends="DeleteMegastructure" run={() => undefined}>
        Delete
      </MenuItem>,
    );
    for (const html of [field, item]) {
      expect(html).toContain("disabled");
      expect(html).toContain(OFF);
    }
  });
});

describe("a control that opens the way to several edits", () => {
  const item = () =>
    renderToStaticMarkup(
      <AddMegastructureItem
        system={1}
        spot={{ kind: "space", x: 0, y: 0 }}
        label="Add megastructure…"
      />,
    );

  it("is off only once every edit it leads to is", () => {
    useGameDataStore.setState({ status: "ready" });
    useKnownProblemsStore.setState({ problems: [knownProblem({ ops: ["AddMegastructure"] })] });
    expect(item()).not.toContain("disabled");
    expect(item()).not.toContain(OFF);

    const ops = ["AddMegastructure", "AddRingWorld", "AddHabitat"];
    useKnownProblemsStore.setState({ problems: [knownProblem({ ops })] });
    expect(item()).toContain("disabled");
    expect(item()).toContain(OFF);

    const RING = knownProblem({ ops: ["AddRingWorld", "AddHabitat"] });
    useKnownProblemsStore.setState({ problems: [RING, { ...WARNED, ops }] });
    expect(item(), "the megastructures are only warned of").not.toContain("disabled");
    expect(item()).toContain(WARNING);
  });
});

describe("a problem limited to some definitions", () => {
  const LIMITED = knownProblem({ ops: ["AddMegastructure"], content: "gateway_*" });
  const add = { type: "AddMegastructure", system: 1, megastructure: {} } as unknown as Op;

  it("leaves a control that does not know its op alone, and asks nothing", () => {
    useKnownProblemsStore.setState({ problems: [LIMITED] });
    const html = renderToStaticMarkup(<EditButton sends="AddMegastructure">Add</EditButton>);
    expect(html).not.toContain("disabled");
    expect(mockedIpc.knownProblem).not.toHaveBeenCalled();
  });

  it("asks the core about the op once, and shows its answer", async () => {
    useKnownProblemsStore.setState({ problems: [LIMITED] });
    mockedIpc.knownProblem.mockResolvedValue(LIMITED);
    const html = () =>
      renderToStaticMarkup(
        <EditButton sends="AddMegastructure" op={add}>
          Add
        </EditButton>,
      );
    expect(html()).not.toContain("disabled");
    await until(() => expect(useKnownProblemsStore.getState().answers.size).toBe(1));
    expect(html()).toContain(OFF);
    expect(mockedIpc.knownProblem).toHaveBeenCalledTimes(1);
  });
});
