import type { ReactElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../api/ipc");
vi.mock("../../api/events");
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import type { BackupRow } from "../../generated/BackupRow";
import { useFileSessionStore } from "../../store/fileSessionStore";
import type { RestoreNote } from "../../store/fileSessionStore.restore";
import { useOpenScreenStore } from "../../store/openScreenStore";
import { backupRow, saveFile, saveMeta } from "../../test/builders";
import { buttonIn, buttons, elements, shown } from "../../test/elements";
import { OpenBackups } from "./OpenBackups";

const { path, meta } = saveFile();

function backups(
  rows: BackupRow[] | null,
  note: RestoreNote | null = null,
  wanted = false,
): string {
  useOpenScreenStore.setState({ backups: { path, rows, note, wanted } });
  return renderToStaticMarkup(<OpenBackups path={path} meta={meta} />);
}

const text = (rows: BackupRow[]) => shown(backups(rows));

beforeEach(() => {
  useFileSessionStore.setState({ ...useFileSessionStore.getInitialState() });
  useOpenScreenStore.setState({ ...useOpenScreenStore.getInitialState() });
});

describe("the backups of a file", () => {
  it("stay hidden until they are read, for a file without any, and for another file", () => {
    expect(backups(null)).toBe("");
    expect(backups([])).toBe("");
    for (const other of ["C:/b.sav", path.toUpperCase()]) {
      useOpenScreenStore.setState({
        backups: { path: other, rows: [backupRow()], note: null, wanted: true },
      });
      expect(renderToStaticMarkup(<OpenBackups path={path} meta={meta} />)).toBe("");
    }
  });

  it("say there are none once File → Backups… asked for them", () => {
    expect(backups(null, null, true)).toBe("");
    expect(shown(backups([], null, true))).toBe(
      "Backups · 0 No backups yet. Saving over this file makes one.",
    );
    const gone = backups([], { message: "Gone.", refused: true }, true);
    expect(shown(gone)).toBe("Backups · 0 Gone.");
    expect(shown(backups([backupRow()], null, true))).not.toContain("No backups yet");
  });

  it("say when each was replaced, what it holds and what came next, in the order given", () => {
    const html = backups([
      backupRow(["Deleted Sol and its 4 planets", "Moved Kel"], { path: "b" }),
      backupRow(["Set Deneb's star class to Black Hole"], { path: "a", mark: "original" }),
    ]);
    const all = shown(html);
    expect(all).toMatch(/ Replaced .*2020, .* Never delete .*Replaced .*2020, .* Original /);
    expect(all).toContain("2206.11.16 · 3.0 MB");
    expect(all).toContain("Before: Deleted Sol and its 4 planets. Moved Kel.");
    expect(all).toContain("Before: Set Deneb's star class to Black Hole.");
    expect(buttons(html)).toEqual([
      "▸ 2 edits",
      "Restore…",
      "Open a copy",
      "Restore…",
      "Open a copy",
    ]);
    expect(html).toContain('title="2206.11.16.sav.bak-20201208-204000"');
  });

  it("name the empire only when it is not the file's own", () => {
    expect(text([backupRow()])).not.toContain("Terran Federation");
    const holds = { kind: "save", meta: saveMeta({ name: "Tzynn Empire" }) } as const;
    expect(text([backupRow([], { holds })])).toContain("Tzynn Empire · 2206.11.16 · 3.0 MB");
  });

  it("say what other than the file's own edits wrote over it", () => {
    const over = (cause: NonNullable<BackupRow["record"]>["cause"], edits: string[] = []) =>
      text([
        backupRow(edits, { record: { cause, changes: edits.map((key) => ({ key })), more: 0 } }),
      ]);
    expect(over({ kind: "restore", replaced: "2020-12-08T20:40:00" })).toMatch(
      /Before: restored the version replaced .*2020, .*\. Restore…/,
    );
    expect(over({ kind: "save_as", from: "a.sav" })).toContain("Saved over from a.sav.");
    expect(over({ kind: "save_as", from: null })).toContain("Saved over with a new scenario.");
    expect(over({ kind: "overwrite" })).toContain("Saved over a change made outside Galaxy Forge.");
  });

  it("say when no edits were recorded, and why the earliest is not the original", () => {
    const html = backups([backupRow([], { record: null, mark: "earliest" })]);
    expect(shown(html)).toContain("Earliest");
    expect(shown(html)).toContain("Edits not recorded");
    expect(html).toContain('title="Older backups of this file were removed"');
  });

  it("hold no date for a scenario, and no button for one that can't be read", () => {
    const scenario = text([backupRow(["Moved Kel"], { holds: { kind: "scenario" } })]);
    expect(scenario).toContain(" 3.0 MB Before: Moved Kel.");
    expect(scenario).not.toContain("2206.11.16");
    const html = backups([backupRow([], { holds: { kind: "unreadable" } })]);
    expect(shown(html)).toContain("Can't be read · 3.0 MB");
    expect(buttons(html)).toEqual([]);
  });

  it("say how the last restore ended, even with no backup left", () => {
    const done = backups([backupRow([], { mark: "original" })], {
      message: "Restored.",
      refused: false,
    });
    expect(shown(done)).toMatch(/^Backups · 1 Restored\. Replaced/);
    expect(done).not.toContain("od-warn");
    const gone = backups([], { message: "Gone.", refused: true });
    expect(shown(gone)).toBe("Backups · 0 Gone.");
    expect(gone).toContain("od-warn");
  });
});

interface Box {
  checked: boolean;
  disabled: boolean;
  onChange(event: { currentTarget: { checked: boolean } }): void;
}

describe("Never delete", () => {
  const HELP =
    "Saving deletes some of these once there are more than 8. Tick &quot;Never delete&quot; to protect one.";
  const boxes = () =>
    elements(<OpenBackups path={path} meta={meta} />)
      .filter((el) => el.type === "input")
      .map((el) => el.props as Box);

  it("has a box on every backup a save can delete, and on any protected one so it can be let go", () => {
    const keep = vi.fn();
    useOpenScreenStore.setState({ keep });
    const loose = backupRow([], { path: "b" });
    const first = backupRow([], { mark: "original", kept: true });
    const html = backups([
      loose,
      backupRow([], { path: "a-kept", kept: true, holds: { kind: "unreadable" } }),
      first,
    ]);
    expect(shown(html)).toMatch(new RegExp(`^Backups · 3 ${HELP} Replaced`));
    expect(boxes().map((box) => box.checked)).toEqual([false, true, true]);

    boxes()[0].onChange({ currentTarget: { checked: true } });
    boxes()[2].onChange({ currentTarget: { checked: false } });
    expect(keep.mock.calls).toEqual([
      [loose, true],
      [first, false],
    ]);
  });

  it("has neither a box nor the line about it with one backup alone, which is never deleted", () => {
    for (const mark of ["original", "earliest"] as const) {
      expect(text([backupRow([], { mark })])).not.toContain("Never delete");
      expect(boxes()).toEqual([]);
    }
  });

  it("waits while a save or a restore is asking or writing", () => {
    backups([backupRow()]);
    const disabled = () => boxes().map((box) => box.disabled);
    expect(disabled()).toEqual([false]);
    for (const busy of [{ saving: true }, { saving: false, checkingSave: true }]) {
      useFileSessionStore.setState(busy);
      expect(disabled()).toEqual([true]);
    }
  });

  it("keeps the row it is on, and so the focus, when its backup is renamed or another goes", () => {
    const keys = (rows: BackupRow[]) => {
      backups(rows);
      return elements(<OpenBackups path={path} meta={meta} />)
        .flatMap((el) =>
          el.type === "ul" ? (el.props as { children: ReactElement[] }).children : [],
        )
        .map((row) => row.key);
    };
    const named = (name: string, more: Partial<BackupRow> = {}) =>
      backupRow([], { path: name, file_name: name, kept: name.endsWith("-kept"), ...more });
    const [newer, older, first] = [
      named("c-2"),
      named("c-1"),
      named("a", { replaced: "2020-12-07T20:40:00", mark: "original" }),
    ];
    const before = keys([newer, older, first]);
    expect(new Set(before).size).toBe(3);
    expect(keys([newer, named("c-1-kept"), first])).toEqual(before);
    expect(keys([named("c-3"), newer, older, first]).slice(1)).toEqual(before);
    expect(keys([newer, first])).toEqual([before[0], before[2]]);
    expect(new Set(keys([named("c-1-kept"), older, first])).size).toBe(3);
  });
});

describe.each([
  ["Restore…", "restore"],
  ["Open a copy", "openCopy"],
] as const)("%s", (label, action) => {
  it("takes its own backup, and waits while a file is being written or read", () => {
    const taken = vi.fn();
    const row = backupRow();
    useOpenScreenStore.setState({
      [action]: taken,
      backups: { path, rows: [row], note: null, wanted: false },
    });
    const button = () => buttonIn(<OpenBackups path={path} meta={meta} />, label);

    button()?.props.onClick();
    expect(taken).toHaveBeenCalledExactlyOnceWith(row);
    expect(button()?.props.disabled).toBe(false);
    for (const busy of ["saving", "checkingSave", "rereading"]) {
      useFileSessionStore.setState({ [busy]: true });
      expect(button()?.props.disabled).toBe(true);
      useFileSessionStore.setState({ [busy]: false });
    }
  });
});
