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

export const ENGLISH: string;
export const META: string;
export const LOCALES_DIR: string;
export function canonical(message: Message): string;
export function fingerprint(message: Message): string;
export function readLocales(dir?: string): Record<string, Record<string, unknown>>;
export function problemOf(tag: string, english: Message, text: unknown): string | null;
export function checkLocale(
  tag: string,
  english: Record<string, Message>,
  entries: Record<string, unknown>,
): LocaleCheck;
export function status(locales: Record<string, Record<string, unknown>>): LocaleCheck[];
export function needsWork(result: LocaleCheck, brokenOnly?: boolean): boolean;
export function formatReport(results: LocaleCheck[], brokenOnly?: boolean): string;
