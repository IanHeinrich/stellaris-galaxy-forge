import { useEffect, useState } from "react";

/** `value` once it has stayed the same for `ms`, and the one before until then: `first` at the start. */
export function useSettled<T>(value: T, ms: number, first: T = value): T {
  const [settled, setSettled] = useState<{ value: T }>({ value: first });
  useEffect(() => {
    if (value === settled.value) return;
    const timer = setTimeout(() => setSettled({ value }), ms);
    return () => clearTimeout(timer);
  }, [value, ms, settled]);
  return settled.value;
}
