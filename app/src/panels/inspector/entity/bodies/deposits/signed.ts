import { formatAmount } from "../../../../../lib/details/resources";

export function signed(n: number): string {
  return n > 0 ? `+${formatAmount(n)}` : formatAmount(n);
}
