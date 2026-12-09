import { useEffect, useMemo, useState, type ReactNode } from "react";

import type { ScreenProps } from "../App";
import type {
  DeclarationCarryDto,
  DeclarationDto,
  DeclarationRowDto,
} from "../bindings.specta";
import { Rendiconto } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { declaration } from "../lib/backend";
import { formatDate } from "../lib/format";
import { it } from "../lib/i18n";

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Etichetta del quadro: RL, RM, RW o IM. */
function quadroLabel(quadro: string): string {
  if (quadro === "RL") return it.declaration.quadroRl;
  if (quadro === "RM") return it.declaration.quadroRm;
  if (quadro === "RW") return it.declaration.quadroRw;
  return it.declaration.quadroIm;
}

function statusLabel(status: string): string {
  if (status === "verified") return it.realized.statusVerified;
  if (status === "unverified") return it.realized.statusUnverified;
  return it.realized.statusMissing;
}

/** CSV del prospetto: quadro, voce, importo e nota. */
function toCsv(data: DeclarationDto): string {
  const quote = (value: string) => `"${value.replace(/"/g, '""')}"`;
  const lines = [["quadro", "voce", "importo", "nota"].map(quote).join(";")];
  for (const row of data.rows) {
    lines.push(
      [
        row.quadro,
        row.label,
        row.amount ? row.amount.text : "",
        row.note ?? "",
      ]
        .map(quote)
        .join(";"),
    );
  }
  for (const carry of data.carry) {
    lines.push(
      [
        "RIP",
        `${it.declaration.carryYear} ${carry.year}`,
        carry.amount.text,
        carry.expiry_year === null ? "" : String(carry.expiry_year),
      ]
        .map(quote)
        .join(";"),
    );
  }
  return lines.join("\r\n");
}

function downloadCsv(data: DeclarationDto): void {
  const blob = new Blob([`\uFEFF${toCsv(data)}`], { type: "text/csv;charset=utf-8" });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = `prospetto-dichiarazione-${data.year}.csv`;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

/**
 * Barra di stato: dentro la shell c'è già il piè di pagina dell'app, quindi la
 * pagina usa un blocco; da sola (storie, stampa) la pagina dichiara il proprio.
 */
function Status({
  standalone,
  className,
  children,
  ...rest
}: {
  standalone: boolean;
  className: string;
  children: ReactNode;
  "data-declaration-status"?: boolean;
}) {
  return standalone ? (
    <footer className={className} {...rest}>
      {children}
    </footer>
  ) : (
    <div className={className} {...rest}>
      {children}
    </div>
  );
}

function Row({ row, privacy }: { row: DeclarationRowDto; privacy: boolean }) {
  return (
    <tr
      data-declaration-row={row.label}
      data-declaration-quadro={row.quadro}
      data-declaration-amount={row.amount?.minor ?? ""}
    >
      <td className="border-b border-line/60 px-2 py-0 text-[12px]">{row.label}</td>
      <td className="tnum whitespace-nowrap border-b border-line/60 px-2 py-0 text-right text-[12px]">
        {row.amount ? (
          <Money value={row.amount} privacy={privacy} />
        ) : (
          <span className="text-muted">{it.declaration.notEstimated}</span>
        )}
      </td>
      <td className="border-b border-line/60 px-2 py-0 text-[11px] text-muted">
        {row.note ?? "—"}
      </td>
    </tr>
  );
}

function CarryTable({
  carry,
  privacy,
}: {
  carry: DeclarationCarryDto[];
  privacy: boolean;
}) {
  if (carry.length === 0) {
    return <p className="mt-1 text-muted">{it.declaration.carryEmpty}</p>;
  }
  return (
    <table className="mt-1 w-full">
      <thead>
        <tr className="text-[11px] uppercase tracking-wide text-muted">
          <th className="px-2 py-1 text-left font-medium">{it.declaration.carryYear}</th>
          <th className="px-2 py-1 text-right font-medium">{it.declaration.carryAmount}</th>
          <th className="px-2 py-1 text-right font-medium">{it.declaration.carryExpiry}</th>
        </tr>
      </thead>
      <tbody>
        {carry.map((loss) => (
          <tr key={loss.year} data-declaration-carry={loss.year}>
            <td className="tnum border-b border-line/60 px-2 py-1 text-[12px]">{loss.year}</td>
            <td className="tnum border-b border-line/60 px-2 py-1 text-right text-[12px]">
              <Money value={loss.amount} privacy={privacy} />
            </td>
            <td className="tnum border-b border-line/60 px-2 py-1 text-right text-[12px]">
              {loss.expiry_year ?? "—"}
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

type ViewProps = {
  data: DeclarationDto | null;
  privacy: boolean;
  busy: boolean;
  ready: boolean;
  error: string | null;
  onRetry: () => void;
  /** Vera quando la pagina è mostrata da sola (storie), non dentro la shell. */
  standalone?: boolean;
};

/**
 * FIS-4 — Supporto dichiarazione, template T5.
 *
 * Le righe per quadro, i riporti e i dati mancanti arrivano da
 * `POST /api/tax/declaration`: la pagina dispone e formatta soltanto.
 */
function DeclarationView({
  data,
  privacy,
  busy,
  ready,
  error,
  onRetry,
  standalone = false,
}: ViewProps) {
  const period = data ? `${it.declaration.year} ${data.year} · ${formatDate(data.as_of)}` : undefined;

  if (error) {
    return (
      <Rendiconto
        title={it.declaration.title}
        question={it.declaration.question}
        period={period}
        embedded={!standalone}
      >
        <div role="alert" className="rounded-md border border-line bg-panel p-4">
          <p className="text-[13px]">{error}</p>
          <button type="button" className="btn mt-3 h-8 text-[12px]" onClick={onRetry}>
            {it.declaration.retry}
          </button>
        </div>
      </Rendiconto>
    );
  }

  if (!ready || busy || !data) {
    return (
      <Rendiconto
        title={it.declaration.title}
        question={it.declaration.question}
        period={period}
        embedded={!standalone}
      >
        <p className="text-[13px] text-muted" data-declaration-loading="1">
          {it.declaration.loading}
        </p>
      </Rendiconto>
    );
  }

  const quadri = ["RL", "RM", "RW", "IM"];
  // L'ultima riga del quadro IM è il totale delle imposte (DOMAIN.md §17):
  // la cifra-eroe legge il motore, non una etichetta scritta qui.
  const total = data.rows.filter((row) => row.quadro === "IM").at(-1)?.amount ?? null;
  const rowsOf = (quadro: string) => data.rows.filter((row) => row.quadro === quadro);

  return (
    <Rendiconto
      title={it.declaration.title}
      question={it.declaration.question}
      period={period}
      embedded={!standalone}
      notes={
        <div className="space-y-3">
          <section>
            <h2 className="text-[11px] uppercase tracking-wide text-muted">
              {it.declaration.carry}
            </h2>
            <p className="text-muted">{it.declaration.carryHint}</p>
            <CarryTable carry={data.carry} privacy={privacy} />
          </section>
          <section>
            <h2 className="text-[11px] uppercase tracking-wide text-muted">
              {it.declaration.missing}
            </h2>
            {data.missing.length === 0 ? (
              <p className="mt-1 text-muted">—</p>
            ) : (
              <ul className="mt-1 list-disc space-y-1 pl-4 text-ink-2">
                {data.missing.map((item) => (
                  <li key={item}>{item}</li>
                ))}
              </ul>
            )}
          </section>
        </div>
      }
      margin={
        <div
          role="region"
          aria-label={it.declaration.rules}
          tabIndex={0}
          className="max-h-[calc(100dvh-320px)] space-y-3 overflow-y-auto pr-1 text-[12px]"
        >
          <section>
            <h2 className="text-[11px] uppercase tracking-wide text-muted">
              {it.declaration.rules}
            </h2>
            <p className="mt-1 text-ink-2" data-declaration-rule={data.rule_info.status}>
              {data.rule}
            </p>
            <p className="mt-2 text-muted">
              {it.sellSimulator.ruleStatus}: {statusLabel(data.rule_info.status)} ·{" "}
              {it.sellSimulator.ruleYear}: {data.rule_info.year}
            </p>
            {data.rule_info.source && (
              <p className="text-muted">
                {it.sellSimulator.ruleSource}: {data.rule_info.source}
              </p>
            )}
            {data.rule_info.verified_on && (
              <p className="text-muted">
                {it.sellSimulator.ruleVerifiedOn}: {data.rule_info.verified_on}
              </p>
            )}
            {data.rule_info.verified_by && (
              <p className="text-muted">
                {it.sellSimulator.ruleVerifiedBy}: {data.rule_info.verified_by}
              </p>
            )}
            {data.rule_info.notes && <p className="text-muted">{data.rule_info.notes}</p>}
          </section>
        </div>
      }
    >
      <div data-declaration-ready="1" className="space-y-3">
        <p className="rounded-md border border-line bg-panel px-3 py-2 text-[12px] text-ink-2">
          {it.declaration.banner}
        </p>

        <div className="flex flex-wrap items-center justify-between gap-2">
          <p className="text-[12px] text-muted">{it.declaration.intro}</p>
          <button
            type="button"
            className="btn h-8 text-[12px]"
            data-declaration-export
            disabled={privacy}
            title={privacy ? it.declaration.privacyOff : undefined}
            onClick={() => downloadCsv(data)}
          >
            {it.declaration.export}
          </button>
        </div>
        {privacy && <p className="text-[11px] text-muted">{it.declaration.privacyOff}</p>}

        <section aria-label={it.declaration.total} data-declaration-total>
          <p className="text-[11px] uppercase tracking-wide text-muted">
            {it.declaration.total}
          </p>
          <p className="tnum text-[26px] font-semibold leading-tight">
            {total ? (
              <Money value={total} privacy={privacy} />
            ) : (
              <span className="text-muted">{it.declaration.notEstimated}</span>
            )}
          </p>
        </section>

        <section aria-label={it.declaration.prospect}>
          <div
            role="region"
            aria-label={it.declaration.prospect}
            tabIndex={0}
            className="max-h-[calc(100dvh-396px)] overflow-auto"
          >
            {data.empty ? (
              <p
                className="rounded-md border border-line bg-panel p-4 text-[13px]"
                data-declaration-empty="1"
              >
                {it.declaration.empty}
              </p>
            ) : (
            <table className="w-full min-w-[560px]">
              <caption className="sr-only">{it.declaration.prospect}</caption>
              <thead>
                <tr className="text-[11px] uppercase tracking-wide text-muted">
                  <th className="px-2 py-1 text-left font-medium">{it.declaration.voice}</th>
                  <th className="px-2 py-1 text-right font-medium">{it.declaration.amount}</th>
                  <th className="px-2 py-1 text-left font-medium">{it.declaration.note}</th>
                </tr>
              </thead>
              {quadri.map((quadro) => (
                <tbody key={quadro}>
                  <tr>
                    <th
                      scope="colgroup"
                      colSpan={3}
                      className="border-t border-line px-2 pt-2 pb-1 text-left text-[11px] uppercase tracking-wide text-ink-2"
                    >
                      {quadroLabel(quadro)}
                    </th>
                  </tr>
                  {rowsOf(quadro).map((row) => (
                    <Row key={row.label} row={row} privacy={privacy} />
                  ))}
                </tbody>
              ))}
            </table>
            )}
          </div>
        </section>

        <Status
          standalone={standalone}
          className="flex flex-wrap items-center justify-between gap-2 border-t border-line pt-2 text-[11px] text-muted"
          data-declaration-status
        >
          <span>
            {it.declaration.status}: {data.rows.length} {it.declaration.statusRows}
          </span>
          <span>{formatDate(data.as_of)}</span>
        </Status>
      </div>
    </Rendiconto>
  );
}

/** Anteprima con dati fissi, usata dalle storie Ladle. */
export function DeclarationPreview({ data }: { data: DeclarationDto }) {
  return (
    <DeclarationView
      data={data}
      privacy={false}
      busy={false}
      ready
      error={null}
      onRetry={() => undefined}
      standalone
    />
  );
}

export function Declaration({ period, privacy }: Pick<ScreenProps, "period" | "privacy">) {
  const asOf = useMemo(() => period.end, [period.end]);
  const [data, setData] = useState<DeclarationDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    void declaration({ as_of: asOf })
      .then((next) => {
        if (cancelled) return;
        setData(next);
        setError(null);
      })
      .catch((cause: unknown) => {
        if (cancelled) return;
        setData(null);
        setError(errorText(cause));
      })
      .finally(() => {
        if (cancelled) return;
        setBusy(false);
        setReady(true);
      });
    return () => {
      cancelled = true;
    };
  }, [asOf, attempt]);

  return (
    <DeclarationView
      data={data}
      privacy={privacy}
      busy={busy}
      ready={ready}
      error={error}
      onRetry={() => setAttempt((value) => value + 1)}
    />
  );
}
