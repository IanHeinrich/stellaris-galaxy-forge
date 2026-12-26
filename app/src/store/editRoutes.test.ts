import ts from "typescript";
import { expect, it } from "vitest";
import { readTree } from "../test/files";
import { useEditorStore } from "./editorStore";

const SOURCES = readTree(
  `${import.meta.dirname}/..`,
  (path) => /\.tsx?$/.test(path) && !/(^|\/)(__mocks__|test)\/|\.test\.tsx?$/.test(path),
);

/** The one file that sends an op, an undo or a redo to the core. */
const SENDER = "store/editor/editorEdits.ts";
const SENDER_ONLY = new Set(["applyOp", "undo", "redo", "invoke"]);

/** What runs an edit the core builds itself, in its turn and with its refusal shown. */
const RUNNERS = new Set(["runEdit", "runAnswered"]);

function parse(file: string, source: string): ts.SourceFile {
  const kind = file.endsWith("x") ? ts.ScriptKind.TSX : ts.ScriptKind.TS;
  return ts.createSourceFile(file, source, ts.ScriptTarget.Latest, true, kind);
}

/** The generated types that carry an edit's result: `EditResult`, and each holding one. */
const RESULT_TYPES = [
  "EditResult",
  ...Object.entries(SOURCES)
    .filter(([file, text]) => file.startsWith("generated/") && /\bedit: EditResult\b/.test(text))
    .map(([file]) => file.slice("generated/".length, -".ts".length)),
];

/** The shell's wrappers that change the document, by what they answer. */
const EDITING = new Set(
  Object.entries(SOURCES)
    .filter(([file]) => file.startsWith("api/"))
    .flatMap(([file, text]) => parse(file, text).statements.filter(ts.isFunctionDeclaration))
    .filter(({ type }) => {
      const answers: string[] = type?.getText().match(/\w+/g) ?? [];
      return RESULT_TYPES.some((name) => answers.includes(name));
    })
    .map(({ name }) => name!.text),
);

/** The names `file` calls the shell's wrappers by: the module's own, and each imported singly. */
function shellNames(file: ts.SourceFile): { modules: Set<string>; singles: Map<string, string> } {
  const modules = new Set<string>();
  const singles = new Map<string, string>();
  for (const statement of file.statements) {
    if (!ts.isImportDeclaration(statement)) continue;
    if (!/(^|\/)api\/\w+$/.test((statement.moduleSpecifier as ts.StringLiteral).text)) continue;
    const bindings = statement.importClause?.namedBindings;
    if (bindings && ts.isNamespaceImport(bindings)) modules.add(bindings.name.text);
    else {
      for (const one of bindings?.elements ?? []) {
        singles.set(one.name.text, (one.propertyName ?? one.name).text);
      }
    }
  }
  return { modules, singles };
}

function insideRunner(node: ts.Node): boolean {
  for (let at = node.parent; at; at = at.parent) {
    if (ts.isCallExpression(at) && RUNNERS.has(at.expression.getText())) return true;
  }
  return false;
}

/** Parsing every file is slow, so only one that imports the shell's wrappers is read. */
const IMPORTS_SHELL = /from\s*["'][^"']*\bapi\/\w+["']/;

/** Each place `source` reaches an editing wrapper by a route other than the shared one. */
function strayRoutes(path: string, source: string): string[] {
  if (!IMPORTS_SHELL.test(source)) return [];
  const file = parse(path, source);
  const { modules, singles } = shellNames(file);
  const strays: string[] = [];
  const check = (node: ts.Node, name: string) => {
    if (!EDITING.has(name) && name !== "invoke") return;
    const allowed = SENDER_ONLY.has(name)
      ? path === SENDER
      : path.startsWith("store/") && insideRunner(node);
    if (allowed) return;
    const { line } = file.getLineAndCharacterOfPosition(node.getStart());
    strays.push(`app/src/${path}:${line + 1}: ${name}`);
  };
  const visit = (node: ts.Node) => {
    if (ts.isImportDeclaration(node)) return;
    if (ts.isPropertyAccessExpression(node) && modules.has(node.expression.getText())) {
      check(node, node.name.text);
    } else if (ts.isIdentifier(node) && singles.has(node.text)) {
      check(node, singles.get(node.text)!);
    }
    ts.forEachChild(node, visit);
  };
  visit(file);
  return strays;
}

it("knows the wrappers that change the document", () => {
  expect([...EDITING].sort()).toEqual([
    "addAmbientObject",
    "addBody",
    "addBuiltSystem",
    "addHabitat",
    "addMegastructure",
    "addNebula",
    "addRandomSystem",
    "addRandomSystems",
    "addRingWorld",
    "addSpecialCluster",
    "addSpecialSystem",
    "applyOp",
    "deleteMegastructure",
    "deleteRingWorld",
    "prepareApply",
    "redo",
    "removeAddedSystems",
    "rerollSystem",
    "setFeLinks",
    "undo",
  ]);
});

it("sees an op sent from a component, a bare command, and an edit sent outside its turn", () => {
  expect(
    strayRoutes(
      "panels/Bad.tsx",
      'import * as ipc from "../api/ipc";\nconst go = () => ipc.applyOp({ type: "DeleteLane" });',
    ),
  ).toEqual(["app/src/panels/Bad.tsx:2: applyOp"]);
  expect(
    strayRoutes(
      "store/bad.ts",
      'import { invoke } from "../api/invoke";\nvoid runEdit(() => invoke("apply_op"));',
    ),
  ).toEqual(["app/src/store/bad.ts:2: invoke"]);
  expect(
    strayRoutes(
      "store/badEdits.ts",
      'import { addNebula as add } from "../api/nebula";\nvoid add(1, 0, 0, 30);\nvoid runEdit(() => add(1, 0, 0, 30));',
    ),
  ).toEqual(["app/src/store/badEdits.ts:2: addNebula"]);
});

it("sends every edit through applyOp, runEdit or runAnswered", () => {
  const strays = Object.entries(SOURCES)
    .filter(([path]) => !/^(api|generated)\//.test(path))
    .flatMap(([path, source]) => strayRoutes(path, source));
  expect(strays, `Send an op with applyOp from ${SENDER}`).toEqual([]);
});

it("keeps edits out of the editor store", () => {
  const actions = Object.entries(useEditorStore.getInitialState())
    .filter(([, value]) => typeof value === "function")
    .map(([name]) => name);
  expect(actions.sort(), "An edit is a plain function that calls applyOp").toEqual([
    "clearHeldRings",
    "clearSearch",
    "clearSelection",
    "fitSelection",
    "focusOn",
    "jumpTo",
    "noteSearchHit",
    "panTo",
    "redo",
    "redoTo",
    "requestFit",
    "resetSession",
    "ringSystems",
    "runSearch",
    "select",
    "selectAll",
    "selectLane",
    "selectNebula",
    "setHover",
    "setRotateNebulae",
    "setRotatePivot",
    "setSelection",
    "toggleSelect",
    "undo",
    "undoTo",
  ]);
});
