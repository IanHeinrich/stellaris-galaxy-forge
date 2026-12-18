type Message = string | Record<string, string>;

export interface GameTerm {
  english: Map<string, number>;
  translations: Map<string, number>;
}

export interface GlossaryEntry {
  term: string;
  translations: string[];
  keys: string[];
}

export function parseLocalisation(text: string): [string, string][];
export function cleanText(text: string): string | null;
export function wordsOf(text: string): string[];
export function localisationFiles(dir: string): string[];
export function gameTerms(
  messages: Record<string, Message>,
  englishDir: string,
  targetDir: string,
): Map<string, GameTerm>;
export function glossary(
  messages: Record<string, Message>,
  terms: Map<string, GameTerm>,
): GlossaryEntry[];
export function glossaryJson(
  entries: GlossaryEntry[],
): Record<string, { game: string[]; keys: string[] }>;
export function formatGlossary(entries: GlossaryEntry[]): string;
export function localisationDir(install: string, tag: string): string | null;
