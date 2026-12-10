import { tr } from "../lib/i18n";
import { Scheda } from "../components/EditorialTemplates";
import sbom from "../generated/sbom.json";

interface SbomComponent {
  name: string;
  version: string;
  license: string | null;
  kind: string;
  checksum?: string | null;
}

const components = sbom.components as SbomComponent[];
const totals = sbom.totals;

function licenseLabel(component: SbomComponent): string {
  return component.license ?? tr("da verificare");
}

/**
 * Nessuna prop: la pagina legge solo i file del progetto. La shell le passa
 * comunque il proprio `ScreenProps`, che qui è ignorato.
 */
export type AboutProps = Record<string, unknown>;

/**
 * IMP-7 — «Informazioni». Modello T3 `Scheda`: la versione in evidenza, poi le
 * sezioni. Licenze e SBOM vengono da `src/generated/sbom.json`, rigenerato dai
 * file del progetto (Cargo.lock, package.json, cache Cargo): nessun elenco
 * scritto a mano.
 */
export function About(_props: AboutProps) {
  const licenses = (
    <div data-about-licenses="1">
      <p className="mb-3 text-[12px] leading-relaxed">
        {tr(
          "Le licenze sono quelle dichiarate dai pacchetti installati. {declared} componenti su {total} le dichiarano; per {missing} la cache locale non contiene il file e la pagina lo scrive invece di indovinare.",
          {
            declared: String(totals.declared),
            total: String(totals.components),
            missing: String(totals.missing),
          },
        )}
      </p>
      <table className="ed-lines">
        <caption className="text-[11px] text-muted">
          {tr("Componenti per licenza dichiarata.")}
        </caption>
        <thead>
          <tr>
            <th scope="col">{tr("Licenza")}</th>
            <th scope="col">{tr("Componenti")}</th>
          </tr>
        </thead>
        <tbody>
          {sbom.licenses.map((entry) => (
            <tr key={entry.id}>
              <td>{entry.id === "da verificare" ? tr("da verificare") : entry.id}</td>
              <td className="tnum">{entry.count}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );

  const inventory = (
    <div data-about-sbom="1">
      <p className="mb-3 text-[12px] leading-relaxed">
        {tr(
          "Distinta base dei componenti: {rust} crate Rust e {npm} pacchetti npm. Ogni riga riporta la versione del lock del progetto.",
          { rust: String(totals.rust), npm: String(totals.npm) },
        )}
      </p>
      <div className="max-h-[420px] overflow-auto">
        <table className="w-full border-collapse text-[12px]">
          <caption className="sr-only">{tr("Componenti di terze parti")}</caption>
          <thead>
            <tr>
              <th className="sticky top-0 bg-base py-2 pr-3 text-left text-[10px] uppercase tracking-wide text-muted">
                {tr("Componente")}
              </th>
              <th className="py-2 pr-3 text-left text-[10px] uppercase tracking-wide text-muted">
                {tr("Versione")}
              </th>
              <th className="py-2 pr-3 text-left text-[10px] uppercase tracking-wide text-muted">
                {tr("Licenza")}
              </th>
              <th className="py-2 text-left text-[10px] uppercase tracking-wide text-muted">
                {tr("Origine")}
              </th>
            </tr>
          </thead>
          <tbody>
            {components.map((component) => (
              <tr key={`${component.kind}:${component.name}:${component.version}`}>
                <td className="py-1.5 pr-3 font-560">{component.name}</td>
                <td className="py-1.5 pr-3 tnum">{component.version}</td>
                <td className="py-1.5 pr-3">{licenseLabel(component)}</td>
                <td className="py-1.5 text-muted">
                  {component.kind === "build" ? tr("build") : tr("runtime")}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );

  const regenerate = (
    <div data-about-regenerate="1">
      <p className="mb-3 text-[12px] leading-relaxed">
        {tr(
          "Il file si rigenera dai file del progetto, senza rete: legge Cargo.lock, package.json e la cache locale dei sorgenti.",
        )}
      </p>
      <pre className="overflow-auto rounded-[6px] border border-line bg-base/60 p-3 text-[12px]">
        <code>{tr("bun run sbom")}</code>
      </pre>
      <table className="ed-lines mt-4">
        <tbody>
          <tr>
            <th scope="row">{tr("Generato il")}</th>
            <td className="tnum" data-about-generated={sbom.generated_at}>
              {sbom.generated_at}
            </td>
          </tr>
          <tr>
            <th scope="row">{tr("Generatore")}</th>
            <td>{sbom.generator}</td>
          </tr>
          <tr>
            <th scope="row">{tr("Fonti")}</th>
            <td>{sbom.sources.join(" · ")}</td>
          </tr>
          <tr>
            <th scope="row">{tr("Formato")}</th>
            <td>{tr("JSON versionato accanto al codice, letto dalla pagina.")}</td>
          </tr>
        </tbody>
      </table>
    </div>
  );

  return (
    <Scheda
      embedded
      title={tr("Informazioni")}
      question={tr("Che versione è, e su cosa si appoggia?")}
      period={tr("Dati dai file del progetto")}
      figure={
        <span className="flex items-baseline gap-3">
          <span data-about-version={sbom.app.version}>{sbom.app.version}</span>
          <span className="text-[13px] text-muted">{sbom.app.name}</span>
        </span>
      }
      tabs={[
        { label: tr("Licenze di terze parti"), content: licenses },
        { label: tr("SBOM"), content: inventory },
        { label: tr("Come si rigenera"), content: regenerate },
      ]}
      margin={
        <>
          <p data-about-components={String(totals.components)}>
            {tr("{total} componenti di terze parti, {declared} con licenza dichiarata.", {
              total: String(totals.components),
              declared: String(totals.declared),
            })}
          </p>
          <p>
            {tr(
              "Il codice del progetto non entra nella distinta: qui ci sono solo le terze parti.",
            )}
          </p>
          <p>{tr("Nessun dato dell'archivio viene letto da questa pagina.")}</p>
        </>
      }
    />
  );
}
