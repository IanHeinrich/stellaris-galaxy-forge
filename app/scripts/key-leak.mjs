// Finds a message key that reaches a place taking any string, where it would show as the key
// itself: a template, a `+`, a JSX child or a string argument. `t()` and `msg()` take a key and
// give text, so a key that reaches text without them is a raw key on screen. `npm run lint` runs
// it; it exits 1 on a finding.
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";
import ts from "typescript";

const APP = join(dirname(fileURLToPath(import.meta.url)), "..");
const ENGLISH = join(APP, "src/locales/en");

/** The i18n module turns keys into text, so it passes them on as strings by design. */
const I18N = "/src/lib/i18n/";

const keys = new Set();
for (const file of readdirSync(ENGLISH)) {
  if (!file.endsWith(".json")) continue;
  for (const key of Object.keys(JSON.parse(readFileSync(join(ENGLISH, file), "utf8")))) {
    keys.add(key);
  }
}

const config = ts.readConfigFile(join(APP, "tsconfig.json"), ts.sys.readFile);
const parsed = ts.parseJsonConfigFileContent(config.config, ts.sys, APP);
const program = ts.createProgram(parsed.fileNames, parsed.options);
const checker = program.getTypeChecker();
const stringType = checker.getStringType();
const IGNORED = ts.TypeFlags.Undefined | ts.TypeFlags.Null | ts.TypeFlags.BooleanLiteral;
const CHOOSING = new Set([
  ts.SyntaxKind.QuestionQuestionToken,
  ts.SyntaxKind.BarBarToken,
  ts.SyntaxKind.AmpersandAmpersandToken,
]);

/** Whether `type` is a key, or a union of keys and nothing else but null and undefined. */
function isKey(type) {
  if (type.isStringLiteral()) return keys.has(type.value);
  if (!type.isUnion()) return false;
  const rest = type.types.filter((t) => !(t.flags & IGNORED));
  return rest.length > 0 && rest.every((t) => t.isStringLiteral() && keys.has(t.value));
}

/** Whether `node` is a React `key` attribute or its value, which is never shown. */
function isReactKey(node) {
  const attribute = ts.isJsxExpression(node.parent) ? node.parent.parent : node.parent;
  return ts.isJsxAttribute(attribute) && attribute.name.getText() === "key";
}

/** Why a key at `node` would show as itself, or null when it goes somewhere that takes keys. */
function leak(node) {
  const parent = node.parent;
  if (ts.isTemplateSpan(parent)) return "key in a template";
  if (ts.isBinaryExpression(parent) && parent.operatorToken.kind === ts.SyntaxKind.PlusToken) {
    return "key joined with +";
  }
  if (
    ts.isJsxExpression(parent) &&
    (ts.isJsxElement(parent.parent) || ts.isJsxFragment(parent.parent))
  ) {
    return "key as a JSX child";
  }
  if (ts.isConditionalExpression(parent)) return null;
  if (ts.isBinaryExpression(parent) && CHOOSING.has(parent.operatorToken.kind)) return null;
  if (isReactKey(node)) return null;
  const into = checker.getContextualType(node);
  if (into === undefined || !checker.isTypeAssignableTo(stringType, into)) return null;
  return `key into ${checker.typeToString(into).slice(0, 60)}`;
}

const findings = [];
for (const source of program.getSourceFiles()) {
  const file = source.fileName;
  if (!file.includes("/src/") || file.includes("/node_modules/")) continue;
  if (file.includes("/src/generated/") || file.includes(I18N)) continue;
  if (/\.test\.tsx?$/.test(file) || file.includes("/src/test/")) continue;
  const visit = (node) => {
    if (ts.isExpression(node) && !ts.isParenthesizedExpression(node)) {
      const why = isKey(checker.getTypeAtLocation(node)) ? leak(node) : null;
      if (why !== null) {
        const { line } = source.getLineAndCharacterOfPosition(node.getStart());
        const where = relative(APP, file).replace(/\\/g, "/");
        findings.push(`${where}:${line + 1}: ${why}: ${node.getText().slice(0, 80)}`);
      }
    }
    ts.forEachChild(node, visit);
  };
  visit(source);
}

if (findings.length > 0) {
  const total = `${findings.length} message keys would show as the key. Pass each through t().`;
  process.stderr.write(`${findings.join("\n")}\n${total}\n`);
  process.exit(1);
}
