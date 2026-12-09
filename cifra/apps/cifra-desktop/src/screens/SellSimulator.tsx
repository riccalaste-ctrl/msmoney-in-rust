import { useEffect, useMemo, useState, type ReactNode } from "react";

import type { ScreenProps } from "../App";
import type {
  CarryLossDto,
  MoneyDto,
  SellLineDto,
  SellSimulatorDto,
} from "../bindings.specta";
import { Simulatore } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { sellSimulator } from "../lib/backend";
import { formatDate, formatPercent } from "../lib/format";
import { it } from "../lib/i18n";

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Aliquota dal decimale grezzo del motore: 0,26 è il 26%. */
function rate(value: string | null | undefined): string {
  if (value === null || value === undefined) return "—";
  const number = Number(value);
  return Number.isFinite(number) ? formatPercent(number, undefined, 2) : "—";
}

function statusLabel(status: string): string {
  if (status === "verified") return it.realized.statusVerified;
  if (status === "unverified") return it.realized.statusUnverified;
  return it.realized.statusMissing;
}

function Row({
  label,
  value,
  privacy,
  testId,
}: {
  label: string;
  value: MoneyDto | null;
  privacy: boolean;
  testId: string;
}) {
  return (
    <tr data-sell-row={testId} data-sell-amount={value?.minor ?? ""}>
      <td className="border-b border-line/60 px-2 py-0.5 text-[12px]">{label}</td>
      <td className="tnum border-b border-line/60 px-2 py-0.5 text-right text-[12px]">
        {value ? <Money value={value} privacy={privacy} /> : it.sellSimulator.netUnavailable}
      </td>
    </tr>
  );
}

function PriorLosses({
  losses,
  privacy,
}: {
  losses: CarryLossDto[];
  privacy: boolean;
}) {
  if (losses.length === 0) {
    return <p className="text-[12px] text-muted">{it.sellSimulator.priorEmpty}</p>;
  }
  return (
    <table className="w-full">
      <thead>
        <tr className="text-[11px] uppercase tracking-wide text-muted">
          <th className="px-2 py-1 text-left font-medium">{it.realized.carryYear}</th>
          <th className="px-2 py-1 text-right font-medium">{it.realized.carryAmount}</th>
          <th className="px-2 py-1 text-right font-medium">{it.realized.carryExpiry}</th>
        </tr>
      </thead>
      <tbody>
        {losses.map((loss) => (
          <tr key={loss.year} data-sell-carry={loss.year}>
            <td className="border-b border-line/60 px-2 py-1 text-[12px] tnum">{loss.year}</td>
            <td className="border-b border-line/60 px-2 py-1 text-right text-[12px] tnum">
              <Money value={loss.amount} privacy={privacy} />
            </td>
            <td className="border-b border-line/60 px-2 py-1 text-right text-[12px] tnum">
              {loss.expiry_year ?? "—"}
              {loss.expiring ? ` · ${it.realized.carryExpiring}` : ""}
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

function LotsTable({
  lines,
  privacy,
}: {
  lines: SellLineDto[];
  privacy: boolean;
}) {
  return (
    <table className="w-full min-w-[560px] text-[11px]">
      <thead>
        <tr className="text-[11px] uppercase tracking-wide text-muted">
          <th className="whitespace-nowrap px-1.5 py-0.5 text-left font-medium">{it.sellSimulator.lotName}</th>
          <th className="whitespace-nowrap px-1.5 py-0.5 text-left font-medium">{it.sellSimulator.lotAccount}</th>
          <th className="whitespace-nowrap px-1.5 py-0.5 text-left font-medium">{it.sellSimulator.lotAcquired}</th>
          <th className="whitespace-nowrap px-1.5 py-0.5 text-right font-medium">{it.sellSimulator.lotQuantity}</th>
          <th className="whitespace-nowrap px-1.5 py-0.5 text-right font-medium">{it.sellSimulator.lotValue}</th>
          <th className="whitespace-nowrap px-1.5 py-0.5 text-right font-medium">{it.sellSimulator.lotCost}</th>
          <th className="whitespace-nowrap px-1.5 py-0.5 text-right font-medium">{it.sellSimulator.lotGain}</th>
          <th className="whitespace-nowrap px-1.5 py-0.5 text-left font-medium">{it.sellSimulator.lotPriced}</th>
        </tr>
      </thead>
      <tbody>
        {lines.map((line, index) => (
          <tr
            key={`${line.name}-${line.acquired_on}-${index}`}
            data-sell-lot={index}
            data-sell-lot-gain={line.gain.minor}
          >
            <td className="max-w-[130px] truncate border-b border-line/60 px-1.5 py-0.5 text-[12px]">{line.name}</td>
            <td className="whitespace-nowrap border-b border-line/60 px-1.5 py-0.5 text-[11px] text-ink-2">{line.account}</td>
            <td className="whitespace-nowrap border-b border-line/60 px-1.5 py-0.5 text-[11px] tnum">{formatDate(line.acquired_on)}</td>
            <td className="border-b border-line/60 px-1.5 py-0.5 text-right text-[11px] tnum">{line.quantity}</td>
            <td className="whitespace-nowrap border-b border-line/60 px-1.5 py-0.5 text-right text-[11px] tnum">
              <Money value={line.market_value} privacy={privacy} />
            </td>
            <td className="whitespace-nowrap border-b border-line/60 px-1.5 py-0.5 text-right text-[11px] tnum">
              <Money value={line.cost} privacy={privacy} />
            </td>
            <td className="whitespace-nowrap border-b border-line/60 px-1.5 py-0.5 text-right text-[11px] tnum">
              <Money value={line.gain} privacy={privacy} />
            </td>
            <td className="whitespace-nowrap border-b border-line/60 px-1.5 py-0.5 text-[11px] text-muted">
              {line.priced ? it.sellSimulator.lotPricedYes : it.sellSimulator.lotUnpriced}
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

/**
 * Barra di stato: dentro la shell c'è già il piè di pagina dell'app, quindi la
 * pagina usa un blocco; da sola (storie, stampa) la pagina dichiara il proprio.
 */
function StatusBar({ standalone, children }: { standalone: boolean; children: ReactNode }) {
  const className =
    "flex flex-wrap items-center justify-between gap-2 border-t border-line pt-2 text-[11px] text-muted";
  return standalone ? <footer className={className}>{children}</footer> : <div className={className}>{children}</div>;
}

type ViewProps = {
  data: SellSimulatorDto | null;
  privacy: boolean;
  busy: boolean;
  ready: boolean;
  error: string | null;
  onRetry: () => void;
  onReset: () => void;
  /** Vera quando la pagina è mostrata da sola (storie), non dentro la shell. */
  standalone?: boolean;
};

/**
 * FIS-3 — Simulatore «se vendo oggi», template T4.
 *
 * Righe dei lotti aperti, valore, costo, latente, compensazione, imposta e
 * netto arrivano da `POST /api/tax/sell-simulator`: il motore calcola, la
 * pagina formatta soltanto.
 */
function SellSimulatorView({
  data,
  privacy,
  busy,
  ready,
  error,
  onRetry,
  onReset,
  standalone = false,
}: ViewProps) {
  const lines = data?.lines ?? [];

  if (error) {
    return (
      <Simulatore
        title={it.sellSimulator.title}
        question={it.sellSimulator.question}
        embedded={!standalone}
        parameters={<p className="text-[12px] text-muted">{it.sellSimulator.parameters}</p>}
        onReset={onReset}
        date="—"
        rules="—"
      >
        <div role="alert" className="rounded-md border border-line bg-panel p-4">
          <p className="text-[13px]">{error}</p>
          <button type="button" className="btn mt-3 h-8 text-[12px]" onClick={onRetry}>
            {it.sellSimulator.retry}
          </button>
        </div>
      </Simulatore>
    );
  }

  if (!ready || busy || !data) {
    return (
      <Simulatore
        title={it.sellSimulator.title}
        question={it.sellSimulator.question}
        embedded={!standalone}
        parameters={<p className="text-[12px] text-muted">{it.sellSimulator.parameters}</p>}
        onReset={onReset}
        date="—"
        rules="—"
      >
        <p className="text-[13px] text-muted" data-sell-loading="1">
          {it.sellSimulator.loading}
        </p>
      </Simulatore>
    );
  }

  const rateText =
    data.rule_info.capital_gains_rate === null
      ? it.sellSimulator.rateMissing
      : rate(data.rule_info.capital_gains_rate);

  return (
    <Simulatore
      title={it.sellSimulator.title}
      question={it.sellSimulator.question}
      embedded={!standalone}
      parameters={
        <dl className="space-y-2 text-[12px]">
          <div className="flex items-baseline justify-between gap-3">
            <dt className="text-muted">{it.sellSimulator.asOf}</dt>
            <dd className="tnum">{formatDate(data.as_of)}</dd>
          </div>
          <div className="flex items-baseline justify-between gap-3">
            <dt className="text-muted">{it.sellSimulator.lots}</dt>
            <dd className="tnum">{data.lots}</dd>
          </div>
          <div className="flex items-baseline justify-between gap-3">
            <dt className="text-muted">{it.sellSimulator.rate}</dt>
            <dd className="tnum">{rateText}</dd>
          </div>
        </dl>
      }
      onReset={onReset}
      date={formatDate(data.as_of)}
      rules={statusLabel(data.rule_info.status)}
      margin={
        <div
          role="region"
          aria-label={it.sellSimulator.rules}
          tabIndex={0}
          className="max-h-[calc(100dvh-320px)] space-y-3 overflow-y-auto pr-1 text-[12px]"
        >
          <section aria-label={it.sellSimulator.priorLosses}>
            <h2 className="text-[11px] uppercase tracking-wide text-muted">
              {it.sellSimulator.priorLosses}
            </h2>
            <p className="mt-1 text-muted">{it.sellSimulator.priorHint}</p>
            <PriorLosses losses={data.prior_losses} privacy={privacy} />
          </section>
          <section>
            <h2 className="text-[11px] uppercase tracking-wide text-muted">
              {it.sellSimulator.rules}
            </h2>
            <p className="mt-1 text-ink-2" data-sell-rule={data.rule_info.status}>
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
          <section>
            <h2 className="text-[11px] uppercase tracking-wide text-muted">
              {it.sellSimulator.missing}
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
    >
      <div data-sell-ready="1" className="space-y-3">
        <p className="rounded-md border border-line bg-panel px-3 py-2 text-[12px] text-ink-2">
          {it.sellSimulator.banner}
        </p>

        <section aria-label={it.sellSimulator.result}>
          <p className="text-[11px] uppercase tracking-wide text-muted">
            {it.sellSimulator.netAfterTax}
          </p>
          <p className="tnum text-[26px] font-semibold leading-tight" data-sell-net>
            {data.net_after_tax ? (
              <Money value={data.net_after_tax} privacy={privacy} />
            ) : (
              it.sellSimulator.netUnavailable
            )}
          </p>
          <p className="line-clamp-2 max-w-[62ch] text-[12px] text-muted">{it.sellSimulator.netHint}</p>
        </section>

        {!data.empty && (
            <section aria-label={it.sellSimulator.totals}>
              <h2 className="text-[11px] uppercase tracking-wide text-muted">
                {it.sellSimulator.totals}
              </h2>
              <table className="mt-1 w-full">
                <tbody>
                  <Row
                    label={it.sellSimulator.marketValue}
                    value={data.total_value}
                    privacy={privacy}
                    testId="value"
                  />
                  <Row
                    label={it.sellSimulator.cost}
                    value={data.total_cost}
                    privacy={privacy}
                    testId="cost"
                  />
                  <Row
                    label={it.sellSimulator.latentGains}
                    value={data.latent_gains}
                    privacy={privacy}
                    testId="latent-gains"
                  />
                  <Row
                    label={it.sellSimulator.latentLosses}
                    value={data.latent_losses}
                    privacy={privacy}
                    testId="latent-losses"
                  />
                  <Row
                    label={it.sellSimulator.netLatent}
                    value={data.net_latent}
                    privacy={privacy}
                    testId="net-latent"
                  />
                  <Row
                    label={it.sellSimulator.compensableLoss}
                    value={data.compensable_loss}
                    privacy={privacy}
                    testId="compensable"
                  />
                  <Row
                    label={it.sellSimulator.taxableGain}
                    value={data.taxable_gain}
                    privacy={privacy}
                    testId="taxable"
                  />
                  <Row
                    label={it.sellSimulator.taxDue}
                    value={data.tax_due}
                    privacy={privacy}
                    testId="tax"
                  />
                </tbody>
              </table>
            </section>
        )}

            <section aria-label={it.sellSimulator.perLot}>
              <h2 className="text-[11px] uppercase tracking-wide text-muted">
                {it.sellSimulator.perLot}
              </h2>
              <div
                role="region"
                aria-label={it.sellSimulator.perLot}
                className="max-h-[180px] overflow-auto"
                tabIndex={0}
              >
                {data.empty ? (
                  <p className="rounded-md border border-line bg-panel p-4 text-[13px]">
                    {it.sellSimulator.empty}
                  </p>
                ) : (
                  <LotsTable lines={lines} privacy={privacy} />
                )}
              </div>
            </section>

        <StatusBar standalone={standalone}>
          <span data-sell-status>
            {it.sellSimulator.status}: {data.lots} {it.sellSimulator.statusLots}
          </span>
          <span>{formatDate(data.as_of)}</span>
        </StatusBar>
      </div>
    </Simulatore>
  );
}

/** Anteprima con dati fissi, usata dalle storie Ladle. */
export function SellSimulatorPreview({ data }: { data: SellSimulatorDto }) {
  return (
    <SellSimulatorView
      data={data}
      privacy={false}
      busy={false}
      ready
      error={null}
      onRetry={() => undefined}
      onReset={() => undefined}
      standalone
    />
  );
}

export function SellSimulator({ period, privacy }: Pick<ScreenProps, "period" | "privacy">) {
  const asOf = useMemo(() => period.end, [period.end]);
  const [data, setData] = useState<SellSimulatorDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    void sellSimulator({ as_of: asOf })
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
    <SellSimulatorView
      data={data}
      privacy={privacy}
      busy={busy}
      ready={ready}
      error={error}
      onRetry={() => setAttempt((value) => value + 1)}
      onReset={() => setAttempt((value) => value + 1)}
    />
  );
}
