type Message = string | Record<string, string>;

export interface Entry {
  text: Message;
  from: string;
}

export interface LocaleCheck {
  tag: string;
  missing: string[];
  stale: string[];
  orphaned: string[];
  broken: { key: string; problem: string }[];
}

interface Writer {
  write(text: string): unknown;
}

export const LOCALES_DIR: string;
export function canonical(message: Message): string;
export function fingerprint(message: Message): string;
export function readLocales(dir?: string): Record<string, Record<string, unknown>>;
export function checkLocale(
  tag: string,
  english: Record<string, Message>,
  entries: Record<string, unknown>,
): LocaleCheck;
export function status(locales: Record<string, Record<string, unknown>>): LocaleCheck[];
export function needsWork(result: LocaleCheck): boolean;
export function formatReport(results: LocaleCheck[]): string;
export function main(args: string[], dir?: string, out?: Writer, err?: Writer): number;
