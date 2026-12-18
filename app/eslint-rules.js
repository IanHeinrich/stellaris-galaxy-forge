// ESLint rules of our own, which keep every word a player reads behind a message key
// (.claude/rules/text.md). `eslint.config.js` says where each one runs.

/** Text that reads the same in every language: axis names, key names, the font sample, the Sun. */
const SAME_IN_EVERY_LANGUAGE = new Set([
  ...["x", "y", "F", "Ctrl+D", "Aa", "DLC", "Enter", "Esc", "Del", "Tab", "Sol"],
]);

/** The JSX attributes a player reads. */
const TEXT_ATTRIBUTES = new Set(["title", "aria-label", "placeholder", "alt", "label"]);

/** Words a player reads, written into JSX rather than read through `t()` (.claude/rules/text.md). */
export const noRawText = {
  meta: {
    type: "problem",
    schema: [],
    messages: {
      text: "Put text a player reads in locales/en and read it with t(): {{text}}",
    },
  },
  create(context) {
    const words = (text) => /\p{L}/u.test(text) && !SAME_IN_EVERY_LANGUAGE.has(text.trim());
    const report = (node, text) =>
      context.report({ node, messageId: "text", data: { text: text.trim().slice(0, 40) } });
    /** A string literal, or a template's fixed text, that `node` can be. */
    function check(node) {
      if (node.type === "Literal" && typeof node.value === "string" && words(node.value)) {
        report(node, node.value);
      } else if (node.type === "TemplateLiteral") {
        const fixed = node.quasis.map((q) => q.value.cooked).join("");
        if (words(fixed)) report(node, fixed);
      } else if (node.type === "ConditionalExpression") {
        check(node.consequent);
        check(node.alternate);
      } else if (node.type === "LogicalExpression") {
        check(node.right);
      }
    }
    return {
      JSXText(node) {
        if (words(node.value)) report(node, node.value);
      },
      JSXExpressionContainer(node) {
        if (node.parent.type === "JSXElement" || node.parent.type === "JSXFragment") {
          check(node.expression);
        }
      },
      JSXAttribute(node) {
        if (node.name.type !== "JSXIdentifier" || !TEXT_ATTRIBUTES.has(node.name.name)) return;
        if (node.value === null) return;
        if (node.value.type === "Literal") check(node.value);
        else if (node.value.type === "JSXExpressionContainer") check(node.value.expression);
      },
    };
  },
};

/** The fields, variables and functions whose value is text a player reads. */
const TEXT_NAMES = new Set([
  ...["label", "title", "text", "hint", "subline", "message", "name", "note", "reason", "why"],
  ...["line", "heading", "placeholder", "tooltip", "description", "group"],
]);

/**
 * What holds an op's description, which goes to the core as an English sentence. The rule that
 * every word goes through `t()` (.claude/rules/text.md) reaches these once an op carries a
 * message in place of a sentence; delete this set, and its exemption below, then.
 */
const OP_DESCRIPTIONS = new Set([
  // A batch's own field and the variables it is built in.
  ...["description", "RECOMPUTE_FE_ZONES"],
  // The functions that word one.
  ...["doneIn", "flagDone", "setFlagOn", "outerNote", "placeLead", "arrangeDescription"],
  ...["placeDescription", "preventDescription"],
  // The functions that take one.
  ...["systemsBatch", "widened", "oneEdit", "entriesOp", "removeAll", "addLanes"],
  // What a history line calls a shape.
  ...["noun", "hollowed", "SECTOR_NOUNS", "POLYGON_NOUNS"],
]);

/** What holds words no player reads: the font stacks, and what a read is called in the console. */
const UNREAD = new Set(["FAMILY", "MAP_FONT", "MAP_NAME_FALLBACK", "loggedAs"]);

/** Stands for a template's inserted value while its text is judged. */
const HOLE = "\u0000";

/** Two words, or a word beside an inserted value: `no home`, `${n} selected`. */
const PHRASE = /(\0|[\p{L}'’-]+)[,.:;…)]*\s+\p{L}{2,}|\p{L}{2,}[,.:;]*\s+\0/u;
/** One word as a label writes it: `Galaxy`. */
const CAPITALISED = /^\p{Lu}\p{Ll}{2,}…?$/u;
/** Script or markup, which the game reads. */
const CODE = /[{}=]/;

/** What `node` is called where it is a named field, variable, function or call; null otherwise. */
function nameOf(node) {
  switch (node.type) {
    case "Property":
    case "PropertyDefinition":
    case "MethodDefinition":
      return node.key.name ?? node.key.value ?? null;
    case "VariableDeclarator":
    case "FunctionDeclaration":
      return node.id?.name ?? null;
    case "CallExpression":
      return node.callee.name ?? node.callee.property?.name ?? null;
    default:
      return null;
  }
}

/** The nodes a value passes through on its way to the field, variable or call that takes it. */
const PASSED_THROUGH = new Set([
  ...["ConditionalExpression", "LogicalExpression", "TemplateLiteral", "TSAsExpression"],
  ...["TSSatisfiesExpression", "ArrowFunctionExpression", "ArrayExpression"],
]);

/** Whether `node` is the value of something `TEXT_NAMES` names. */
function isTextValue(node) {
  let at = node.parent;
  while (PASSED_THROUGH.has(at.type)) at = at.parent;
  return TEXT_NAMES.has(nameOf(at));
}

const COMPARING = new Set(["===", "!==", "==", "!=", "in"]);

/** Whether the string at `node` never reaches the screen: a type, a comparison, an error, a log. */
function isUnshown(node) {
  const { parent } = node;
  if (/^(Import|Export|TSLiteralType|SwitchCase|MemberExpression)/.test(parent.type)) return true;
  if (parent.type === "BinaryExpression" && COMPARING.has(parent.operator)) return true;
  if (parent.type === "Property" && parent.key === node) return true;
  for (let at = parent; at; at = at.parent) {
    if (at.type === "JSXAttribute" || at.type === "JSXExpressionContainer") return true;
    if (at.type === "NewExpression" && at.callee.name === "Error") return true;
    if (at.type === "CallExpression" && at.callee.object?.name === "console") return true;
    const name = nameOf(at);
    if (OP_DESCRIPTIONS.has(name) || UNREAD.has(name)) return true;
  }
  return false;
}

/**
 * English written in code rather than in JSX, which `no-raw-text` covers. A `.ts` file reports any
 * phrase, and a single capitalised word given to something `TEXT_NAMES` names. A `.tsx` file
 * reports both only there, since its other phrases are class names.
 */
export const noRawWords = {
  meta: {
    type: "problem",
    schema: [],
    messages: {
      text: "Put text a player reads in locales/en and read it with t(): {{text}}",
    },
  },
  create(context) {
    const inJsxFile = context.filename.endsWith("x");
    function check(node, text) {
      if (CODE.test(text) || SAME_IN_EVERY_LANGUAGE.has(text.trim())) return;
      const phrase = PHRASE.test(text);
      if (!phrase && !CAPITALISED.test(text)) return;
      if (isUnshown(node)) return;
      if ((!phrase || inJsxFile) && !isTextValue(node)) return;
      const shown = text.replaceAll(HOLE, "…").trim().slice(0, 40);
      context.report({ node, messageId: "text", data: { text: shown } });
    }
    return {
      Literal(node) {
        if (typeof node.value === "string") check(node, node.value);
      },
      TemplateLiteral(node) {
        check(node, node.quasis.map((q) => q.value.cooked).join(HOLE));
      },
    };
  },
};

/** A `useMemo` that lists `t`, which never changes, so what it makes stays in the old language. */
export const noStaleText = {
  meta: {
    type: "problem",
    schema: [],
    messages: { stale: "t is the same function in every language. Use useTextMemo here." },
  },
  create(context) {
    return {
      CallExpression(node) {
        if ((node.callee.name ?? node.callee.property?.name) !== "useMemo") return;
        const deps = node.arguments[1];
        if (deps?.type !== "ArrayExpression") return;
        const listed = deps.elements.find((dep) => dep?.type === "Identifier" && dep.name === "t");
        if (listed) context.report({ node: listed, messageId: "stale" });
      },
    };
  },
};
