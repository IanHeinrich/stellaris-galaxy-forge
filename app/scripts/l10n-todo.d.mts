type Message = string | Record<string, string>;

export interface TodoEntry {
  english: Message;
  current?: Message;
}

export function todoOf(
  tag: string,
  english: Record<string, Message>,
  entries: Record<string, unknown>,
): Record<string, TodoEntry>;
export function formatTodo(tag: string, todo: Record<string, TodoEntry>): string;
