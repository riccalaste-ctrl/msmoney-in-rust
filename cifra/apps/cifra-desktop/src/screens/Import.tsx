import { useEffect, useRef, useState } from "react";
import type { ScreenProps } from "../App";
import type { ImportBatchDto } from "../bindings.specta";
import type { ImportMappingDto } from "../bindings.specta";
import type { ImportPreviewDto } from "../bindings.specta";
import type { ImportResultDto } from "../bindings.specta";
import { Card } from "../components/Card";
import { Procedura } from "../components/EditorialTemplates";
import { MnyImportPanel } from "../components/MnyImportPanel";
import { RendicontiImportPanel } from "../components/RendicontiImportPanel";
import { Icon } from "../components/Icons";
import { Money } from "../components/Money";
import { commitImport, listImportBatches, previewImport, undoImport } from "../lib/backend";
import { formatDate, formatNumber } from "../lib/format";
import { it, tr } from "../lib/i18n";

type Phase = "file" | "preview" | "done";

const DATE_FORMATS = ["%d/%m/%Y", "%Y-%m-%d", "%d-%m-%Y", "%d.%m.%Y"];
const DELIMITERS = [
  { value: ";", label: "Punto e virgola (;)" },
  { value: ",", label: "Virgola (,)" },
  { value: "\t", label: "Tabulazione" },
  { value: "|", label: "Barra verticale (|)" },
];

function Columns({
  label,
  value,
  header,
  optional,
  onChange,
}: {
  label: string;
  value: number | null;
  header: string[];
  optional: boolean;
  onChange: (value: number | null) => void;
}) {
  return (
    <label className="block">
      <span className="label mb-1.5 block">{label}</span>
      <select
        className="field w-full"
        value={value ?? ""}
        onChange={(event) =>
          onChange(event.target.value === "" ? null : Number(event.target.value))
        }
      >
        {optional && <option value="">{it.import.none}</option>}
        {header.map((cell, index) => (
          <option key={`${index}-${cell}`} value={index}>
            {index + 1}. {cell || `${it.import.columns} ${index + 1}`}
          </option>
        ))}
      </select>
    </label>
  );
}

export function Import({ bundle, privacy, onBundle, onOpenLedger }: ScreenProps) {
  const accounts = bundle.accounts.filter(
    (account) => account.kind === "asset" || account.kind === "liability",
  );
  const preferred = accounts.find((account) => account.name === "Conto corrente") ?? accounts[0];
  const [accountId, setAccountId] = useState(preferred?.id ?? "");
  // In preview il bundle demo viene sostituito da quello del motore Rust dopo
  // il mount: il conto iniziale può non esistere più nell'archivio reale.
  const selectedAccount =
    accounts.find((account) => account.id === accountId) ?? preferred ?? accounts[0];
  const effectiveAccountId = selectedAccount?.id ?? "";
  const [file, setFile] = useState<{ name: string; content: string } | null>(null);
  const [preview, setPreview] = useState<ImportPreviewDto | null>(null);
  const [mapping, setMapping] = useState<ImportMappingDto | null>(null);
  const [dirty, setDirty] = useState(false);
  const [result, setResult] = useState<ImportResultDto | null>(null);
  const [phase, setPhase] = useState<Phase>("file");
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [profileName, setProfileName] = useState("");
  const [batches, setBatches] = useState<ImportBatchDto[]>([]);
  // Passo della procedura T6: 0 file e conto, 1 anteprima ed esito.
  const [step, setStep] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);

  async function refreshBatches() {
    setBatches(await listImportBatches());
  }

  useEffect(() => {
    void refreshBatches();
  }, []);

  async function analyze(
    nextFile: { name: string; content: string } | null = file,
    nextMapping: ImportMappingDto | null = mapping,
    nextAccount: string = effectiveAccountId,
  ) {
    if (!nextFile) return;
    if (!nextAccount) {
      setError(it.import.account);
      return;
    }
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const data = await previewImport({
        account_id: nextAccount,
        file_name: nextFile.name,
        content: nextFile.content,
        mapping: nextMapping,
      });
      setPreview(data);
      setMapping(data.mapping);
      setProfileName((current) => current || data.saved_profile || "");
      setDirty(false);
      setPhase("preview");
      setStep(1);
    } catch (cause) {
      setPreview(null);
      setPhase("file");
      setStep(0);
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setBusy(false);
    }
  }

  async function choose(nextFile: { name: string; content: string }) {
    setFile(nextFile);
    setPreview(null);
    setResult(null);
    setMapping(null);
    setDirty(false);
    setProfileName("");
    setNotice(null);
    await analyze(nextFile, null);
  }

  async function onFileInput(event: React.ChangeEvent<HTMLInputElement>) {
    const selected = event.target.files?.[0];
    if (!selected) return;
    const content = await selected.text();
    await choose({ name: selected.name, content });
  }

  async function loadSample(path: string, name: string) {
    setBusy(true);
    setError(null);
    try {
      const response = await fetch(path);
      if (!response.ok) throw new Error(`${it.import.errorTitle}: ${response.status}`);
      await choose({ name, content: await response.text() });
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setBusy(false);
    }
  }

  function patch(changes: Partial<ImportMappingDto>) {
    setMapping((current) => (current ? { ...current, ...changes } : current));
    setDirty(true);
  }

  async function commit() {
    if (!file || !mapping) return;
    setBusy(true);
    setError(null);
    try {
      const imported = await commitImport({
        account_id: effectiveAccountId,
        file_name: file.name,
        content: file.content,
        mapping,
        profile_name: profileName.trim() || null,
      });
      setResult(imported);
      onBundle(imported.bundle);
      setPhase("done");
      await refreshBatches();
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setBusy(false);
    }
  }

  async function undoBatch(batchId: string) {
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const undone = await undoImport(batchId);
      onBundle(undone.bundle);
      setBatches(await listImportBatches());
      setFile(null);
      setPreview(null);
      setMapping(null);
      setResult(null);
      setDirty(false);
      setProfileName("");
      setPhase("file");
      setStep(0);
      if (inputRef.current) inputRef.current.value = "";
      setNotice(
        undone.removed > 0
          ? it.import.batchUndoRemoved.replace("{n}", String(undone.removed))
          : it.import.batchUndoDone,
      );
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setBusy(false);
    }
  }

  function reset() {
    setFile(null);
    setPreview(null);
    setMapping(null);
    setResult(null);
    setDirty(false);
    setProfileName("");
    setError(null);
    setNotice(null);
    setPhase("file");
    setStep(0);
    if (inputRef.current) inputRef.current.value = "";
  }
  const commitLabel =
    preview && preview.new_count > 0
      ? it.import.commitMany.replace("{n}", String(preview.new_count))
      : it.import.commitZero;
  const mappedFields =
    preview?.format === "qif"
      ? [it.import.date, it.import.amount, it.import.payee, it.import.description]
      : preview?.format === "ofx"
        ? [
            it.import.date,
            it.import.amount,
            it.import.payee,
            it.import.description,
            "FITID",
          ]
        : [];

  return (
    <div className="grid grid-cols-12 gap-4">
      <div className="col-span-12">
        <Procedura
          embedded
          title={it.import.title}
          question={it.import.question}
          steps={[it.import.stepFile, it.import.stepPreview]}
          current={step}
          onBack={() => {
            if (step === 0) return;
            reset();
          }}
          onContinue={() => {
            if (step === 0) void analyze();
          }}
        >
          {step === 0 && (
            <div className="grid gap-4">
          <div className="rounded-[9px] border border-dashed border-line-strong bg-base/50 p-4">
            <div className="label">{it.import.fileTitle}</div>
            <p className="mt-1 max-w-[52ch] text-[12px] text-muted">{it.import.fileHint}</p>
            <input
              ref={inputRef}
              type="file"
              accept=".csv,.ofx,.qfx,.qif,.xml,text/csv"
              className="sr-only"
              onChange={(event) => void onFileInput(event)}
              aria-label={it.import.choose}
            />
            <div className="mt-3 flex flex-wrap items-center gap-2">
              <button
                type="button"
                className="btn btn-primary h-9 text-[12px]"
                onClick={() => inputRef.current?.click()}
                disabled={busy}
              >
                <Icon name="upload" size={15} />
                {it.import.choose}
              </button>
              <span className="text-[11px] text-muted">{it.import.or}</span>
              <button
                type="button"
                className="btn h-9 text-[12px]"
                onClick={() =>
                  void loadSample("/esempi/estratto-novembre-2026.csv", "estratto-novembre-2026.csv")
                }
                disabled={busy}
              >
                {it.import.sample}
              </button>
              <button
                type="button"
                className="btn h-9 text-[12px]"
                onClick={() =>
                  void loadSample("/esempi/estratto-novembre-2026.qif", "estratto-novembre-2026.qif")
                }
                disabled={busy}
              >
                {it.import.sampleQif}
              </button>
              <button
                type="button"
                className="btn h-9 text-[12px]"
                onClick={() =>
                  void loadSample("/esempi/estratto-novembre-2026.ofx", "estratto-novembre-2026.ofx")
                }
                disabled={busy}
              >
                {it.import.sampleOfx}
              </button>
            </div>
            <div className="mt-2 flex flex-wrap gap-3">
              <button
                type="button"
                className="btn btn-ghost h-7 text-[11px] text-muted"
                onClick={() => void loadSample("/esempi/estratto-malformato.csv", "estratto-malformato.csv")}
                disabled={busy}
              >
                {it.import.malformed}
              </button>
              <button
                type="button"
                className="btn btn-ghost h-7 text-[11px] text-muted"
                onClick={() => void loadSample("/esempi/estratto-malformato.qif", "estratto-malformato.qif")}
                disabled={busy}
              >
                {it.import.malformedQif}
              </button>
              <button
                type="button"
                className="btn btn-ghost h-7 text-[11px] text-muted"
                onClick={() => void loadSample("/esempi/estratto-malformato.ofx", "estratto-malformato.ofx")}
                disabled={busy}
              >
                {it.import.malformedOfx}
              </button>
            </div>
            {file && (
              <div className="mt-4 rounded-[7px] border border-line bg-raised px-3 py-2">
                <div className="flex flex-wrap items-baseline justify-between gap-2">
                  <div className="text-[12px] font-560">{it.import.fileRead}</div>
                  <div className="text-[11px] text-muted">{file.name}</div>
                </div>
                {preview ? (
                  <div className="mt-1 flex flex-wrap gap-x-4 gap-y-1 text-[11px] text-ink-2">
                    <span>
                      <span className="tnum font-560">{formatNumber(preview.row_count)}</span> {it.import.rowsFound}
                    </span>
                    <span>
                      <span className="tnum font-560">{formatNumber(preview.column_count)}</span>{" "}
                      {preview.format === "csv" ? it.import.columns : it.import.fields}
                    </span>
                    <span>
                      {it.import.format}: <span className="font-560">{preview.format_label}</span>
                    </span>
                  </div>
                ) : (
                  <div className="mt-1 text-[11px] text-muted">{it.import.readHint}</div>
                )}
              </div>
            )}
          </div>

          <div>
            <label className="block">
              <span className="label mb-1.5 block">{it.import.account}</span>
              <select
                className="field w-full"
                aria-label={it.import.account}
                value={effectiveAccountId}
                onChange={(event) => {
                  setAccountId(event.target.value);
                  if (file) void analyze(file, mapping, event.target.value);
                }}
                disabled={busy}
              >
                {accounts.map((account) => (
                  <option key={account.id} value={account.id}>
                    {account.name}
                  </option>
                ))}
              </select>
            </label>
            <div className="mt-3 rounded-[7px] border border-line bg-base/60 p-3 text-[11px] leading-relaxed text-muted">
              {it.import.profileHint}
            </div>
          </div>
        </div>
          )}

          {step === 1 && (
            <div className="grid gap-4">

      {phase === "done" && result && (
        <Card className="col-span-12" title={it.import.doneTitle} hint={it.import.doneText}>
          <div className="flex flex-wrap items-center gap-6">
            <div className="grid h-11 w-11 place-items-center rounded-full bg-pos-soft text-pos">
              <Icon name="check" size={22} />
            </div>
            <dl className="grid flex-1 grid-cols-3 gap-4">
              <div>
                <dt className="label">{it.import.imported}</dt>
                <dd className="tnum mt-1 text-[26px] font-semibold text-pos">{formatNumber(result.imported)}</dd>
              </div>
              <div>
                <dt className="label">{it.import.duplicates}</dt>
                <dd className="tnum mt-1 text-[26px] font-semibold">{formatNumber(result.duplicates)}</dd>
              </div>
              <div>
                <dt className="label">{it.import.rejected}</dt>
                <dd className="tnum mt-1 text-[26px] font-semibold">{formatNumber(result.rejected)}</dd>
              </div>
            </dl>
            <div className="flex flex-wrap gap-2">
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
              <button
                type="button"
                className="btn h-9 text-[12px] text-neg"
                onClick={() => void undoBatch(result.batch_id)}
                disabled={busy}
              >
                {it.import.undoImport}
              </button>
            </div>
          </div>
        </Card>
      )}

      {phase !== "done" && preview && mapping && (
        <>
          <Card
            className="col-span-12"
            title={
              preview.format === "csv"
                ? it.import.mappingTitle
                : it.import.mappingTitleStructured
            }
            hint={
              preview.format === "csv"
                ? it.import.mappingHint
                : it.import.mappingHintStructured
            }
            action={
              <span className="chip">
                {it.import.rowsFound}: <span className="tnum">{formatNumber(preview.row_count)}</span>
              </span>
            }
          >
            {preview.saved_profile && (
              <div className="mb-3 flex items-center gap-2 rounded-[7px] border border-pos/30 bg-pos-soft px-3 py-2 text-[12px] text-ink-2">
                <Icon name="check" size={14} />
                {it.import.savedProfile}: <span className="font-560">{preview.saved_profile}</span>
              </div>
            )}

            {preview.format === "csv" ? (
              <>
                <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                  <Columns
                    label={it.import.date}
                    value={mapping.date}
                    header={preview.header}
                    optional={false}
                    onChange={(value) => value !== null && patch({ date: value })}
                  />
                  <Columns
                    label={it.import.amount}
                    value={mapping.amount}
                    header={preview.header}
                    optional
                    onChange={(value) => patch({ amount: value })}
                  />
                  <Columns
                    label={it.import.debit}
                    value={mapping.debit}
                    header={preview.header}
                    optional
                    onChange={(value) => patch({ debit: value })}
                  />
                  <Columns
                    label={it.import.credit}
                    value={mapping.credit}
                    header={preview.header}
                    optional
                    onChange={(value) => patch({ credit: value })}
                  />
                  <Columns
                    label={it.import.description}
                    value={mapping.description}
                    header={preview.header}
                    optional={false}
                    onChange={(value) => value !== null && patch({ description: value })}
                  />
                  <Columns
                    label={it.import.payee}
                    value={mapping.payee}
                    header={preview.header}
                    optional
                    onChange={(value) => patch({ payee: value })}
                  />
                  <label className="block">
                    <span className="label mb-1.5 block">{it.import.delimiter}</span>
                    <select
                      className="field w-full"
                      aria-label={it.import.delimiter}
                      value={mapping.delimiter}
                      onChange={(event) => patch({ delimiter: event.target.value })}
                    >
                      {DELIMITERS.map((entry) => (
                        <option key={entry.value} value={entry.value}>
                          {tr(entry.label)}
                        </option>
                      ))}
                    </select>
                  </label>
                  <label className="block">
                    <span className="label mb-1.5 block">{it.import.dateFormat}</span>
                    <select
                      className="field w-full"
                      aria-label={it.import.dateFormat}
                      value={mapping.date_format}
                      onChange={(event) => patch({ date_format: event.target.value })}
                    >
                      {DATE_FORMATS.map((format) => (
                        <option key={format} value={format}>
                          {format}
                        </option>
                      ))}
                    </select>
                  </label>
                </div>
                <div className="mt-3 flex flex-wrap items-center gap-x-5 gap-y-2 text-[12px] text-ink-2">
                  <label className="flex items-center gap-2">
                    <input
                      type="checkbox"
                      checked={mapping.decimal_comma}
                      onChange={(event) => patch({ decimal_comma: event.target.checked })}
                    />
                    {it.import.decimalComma}
                  </label>
                  <label className="flex items-center gap-2">
                    <input
                      type="checkbox"
                      checked={mapping.has_header}
                      onChange={(event) => patch({ has_header: event.target.checked })}
                    />
                    {it.import.hasHeader}
                  </label>
                  <label className="flex items-center gap-2">
                    {it.import.skipRows}
                    <input
                      type="number"
                      min={0}
                      max={20}
                      className="field h-8 w-16 px-2 text-[12px]"
                      value={mapping.skip_rows}
                      onChange={(event) =>
                        patch({ skip_rows: Math.max(0, Number(event.target.value) || 0) })
                      }
                    />
                  </label>
                </div>
              </>
            ) : (
              <div className="rounded-[8px] border border-line bg-base/50 p-3">
                <div className="label mb-2">{it.import.mappedFields}</div>
                <div className="grid gap-2 sm:grid-cols-2 lg:grid-cols-4">
                  {preview.header.map((field, index) => (
                    <div
                      key={`${field}-${index}`}
                      className="flex items-center justify-between gap-2 rounded-[6px] border border-line bg-raised px-2.5 py-1.5 text-[12px]"
                    >
                      <span className="font-560 text-ink-2">{field}</span>
                      <span className="text-muted">{mappedFields[index] ?? it.import.columns}</span>
                    </div>
                  ))}
                </div>
                {preview.format === "qif" && (
                  <label className="mt-3 block max-w-[260px]">
                    <span className="label mb-1.5 block">{it.import.qifDateOrder}</span>
                    <select
                      className="field w-full"
                      aria-label={it.import.qifDateOrder}
                      value={mapping.date_format}
                      onChange={(event) => patch({ date_format: event.target.value })}
                    >
                      <option value="%d/%m/%Y">{it.import.qifDayFirst}</option>
                      <option value="%m/%d/%Y">{it.import.qifMonthFirst}</option>
                    </select>
                  </label>
                )}
              </div>
            )}

            <div className="mt-3 flex flex-wrap items-center gap-x-5 gap-y-2 text-[12px] text-ink-2">
              <label className="flex items-center gap-2">
                <input
                  type="checkbox"
                  checked={mapping.invert_sign}
                  onChange={(event) => patch({ invert_sign: event.target.checked })}
                />
                {it.import.invertSign}
              </label>
              <div className="ml-auto flex items-center gap-2">
                <input
                  className="field h-8 w-[190px] px-2 text-[12px]"
                  placeholder={it.import.profileName}
                  aria-label={it.import.profileName}
                  value={profileName}
                  onChange={(event) => setProfileName(event.target.value)}
                />
                <button
                  type="button"
                  className="btn h-8 text-[12px]"
                  onClick={() => void analyze(file, mapping)}
                  disabled={busy}
                >
                  {it.import.apply}
                </button>
              </div>
            </div>
          </Card>

          <Card className="col-span-12" title={it.import.previewTitle} hint={it.import.commitHint}>
            <div className="grid grid-cols-2 gap-3 md:grid-cols-4">
              <div className="rounded-[8px] border border-line bg-base/60 p-3">
                <div className="label">{it.import.rowsFound}</div>
                <div className="tnum mt-1 text-[22px] font-semibold">{formatNumber(preview.row_count)}</div>
              </div>
              <div className="rounded-[8px] border border-pos/30 bg-pos-soft p-3">
                <div className="label">{it.import.newRows}</div>
                <div className="tnum mt-1 text-[22px] font-semibold text-pos">{formatNumber(preview.new_count)}</div>
              </div>
              <div className="rounded-[8px] border border-line bg-base/60 p-3">
                <div className="label">{it.import.duplicates}</div>
                <div className="tnum mt-1 text-[22px] font-semibold">{formatNumber(preview.duplicate_count)}</div>
              </div>
              <div className="rounded-[8px] border border-neg/30 bg-neg-soft p-3">
                <div className="label">{it.import.rejected}</div>
                <div className="tnum mt-1 text-[22px] font-semibold text-neg">{formatNumber(preview.rejected_count)}</div>
              </div>
            </div>

            <div className="mt-3 grid gap-3 sm:grid-cols-3">
              <div className="rounded-[8px] border border-line px-3 py-2">
                <div className="label">{it.import.income}</div>
                <Money value={preview.totals.income} privacy={privacy} className="mt-1 block text-[15px]" />
              </div>
              <div className="rounded-[8px] border border-line px-3 py-2">
                <div className="label">{it.import.expenses}</div>
                <Money value={preview.totals.expenses} privacy={privacy} className="mt-1 block text-[15px]" />
              </div>
              <div className="rounded-[8px] border border-line px-3 py-2">
                <div className="label">{it.import.balance}</div>
                <Money
                  value={preview.totals.balance}
                  privacy={privacy}
                  tone="signed"
                  className="mt-1 block text-[15px]"
                />
              </div>
            </div>

            <div
              className="mt-4 max-h-[46vh] overflow-auto rounded-[8px] border border-line"
              role="region"
              aria-label={it.import.previewTitle}
              tabIndex={0}
            >
              <table className="grid" aria-label={it.import.previewTitle}>
                <thead>
                  <tr>
                    <th style={{ width: 92 }}>{it.ledger.date}</th>
                    <th>{it.ledger.memo}</th>
                    <th>{it.ledger.payee}</th>
                    <th>{it.ledger.category}</th>
                    <th className="text-right">{it.ledger.amount}</th>
                  </tr>
                </thead>
                <tbody>
                  {preview.rows.length === 0 && (
                    <tr>
                      <td colSpan={5} className="py-8 text-center text-[13px] text-muted">
                        {it.import.noRows}
                      </td>
                    </tr>
                  )}
                  {preview.rows.map((row, index) => (
                    <tr key={`${row.date}-${index}`} className={row.duplicate ? "opacity-60" : ""}>
                      <td className="tnum text-[12px] text-ink-2">{formatDate(row.date)}</td>
                      <td className="max-w-[300px] truncate text-[12px]">{row.description}</td>
                      <td className="max-w-[160px] truncate text-[12px] text-ink-2">{row.payee}</td>
                      <td className="text-[12px] text-ink-2">
                        <div>{row.category}</div>
                        {row.category_reason && (
                          <div className="max-w-[180px] truncate text-[10px] text-muted" title={row.category_reason}>
                            {row.category_reason}
                          </div>
                        )}
                      </td>
                      <td className="text-right">
                        <div className="flex items-center justify-end gap-2">
                          {row.duplicate && (
                            <span className="rounded bg-base px-1.5 py-0.5 text-[10px] text-muted">
                              {it.import.duplicateBadge}
                            </span>
                          )}
                          <Money value={row.amount} privacy={privacy} tone="signed" className="text-[12px]" />
                        </div>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>

            {preview.rejected.length > 0 && (
              <div className="mt-4">
                <div className="flex flex-wrap items-baseline justify-between gap-2">
                  <div className="text-[12px] font-560">{it.import.rejectedTitle}</div>
                  <div className="text-[11px] text-muted">{it.import.rejectedHint}</div>
                </div>
                <div
                  className="mt-2 max-h-[24vh] overflow-auto rounded-[8px] border border-neg/30"
                  role="region"
                  aria-label={it.import.rejectedTitle}
                  tabIndex={0}
                >
                  <table className="grid" aria-label={it.import.rejectedTitle}>
                    <thead>
                      <tr>
                        <th style={{ width: 70 }}>#</th>
                        <th>{it.import.rejectedTitle}</th>
                        <th>{it.import.description}</th>
                      </tr>
                    </thead>
                    <tbody>
                      {preview.rejected.map((row) => (
                        <tr key={`${row.row}-${row.reason}`}>
                          <td className="tnum text-[12px] text-muted">{formatNumber(row.row)}</td>
                          <td className="text-[12px] text-neg">{row.reason}</td>
                          <td className="max-w-[420px] truncate text-[11px] text-muted">{row.raw}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </div>
            )}

            <div className="mt-4 flex flex-wrap items-center justify-between gap-3">
              <p className="max-w-[62ch] text-[11px] text-muted">{it.import.commitHint}</p>
              <button
                type="button"
                className="btn btn-primary h-9 text-[12px]"
                onClick={() => void commit()}
                disabled={busy || dirty || !file}
                aria-busy={busy}
              >
                <Icon name="check" size={15} />
                {commitLabel}
              </button>
            </div>
          </Card>
        </>
      )}

            </div>
          )}
        </Procedura>

      <div className="mt-4 grid gap-4">
      <Card
        className="col-span-12"
        title={it.import.batchesTitle}
        hint={it.import.batchesHint}
      >
        {batches.length === 0 ? (
          <p className="text-[12px] text-muted">{it.import.batchesNone}</p>
        ) : (
          <div className="divide-y divide-line rounded-[8px] border border-line">
            {batches.map((batch) => (
              <div
                key={batch.id}
                className="flex flex-wrap items-center gap-3 px-3 py-2.5"
              >
                <div className="min-w-0 flex-1">
                  <div className="truncate text-[12px] font-560">{batch.source_name}</div>
                  <div className="mt-0.5 text-[11px] text-muted">
                    {batch.format.toUpperCase()} · {formatNumber(batch.row_count)} {it.import.rowsFound} ·{" "}
                    {formatDate(batch.imported_at.slice(0, 10))}
                  </div>
                </div>
                <span
                  className={`chip ${
                    batch.status === "committed"
                      ? "border-pos/30 bg-pos-soft text-pos"
                      : "text-muted"
                  }`}
                >
                  {batch.status === "committed"
                    ? it.import.batchCommitted
                    : it.import.batchUndone}
                </span>
                {batch.undoable && (
                  <button
                    type="button"
                    className="btn h-8 text-[11px] text-neg"
                    onClick={() => void undoBatch(batch.id)}
                    disabled={busy}
                  >
                    {it.import.batchUndo}
                  </button>
                )}
              </div>
            ))}
          </div>
        )}
      </Card>
      </div>

      {notice && (
        <div
          role="status"
          className="mt-4 flex items-start gap-2.5 rounded-[9px] border border-pos/40 bg-pos-soft px-4 py-3"
        >
          <Icon name="check" size={17} />
          <p className="text-[12px] text-ink-2">{notice}</p>
          <button
            type="button"
            className="btn btn-ghost ml-auto h-7 px-2"
            onClick={() => setNotice(null)}
            aria-label={it.import.dismiss}
          >
            <Icon name="close" size={14} />
          </button>
        </div>
      )}

      {error && (
        <div
          role="alert"
          className="mt-4 rounded-[9px] border border-neg/40 bg-neg-soft px-4 py-3"
        >
          <div className="flex items-start gap-2.5">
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
        </div>
      )}
    </div>
      <RendicontiImportPanel
        onBundle={onBundle}
        onOpenLedger={onOpenLedger}
        onImported={() => void refreshBatches()}
        privacy={privacy}
      />
      <MnyImportPanel
        onBundle={onBundle}
        onOpenLedger={onOpenLedger}
        onImported={() => void refreshBatches()}
      />
    </div>
  );
}
