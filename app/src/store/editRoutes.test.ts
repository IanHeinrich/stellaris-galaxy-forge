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
    "addSavedSystem",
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

/** What asks for an edit, which counts as asked for only once one of these runs. */
const ASKERS = new Set([
  ...RUNNERS,
  "applyOp",
  "runOp",
  "applySymmetric",
  "applyWidened",
  "applyGeometry",
  "applyGeometryFrom",
]);

/** Whether `node` is in a branch that returns before `later`, which it doesn't hold. */
function branchedOff(node: ts.Node, later: ts.Node): boolean {
  for (let at = node.parent; at; at = at.parent) {
    if (later.pos >= at.pos && later.end <= at.end) return false;
    if (!ts.isIfStatement(at)) continue;
    const { thenStatement: then } = at;
    if (node.pos < then.pos || node.end > then.end) continue;
    const last = ts.isBlock(then) ? then.statements.at(-1) : then;
    if (last !== undefined && ts.isReturnStatement(last)) return true;
  }
  return false;
}

/** Each edit `source` asks for only after waiting for something, when no save or close sees it. */
function lateEdits(path: string, source: string): string[] {
  const file = parse(path, source);
  const late: string[] = [];
  const note = (node: ts.Node, what: string) => {
    const { line } = file.getLineAndCharacterOfPosition(node.getStart());
    late.push(`app/src/${path}:${line + 1}: ${what}`);
  };
  type Body = { waits: ts.Node[]; asks: ts.CallExpression[] };
  const visit = (node: ts.Node, body: Body | null) => {
    const own: Body | null = ts.isFunctionLike(node) ? { waits: [], asks: [] } : body;
    ts.forEachChild(node, (child) => visit(child, own));
    if (own === null) return;
    if (ts.isAwaitExpression(node)) own.waits.push(node);
    if (ts.isCallExpression(node) && ASKERS.has(node.expression.getText())) own.asks.push(node);
    if (own === body) return;
    const chained =
      ts.isCallExpression(node.parent) &&
      /\.(then|finally)$/.test(node.parent.expression.getText());
    for (const ask of own.asks) {
      const waited = own.waits.some((wait) => wait.end <= ask.pos && !branchedOff(wait, ask));
      if (chained || waited) note(ask, ask.expression.getText());
    }
  };
  visit(file, null);
  for (const statement of file.statements.filter(ts.isVariableStatement)) {
    if (!(statement.declarationList.flags & ts.NodeFlags.Let)) continue;
    if (/= Promise\.resolve\(/.test(statement.getText())) note(statement, "a queue of its own");
  }
  return late;
}

it("sees an edit asked for after a wait, chained to a promise or kept in a second queue", () => {
  const source = [
    "let queue: Promise<unknown> = Promise.resolve();",
    "async function read() {",
    "  const page = await ipc.getPage();",
    "  return applyOp(page.op);",
    "}",
    "async function agreed() {",
    "  if (!(await asked())) return false;",
    "  return applyOp(op);",
    "}",
    "void ready.then(() => applyOp(op));",
    "const now = () => applyOp(async () => (await ipc.getPage()).op);",
    "async function either() {",
    "  if (one) return (await runEdit(edit)) !== null;",
    "  return applyOp(op);",
    "}",
  ];
  expect(lateEdits("store/bad.ts", source.join("\n"))).toEqual([
    "app/src/store/bad.ts:4: applyOp",
    "app/src/store/bad.ts:8: applyOp",
    "app/src/store/bad.ts:10: applyOp",
    "app/src/store/bad.ts:1: a queue of its own",
  ]);
});

it("asks for every edit at once, in the one queue that saving and leaving wait for", () => {
  const late = Object.entries(SOURCES)
    .filter(([path]) => !path.startsWith("generated/") && path !== "store/editor/editQueue.ts")
    .filter(([, source]) => /\b(apply|run)[A-Z]|= Promise\.resolve\(/.test(source))
    .flatMap(([path, source]) => lateEdits(path, source));
  expect(late, "Read what the edit needs in the builder given to applyOp").toEqual([]);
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
