import "@fontsource-variable/instrument-sans";
import "@fontsource/newsreader/400.css";
import "@fontsource/newsreader/400-italic.css";
import "@fontsource/newsreader/500.css";
import { useState } from "react";
import type { Story } from "@ladle/react";
import { Tavola, Registro, Scheda, Simulatore, Rendiconto, Procedura } from "./EditorialTemplates";

export default { title: "Template editoriali" };

function Theme({ children }: { children: React.ReactNode }) {
  const params = new URLSearchParams(window.location.search);
  return <div data-theme={params.get("theme") === "dark" ? "dark" : "light"} data-density={params.get("density") === "compact" ? "compact" : "comfortable"}>{children}</div>;
}
const note = <><h2>Come si legge</h2><p>Questo è un esempio sintetico, usato solo per verificare l’impaginazione.</p></>;
const rows = [
  { label: "Entrate del periodo", amount: "4.500,00 €" },
  { label: "Uscite del periodo", amount: "−2.350,00 €" },
  { label: "Saldo", amount: "2.150,00 €" },
];
function Lines() { return <table className="ed-lines"><caption className="sr-only">Dati di esempio</caption><tbody>{rows.map((r, i) => <tr key={r.label} className={i === rows.length - 1 ? "ed-total" : ""}><th scope="row"><span className="ed-leader">{r.label}</span></th><td>{r.amount}</td></tr>)}</tbody></table>; }

export const T1Tavola: Story = () => <Theme><Tavola title="Tavola di prova" question="Come si organizza una pagina?" period="Periodo di esempio" margin={note}><section className="ed-story-section"><h2>Il dato principale</h2><p className="ed-hero tnum">2.150,00 €</p><p>Saldo del periodo, dati sintetici.</p></section><section className="ed-story-section ed-example"><h2>Riepilogo</h2><Lines /></section><section className="ed-story-section"><h2>Nota sul periodo</h2><p>Le sezioni di supporto hanno ampiezze diverse.</p></section></Tavola></Theme>;

function VirtualGrid({ filter }: { filter: string }) {
  const [start, setStart] = useState(0);
  const height = new URLSearchParams(window.location.search).get("density") === "compact" ? 28 : 36;
  const entries = Array.from({ length: 200 }, (_, i) => i + 1).filter(i => `movimento sintetico ${i}`.includes(filter.toLowerCase()));
  const total = entries.length;
  const first = Math.min(start, Math.max(0, total - 1));
  const end = Math.min(total, first + 30);
  return <div className="ed-ledger-scroll" role="region" aria-label="Registro di esempio" tabIndex={0} onScroll={e => setStart(Math.max(0, Math.floor(e.currentTarget.scrollTop / height) - 3))}><table className="ed-lines"><caption className="sr-only">Movimenti sintetici</caption><thead><tr><th>Data</th><th>Descrizione</th><th>Importo</th></tr></thead><tbody><tr aria-hidden="true"><td colSpan={3} style={{ height: first * height, padding: 0, border: 0 }} /></tr>{entries.slice(first, end).map(i => <tr key={i} style={{ height }}><td>01/12/2026</td><td>Movimento sintetico {i}</td><td>100,00 €</td></tr>)}<tr aria-hidden="true"><td colSpan={3} style={{ height: (total - end) * height, padding: 0, border: 0 }} /></tr></tbody></table></div>;
}
export const T2Registro: Story = () => {
  const [filter, setFilter] = useState("");
  return <Theme><Registro title="Registro di prova" question="Come si leggono le righe?" filters={<label>Filtro <input className="ed-field" placeholder="Cerca nel registro" value={filter} onChange={e => setFilter(e.target.value)} /></label>} grid={<VirtualGrid key={filter} filter={filter} />} status="Nessuna riga selezionata" /></Theme>;
};
export const T3Scheda: Story = () => <Theme><Scheda title="Scheda di prova" question="Quali dettagli descrivono questa voce?" figure="120.000,00 €" period="Valore al 6 dicembre 2026" margin={note} tabs={[{label:"Panoramica", content:<><h2>Valore di esempio</h2><Lines /></>},{label:"Storico",content:<p>Nessuna variazione registrata nell’esempio.</p>},{label:"Documenti",content:<p>Nessun documento nell’esempio.</p>},{label:"Note",content:<p>Nessuna nota nell’esempio.</p>}]} /></Theme>;
export const T4Simulatore: Story = () => {
  const [years, setYears] = useState("10");
  return <Theme><Simulatore title="Simulatore di prova" question="Come si leggono ipotesi e risultato?" seed="42" date="06/12/2026" rules="esempio 1" parameters={<label>Orizzonte (anni)<input className="ed-field" value={years} onChange={e => setYears(e.target.value)} inputMode="numeric" /></label>} onReset={() => setYears("10")} margin={<><h2>Ipotesi usate</h2><p>Dati sintetici, senza calcolo finanziario. Il risultato mostrato è un esempio statico.</p></>}><h2>Risultato di esempio</h2><Lines /></Simulatore></Theme>;
};
export const T5Rendiconto: Story = () => <Theme><Rendiconto title="Rendiconto di prova" question="Come sono composti i totali?" period="Anno di esempio" margin={note} notes="Dati sintetici a scopo di impaginazione."><h2>Prospetto</h2><Lines /></Rendiconto></Theme>;
export const T6Procedura: Story = () => {
  const steps = ["Preparazione", "Controllo", "Conclusione"];
  const [current, setCurrent] = useState(0);
  return <Theme><Procedura title="Procedura di prova" question="Qual è il prossimo passo?" steps={steps} current={current} onBack={() => setCurrent(v => Math.max(0, v - 1))} onContinue={() => setCurrent(v => Math.min(steps.length - 1, v + 1))}><h2>{steps[current]}</h2><p>Questo passo mostra un solo compito di esempio.</p></Procedura></Theme>;
};
