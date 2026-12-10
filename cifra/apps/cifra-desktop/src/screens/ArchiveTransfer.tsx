import { useEffect, useState } from "react";
import type { ScreenProps } from "../App";
import type {
  TransferDto,
  TransferExportRequest,
  TransferImportDto,
  TransferPreviewDto,
} from "../bindings.specta";
import { Registro } from "../components/EditorialTemplates";
import { Icon } from "../components/Icons";
import {
  runTransfer,
  runTransferExport,
  runTransferImport,
  runTransferPreview,
} from "../lib/backend";
import { formatDate, formatNumber } from "../lib/format";
import { tr } from "../lib/i18n";
import { ATTEPRIMA_PIENA, ATTEPRIMA_VUOTA, TRASFERIMENTO_PIENO, TRASFERIMENTO_VUOTO } from "./ArchiveTransferFixtures";

function todayIso(): string {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${now.getFullYear()}-${month}-${day}`;
}

/** Byte in forma leggibile: 640 B, 12,4 kB, 1,24 MB. */
function bytesText(bytes: number): string {
  if (bytes < 1024) return `${formatNumber(bytes, undefined, 0)} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1).replace(".", ",")} kB`;
  return `${(bytes / (1024 * 1024)).toFixed(2).replace(".", ",")} MB`;
}

function keyModeLabel(mode: string): string {
  return mode === "passphrase" ? tr("Passphrase") : tr("Chiave dell'archivio");
}

/** Base64 del file: `btoa` accetta una stringa binaria, quindi a blocchi. */
async function fileToBase64(file: File): Promise<string> {
  const bytes = new Uint8Array(await file.arrayBuffer());
  let binary = "";
  const chunk = 0x8000;
  for (let index = 0; index < bytes.length; index += chunk) {
    binary += String.fromCharCode(...bytes.subarray(index, index + chunk));
  }
  return btoa(binary);
}

function downloadFile(fileName: string, contentBase64: string): void {
  const binary = atob(contentBase64);
  const bytes = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index += 1) {
    bytes[index] = binary.charCodeAt(index);
  }
  const url = URL.createObjectURL(new Blob([bytes], { type: "application/octet-stream" }));
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = fileName;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

/**
 * Esporta e importa (ARC-3, template T2 `Registro`).
 *
 * Motore: `plan_transfer` in Rust (`docs/DOMAIN.md` §24) decide il piano —
 * nuovi, già presenti, conflitti di nome, riferimenti che restano fuori — e
 * l'API produce il pacchetto sigillato. La pagina mostra il piano prima di
 * applicare, non ricalcola nulla e non scrive mai dati in chiaro.
 */
export function ArchiveTransferView({
  data,
  preview = null,
  applied = null,
  busy = false,
  ready = true,
  error = null,
  formError = null,
  formBusy = false,
  asOf,
  onRetry,
  onExport,
  onPreview,
  onImport,
}: {
  data: TransferDto | null;
  preview?: TransferPreviewDto | null;
  applied?: TransferImportDto | null;
  busy?: boolean;
  ready?: boolean;
  error?: string | null;
  formError?: string | null;
  formBusy?: boolean;
  asOf: string;
  onRetry?: () => void;
  onExport?: (request: Omit<TransferExportRequest, "as_of">) => void;
  onPreview?: (contentBase64: string, passphrase: string, fileName: string) => void;
  onImport?: (contentBase64: string, passphrase: string) => void;
}) {
  const [fileName, setFileName] = useState("");
  const [keyMode, setKeyMode] = useState("archive");
  const [exportPass, setExportPass] = useState("");
  const [importPass, setImportPass] = useState("");
  const [pending, setPending] = useState<{ content: string; name: string } | null>(null);
  const [localError, setLocalError] = useState<string | null>(null);

  const archive = data?.archive ?? [];
  const totalArchive = archive.reduce((sum, row) => sum + row.count, 0);
  const exports = data?.exports ?? [];
  const maxBytes = data?.max_bytes ?? 64 * 1024 * 1024;

  const exportDisabled = formBusy || (keyMode === "passphrase" && exportPass.trim().length < 8);
  const importDisabled = formBusy || !pending || (preview?.new ?? 0) === 0;

  return (
    <div
      data-transfer-ready={ready ? "1" : "0"}
      data-transfer-busy={busy ? "1" : "0"}
      data-transfer-as-of={data?.as_of ?? asOf}
      data-transfer-archive-total={String(totalArchive)}
      data-transfer-exports={String(exports.length)}
      data-transfer-mode={keyMode}
      data-transfer-preview-new={String(preview?.new ?? 0)}
      data-transfer-preview-conflicts={String(preview?.conflicts ?? 0)}
      data-transfer-preview-empty={preview?.empty ? "1" : "0"}
      data-transfer-applied={String(applied?.total_applied ?? 0)}
    >
      <Registro
        embedded
        title={tr("Esporta e importa")}
        question={tr("Come porto i dati su un altro archivio?")}
        period={`${formatDate(data?.as_of ?? asOf)} · ${tr("{n} esportazioni", {
          n: formatNumber(exports.length, undefined, 0),
        })}`}
        filters={
          <div className="flex flex-wrap items-center gap-2 text-[12px] text-muted">
            <span className="tnum">
              {tr("Elementi in archivio")}: {formatNumber(totalArchive, undefined, 0)}
            </span>
            <span aria-hidden="true">·</span>
            <span>
              {tr("Pacchetto massimo")}: {bytesText(maxBytes)}
            </span>
            <span aria-hidden="true">·</span>
            <span>{tr("Nessun dato in chiaro sul disco")}</span>
          </div>
        }
        grid={
          <div className="grid gap-6">
            {error && (
              <p className="text-[12px] text-neg" role="alert" data-transfer-error={error}>
                {tr("Esportazione non disponibile: {message}", { message: error })}{" "}
                {onRetry && (
                  <button
                    type="button"
                    className="btn btn-ghost h-7 px-2 text-[11px]"
                    onClick={onRetry}
                    data-transfer-retry="1"
                  >
                    {tr("Riprova")}
                  </button>
                )}
              </p>
            )}
            {busy && !data && (
              <p className="py-8 text-center text-[13px] text-muted" data-transfer-loading="1">
                {tr("Lettura dell'archivio…")}
              </p>
            )}

            <section aria-label={tr("Contenuto esportabile")} className="grid gap-2">
              <h2 className="text-[14px] font-560">{tr("Cosa entra nel pacchetto")}</h2>
              <div className="overflow-auto" role="region" aria-label={tr("Contenuto esportabile")} tabIndex={0}>
                <table className="w-full border-collapse text-[12px]">
                  <caption className="sr-only">{tr("Contenuto esportabile")}</caption>
                  <thead>
                    <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
                      <th scope="col" className="py-2 pr-3 font-560">
                        {tr("Sezione")}
                      </th>
                      <th scope="col" className="py-2 pr-3 text-right font-560">
                        {tr("Elementi")}
                      </th>
                      <th scope="col" className="py-2 pl-3 font-560">
                        {tr("Chiave del pacchetto")}
                      </th>
                    </tr>
                  </thead>
                  <tbody>
                    {archive.map((row) => (
                      <tr key={row.key} data-transfer-section={row.key} data-transfer-section-count={row.count}>
                        <th scope="row" className="py-2 pr-3 text-left font-normal">
                          {tr(row.label)}
                        </th>
                        <td className="tnum py-2 pr-3 text-right">
                          {formatNumber(row.count, undefined, 0)}
                        </td>
                        <td className="py-2 pl-3 text-[11px] text-muted">{row.key}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </section>

            <ExportForm
              fileName={fileName}
              keyMode={keyMode}
              passphrase={exportPass}
              disabled={exportDisabled}
              busy={formBusy}
              onFileName={setFileName}
              onKeyMode={setKeyMode}
              onPassphrase={setExportPass}
              onSubmit={() => {
                setLocalError(null);
                onExport?.({
                  file_name: fileName,
                  key_mode: keyMode,
                  passphrase: exportPass,
                });
              }}
            />

            <section aria-label={tr("Importa un pacchetto")} className="grid gap-2 border-t border-line pt-4">
              <h2 className="text-[14px] font-560">{tr("Importa un pacchetto")}</h2>
              <p className="text-[12px] leading-relaxed text-muted">
                {tr(
                  "Scegli il file, guarda l'anteprima e applica solo quando i numeri tornano. Un nome già usato non viene fuso: resta quello in archivio.",
                )}
              </p>
              <div className="grid gap-2 sm:grid-cols-2">
                <label>
                  <span className="label">{tr("File del pacchetto")}</span>
                  <input
                    type="file"
                    accept=".cifraexp,.json"
                    className="field mt-1 h-8 w-full text-[12px]"
                    aria-label={tr("File del pacchetto da importare")}
                    data-transfer-file
                    onChange={(event) => {
                      const file = event.target.files?.[0] ?? null;
                      setLocalError(null);
                      if (!file) {
                        setPending(null);
                        return;
                      }
                      if (file.size > maxBytes) {
                        setLocalError(
                          tr("Il file supera il limite di {size}.", { size: bytesText(maxBytes) }),
                        );
                        setPending(null);
                        return;
                      }
                      void fileToBase64(file)
                        .then((content) => setPending({ content, name: file.name }))
                        .catch((cause: unknown) =>
                          setLocalError(
                            cause instanceof Error ? cause.message : tr("Operazione non riuscita."),
                          ),
                        );
                    }}
                  />
                </label>
                <label>
                  <span className="label">{tr("Passphrase")}</span>
                  <input
                    type="password"
                    className="field mt-1 h-8 w-full text-[12px]"
                    value={importPass}
                    onChange={(event) => setImportPass(event.target.value)}
                    placeholder={tr("Serve se il pacchetto è stato sigillato con passphrase")}
                    aria-label={tr("Passphrase del pacchetto")}
                    data-transfer-import-pass
                  />
                </label>
              </div>
              <div className="flex flex-wrap items-center gap-2">
                <button
                  type="button"
                  className="btn btn-ghost h-7 text-[11px]"
                  disabled={formBusy || !pending}
                  data-transfer-preview-button
                  onClick={() => {
                    setLocalError(null);
                    if (!pending) return;
                    onPreview?.(pending.content, importPass, pending.name);
                  }}
                >
                  {tr("Leggi l'anteprima")}
                </button>
                <button
                  type="button"
                  className="btn h-7 text-[11px]"
                  disabled={importDisabled}
                  data-transfer-apply
                  onClick={() => {
                    setLocalError(null);
                    if (!pending) return;
                    onImport?.(pending.content, importPass);
                  }}
                >
                  {tr("Applica importazione")}
                </button>
                {pending && (
                  <span className="text-[11px] text-muted" data-transfer-pending={pending.name}>
                    {tr("File scelto")}: {pending.name}
                  </span>
                )}
              </div>
              {(localError ?? formError) && (
                <p role="alert" className="text-[11px] text-neg" data-transfer-form-error>
                  {tr("Operazione non riuscita: {message}", { message: localError ?? formError ?? "" })}
                </p>
              )}

              {preview && (
                <div className="grid gap-2" data-transfer-preview-card="1">
                  <p className="text-[12px] text-ink-2" data-transfer-preview-summary>
                    {tr("Pacchetto del {date} · impronta {hash}", {
                      date: preview.created_at,
                      hash: `${preview.sha256.slice(0, 12)}…`,
                    })}
                  </p>
                  <div className="overflow-auto" role="region" aria-label={tr("Anteprima dell'importazione")} tabIndex={0}>
                    <table className="w-full border-collapse text-[12px]">
                      <caption className="sr-only">{tr("Anteprima dell'importazione")}</caption>
                      <thead>
                        <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
                          <th scope="col" className="py-2 pr-3 font-560">
                            {tr("Sezione")}
                          </th>
                          <th scope="col" className="py-2 pr-3 text-right font-560">
                            {tr("Nel pacchetto")}
                          </th>
                          <th scope="col" className="py-2 pr-3 text-right font-560">
                            {tr("Nuovi")}
                          </th>
                          <th scope="col" className="py-2 pr-3 text-right font-560">
                            {tr("Già presenti")}
                          </th>
                          <th scope="col" className="py-2 pr-3 text-right font-560">
                            {tr("Nomi in conflitto")}
                          </th>
                          <th scope="col" className="py-2 pr-3 text-right font-560">
                            {tr("Fuori per riferimenti")}
                          </th>
                        </tr>
                      </thead>
                      <tbody>
                        {preview.sections.map((section) => (
                          <tr
                            key={section.key}
                            data-transfer-preview-row={section.key}
                            data-transfer-preview-new-row={section.new}
                            data-transfer-preview-orphan-row={section.orphan}
                          >
                            <th scope="row" className="py-2 pr-3 text-left font-normal">
                              {tr(section.label)}
                            </th>
                            <td className="tnum py-2 pr-3 text-right">
                              {formatNumber(section.total, undefined, 0)}
                            </td>
                            <td className="tnum py-2 pr-3 text-right">
                              {formatNumber(section.new, undefined, 0)}
                            </td>
                            <td className="tnum py-2 pr-3 text-right">
                              {formatNumber(section.existing, undefined, 0)}
                            </td>
                            <td
                              className={`tnum py-2 pr-3 text-right ${
                                section.by_name > 0 ? "text-warn" : ""
                              }`}
                            >
                              {formatNumber(section.by_name, undefined, 0)}
                            </td>
                            <td className="tnum py-2 pr-3 text-right">
                              {formatNumber(section.orphan, undefined, 0)}
                            </td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                  <p className="text-[12px] tabular-nums text-ink-2" data-transfer-preview-totals>
                    {tr("Nuovi")}: {formatNumber(preview.new, undefined, 0)} ·{" "}
                    {tr("già presenti")}: {formatNumber(preview.existing, undefined, 0)} ·{" "}
                    {tr("conflitti di nome")}: {formatNumber(preview.conflicts, undefined, 0)}
                  </p>
                  {preview.warnings.length > 0 && (
                    <ul className="list-disc pl-5 text-[12px] leading-relaxed text-muted">
                      {preview.warnings.map((warning) => (
                        <li key={warning} data-transfer-warning={warning}>
                          {warning}
                        </li>
                      ))}
                    </ul>
                  )}
                </div>
              )}

              {applied && (
                <p
                  className="flex items-start gap-2 text-[12px] leading-relaxed text-ink-2"
                  role="status"
                  data-transfer-result={applied.total_applied}
                >
                  <Icon name="check" size={14} />
                  <span>
                    {tr("Importati {n} elementi in un solo passo, annullabile con Annulla.", {
                      n: formatNumber(applied.total_applied, undefined, 0),
                    })}
                  </span>
                </p>
              )}
            </section>

            <section aria-label={tr("Esportazioni registrate")} className="grid gap-2 border-t border-line pt-4">
              <h2 className="text-[14px] font-560">{tr("Esportazioni registrate")}</h2>
              {exports.length === 0 ? (
                <p className="py-4 text-center text-[13px] text-muted" data-transfer-exports-empty="1">
                  {tr("Nessuna esportazione registrata in questo archivio.")}
                </p>
              ) : (
                <div className="overflow-auto" role="region" aria-label={tr("Esportazioni registrate")} tabIndex={0}>
                  <table className="w-full border-collapse text-[12px]">
                    <caption className="sr-only">{tr("Esportazioni registrate")}</caption>
                    <thead>
                      <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
                        <th scope="col" className="py-2 pr-3 font-560">
                          {tr("Data")}
                        </th>
                        <th scope="col" className="py-2 pr-3 font-560">
                          {tr("File")}
                        </th>
                        <th scope="col" className="py-2 pr-3 font-560">
                          {tr("Chiave")}
                        </th>
                        <th scope="col" className="py-2 pr-3 text-right font-560">
                          {tr("Dimensione")}
                        </th>
                        <th scope="col" className="py-2 pl-3 font-560">
                          {tr("Impronta SHA-256")}
                        </th>
                      </tr>
                    </thead>
                    <tbody>
                      {exports.map((job) => (
                        <tr key={job.id} data-transfer-export={job.id} data-transfer-export-mode={job.key_mode}>
                          <td className="tnum py-2 pr-3 whitespace-nowrap">{job.created_at}</td>
                          <th scope="row" className="py-2 pr-3 text-left font-normal">
                            {job.file_name}
                          </th>
                          <td className="py-2 pr-3 whitespace-nowrap">{keyModeLabel(job.key_mode)}</td>
                          <td className="tnum py-2 pr-3 text-right">{bytesText(job.size_bytes)}</td>
                          <td className="py-2 pl-3 font-mono text-[10px] text-muted">
                            {job.sha256.slice(0, 16)}…
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </section>

            <section aria-label={tr("Come si legge")} className="grid gap-2 border-t border-line pt-4">
              <h2 className="text-[14px] font-560">{tr("Come si legge")}</h2>
              <p className="text-[12px] leading-relaxed text-muted" data-transfer-rule="1">
                {data?.rule ?? ""}
              </p>
              {data && data.missing.length > 0 && (
                <>
                  <h3 className="text-[12px] font-560">{tr("Cosa il pacchetto non contiene")}</h3>
                  <ul className="list-disc pl-5 text-[12px] leading-relaxed text-muted">
                    {data.missing.map((line) => (
                      <li key={line} data-transfer-missing-line={line}>
                        {line}
                      </li>
                    ))}
                  </ul>
                </>
              )}
              <p className="flex items-start gap-2 text-[12px] leading-relaxed text-ink-2" data-transfer-banner="1">
                <Icon name="alert" size={14} />
                <span>
                  {tr(
                    "Il file scaricato è sigillato: il contenuto si legge solo con la chiave dell'archivio o con la passphrase scelta. Nessun dato in chiaro resta sul disco.",
                  )}
                </span>
              </p>
            </section>
          </div>
        }
        status={
          <div className="flex flex-wrap items-baseline gap-x-4 gap-y-1 text-[11px] text-muted">
            <span>
              {tr("Elementi")}: {formatNumber(totalArchive, undefined, 0)} · {tr("esportazioni")}:{" "}
              {formatNumber(exports.length, undefined, 0)}
            </span>
            <span className="tnum">
              {tr("Ultima esportazione")}: {exports[0]?.created_at ?? "—"} ·{" "}
              {exports[0] ? bytesText(exports[0].size_bytes) : "—"}
            </span>
            <span>{tr("L'importazione è solo aggiuntiva e si annulla in un passo.")}</span>
          </div>
        }
      />
    </div>
  );
}

function ExportForm({
  fileName,
  keyMode,
  passphrase,
  disabled,
  busy,
  onFileName,
  onKeyMode,
  onPassphrase,
  onSubmit,
}: {
  fileName: string;
  keyMode: string;
  passphrase: string;
  disabled: boolean;
  busy: boolean;
  onFileName: (value: string) => void;
  onKeyMode: (value: string) => void;
  onPassphrase: (value: string) => void;
  onSubmit: () => void;
}) {
  return (
    <form
      className="grid gap-2 border-t border-line pt-4"
      data-transfer-export-form="1"
      onSubmit={(event) => {
        event.preventDefault();
        onSubmit();
      }}
    >
      <h2 className="text-[14px] font-560">{tr("Esporta l'archivio")}</h2>
      <p className="text-[12px] leading-relaxed text-muted">
        {tr(
          "La chiave dell'archivio apre il file solo su questo archivio: per portarlo altrove scegli una passphrase.",
        )}
      </p>
      <div className="grid gap-2 sm:grid-cols-3">
        <label>
          <span className="label">{tr("Nome del file")}</span>
          <input
            className="field mt-1 h-8 w-full text-[12px]"
            value={fileName}
            onChange={(event) => onFileName(event.target.value)}
            placeholder={tr("esportazione")}
            aria-label={tr("Nome del file da esportare")}
            data-transfer-export-name
          />
        </label>
        <label>
          <span className="label">{tr("Chiave")}</span>
          <select
            className="field mt-1 h-8 w-full text-[12px]"
            value={keyMode}
            onChange={(event) => onKeyMode(event.target.value)}
            aria-label={tr("Modalità della chiave")}
            data-transfer-key-mode
          >
            <option value="archive">{tr("Chiave dell'archivio")}</option>
            <option value="passphrase">{tr("Passphrase")}</option>
          </select>
        </label>
        <label>
          <span className="label">{tr("Passphrase (facoltativa)")}</span>
          <input
            type="password"
            className="field mt-1 h-8 w-full text-[12px]"
            value={passphrase}
            onChange={(event) => onPassphrase(event.target.value)}
            placeholder={tr("Almeno 8 caratteri")}
            aria-label={tr("Passphrase per sigillare il pacchetto")}
            data-transfer-export-pass
          />
        </label>
      </div>
      <button type="submit" className="btn h-7 w-fit text-[11px]" disabled={disabled} data-transfer-export>
        {busy ? tr("Preparazione…") : tr("Esporta e scarica")}
      </button>
    </form>
  );
}

/** Pagina live: i dati arrivano dal motore via API o comando Tauri. */
export function ArchiveTransfer({ privacy }: ScreenProps) {
  const asOf = todayIso();
  const [data, setData] = useState<TransferDto | null>(null);
  const [preview, setPreview] = useState<TransferPreviewDto | null>(null);
  const [applied, setApplied] = useState<TransferImportDto | null>(null);
  const [busy, setBusy] = useState(true);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [formError, setFormError] = useState<string | null>(null);
  const [formBusy, setFormBusy] = useState(false);
  const [attempt, setAttempt] = useState(0);
  void privacy;

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    runTransfer({ as_of: asOf })
      .then((report) => {
        if (cancelled) return;
        setData(report);
        setError(null);
        setReady(true);
      })
      .catch((cause: unknown) => {
        if (cancelled) return;
        setError(cause instanceof Error ? cause.message : tr("Operazione non riuscita."));
        setReady(false);
      })
      .finally(() => {
        if (!cancelled) setBusy(false);
      });
    return () => {
      cancelled = true;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [attempt]);

  return (
    <ArchiveTransferView
      data={data}
      preview={preview}
      applied={applied}
      busy={busy}
      ready={ready}
      error={error}
      formError={formError}
      formBusy={formBusy}
      asOf={asOf}
      onRetry={() => setAttempt((value) => value + 1)}
      onExport={(request) => {
        setFormError(null);
        setFormBusy(true);
        setApplied(null);
        void runTransferExport({ ...request, as_of: asOf })
          .then((file) => {
            downloadFile(file.file_name, file.content_base64);
            return runTransfer({ as_of: asOf });
          })
          .then((next) => {
            setData(next);
            setError(null);
          })
          .catch((cause: unknown) =>
            setFormError(cause instanceof Error ? cause.message : tr("Operazione non riuscita.")),
          )
          .finally(() => setFormBusy(false));
      }}
      onPreview={(content, passphrase) => {
        setFormError(null);
        setFormBusy(true);
        setApplied(null);
        void runTransferPreview({ as_of: asOf, content_base64: content, passphrase })
          .then((report) => setPreview(report))
          .catch((cause: unknown) => {
            setPreview(null);
            setFormError(cause instanceof Error ? cause.message : tr("Operazione non riuscita."));
          })
          .finally(() => setFormBusy(false));
      }}
      onImport={(content, passphrase) => {
        setFormError(null);
        setFormBusy(true);
        void runTransferImport({ as_of: asOf, content_base64: content, passphrase })
          .then((report) => {
            setApplied(report);
            setPreview(report.plan);
            return runTransfer({ as_of: asOf }).then((next) => {
              setData(next);
              setError(null);
            });
          })
          .catch((cause: unknown) =>
            setFormError(cause instanceof Error ? cause.message : tr("Operazione non riuscita.")),
          )
          .finally(() => setFormBusy(false));
      }}
    />
  );
}

/** Anteprima su fixture (storie Ladle, test SSR, matrice visiva). */
export function ArchiveTransferPreview({
  data,
  preview = null,
  applied = null,
  privacy = false,
}: {
  data: TransferDto;
  preview?: TransferPreviewDto | null;
  applied?: TransferImportDto | null;
  privacy?: boolean;
}) {
  void privacy;
  return (
    <ArchiveTransferView
      data={data}
      preview={preview}
      applied={applied}
      ready
      asOf={data.as_of}
    />
  );
}

export { ATTEPRIMA_PIENA, ATTEPRIMA_VUOTA, TRASFERIMENTO_PIENO, TRASFERIMENTO_VUOTO };
