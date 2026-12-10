import { useState } from "react";
import type { ScreenProps } from "../App";
import { exportExchange, importExchange } from "../lib/backend";
import { tr } from "../lib/i18n";
import { Card } from "./Card";
import { Icon } from "./Icons";

const MAX_EXCHANGE_BYTES = 64 * 1024 * 1024;
const EXCHANGE_MIME = "application/octet-stream";

interface ChosenFile {
  name: string;
  base64: string;
  size: number;
}

function formatBytes(size: number): string {
  if (size < 1024) return `${size} B`;
  if (size < 1024 * 1024) return `${(size / 1024).toFixed(1)} KB`;
  return `${(size / (1024 * 1024)).toFixed(1)} MB`;
}

function bytesToBase64(bytes: Uint8Array): string {
  let binary = "";
  const chunk = 0x8000;
  for (let offset = 0; offset < bytes.length; offset += chunk) {
    binary += String.fromCharCode(...bytes.subarray(offset, offset + chunk));
  }
  return btoa(binary);
}

function base64ToBytes(base64: string): Uint8Array<ArrayBuffer> {
  const binary = atob(base64);
  const bytes = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index += 1) {
    bytes[index] = binary.charCodeAt(index);
  }
  return bytes;
}

function downloadFile(fileName: string, contentBase64: string): void {
  const url = URL.createObjectURL(
    new Blob([base64ToBytes(contentBase64)], { type: EXCHANGE_MIME }),
  );
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = fileName;
  anchor.rel = "noopener";
  document.body.append(anchor);
  anchor.click();
  anchor.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

interface NavigatorShare {
  canShare?: (data: ShareData) => boolean;
  share?: (data: ShareData) => Promise<void>;
}

/**
 * Scambio dati fisico: un unico file `.cifra` (SQLite in chiaro) vale su PC,
 * Android e iOS. Sul telefono si apre il foglio di condivisione, su desktop il
 * file viene scaricato. L'importazione sostituisce l'archivio attuale.
 */
export function ExchangePanel({ onBundle }: { onBundle: (bundle: ScreenProps["bundle"]) => void }) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [chosen, setChosen] = useState<ChosenFile | null>(null);
  const [confirmed, setConfirmed] = useState(false);

  const runExport = async () => {
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const result = await exportExchange();
      const file = new File([base64ToBytes(result.content_base64)], result.file_name, {
        type: EXCHANGE_MIME,
      });
      const nav = navigator as Navigator & NavigatorShare;
      let shared = false;
      const shareData = { files: [file], title: result.file_name } as ShareData;
      if (nav.canShare?.(shareData) && nav.share) {
        try {
          await nav.share(shareData);
          shared = true;
        } catch (shareError) {
          if ((shareError as DOMException)?.name === "AbortError") {
            setNotice(tr("Condivisione annullata."));
            return;
          }
        }
      }
      if (!shared) downloadFile(result.file_name, result.content_base64);
      setNotice(
        tr("Dati esportati: {name} ({size}) · {accounts} conti, {entries} scritture", {
          name: result.file_name,
          size: formatBytes(result.size),
          accounts: result.accounts,
          entries: result.entries,
        }),
      );
    } catch (exportError) {
      setError(exportError instanceof Error ? exportError.message : tr("Esportazione non riuscita"));
    } finally {
      setBusy(false);
    }
  };

  const chooseFile = async (file: File | null) => {
    setError(null);
    setNotice(null);
    if (!file) {
      setChosen(null);
      return;
    }
    if (file.size > MAX_EXCHANGE_BYTES) {
      setChosen(null);
      setError(
        tr("File troppo grande: il limite è {size}.", { size: formatBytes(MAX_EXCHANGE_BYTES) }),
      );
      return;
    }
    try {
      const bytes = new Uint8Array(await file.arrayBuffer());
      setChosen({ name: file.name, base64: bytesToBase64(bytes), size: file.size });
      setConfirmed(false);
    } catch (readError) {
      setChosen(null);
      setError(readError instanceof Error ? readError.message : tr("File non leggibile"));
    }
  };

  const runImport = async () => {
    setError(null);
    setNotice(null);
    if (!chosen) {
      setError(tr("Scegli un file .cifra."));
      return;
    }
    if (!confirmed) {
      setError(tr("Conferma la sostituzione dell'archivio attuale."));
      return;
    }
    setBusy(true);
    try {
      const result = await importExchange({
        file_name: chosen.name,
        content_base64: chosen.base64,
      });
      onBundle(result.bundle);
      setNotice(
        tr("Dati importati da {name}: {accounts} conti, {entries} scritture · SHA-256 {hash}…", {
          name: chosen.name,
          accounts: result.bundle.state.accounts,
          entries: result.bundle.state.entries,
          hash: result.sha256.slice(0, 16),
        }),
      );
      setChosen(null);
      setConfirmed(false);
    } catch (importError) {
      setError(importError instanceof Error ? importError.message : tr("Importazione non riuscita"));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Card
      className="col-span-12"
      title={tr("Scambio dati")}
      hint={tr("Un file .cifra identico su PC, Android e iOS")}
    >
      {notice && (
        <p
          className="mb-3 rounded-[6px] border border-pos/30 bg-pos-soft px-3 py-2 text-[12px] text-pos"
          role="status"
        >
          {notice}
        </p>
      )}
      {error && (
        <p
          className="mb-3 rounded-[6px] border border-neg/30 bg-neg-soft px-3 py-2 text-[12px] text-neg"
          role="alert"
        >
          {error}
        </p>
      )}
      <p className="mb-4 rounded-[6px] border border-warn/30 bg-warn-soft px-3 py-2 text-[11px] text-ink-2">
        {tr(
          "Il file contiene tutto l'archivio ed è interscambiabile tra i dispositivi. Non è cifrato: chi lo trova può leggerlo. Trasferiscilo su un canale sicuro e cancellalo quando hai finito.",
        )}
      </p>
      <div className="grid gap-6 xl:grid-cols-2">
        <section className="space-y-3">
          <div className="text-[13px] font-560">{tr("Esporta i dati")}</div>
          <p className="text-[11px] text-muted">
            {tr(
              "Crea un file .cifra con conti, scritture, categorie, budget e impostazioni dell'archivio.",
            )}
          </p>
          <button
            type="button"
            className="btn btn-primary h-8 text-[12px]"
            disabled={busy}
            onClick={() => void runExport()}
          >
            <Icon name="download" size={14} />
            {busy ? tr("Preparazione…") : tr("Esporta file .cifra")}
          </button>
          <p className="text-[11px] text-muted">
            {tr(
              "Sul telefono si apre la condivisione (Files, e-mail, cloud). Sul PC il file viene scaricato.",
            )}
          </p>
        </section>

        <section className="space-y-3 xl:border-l xl:border-line xl:pl-6">
          <div className="text-[13px] font-560">{tr("Importa i dati")}</div>
          <p className="text-[11px] text-muted">
            {tr(
              "L'importazione sostituisce l'archivio attuale. Formato e schema vengono verificati prima di scrivere: un errore non tocca l'archivio.",
            )}
          </p>
          <label className="block">
            <span className="label">{tr("File di scambio")}</span>
            <input
              className="field mt-1 block w-full text-[11px] file:mr-2 file:rounded-[4px] file:border-0 file:bg-raised file:px-2 file:py-1 file:text-[11px]"
              type="file"
              accept=".cifra,application/octet-stream"
              aria-label={tr("File di scambio")}
              onChange={(event) => {
                const file = event.target.files?.[0] ?? null;
                event.target.value = "";
                void chooseFile(file);
              }}
            />
          </label>
          {chosen && (
            <p className="text-[11px] text-ink-2">
              {tr("Selezionato: {name} · {size}", {
                name: chosen.name,
                size: formatBytes(chosen.size),
              })}
            </p>
          )}
          <label className="flex items-start gap-2 text-[11px] text-ink-2">
            <input
              className="mt-0.5"
              type="checkbox"
              checked={confirmed}
              onChange={(event) => setConfirmed(event.target.checked)}
            />
            {tr("Confermo che l'importazione sostituisce l'archivio attuale.")}
          </label>
          <button
            type="button"
            className="btn btn-primary h-8 text-[12px]"
            disabled={busy || !chosen || !confirmed}
            onClick={() => void runImport()}
          >
            <Icon name="upload" size={14} />
            {busy ? tr("Importazione…") : tr("Importa file .cifra")}
          </button>
        </section>
      </div>
    </Card>
  );
}
