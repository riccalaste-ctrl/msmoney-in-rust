import { useEffect, useMemo, useState } from "react";
import type { ScreenProps } from "../App";
import type { VaultDocDto, VaultDto, VaultSaveRequest } from "../bindings.specta";
import { Registro } from "../components/EditorialTemplates";
import { Icon } from "../components/Icons";
import { runVault, runVaultDelete, runVaultDownload, runVaultSave } from "../lib/backend";
import { formatDate, formatNumber } from "../lib/format";
import { tr } from "../lib/i18n";
import { VAULT_PIENA, VAULT_VUOTA } from "./DocumentVaultFixtures";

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

function statusLabel(status: string): string {
  if (status === "expired") return tr("Scaduto");
  if (status === "expiring") return tr("In scadenza");
  if (status === "undated") return tr("Senza data");
  return tr("Corrente");
}

function statusTone(status: string): string {
  if (status === "expired") return "text-neg";
  if (status === "expiring") return "text-warn";
  if (status === "undated") return "text-muted";
  return "text-pos";
}

function daysText(row: VaultDocDto): string {
  if (row.days_to_expiry === null) return "—";
  if (row.days_to_expiry < 0) {
    return tr("{n} gg fa", { n: Math.abs(row.days_to_expiry) });
  }
  if (row.days_to_expiry === 0) return tr("oggi");
  return tr("fra {n} gg", { n: row.days_to_expiry });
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

function downloadFile(fileName: string, contentBase64: string, mime: string): void {
  const binary = atob(contentBase64);
  const bytes = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index += 1) {
    bytes[index] = binary.charCodeAt(index);
  }
  const url = URL.createObjectURL(new Blob([bytes], { type: mime || "application/octet-stream" }));
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = fileName;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

/** Tipi del selettore, tradotti al render (mai congelati al caricamento). */
function kindOptions() {
  return [
    { key: "contract", label: tr("Contratto") },
    { key: "policy", label: tr("Polizza") },
    { key: "deed", label: tr("Rogito") },
    { key: "certificate", label: tr("Certificato") },
    { key: "tax", label: tr("Documento fiscale") },
    { key: "other", label: tr("Altro") },
  ];
}

/**
 * Cassaforte documenti (ARC-2, template T2 `Registro`).
 *
 * Motore: `vault_report` in Rust (`docs/DOMAIN.md` §23) per stati, ordine,
 * totali e dati mancanti; lo store sigilla ogni allegato con la DEK e calcola
 * impronta e dimensione sui byte reali. Nessun calcolo in TypeScript: la
 * pagina formatta, filtra e presenta. Un documento senza file non esiste; il
 * contenuto non viene mai mostrato, solo scaricato su richiesta.
 */
export function DocumentVaultView({
  data,
  busy = false,
  ready = true,
  error = null,
  formError = null,
  formBusy = false,
  asOf,
  onRetry,
  onSave,
  onDelete,
  onDownload,
}: {
  data: VaultDto | null;
  busy?: boolean;
  ready?: boolean;
  error?: string | null;
  formError?: string | null;
  formBusy?: boolean;
  asOf: string;
  onRetry?: () => void;
  onSave?: (request: Omit<VaultSaveRequest, "as_of">) => void;
  onDelete?: (id: string) => void;
  onDownload?: (id: string) => void;
}) {
  const [query, setQuery] = useState("");
  const [kind, setKind] = useState("all");
  const [expiredOnly, setExpiredOnly] = useState(false);
  const [expiringOnly, setExpiringOnly] = useState(false);
  const [unlinkedOnly, setUnlinkedOnly] = useState(false);

  const docs = data?.docs ?? [];
  const rows = useMemo(() => {
    const needle = query.trim().toLowerCase();
    return docs.filter((row) => {
      if (kind !== "all" && row.kind !== kind) return false;
      if (expiredOnly && row.status !== "expired") return false;
      if (expiringOnly && row.status !== "expiring") return false;
      if (unlinkedOnly && row.link_kind !== "none" && !row.link_missing) return false;
      if (needle === "") return true;
      return (
        row.title.toLowerCase().includes(needle) ||
        row.file_name.toLowerCase().includes(needle) ||
        (row.link_label ?? row.link_ref).toLowerCase().includes(needle)
      );
    });
  }, [docs, query, kind, expiredOnly, expiringOnly, unlinkedOnly]);

  const filtersActive =
    query.trim() !== "" || kind !== "all" || expiredOnly || expiringOnly || unlinkedOnly;
  const clearFilters = () => {
    setQuery("");
    setKind("all");
    setExpiredOnly(false);
    setExpiringOnly(false);
    setUnlinkedOnly(false);
  };

  const totals = data?.totals;
  const upcoming = docs.filter((row) => row.status === "expired" || row.status === "expiring");
  const maxBytes = data?.max_bytes ?? 5 * 1024 * 1024;
  const freeBytes = Math.max(0, maxBytes - (totals?.total_bytes ?? 0));

  return (
    <div
      data-vault-ready={ready ? "1" : "0"}
      data-vault-busy={busy ? "1" : "0"}
      data-vault-as-of={data?.as_of ?? asOf}
      data-vault-count={String(totals?.count ?? 0)}
      data-vault-expired={String(totals?.expired ?? 0)}
      data-vault-expiring={String(totals?.expiring ?? 0)}
      data-vault-unlinked={String(totals?.unlinked ?? 0)}
      data-vault-bytes={String(totals?.total_bytes ?? 0)}
      data-vault-empty={data?.empty ? "1" : "0"}
    >
      <Registro
        embedded
        title={tr("Cassaforte documenti")}
        question={tr("Dove sono contratti, polizze, rogiti?")}
        period={`${formatDate(data?.as_of ?? asOf)} · ${tr("{n} documenti", {
          n: formatNumber(totals?.count ?? 0, undefined, 0),
        })}`}
        filters={
          <div className="flex flex-wrap items-center gap-2">
            <input
              className="field h-8 min-w-[180px] flex-1 text-[12px]"
              placeholder={tr("Cerca titolo, file o collegamento")}
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              aria-label={tr("Cerca nella cassaforte")}
              data-vault-filter-query={query}
            />
            <label className="flex items-center gap-1.5 text-[12px] text-muted">
              <span className="sr-only">{tr("Tipo")}</span>
              <select
                className="field h-8 text-[12px]"
                value={kind}
                onChange={(event) => setKind(event.target.value)}
                aria-label={tr("Tipo di documento")}
                data-vault-filter-kind={kind}
              >
                <option value="all">{tr("Tutti i tipi")}</option>
                {kindOptions().map((option) => (
                  <option key={option.key} value={option.key}>
                    {option.label}
                  </option>
                ))}
              </select>
            </label>
            <label className="flex items-center gap-1.5 text-[12px] text-muted">
              <input
                type="checkbox"
                checked={expiredOnly}
                onChange={(event) => setExpiredOnly(event.target.checked)}
                data-vault-filter-expired={expiredOnly ? "1" : "0"}
              />
              {tr("Solo scaduti")}
            </label>
            <label className="flex items-center gap-1.5 text-[12px] text-muted">
              <input
                type="checkbox"
                checked={expiringOnly}
                onChange={(event) => setExpiringOnly(event.target.checked)}
                data-vault-filter-expiring={expiringOnly ? "1" : "0"}
              />
              {tr("Solo in scadenza")}
            </label>
            <label className="flex items-center gap-1.5 text-[12px] text-muted">
              <input
                type="checkbox"
                checked={unlinkedOnly}
                onChange={(event) => setUnlinkedOnly(event.target.checked)}
                data-vault-filter-unlinked={unlinkedOnly ? "1" : "0"}
              />
              {tr("Senza collegamento")}
            </label>
            {filtersActive && (
              <button type="button" className="btn btn-ghost h-8 text-[12px]" onClick={clearFilters}>
                {tr("Azzera filtri")}
              </button>
            )}
          </div>
        }
        grid={
          <div className="grid gap-6">
            {error && (
              <p className="text-[12px] text-neg" role="alert" data-vault-error={error}>
                {tr("Cassaforte non disponibile: {message}", { message: error })}{" "}
                {onRetry && (
                  <button
                    type="button"
                    className="btn btn-ghost h-7 px-2 text-[11px]"
                    onClick={onRetry}
                    data-vault-retry="1"
                  >
                    {tr("Riprova")}
                  </button>
                )}
              </p>
            )}
            {busy && !data && (
              <p className="py-8 text-center text-[13px] text-muted" data-vault-loading="1">
                {tr("Caricamento della cassaforte…")}
              </p>
            )}

            <section aria-label={tr("Totali della cassaforte")} className="grid gap-3">
              <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-5">
                <div>
                  <span className="label">{tr("Documenti")}</span>
                  <span className="tnum mt-1 block font-serif text-[24px] leading-none">
                    {formatNumber(totals?.count ?? 0, undefined, 0)}
                  </span>
                </div>
                <div>
                  <span className="label">{tr("Scaduti")}</span>
                  <span
                    className={`tnum mt-1 block font-serif text-[24px] leading-none ${
                      (totals?.expired ?? 0) > 0 ? "text-neg" : ""
                    }`}
                    data-vault-stat-expired={String(totals?.expired ?? 0)}
                  >
                    {formatNumber(totals?.expired ?? 0, undefined, 0)}
                  </span>
                </div>
                <div>
                  <span className="label">{tr("In scadenza (60 giorni)")}</span>
                  <span
                    className={`tnum mt-1 block font-serif text-[24px] leading-none ${
                      (totals?.expiring ?? 0) > 0 ? "text-warn" : ""
                    }`}
                    data-vault-stat-expiring={String(totals?.expiring ?? 0)}
                  >
                    {formatNumber(totals?.expiring ?? 0, undefined, 0)}
                  </span>
                </div>
                <div>
                  <span className="label">{tr("Senza collegamento")}</span>
                  <span
                    className="tnum mt-1 block font-serif text-[24px] leading-none"
                    data-vault-stat-unlinked={String(totals?.unlinked ?? 0)}
                  >
                    {formatNumber(totals?.unlinked ?? 0, undefined, 0)}
                  </span>
                </div>
                <div>
                  <span className="label">{tr("Spazio usato")}</span>
                  <span
                    className="tnum mt-1 block font-serif text-[24px] leading-none"
                    data-vault-stat-bytes={String(totals?.total_bytes ?? 0)}
                  >
                    {bytesText(totals?.total_bytes ?? 0)}
                  </span>
                  <span className="block text-[11px] text-muted">
                    {tr("limite {size} per file", { size: bytesText(maxBytes) })}
                  </span>
                </div>
              </div>
            </section>

            <section aria-label={tr("Documenti in cassaforte")} className="grid gap-2">
              <h2 className="text-[14px] font-560">{tr("Documenti in cassaforte")}</h2>
              {docs.length === 0 ? (
                <p className="py-6 text-center text-[13px] text-muted" data-vault-empty-note="1">
                  {tr("La cassaforte è vuota: allega un contratto, una polizza o un rogito.")}
                </p>
              ) : rows.length === 0 ? (
                <p className="py-6 text-center text-[13px] text-muted" data-vault-empty-note="1">
                  {tr("Nessun documento corrisponde ai filtri.")}
                </p>
              ) : (
                <div className="scroll-contained overflow-x-clip">
                  <div
                    className="min-w-0 overflow-x-auto"
                    role="region"
                    aria-label={tr("Documenti in cassaforte")}
                    tabIndex={0}
                  >
                    <table className="w-full border-collapse text-[12px]">
                      <caption className="sr-only">{tr("Documenti in cassaforte")}</caption>
                      <thead>
                        <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
                          <th scope="col" className="py-2 pr-3 font-560">
                            {tr("Documento")}
                          </th>
                          <th scope="col" className="py-2 pr-3 font-560">
                            {tr("Tipo")}
                          </th>
                          <th scope="col" className="py-2 pr-3 font-560">
                            {tr("Collegamento")}
                          </th>
                          <th scope="col" className="py-2 pr-3 font-560">
                            {tr("Data")}
                          </th>
                          <th scope="col" className="py-2 pr-3 font-560">
                            {tr("Scadenza")}
                          </th>
                          <th scope="col" className="py-2 pr-3 font-560">
                            {tr("Giorni")}
                          </th>
                          <th scope="col" className="py-2 pr-3 font-560">
                            {tr("Stato")}
                          </th>
                          <th scope="col" className="py-2 pr-3 text-right font-560">
                            {tr("Dimensione")}
                          </th>
                          <th scope="col" className="py-2 text-right font-560">
                            {tr("Azioni")}
                          </th>
                        </tr>
                      </thead>
                      <tbody>
                        {rows.map((row) => (
                          <tr
                            key={row.id}
                            data-vault-row={row.id}
                            data-vault-row-title={row.title}
                            data-vault-row-kind={row.kind}
                            data-vault-row-status={row.status}
                            data-vault-row-days={String(row.days_to_expiry ?? "")}
                            data-vault-row-link={row.link_kind}
                            data-vault-row-link-missing={row.link_missing ? "1" : "0"}
                            data-vault-row-bytes={String(row.size_bytes)}
                            data-vault-row-sha={row.sha256}
                          >
                            <th scope="row" className="py-2.5 pr-3 text-left font-normal">
                              <span className="font-560">{row.title}</span>
                              <span className="block text-[11px] text-muted">
                                {row.file_name}
                                {row.note ? ` · ${row.note}` : ""}
                              </span>
                            </th>
                            <td className="py-2.5 pr-3">{tr(row.kind_label)}</td>
                            <td className="py-2.5 pr-3">
                              {row.link_label ?? (
                                <span className={row.link_missing ? "text-warn" : "text-muted"}>
                                  {row.link_missing
                                    ? tr("Collegamento non trovato")
                                    : tr("Nessun collegamento")}
                                </span>
                              )}
                            </td>
                            <td className="py-2.5 pr-3 tabular-nums">
                              {row.issued_on ? formatDate(row.issued_on) : "—"}
                            </td>
                            <td className="py-2.5 pr-3 tabular-nums">
                              {row.expires_on ? formatDate(row.expires_on) : "—"}
                            </td>
                            <td className="py-2.5 pr-3 tabular-nums">{daysText(row)}</td>
                            <td className={`whitespace-nowrap py-2.5 pr-3 ${statusTone(row.status)}`}>
                              {statusLabel(row.status)}
                            </td>
                            <td className="py-2.5 pr-3 text-right tabular-nums">
                              {bytesText(row.size_bytes)}
                            </td>
                            <td className="py-2.5 text-right whitespace-nowrap">
                              {onDownload && (
                                <button
                                  type="button"
                                  className="btn btn-ghost h-7 px-2 text-[11px]"
                                  onClick={() => onDownload(row.id)}
                                  aria-label={tr("Scarica {name}", { name: row.title })}
                                  data-vault-download={row.id}
                                >
                                  {tr("Scarica")}
                                </button>
                              )}
                              {onDelete && (
                                <button
                                  type="button"
                                  className="btn btn-ghost h-7 px-2 text-[11px]"
                                  onClick={() => onDelete(row.id)}
                                  aria-label={tr("Rimuovi {name}", { name: row.title })}
                                  data-vault-remove={row.id}
                                >
                                  {tr("Rimuovi")}
                                </button>
                              )}
                            </td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                </div>
              )}
            </section>

            <section aria-label={tr("Scadenze dei documenti")} className="grid gap-2">
              <h2 className="text-[14px] font-560">{tr("Scadenze da tenere d'occhio")}</h2>
              {upcoming.length === 0 ? (
                <p className="text-[12px] text-muted" data-vault-upcoming-empty="1">
                  {tr("Nessun documento scaduto o in scadenza nei prossimi 60 giorni.")}
                </p>
              ) : (
                <ul className="grid gap-1 text-[12px]">
                  {upcoming.map((row) => (
                    <li
                      key={`upcoming-${row.id}`}
                      data-vault-upcoming={row.id}
                      data-vault-upcoming-status={row.status}
                    >
                      <span className={statusTone(row.status)}>{statusLabel(row.status)}</span> —{" "}
                      {row.title}
                      {row.expires_on ? ` · ${formatDate(row.expires_on)} (${daysText(row)})` : ""}
                    </li>
                  ))}
                </ul>
              )}
            </section>

            <section aria-label={tr("Documenti per tipo")} className="grid gap-2">
              <h2 className="text-[14px] font-560">{tr("Documenti per tipo")}</h2>
              <div className="overflow-auto" role="region" aria-label={tr("Documenti per tipo")} tabIndex={0}>
                <table className="grid" aria-label={tr("Documenti per tipo")}>
                  <caption className="sr-only">{tr("Documenti per tipo")}</caption>
                  <thead>
                    <tr>
                      <th className="text-left">{tr("Tipo")}</th>
                      <th className="text-right">{tr("Documenti")}</th>
                      <th className="text-right">{tr("Spazio usato")}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {(data?.by_kind ?? []).map((total) => (
                      <tr key={total.kind} data-vault-kind={total.kind} data-vault-kind-count={total.count}>
                        <th scope="row" className="text-left font-normal">
                          {tr(total.label)}
                        </th>
                        <td className="tnum text-right text-[12px]">
                          {formatNumber(total.count, undefined, 0)}
                        </td>
                        <td className="tnum text-right text-[12px]">{bytesText(total.size_bytes)}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </section>

            <section aria-label={tr("Come si legge")} className="grid gap-2 border-t border-line pt-4">
              <h2 className="text-[14px] font-560">{tr("Come si legge")}</h2>
              <p className="text-[12px] leading-relaxed text-muted" data-vault-rule="1">
                {data?.rule ?? ""}
              </p>
              {data && data.missing.length > 0 && (
                <ul className="list-disc pl-5 text-[12px] leading-relaxed text-muted">
                  {data.missing.map((line) => (
                    <li key={line} data-vault-missing-line={line}>
                      {line}
                    </li>
                  ))}
                </ul>
              )}
              <p
                className="flex items-start gap-2 text-[12px] leading-relaxed text-ink-2"
                data-vault-banner="1"
              >
                <Icon name="alert" size={14} />
                <span>
                  {tr(
                    "I file restano cifrati nell'archivio: nessuna copia in chiaro sul disco. La cassaforte non sostituisce l'originale firmato né una conservazione a norma.",
                  )}
                </span>
              </p>
            </section>

            {onSave && (
              <UploadForm
                data={data}
                busy={formBusy}
                error={formError}
                onSave={onSave}
                maxBytes={maxBytes}
              />
            )}
          </div>
        }
        status={
          <div className="flex flex-wrap items-baseline gap-x-4 gap-y-1 text-[11px] text-muted">
            <span>
              {tr("Documenti")}: {formatNumber(totals?.count ?? 0, undefined, 0)} ·{" "}
              {tr("in scadenza")}: {formatNumber(totals?.expiring ?? 0, undefined, 0)} ·{" "}
              {tr("scaduti")}: {formatNumber(totals?.expired ?? 0, undefined, 0)}
            </span>
            <span className="tnum">
              {tr("Spazio usato")}: {bytesText(totals?.total_bytes ?? 0)} ·{" "}
              {tr("libero")}: {bytesText(freeBytes)}
            </span>
            <span>{tr("Il contenuto non si apre nella pagina: si scarica su richiesta.")}</span>
          </div>
        }
      />
    </div>
  );
}

function UploadForm({
  data,
  busy,
  error,
  maxBytes,
  onSave,
}: {
  data: VaultDto | null;
  busy: boolean;
  error: string | null;
  maxBytes: number;
  onSave: (request: Omit<VaultSaveRequest, "as_of">) => void;
}) {
  const [title, setTitle] = useState("");
  const [kind, setKind] = useState("contract");
  const [linkKind, setLinkKind] = useState("none");
  const [linkRef, setLinkRef] = useState("");
  const [issued, setIssued] = useState("");
  const [expires, setExpires] = useState("");
  const [note, setNote] = useState("");
  const [file, setFile] = useState<File | null>(null);
  const [localError, setLocalError] = useState<string | null>(null);

  const links = (data?.links ?? []).filter((link) => link.kind === linkKind);

  return (
    <form
      className="grid gap-2 border-t border-line pt-4"
      data-vault-form="1"
      onSubmit={(event) => {
        event.preventDefault();
        setLocalError(null);
        if (!file) {
          setLocalError(tr("Scegli un file da allegare."));
          return;
        }
        if (file.size > maxBytes) {
          setLocalError(tr("Il file supera il limite di {size}.", { size: bytesText(maxBytes) }));
          return;
        }
        void fileToBase64(file)
          .then((content) =>
            onSave({
              id: null,
              title: title.trim() === "" ? file.name : title,
              kind,
              link_kind: linkKind,
              link_ref: linkKind === "none" ? "" : linkRef,
              issued_on: issued,
              expires_on: expires,
              note,
              file_name: file.name,
              mime: file.type || "application/octet-stream",
              content_base64: content,
            }),
          )
          .then(() => {
            setTitle("");
            setNote("");
            setIssued("");
            setExpires("");
            setFile(null);
          })
          .catch((cause: unknown) =>
            setLocalError(cause instanceof Error ? cause.message : tr("Operazione non riuscita.")),
          );
      }}
    >
      <h2 className="text-[14px] font-560">{tr("Aggiungi un documento")}</h2>
      <div className="grid gap-2 sm:grid-cols-2">
        <label>
          <span className="label">{tr("File")}</span>
          <input
            type="file"
            className="field mt-1 h-8 w-full text-[12px]"
            onChange={(event) => setFile(event.target.files?.[0] ?? null)}
            aria-label={tr("File da allegare")}
            data-vault-file
          />
        </label>
        <label>
          <span className="label">{tr("Titolo")}</span>
          <input
            className="field mt-1 h-8 w-full text-[12px]"
            value={title}
            onChange={(event) => setTitle(event.target.value)}
            placeholder={tr("Titolo del documento")}
            aria-label={tr("Titolo del documento")}
            data-vault-title
          />
        </label>
        <label>
          <span className="label">{tr("Tipo")}</span>
          <select
            className="field mt-1 h-8 w-full text-[12px]"
            value={kind}
            onChange={(event) => setKind(event.target.value)}
            aria-label={tr("Tipo di documento")}
            data-vault-form-kind
          >
            {kindOptions().map((option) => (
              <option key={option.key} value={option.key}>
                {option.label}
              </option>
            ))}
          </select>
        </label>
        <label>
          <span className="label">{tr("Collegamento")}</span>
          <select
            className="field mt-1 h-8 w-full text-[12px]"
            value={linkKind}
            onChange={(event) => {
              setLinkKind(event.target.value);
              setLinkRef("");
            }}
            aria-label={tr("Tipo di collegamento")}
            data-vault-form-link-kind
          >
            <option value="none">{tr("Nessun collegamento")}</option>
            <option value="account">{tr("Conto")}</option>
            <option value="property">{tr("Immobile")}</option>
            <option value="policy">{tr("Polizza")}</option>
          </select>
        </label>
        {linkKind !== "none" && (
          <label className="sm:col-span-2">
            <span className="label">{tr("Collega a")}</span>
            <select
              className="field mt-1 h-8 w-full text-[12px]"
              value={linkRef}
              onChange={(event) => setLinkRef(event.target.value)}
              aria-label={tr("Collega a")}
              data-vault-form-link-ref
            >
              <option value="">{tr("Scegli dall'archivio")}</option>
              {links.map((link) => (
                <option key={`${link.kind}:${link.reference}`} value={link.reference}>
                  {link.label}
                </option>
              ))}
            </select>
            {links.length === 0 && (
              <span className="mt-1 block text-[11px] text-muted">
                {tr("Nessuna voce di questo tipo in archivio.")}
              </span>
            )}
          </label>
        )}
        <label>
          <span className="label">{tr("Data del documento")}</span>
          <input
            type="date"
            className="field mt-1 h-8 w-full text-[12px]"
            value={issued}
            onChange={(event) => setIssued(event.target.value)}
            aria-label={tr("Data del documento")}
            data-vault-form-issued
          />
        </label>
        <label>
          <span className="label">{tr("Scadenza")}</span>
          <input
            type="date"
            className="field mt-1 h-8 w-full text-[12px]"
            value={expires}
            onChange={(event) => setExpires(event.target.value)}
            aria-label={tr("Scadenza del documento")}
            data-vault-form-expires
          />
        </label>
        <label className="sm:col-span-2">
          <span className="label">{tr("Nota")}</span>
          <input
            className="field mt-1 h-8 w-full text-[12px]"
            value={note}
            onChange={(event) => setNote(event.target.value)}
            aria-label={tr("Nota del documento")}
            data-vault-form-note
          />
        </label>
      </div>
      <button type="submit" className="btn h-7 w-fit text-[11px]" disabled={busy} data-vault-save>
        {busy ? tr("Salvataggio…") : tr("Aggiungi alla cassaforte")}
      </button>
      {(localError ?? error) && (
        <p role="alert" className="text-[11px] text-neg" data-vault-form-error>
          {tr("Documento non salvato: {message}", { message: localError ?? error ?? "" })}
        </p>
      )}
    </form>
  );
}

/** Pagina live: i dati arrivano dal motore via API o comando Tauri. */
export function DocumentVault({ privacy }: ScreenProps) {
  const asOf = todayIso();
  const [data, setData] = useState<VaultDto | null>(null);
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
    runVault({ as_of: asOf })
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
    <DocumentVaultView
      data={data}
      busy={busy}
      ready={ready}
      error={error}
      formError={formError}
      formBusy={formBusy}
      asOf={asOf}
      onRetry={() => setAttempt((value) => value + 1)}
      onSave={(request) => {
        setFormError(null);
        setFormBusy(true);
        void runVaultSave({ ...request, as_of: asOf })
          .then((next) => {
            setData(next);
            setError(null);
          })
          .catch((cause: unknown) =>
            setFormError(cause instanceof Error ? cause.message : tr("Operazione non riuscita.")),
          )
          .finally(() => setFormBusy(false));
      }}
      onDelete={(id) => {
        setFormError(null);
        void runVaultDelete({ id, as_of: asOf })
          .then((next) => {
            setData(next);
            setError(null);
          })
          .catch((cause: unknown) =>
            setFormError(cause instanceof Error ? cause.message : tr("Operazione non riuscita.")),
          );
      }}
      onDownload={(id) => {
        void runVaultDownload({ id })
          .then((file) => downloadFile(file.file_name, file.content_base64, file.mime))
          .catch((cause: unknown) =>
            setFormError(cause instanceof Error ? cause.message : tr("Operazione non riuscita.")),
          );
      }}
    />
  );
}

/** Anteprima su fixture (storie Ladle, test SSR, matrice visiva). */
export function DocumentVaultPreview({
  data,
  privacy = false,
}: {
  data: VaultDto;
  privacy?: boolean;
}) {
  void privacy;
  return <DocumentVaultView data={data} ready asOf={data.as_of} />;
}

export { VAULT_PIENA, VAULT_VUOTA };
