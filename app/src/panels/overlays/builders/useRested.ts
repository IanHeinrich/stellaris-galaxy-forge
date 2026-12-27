import { useEffect, useState } from "react";

/** How long a choice rests before its pictures are made, so an arrow key held down asks for one. */
const REST_MS = 100;

/** `value` once it has stayed the same for `REST_MS`, as the first one has; until then the one before. */
export function useRested<T>(value: T): T {
  const [rested, setRested] = useState<{ value: T }>({ value });
  useEffect(() => {
    if (value === rested.value) return;
    const timer = setTimeout(() => setRested({ value }), REST_MS);
    return () => clearTimeout(timer);
  }, [value, rested]);
  return rested.value;
}
