import { useEffect, useMemo, useRef, useState } from "react";
import { it } from "../lib/i18n";

export interface Command {
  id: string;
  label: string;
  group: string;
  run: () => void;
}

export function CommandPalette({
  open,
  commands,
  onClose,
}: {
  open: boolean;
  commands: Command[];
  onClose: () => void;
}) {
  const [query, setQuery] = useState("");
  const [active, setActive] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);

  const filtered = useMemo(() => {
    const needle = query.toLowerCase().trim();
    if (!needle) return commands;
    return commands.filter((command) =>
      `${command.label} ${command.group}`.toLowerCase().includes(needle),
    );
  }, [commands, query]);

  useEffect(() => {
    if (open) {
      setQuery("");
      setActive(0);
      requestAnimationFrame(() => inputRef.current?.focus());
    }
  }, [open]);

  if (!open) return null;

  const select = (index: number) => {
    const command = filtered[index];
    if (command) {
      command.run();
      onClose();
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-start justify-center bg-[rgba(20,25,26,0.32)] px-4 pt-[12vh]" role="presentation" onMouseDown={onClose}>
      <div
        role="dialog"
        aria-modal="true"
        aria-label={it.palette.title}
        className="w-full max-w-[560px] overflow-hidden rounded-[14px] border border-line bg-raised"
        style={{ boxShadow: "var(--shadow-e3)" }}
        onMouseDown={(event) => event.stopPropagation()}
      >
        <div className="flex items-center gap-2 border-b border-line px-4">
          <input
            ref={inputRef}
            className="h-12 flex-1 bg-transparent text-[14px] outline-none placeholder:text-muted"
            placeholder={it.palette.title}
            value={query}
            onChange={(event) => {
              setQuery(event.target.value);
              setActive(0);
            }}
            onKeyDown={(event) => {
              if (event.key === "Escape") onClose();
              if (event.key === "ArrowDown") {
                event.preventDefault();
                setActive((current) => Math.min(filtered.length - 1, current + 1));
              }
              if (event.key === "ArrowUp") {
                event.preventDefault();
                setActive((current) => Math.max(0, current - 1));
              }
              if (event.key === "Enter") {
                event.preventDefault();
                select(active);
              }
            }}
          />
          <kbd className="rounded border border-line px-1.5 py-0.5 text-[10px] text-muted">Esc</kbd>
        </div>
        <ul className="max-h-[50vh] overflow-auto p-2">
          {filtered.length === 0 && <li className="px-3 py-6 text-center text-[13px] text-muted">{it.palette.empty}</li>}
          {filtered.map((command, index) => (
            <li key={command.id}>
              <button
                type="button"
                className={`flex w-full items-center justify-between rounded-[8px] px-3 py-2 text-left text-[13px] ${
                  index === active ? "bg-brand-soft text-ink" : "text-ink-2 hover:bg-base"
                }`}
                onMouseEnter={() => setActive(index)}
                onClick={() => select(index)}
              >
                <span>{command.label}</span>
                <span className={`text-[11px] ${index === active ? "text-ink-2" : "text-muted"}`}>
                  {command.group}
                </span>
              </button>
            </li>
          ))}
        </ul>
        <div className="border-t border-line px-4 py-2 text-[11px] text-muted">{it.palette.hint}</div>
      </div>
    </div>
  );
}
