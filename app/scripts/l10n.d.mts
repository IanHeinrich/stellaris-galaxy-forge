interface Writer {
  write(text: string): unknown;
}

export function main(
  args: string[],
  dir?: string,
  out?: Writer,
  err?: Writer,
  env?: Record<string, string | undefined>,
): number;
