import type { ReactNode } from "react";
import { tr } from "../lib/i18n";
import { Icon } from "./Icons";

export function Card({
  title,
  hint,
  action,
  children,
  className = "",
  onOpen,
  as = "section",
}: {
  title?: string;
  hint?: string;
  action?: ReactNode;
  children: ReactNode;
  className?: string;
  onOpen?: () => void;
  as?: "section" | "article" | "div";
}) {
  const Tag = as;
  return (
    <Tag className={`panel p-5 ${onOpen ? "panel-hover" : ""} ${className}`}>
      {(title || action) && (
        <header className="mb-4 flex items-start justify-between gap-3">
          <div>
            {title && <h2 className="text-[15px] font-semibold tracking-tight">{title}</h2>}
            {hint && <p className="mt-0.5 text-[12px] text-muted">{hint}</p>}
          </div>
          <div className="flex shrink-0 items-center gap-2">
            {action}
            {onOpen && (
              <button
                type="button"
                onClick={onOpen}
                className="btn btn-ghost h-7 px-2 text-[12px]"
                aria-label={`${tr("Apri")} ${title ?? tr("scheda")}`}
              >
                <Icon name="arrowRight" size={14} />
              </button>
            )}
          </div>
        </header>
      )}
      {children}
    </Tag>
  );
}

export function Stat({
  label,
  value,
  note,
  tone,
}: {
  label: string;
  value: ReactNode;
  note?: ReactNode;
  tone?: "pos" | "neg" | "warn";
}) {
  const toneClass = tone === "pos" ? "text-pos" : tone === "neg" ? "text-neg" : tone === "warn" ? "text-warn" : "";
  return (
    <div>
      <div className="label">{label}</div>
      <div className={`hero-figure mt-1 text-[26px] ${toneClass}`}>{value}</div>
      {note && <div className="mt-1 text-[12px] text-muted">{note}</div>}
    </div>
  );
}
