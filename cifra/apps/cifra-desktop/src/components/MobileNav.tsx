import { useEffect } from "react";

import type { Division, NavigationLeaf } from "../lib/navigation";
import { tr } from "../lib/i18n";
import { Icon } from "./Icons";

const DIVISION_ICONS: Record<Division["id"], Parameters<typeof Icon>[0]["name"]> = {
  daily: "overview",
  portfolio: "portfolio",
  wealth: "wealth",
  reports: "analysis",
  system: "settings",
};

interface MobileNavProps {
  divisions: Division[];
  activeDivisionId: Division["id"];
  onDivision: (division: Division) => void;
  leaves: NavigationLeaf[];
  activeLeafId: string;
  onLeaf: (leafId: string) => void;
  settingsLeaf?: NavigationLeaf;
  periodOptions: { value: number; label: string }[];
  periodIndex: number;
  onPeriod: (index: number) => void;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

/**
 * Navigazione del telefono: quattro divisioni sempre visibili in basso e un
 * foglio con le sezioni interne della divisione attiva. La barra orizzontale
 * del desktop, pensata per il mouse, qui non c'è.
 */
export function MobileNav({
  divisions,
  activeDivisionId,
  onDivision,
  leaves,
  activeLeafId,
  onLeaf,
  settingsLeaf,
  periodOptions,
  periodIndex,
  onPeriod,
  open,
  onOpenChange,
}: MobileNavProps) {
  useEffect(() => {
    if (!open) return;
    const previous = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    return () => {
      document.body.style.overflow = previous;
    };
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onOpenChange(false);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, onOpenChange]);

  const tabs = divisions.filter((division) => division.id !== "system");

  const choose = (leafId: string) => {
    onLeaf(leafId);
    onOpenChange(false);
  };

  return (
    <>
      <nav className="mobile-tabs" aria-label={tr("Navigazione principale")}>
        {tabs.map((division) => (
          <button
            key={division.id}
            type="button"
            aria-current={activeDivisionId === division.id ? "page" : undefined}
            onClick={() => onDivision(division)}
          >
            <Icon name={DIVISION_ICONS[division.id]} size={20} />
            <span>{division.label}</span>
          </button>
        ))}
        <button
          type="button"
          aria-expanded={open}
          aria-label={tr("Sezioni")}
          onClick={() => onOpenChange(!open)}
        >
          <Icon name="ledger" size={20} />
          <span>{tr("Sezioni")}</span>
        </button>
      </nav>

      {open && (
        <div className="mobile-sheet" role="dialog" aria-modal="true" aria-label={tr("Sezioni")}>
          <button
            type="button"
            className="mobile-sheet-backdrop"
            aria-label={tr("Chiudi")}
            onClick={() => onOpenChange(false)}
          />
          <div className="mobile-sheet-panel">
            <div className="mobile-sheet-head">
              <span className="mobile-sheet-title">{tr("Sezioni")}</span>
              <button
                type="button"
                className="btn btn-ghost h-8 px-2"
                aria-label={tr("Chiudi")}
                onClick={() => onOpenChange(false)}
              >
                <Icon name="close" size={16} />
              </button>
            </div>
            {periodOptions.length > 0 && (
              <label className="mobile-sheet-period">
                <span className="label">{tr("Periodo")}</span>
                <select
                  value={periodIndex}
                  aria-label={tr("Periodo")}
                  onChange={(event) => onPeriod(Number(event.target.value))}
                >
                  {periodOptions.map((option) => (
                    <option key={option.value} value={option.value}>
                      {option.label}
                    </option>
                  ))}
                </select>
              </label>
            )}
            <ul className="mobile-sheet-list">
              {leaves.map((leaf) => (
                <li key={leaf.id}>
                  <button
                    type="button"
                    aria-current={activeLeafId === leaf.id ? "page" : undefined}
                    onClick={() => choose(leaf.id)}
                  >
                    <Icon name={leaf.icon} size={17} />
                    {leaf.label}
                  </button>
                </li>
              ))}
            </ul>
            {settingsLeaf && (
              <div className="mobile-sheet-settings">
                <ul className="mobile-sheet-list">
                  <li>
                    <button
                      type="button"
                      aria-current={activeLeafId === settingsLeaf.id ? "page" : undefined}
                      onClick={() => choose(settingsLeaf.id)}
                    >
                      <Icon name="settings" size={17} />
                      {settingsLeaf.label}
                    </button>
                  </li>
                </ul>
              </div>
            )}
          </div>
        </div>
      )}
    </>
  );
}
