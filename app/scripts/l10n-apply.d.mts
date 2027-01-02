type Message = string | Record<string, string>;

export function problemsOf(
  tag: string,
  english: Record<string, Message>,
  lines: Record<string, unknown>,
): string[];
export function applyLines(
  dir: string,
  tag: string,
  lines: Record<string, unknown>,
  machine: boolean,
  format?: (paths: string[]) => void,
): void;
