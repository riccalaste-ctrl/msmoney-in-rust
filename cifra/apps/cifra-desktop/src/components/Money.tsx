import type { MoneyDto } from "../bindings/MoneyDto";
import { formatMoney } from "../lib/format";

export function Money({
  value,
  privacy = false,
  tone = "neutral",
  className = "",
}: {
  value: MoneyDto;
  privacy?: boolean;
  tone?: "neutral" | "signed";
  className?: string;
}) {
  const text = privacy ? "•••••" : formatMoney(value.minor, value.currency);
  const toneClass =
    tone === "signed" ? (value.minor > 0 ? "text-pos" : value.minor < 0 ? "text-neg" : "") : "";
  return (
    <span className={`tnum ${toneClass} ${className}`} title={privacy ? undefined : text}>
      {text}
    </span>
  );
}

export function signed(value: MoneyDto, privacy = false): string {
  if (privacy) return "•••••";
  const clean = formatMoney(value.minor, value.currency);
  return value.minor > 0 ? `+${clean}` : clean;
}
