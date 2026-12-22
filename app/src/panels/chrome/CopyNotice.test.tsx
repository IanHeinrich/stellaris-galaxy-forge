import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../api/ipc");
vi.mock("../../api/events");
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { useFileSessionStore } from "../../store/fileSessionStore";
import { OPEN_RESULT } from "../../store/fixture";
import { backupRow } from "../../test/builders";
import { buttonIn, buttons, shown } from "../../test/elements";
import { readyAs } from "../../test/session";
import { CopyNotice } from "./CopyNotice";

const notice = () => renderToStaticMarkup(<CopyNotice />);

beforeEach(() => {
  useFileSessionStore.setState({ ...useFileSessionStore.getInitialState() });
  readyAs(OPEN_RESULT);
});

describe("the bar of a copy of a backup", () => {
  it("is there only for a copy, and offers the restore only while it has no edits", () => {
    expect(notice()).toBe("");
    const copy = { file: OPEN_RESULT.path, backup: backupRow() };
    useFileSessionStore.setState({ path: null, copy });
    expect(shown(notice())).toMatch(
      /^A copy of the version replaced .*2020, .*\. Saving asks for a new file\. /,
    );
    expect(buttons(notice())).toEqual(["Restore this version…", "Close copy"]);

    useFileSessionStore.setState({ dirty: true });
    expect(buttons(notice())).toEqual(["Close copy"]);
    useFileSessionStore.setState({ dirty: false });
    expect(buttons(notice())).toEqual(["Restore this version…", "Close copy"]);
  });

  it("waits while a file is being written, and closes the copy", () => {
    const close = vi.fn(async () => undefined);
    const copy = { file: OPEN_RESULT.path, backup: backupRow() };
    useFileSessionStore.setState({ path: null, copy, saving: true, close });
    for (const label of ["Restore this version…", "Close copy"]) {
      expect(buttonIn(<CopyNotice />, label)?.props.disabled).toBe(true);
    }
    useFileSessionStore.setState({ saving: false });
    buttonIn(<CopyNotice />, "Close copy")?.props.onClick();
    expect(close).toHaveBeenCalledOnce();
  });
});
