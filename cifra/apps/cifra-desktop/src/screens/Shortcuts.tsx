import { useEffect, useMemo, useState } from "react";
import { tr } from "../lib/i18n";
import { Registro } from "../components/EditorialTemplates";
import {
  DEFAULT_SHORTCUTS,
  SHORTCUT_IDS,
  comboFromEvent,
  isDefaultShortcuts,
  validateShortcuts,
  type ShortcutId,
  type ShortcutMap,
} from "../lib/shortcuts";

export interface ShortcutsProps {
  shortcuts: ShortcutMap;
  onShortcuts: (map: ShortcutMap) => void;
}

function actionNames(): Record<ShortcutId, { name: string; where: string }> {
  return {
    palette: {
      name: tr("Apri la palette dei comandi"),
      where: tr("Ogni schermata"),
    },
    privacy: {
      name: tr("Nascondi o mostra gli importi"),
      where: tr("Ogni schermata"),
    },
    theme: {
      name: tr("Passa dal tema chiaro a quello scuro"),
      where: tr("Ogni schermata"),
    },
    density: {
      name: tr("Passa dalla densità ampia a quella compatta"),
      where: tr("Ogni schermata"),
    },
  };
}

function errorText(code: string, names: Record<ShortcutId, { name: string }>): string {
  if (code.startsWith("invalid:")) {
    const id = code.slice("invalid:".length) as ShortcutId;
    return tr("{action}: servono Ctrl o Alt con un tasto.", {
      action: names[id]?.name ?? id,
    });
  }
  if (code.startsWith("duplicate:")) {
    const [, first, second] = code.split(":");
    return tr("{first} e {second} usano gli stessi tasti.", {
      first: names[first as ShortcutId]?.name ?? first ?? "",
      second: names[second as ShortcutId]?.name ?? second ?? "",
    });
  }
  return code;
}

/**
 * IMP-6 — «Scorciatoie». Modello T2 `Registro`: la tabella delle azioni vere
 * con i tasti in uso, il filtro in alto, lo stato in fondo. La modifica cattura
 * i tasti premuti, rifiuta i conflitti e salva su questo dispositivo.
 */
export function Shortcuts({ shortcuts, onShortcuts }: ShortcutsProps) {
  const [map, setMap] = useState<ShortcutMap>(shortcuts);
  const [filter, setFilter] = useState("");
  const [capturing, setCapturing] = useState<ShortcutId | null>(null);
  const [errors, setErrors] = useState<string[]>([]);
  const names = useMemo(actionNames, []);

  useEffect(() => {
    setMap(shortcuts);
  }, [shortcuts]);

  useEffect(() => {
    if (!capturing) return;
    const onKey = (event: KeyboardEvent) => {
      // Cattura i tasti prima della shell: mentre si registra una scorciatoia
      // non deve partire l'azione vecchia.
      event.preventDefault();
      event.stopPropagation();
      if (event.key === "Escape") {
        setCapturing(null);
        setErrors([]);
        return;
      }
      const combo = comboFromEvent(event);
      if (!combo) return;
      const candidate: ShortcutMap = { ...map, [capturing]: combo };
      const found = validateShortcuts(candidate);
      if (found.length > 0) {
        setErrors(found);
        setCapturing(null);
        return;
      }
      setMap(candidate);
      onShortcuts(candidate);
      setErrors([]);
      setCapturing(null);
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, [capturing, map, onShortcuts]);

  const rows = SHORTCUT_IDS.filter((id) => {
    const text = `${names[id].name} ${names[id].where} ${map[id]}`.toLowerCase();
    return text.includes(filter.trim().toLowerCase());
  });
  const custom = SHORTCUT_IDS.filter((id) => map[id] !== DEFAULT_SHORTCUTS[id]).length;

  const filters = (
    <div className="flex flex-wrap items-end gap-3">
      <label className="grid min-w-[220px] gap-1">
        <span className="label">{tr("Cerca fra le azioni")}</span>
        <input
          className="field h-8"
          type="search"
          value={filter}
          data-shortcut-filter="1"
          onChange={(event) => setFilter(event.target.value)}
        />
      </label>
      <button
        type="button"
        className="ed-button"
        data-shortcut-reset="1"
        onClick={() => {
          setMap(DEFAULT_SHORTCUTS);
          onShortcuts(DEFAULT_SHORTCUTS);
          setErrors([]);
          setCapturing(null);
        }}
      >
        {tr("Ripristina i tasti predefiniti")}
      </button>
      {errors.length > 0 && (
        <p role="alert" className="text-[12px] text-neg" data-shortcut-error="1">
          {errorText(errors[0] ?? "", names)}
        </p>
      )}
    </div>
  );

  const grid = (
    <table className="w-full border-collapse text-[12px]">
      <caption className="sr-only">{tr("Scorciatoie attive")}</caption>
      <thead>
        <tr>
          <th className="py-2 pr-3 text-left text-[10px] uppercase tracking-wide text-muted">
            {tr("Azione")}
          </th>
          <th className="py-2 pr-3 text-left text-[10px] uppercase tracking-wide text-muted">
            {tr("Dove")}
          </th>
          <th className="py-2 pr-3 text-left text-[10px] uppercase tracking-wide text-muted">
            {tr("Tasti")}
          </th>
          <th className="py-2 text-left text-[10px] uppercase tracking-wide text-muted">
            {tr("Cambia")}
          </th>
        </tr>
      </thead>
      <tbody>
        {rows.map((id) => (
          <tr key={id} data-shortcut-row={id}>
            <td className="py-1.5 pr-3 font-560">{names[id].name}</td>
            <td className="py-1.5 pr-3 text-muted">{names[id].where}</td>
            <td className="py-1.5 pr-3">
              <kbd
                className="rounded-[4px] border border-line bg-base/60 px-1.5 py-0.5 tnum"
                data-shortcut-combo={id}
              >
                {map[id]}
              </kbd>
            </td>
            <td className="py-1.5">
              <button
                type="button"
                className="btn btn-ghost h-7 px-2 text-[11px]"
                data-shortcut-edit={id}
                aria-pressed={capturing === id}
                onClick={() => {
                  setErrors([]);
                  setCapturing(capturing === id ? null : id);
                }}
              >
                {capturing === id ? tr("Premi i tasti…") : tr("Modifica")}
              </button>
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );

  const status = (
    <span data-shortcut-status="1">
      {tr("{count} scorciatoie attive, {custom} personalizzate.", {
        count: rows.length,
        custom,
      })}{" "}
      {isDefaultShortcuts(map)
        ? tr("Sono i tasti predefiniti.")
        : tr("Le modifiche valgono da subito e restano su questo dispositivo.")}
    </span>
  );

  return (
    <Registro
      embedded
      title={tr("Scorciatoie")}
      question={tr("Con quali tasti faccio le cose di ogni giorno?")}
      period={tr("Preferenze di questo dispositivo")}
      filters={filters}
      grid={grid}
      status={status}
    />
  );
}
