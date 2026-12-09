import { useRef, useState } from "react";
import type { DemoBundle, ImportResultDto, RendicontiPreviewDto } from "../bindings.specta";
import { Card } from "../components/Card";
import { Icon } from "../components/Icons";
import { Money } from "../components/Money";
import {
  commitRendicontiImport,
  previewRendicontiImport,
  type MnyImportRequest,
} from "../lib/backend";
import { formatNumber } from "../lib/format";
import { it, tr } from "../lib/i18n";

function toBase64(buffer: ArrayBuffer): string {
  const bytes = new Uint8Array(buffer);
  let binary = "";
  const chunk = 0x8000;
  for (let offset = 0; offset < bytes.length; offset += chunk) {
    binary += String.fromCharCode(...bytes.subarray(offset, offset + chunk));
  }
  return btoa(binary);
}

export function RendicontiImportPanel({
  onBundle,
  onOpenLedger,
  onImported,
  privacy,
}: {
  onBundle: (bundle: DemoBundle) => void;
  onOpenLedger: (accountId: string) => void;
  onImported: () => void;
  privacy: boolean;
}) {
  const inputRef = useRef<HTMLInputElement>(null);
  const [request, setRequest] = useState<MnyImportRequest | null>(null);
  const [preview, setPreview] = useState<RendicontiPreviewDto | null>(null);
  const [result, setResult] = useState<ImportResultDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function choose(file: File) {
    setBusy(true);
    setError(null);
    setResult(null);
    try {
      const content_base64 = toBase64(await file.arrayBuffer());
      const next = { file_name: file.name, content_base64 };
      const data = await previewRendicontiImport(next);
      setRequest(next);
      setPreview(data);
    } catch (cause) {
      setRequest(null);
      setPreview(null);
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setBusy(false);
    }
  }

  async function commit() {
    if (!request || !preview || preview.new_count === 0) return;
    setBusy(true);
    setError(null);
    try {
      const imported = await commitRendicontiImport(request);
      setResult(imported);
      onBundle(imported.bundle);
      setPreview(null);
      onImported();
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setBusy(false);
    }
  }

  function reset() {
    setRequest(null);
    setPreview(null);
    setResult(null);
    setError(null);
    if (inputRef.current) inputRef.current.value = "";
  }

  const stats = preview
    ? [
        [formatNumber(preview.account_count), it.import.rendicontiAccounts],
        [formatNumber(preview.transaction_count), it.import.rendicontiTransactions],
        [formatNumber(preview.transfer_count), it.import.rendicontiTransfers],
        [formatNumber(preview.new_count), it.import.rendicontiNew],
        [formatNumber(preview.duplicate_count), it.import.rendicontiDuplicates],
      ]
    : [];

  return (
    <Card className="col-span-12" title={it.import.rendicontiTitle} hint={it.import.rendicontiSubtitle}>
      <div className="grid gap-4 lg:grid-cols-[0.9fr_1.1fr]">
        <div className="rounded-[9px] border border-dashed border-line-strong bg-base/50 p-4">
          <p className="max-w-[58ch] text-[12px] text-muted">{it.import.rendicontiHint}</p>
          <input
            ref={inputRef}
            type="file"
            accept=".xlsx,.xls,.ods,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet,application/vnd.ms-excel"
            className="sr-only"
            aria-label={it.import.rendicontiChoose}
            onChange={(event) => {
              const selected = event.target.files?.[0];
              if (selected) void choose(selected);
            }}
          />
          <div className="mt-3 flex flex-wrap items-center gap-2">
            <button
              type="button"
              className="btn btn-primary h-9 text-[12px]"
              onClick={() => inputRef.current?.click()}
              disabled={busy}
            >
              <Icon name="upload" size={15} />
              {it.import.rendicontiChoose}
            </button>
            {busy && <span className="text-[11px] text-muted">{it.import.rendicontiReading}</span>}
            {request && (
              <span className="min-w-0 truncate text-[11px] text-muted">{request.file_name}</span>
            )}
          </div>
          {preview?.period_start && preview.period_end && (
            <p className="mt-3 text-[11px] text-muted">
              {it.import.rendicontiPeriod}: {preview.period_start} – {preview.period_end}
            </p>
          )}
        </div>

        {preview && (
          <div className="rounded-[9px] border border-line bg-base/40 p-4">
            <dl className="grid grid-cols-2 gap-x-4 gap-y-3 sm:grid-cols-3">
              {stats.map(([value, label]) => (
                <div key={label}>
                  <dt className="label">{label}</dt>
                  <dd className="tnum mt-0.5 text-[18px] font-semibold">{value}</dd>
                </div>
              ))}
            </dl>
            <div
              className="mt-4 overflow-auto rounded-[7px] border border-line"
              role="region"
              aria-label={tr("Righe importate dai rendiconti")}
              tabIndex={0}
            >
              <table className="grid min-w-[430px]">
                <thead>
                  <tr>
                    <th scope="col">{it.import.rendicontiAccount}</th>
                    <th scope="col">{it.import.rendicontiMapped}</th>
                    <th scope="col" className="text-right">
                      {it.import.rendicontiRows}
                    </th>
                    <th scope="col" className="text-right">
                      {it.import.rendicontiNew}
                    </th>
                    <th scope="col" className="text-right">
                      {it.import.rendicontiNet}
                    </th>
                  </tr>
                </thead>
                <tbody>
                  {preview.accounts.map((account) => (
                    <tr key={account.source}>
                      <td className="text-[12px]">
                        {account.source}
                        {account.created && (
                          <span className="ml-1.5 rounded bg-brand-soft px-1 py-0.5 text-[10px] text-brand-strong">
                            {it.import.rendicontiCreated}
                          </span>
                        )}
                      </td>
                      <td className="text-[12px] text-ink-2">{account.account_name}</td>
                      <td className="tnum text-right text-[12px]">{formatNumber(account.rows)}</td>
                      <td className="tnum text-right text-[12px]">{formatNumber(account.new_count)}</td>
                      <td className="text-right">
                        <Money value={account.net} privacy={privacy} tone="signed" className="text-[12px]" />
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
            {preview.warnings.length > 0 && (
              <div className="mt-3 rounded-[7px] border border-line bg-base/60 p-3">
                <div className="label">{it.import.rendicontiWarnings}</div>
                <ul className="mt-1 space-y-1 text-[11px] text-muted">
                  {preview.warnings.slice(0, 8).map((warning) => (
                    <li key={warning}>{warning}</li>
                  ))}
                </ul>
              </div>
            )}
            <div className="mt-4 flex flex-wrap gap-2">
              <button
                type="button"
                className="btn btn-primary h-9 text-[12px]"
                onClick={() => void commit()}
                disabled={busy || preview.new_count === 0}
              >
                {preview.new_count > 0
                  ? it.import.rendicontiCommit.replace("{n}", formatNumber(preview.new_count))
                  : it.import.rendicontiCommitZero}
              </button>
              <button type="button" className="btn h-9 text-[12px]" onClick={reset} disabled={busy}>
                {it.import.dismiss}
              </button>
            </div>
          </div>
        )}
      </div>

      {result && (
        <div className="mt-4 flex flex-wrap items-center gap-4 rounded-[9px] border border-pos/40 bg-pos-soft px-4 py-3">
          <Icon name="check" size={18} />
          <div className="min-w-0 flex-1">
            <div className="text-[13px] font-560">{it.import.rendicontiDone}</div>
            <p className="mt-0.5 text-[12px] text-ink-2">
              {it.import.rendicontiDoneText}{" "}
              {formatNumber(result.imported)} {it.import.rendicontiNew}
            </p>
          </div>
          <button
            type="button"
            className="btn btn-primary h-9 text-[12px]"
            onClick={() => onOpenLedger("")}
          >
            {it.import.openLedger}
            <Icon name="arrowRight" size={14} />
          </button>
          <button type="button" className="btn h-9 text-[12px]" onClick={reset}>
            {it.import.again}
          </button>
        </div>
      )}

      {error && (
        <div
          role="alert"
          className="mt-4 flex items-start gap-2.5 rounded-[9px] border border-neg/40 bg-neg-soft px-4 py-3"
        >
          <Icon name="alert" size={17} />
          <div className="min-w-0 flex-1">
            <div className="text-[13px] font-560 text-neg">{it.import.errorTitle}</div>
            <p className="mt-0.5 break-words text-[12px] text-ink-2">{error}</p>
            <p className="mt-1 text-[11px] text-muted">{it.import.errorHint}</p>
          </div>
          <button
            type="button"
            className="btn btn-ghost h-7 px-2"
            onClick={() => setError(null)}
            aria-label={it.import.dismiss}
          >
            <Icon name="close" size={14} />
          </button>
        </div>
      )}
    </Card>
  );
}
