import type { ComponentType, ReactNode } from "react";
import { afterEach, vi } from "vitest";

type Runtime = typeof import("react/jsx-dev-runtime");
const actual = await vi.importActual<Runtime>("react/jsx-dev-runtime");

/** The props of one element some component drew during a render. */
export type DrawnProps = Record<string, unknown>;

const drawn: { type: unknown; props: DrawnProps }[] = [];

/**
 * Stands in for React's JSX runtime in a component test, keeping every element a render draws so
 * the test can press the real control. `test/setup.ts` mocks the runtime with this module for every
 * test file, and every test starts with nothing drawn.
 */
export const Fragment = actual.Fragment;
export const jsxDEV: Runtime["jsxDEV"] = (type, props, ...rest) => {
  drawn.push({ type, props: props as DrawnProps });
  return actual.jsxDEV(type, props, ...rest);
};

/** The refs of the page elements drawn that nothing stands behind yet. */
export function emptyRefs(): { current: unknown }[] {
  return drawn.flatMap(({ type, props }) => {
    const ref = props.ref as { current: unknown } | null | undefined;
    return typeof type === "string" && ref?.current === null ? [ref] : [];
  });
}

/** Forgets every element drawn so far. */
export function forgetDrawn(): void {
  drawn.length = 0;
}

afterEach(forgetDrawn);

/** Renders with what earlier renders drew forgotten, so a press reaches only what this one drew. */
export function drawnBy(render: () => string): string {
  forgetDrawn();
  return render();
}

function text(node: ReactNode): string {
  if (typeof node === "string" || typeof node === "number") return String(node);
  if (Array.isArray(node)) return node.map(text).join("");
  return "";
}

/** The props of the last element drawn that passes `test`; it throws when none does. */
export function lastDrawn(
  test: (el: { type: unknown; props: DrawnProps }) => boolean,
  what: string,
) {
  for (let i = drawn.length - 1; i >= 0; i--) if (test(drawn[i])) return drawn[i].props;
  throw new Error(`nothing drawn: ${what}`);
}

/** The key handler of the browse dialog drawn last, which every key pressed inside it reaches. */
export function drawnBrowseKeys(): (e: unknown) => void {
  return lastDrawn(
    ({ type, props }) =>
      (type as { name?: string }).name === "Dialog" && typeof props.onKeyDown === "function",
    "the browse dialog's key handler",
  ).onKeyDown as never;
}

/** The last checkbox drawn. */
export function drawnCheckbox(): { onChange(): void; checked: boolean; disabled?: boolean } {
  return lastDrawn(
    ({ type, props }) => type === "input" && props.type === "checkbox",
    "checkbox",
  ) as never;
}

/** The last button drawn with `name` as its text, title or `aria-label`. */
export function drawnButton(name: string): { onClick(): void; disabled?: boolean } {
  return lastDrawn(
    ({ type, props }) =>
      type === "button" &&
      (text(props.children as ReactNode).trim() === name ||
        props.title === name ||
        props["aria-label"] === name),
    `button ${name}`,
  ) as never;
}

/** The props of the last `field` drawn with `label`, as `EditField`'s fields name themselves. */
export function drawnField<P extends { label: string }>(field: ComponentType<P>, label: string): P {
  return lastDrawn(
    ({ type, props }) => type === field && props.label === label,
    `${field.name} ${label}`,
  ) as P;
}
