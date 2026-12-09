import { useState, type ReactNode } from "react";
import { tr } from "../lib/i18n";
import "./EditorialTemplates.css";

type Heading = { title: string; question: string; period?: ReactNode };
type Margin = { margin?: ReactNode };
type Frame = Heading & { children: ReactNode };

function Header({ title, question, period }: Heading) {
  return <header className="ed-header"><div><h1>{title}</h1><p className="ed-question">{question}</p></div>{period && <div className="ed-period">{period}</div>}</header>;
}

function Aside({ children }: { children: ReactNode }) {
  const [open, setOpen] = useState(true);
  return <aside className="ed-aside" aria-label={tr("A margine")}><button className="ed-link" type="button" onClick={() => setOpen(!open)} aria-expanded={open}>{open ? tr("Chiudi le note") : tr("Apri le note")}</button>{open && <div>{children}</div>}</aside>;
}

/**
 * `embedded` serve alle pagine dentro la shell, che fornisce già il landmark
 * `main`: senza, la pagina anniderebbe due `main` e due `h1`.
 */
export function Tavola({ title, question, period, children, margin, embedded }: Frame & Margin & { embedded?: boolean }) {
  const Wrapper = embedded ? "div" : "main";
  return <Wrapper className={embedded ? "ed-page ed-page-embedded" : "ed-page"}><Header title={title} question={question} period={period} /><div className="ed-layout"><div className="ed-content">{children}</div>{margin && <Aside>{margin}</Aside>}</div></Wrapper>;
}

/** The caller supplies a virtualized grid and its selection summary. */
export function Registro({ title, question, period, filters, grid, status, embedded }: Heading & { filters: ReactNode; grid: ReactNode; status: ReactNode; embedded?: boolean }) {
  const Wrapper = embedded ? "div" : "main";
  return (
    <Wrapper className={embedded ? "ed-page ed-page-embedded ed-register ed-register-embedded" : "ed-page ed-register"}>
      <Header title={title} question={question} period={period} />
      <div className="ed-filters">{filters}</div>
      <div className="ed-grid">{grid}</div>
      <footer className="ed-status">{status}</footer>
    </Wrapper>
  );
}

type Tab = { label: string; content: ReactNode };
export function Scheda({ title, question, period, figure, tabs, margin, embedded }: Heading & Margin & { figure: ReactNode; tabs: Tab[]; embedded?: boolean }) {
  const [active, setActive] = useState(0);
  const Wrapper = embedded ? "div" : "main";
  return <Wrapper className={embedded ? "ed-page ed-page-embedded" : "ed-page"}><Header title={title} question={question} period={period} /><div className="ed-hero tnum">{figure}</div><div className="ed-layout"><div className="ed-content"><nav aria-label={tr("Sezioni della scheda")} className="ed-tabs">{tabs.map((tab, i) => <button type="button" key={tab.label} aria-current={i === active ? "page" : undefined} onClick={() => setActive(i)}>{tab.label}</button>)}</nav><section aria-label={tabs[active]?.label}>{tabs[active]?.content}</section></div>{margin && <Aside>{margin}</Aside>}</div></Wrapper>;
}

export function Simulatore({ title, question, period, parameters, onReset, children, margin, seed, date, rules, embedded }: Frame & Margin & { parameters: ReactNode; onReset: () => void; seed?: string; date: string; rules: string; embedded?: boolean }) {
  const Wrapper = embedded ? "div" : "main";
  const meta = [seed ? tr("Seme: {seed}", { seed }) : null, tr("Data: {date}", { date }), tr("Regole: {rules}", { rules })].filter(Boolean).join(" · ");
  return <Wrapper className={embedded ? "ed-page ed-page-embedded" : "ed-page"}><Header title={title} question={question} period={period} /><p className="ed-disclaimer">{tr("Scenario simulato, non previsione")}</p><div className="ed-simulator"><section className="ed-parameters" aria-label={tr("Parametri")}><h2>{tr("Parametri")}</h2>{parameters}<button type="button" className="ed-button" onClick={onReset}>{tr("Ripristina")}</button></section><section className="ed-content" aria-label={tr("Risultato")}>{children}<p className="ed-meta">{meta}</p></section>{margin && <Aside>{margin}</Aside>}</div></Wrapper>;
}

/**
 * `embedded` vale per le pagine dentro la shell: niente `main` annidato.
 * Le note sono un blocco e non un `footer`: un piè di pagina in fondo a una
 * pagina lunga usciva dalla finestra e la matrice lo rifiuta.
 */
export function Rendiconto({ title, question, period, children, margin, notes, embedded }: Frame & Margin & { notes?: ReactNode; embedded?: boolean }) {
  const Wrapper = embedded ? "div" : "main";
  return <Wrapper className={embedded ? "ed-page ed-page-embedded ed-statement" : "ed-page ed-statement"}><Header title={title} question={question} period={period} /><div className="ed-layout"><div className="ed-content">{children}{notes && <div className="ed-notes">{notes}</div>}</div>{margin && <Aside>{margin}</Aside>}</div></Wrapper>;
}

export function Procedura({ title, question, steps, current, children, onBack, onContinue, embedded }: Omit<Frame, "period"> & { steps: string[]; current: number; onBack: () => void; onContinue: () => void; embedded?: boolean }) {
  const Wrapper = embedded ? "div" : "main";
  return <Wrapper className={embedded ? "ed-page ed-page-embedded" : "ed-page"}><Header title={title} question={question} /><div className="ed-procedure"><nav aria-label={tr("Passi della procedura")}><ol>{steps.map((step, i) => <li key={step} aria-current={i === current ? "step" : undefined}>{step}</li>)}</ol></nav><section className="ed-content" aria-label={steps[current]}>{children}<div className="ed-actions"><button type="button" className="ed-button" onClick={onBack} disabled={current === 0}>{tr("Indietro")}</button><button type="button" className="ed-button ed-primary" onClick={onContinue} disabled={current >= steps.length - 1}>{tr("Continua")}</button></div></section></div></Wrapper>;
}
