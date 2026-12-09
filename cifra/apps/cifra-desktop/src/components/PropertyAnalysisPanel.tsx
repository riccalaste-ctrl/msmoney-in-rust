import { type ReactNode, useEffect, useState } from "react";
import type {
  DemoBundle,
  MoneyDto,
  PropertyConfigDto,
  PropertyPortfolioDto,
  PropertyPortfolioHoldingDto,
  PropertyPortfolioHoldingRequest,
  PropertyPortfolioRequest,
} from "../bindings.specta";
import {
  loadPropertyConfig,
  runPropertyPortfolioAnalysis,
  savePropertyConfig,
} from "../lib/backend";
import { tr } from "../lib/i18n";
import { Card, Stat } from "./Card";
import { Icon } from "./Icons";
import { Money } from "./Money";

function majorText(minor: number): string {
  return (minor / 100).toFixed(2).replace(".", ",");
}

function parseDecimal(value: string): number | null {
  const normalized = value.trim().replace(/\s/g, "").replace(",", ".");
  if (normalized === "") return null;
  const parsed = Number(normalized);
  return Number.isFinite(parsed) ? parsed : null;
}

/**
 * Il mutuo non è collegato alle voci patrimoniali nel vault. Con un solo
 * immobile e un solo prestito "mutuo/ipoteca" l'associazione è certa; con più
 * immobili si tenta il nome, altrimenti il campo resta vuoto e modificabile.
 */
function mortgageFor(
  label: string,
  propertyCount: number,
  loans: DemoBundle["planning"]["loans"],
): DemoBundle["planning"]["loans"][number] | null {
  const mortgages = loans.filter((loan) =>
    /mutuo|ipoteca/i.test(`${loan.name} ${loan.kind_label}`),
  );
  if (propertyCount === 1 && mortgages.length === 1) return mortgages[0] ?? null;
  const normalized = label.trim().toLowerCase();
  if (!normalized) return null;
  const exact = mortgages.find((loan) => loan.name.toLowerCase().includes(normalized));
  if (exact) return exact;
  const words = normalized.split(/[^a-z0-9àèéìòù]+/).filter((word) => word.length >= 4);
  return (
    mortgages.find((loan) => {
      const loanWords = loan.name.toLowerCase().split(/[^a-z0-9àèéìòù]+/);
      return words.some((word) => loanWords.includes(word));
    }) ?? null
  );
}

function propertyRequests(bundle: DemoBundle): PropertyPortfolioHoldingRequest[] {
  const properties = bundle.wealth.assets.filter((asset) => asset.kind === "property");
  return properties.map((asset) => {
    const mortgage = mortgageFor(asset.label, properties.length, bundle.planning.loans);
    return {
      label: asset.label,
      current_value: majorText(asset.value.minor),
      purchase_price: "",
      purchase_date: "",
      annual_rent: "",
      annual_expenses: "",
      mortgage_balance: mortgage ? majorText(mortgage.remaining_balance.minor) : "",
      construction_year: null,
      renovation_cost: "",
      renovation_uplift_percent: "",
      renovation_annual_rent_uplift: "",
      value_source: asset.source,
      valued_on: asset.valued_on,
      mortgage_source: mortgage?.name ?? "",
    };
  });
}

function defaults(bundle: DemoBundle): PropertyPortfolioRequest {
  return {
    as_of: bundle.wealth.as_of,
    net_worth: majorText(bundle.wealth.net_worth.net.minor),
    liquid_assets: majorText(bundle.wealth.net_worth.liquid.minor),
    projection_years: 10,
    annual_revaluation_percent: "2",
    inflation_percent: "2",
    properties: propertyRequests(bundle),
  };
}

function mergeConfig(
  base: PropertyPortfolioRequest,
  config: PropertyConfigDto,
): PropertyPortfolioRequest {
  const saved = new Map(config.properties.map((property) => [property.label, property]));
  return {
    ...base,
    projection_years: config.projection_years,
    annual_revaluation_percent: config.annual_revaluation_percent,
    inflation_percent: config.inflation_percent,
    properties: base.properties.map((property) => {
      const values = saved.get(property.label);
      if (!values) return property;
      return {
        ...property,
        purchase_price: values.purchase_price,
        purchase_date: values.purchase_date,
        annual_rent: values.annual_rent,
        annual_expenses: values.annual_expenses,
        // Vuoto significa "usa il mutuo trovato nel vault"; 0 lo azzera.
        mortgage_balance: values.mortgage_balance || property.mortgage_balance,
        construction_year: values.construction_year,
        renovation_cost: values.renovation_cost,
        renovation_uplift_percent: values.renovation_uplift_percent,
        renovation_annual_rent_uplift: values.renovation_annual_rent_uplift,
      };
    }),
  };
}

function configFrom(
  form: PropertyPortfolioRequest,
  bundle: DemoBundle,
): PropertyConfigDto {
  const automatic = new Map(
    propertyRequests(bundle).map((property) => [property.label, property.mortgage_balance]),
  );
  return {
    projection_years: form.projection_years,
    annual_revaluation_percent: form.annual_revaluation_percent,
    inflation_percent: form.inflation_percent,
    properties: form.properties.map((property) => ({
      label: property.label,
      purchase_price: property.purchase_price,
      purchase_date: property.purchase_date,
      annual_rent: property.annual_rent,
      annual_expenses: property.annual_expenses,
      // Vuoto = mutuo riletto dal vault a ogni apertura; un valore diverso
      // (compreso 0) è un override esplicito dell'utente.
      mortgage_balance:
        property.mortgage_balance === automatic.get(property.label)
          ? ""
          : property.mortgage_balance,
      construction_year: property.construction_year,
      renovation_cost: property.renovation_cost,
      renovation_uplift_percent: property.renovation_uplift_percent,
      renovation_annual_rent_uplift: property.renovation_annual_rent_uplift,
    })),
  };
}

function validate(form: PropertyPortfolioRequest): string | null {
  if (
    !Number.isInteger(form.projection_years) ||
    form.projection_years < 0 ||
    form.projection_years > 100
  ) {
    return tr("L'orizzonte deve essere un numero intero fra 0 e 100 anni.");
  }
  const revaluation = parseDecimal(form.annual_revaluation_percent);
  if (revaluation === null || revaluation <= -100 || revaluation > 1000) {
    return tr(
      "La rivalutazione annua deve essere un numero maggiore di -100% e al massimo 1000%.",
    );
  }
  const inflation = parseDecimal(form.inflation_percent);
  if (inflation === null || inflation <= -100 || inflation > 1000) {
    return tr(
      "L'inflazione annua deve essere un numero maggiore di -100% e al massimo 1000%.",
    );
  }
  for (const property of form.properties) {
    const current = parseDecimal(property.current_value);
    if (current === null || current < 0) {
      return tr(
        'Il valore attuale di "{name}" manca o non è valido: aggiorna la voce patrimoniale nel vault.',
        { name: property.label },
      );
    }
    for (const [label, value] of [
      [tr("Prezzo di acquisto"), property.purchase_price],
      [tr("Canone annuo"), property.annual_rent],
      [tr("Spese annue"), property.annual_expenses],
      [tr("Mutuo residuo"), property.mortgage_balance],
      [tr("Costo ristrutturazione"), property.renovation_cost],
      [tr("Aumento canone annuo"), property.renovation_annual_rent_uplift],
    ] as const) {
      if (value.trim() === "") continue;
      const parsed = parseDecimal(value);
      if (parsed === null || parsed < 0) {
        return tr('{field} di "{name}" non valido: usa un numero non negativo.', {
          field: label,
          name: property.label,
        });
      }
    }
    if (property.purchase_date.trim() !== "" && !/^\d{2}\/\d{2}\/\d{4}$/.test(property.purchase_date.trim())) {
      return tr('La data di acquisto di "{name}" deve essere nel formato gg/mm/aaaa.', {
        name: property.label,
      });
    }
    if (
      property.construction_year !== null &&
      (!Number.isInteger(property.construction_year) ||
        property.construction_year < 1800 ||
        property.construction_year > 2100)
    ) {
      return tr("L'anno di costruzione deve essere fra 1800 e 2100.");
    }
    if (property.renovation_uplift_percent.trim() !== "") {
      const uplift = parseDecimal(property.renovation_uplift_percent);
      if (uplift === null || uplift <= -100 || uplift > 1000) {
        return tr(
          'La rivalutazione attesa di "{name}" deve essere maggiore di -100% e al massimo 1000%.',
          { name: property.label },
        );
      }
    }
  }
  return null;
}

function Field({
  label,
  value,
  onChange,
  placeholder,
  numeric = false,
}: {
  label: string;
  value: string | number;
  onChange: (value: string) => void;
  placeholder?: string;
  numeric?: boolean;
}) {
  return (
    <label>
      <span className="label">{label}</span>
      <input
        className={`field mt-1 h-8 w-full ${numeric ? "text-right" : ""}`}
        inputMode={numeric ? "decimal" : "text"}
        placeholder={placeholder}
        value={value}
        onChange={(event) => onChange(event.target.value)}
      />
    </label>
  );
}

function Metric({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div>
      <div className="label">{label}</div>
      <div className="mt-1 text-[13px]">{children}</div>
    </div>
  );
}

function amount(value: MoneyDto | null, privacy: boolean) {
  return value ? <Money value={value} privacy={privacy} /> : <span className="text-muted">—</span>;
}

function text(value: string | null | undefined) {
  return value ?? <span className="text-muted">—</span>;
}

function PropertyResult({
  item,
  privacy,
  projectionYears,
}: {
  item: PropertyPortfolioHoldingDto;
  privacy: boolean;
  projectionYears: number;
}) {
  return (
    <section className="mt-4 rounded-lg border border-line p-4">
      <header className="flex flex-wrap items-baseline justify-between gap-2 border-b border-line pb-2">
        <h3 className="text-[14px] font-semibold">{item.label}</h3>
        <p className="text-[11px] text-muted">
          {item.value_source}
          {item.valued_on ? ` · ${item.valued_on}` : ""}
          {item.mortgage_source ? ` · ${item.mortgage_source}` : ""}
        </p>
      </header>

      <div className="mt-3 grid grid-cols-2 gap-3 md:grid-cols-4 xl:grid-cols-6">
        <Metric label={tr("Valore attuale")}>{amount(item.current_value, privacy)}</Metric>
        <Metric label={tr("Prezzo di acquisto")}>
          {item.purchase_price ? (
            amount(item.purchase_price, privacy)
          ) : (
            <span className="text-muted">{tr("Non registrato")}</span>
          )}
        </Metric>
        <Metric label={tr("Valore proiettato fra {n} anni", { n: projectionYears })}>
          {amount(item.projected_value, privacy)}
        </Metric>
        <Metric label={tr("Valore reale proiettato")}>
          {amount(item.real_projected_value, privacy)}
        </Metric>
        <Metric label={tr("Equity netta")}>{amount(item.equity, privacy)}</Metric>
        <Metric label={tr("Equity proiettata")}>
          {amount(item.projected_equity, privacy)}
        </Metric>
        <Metric label={tr("Mutuo residuo")}>{amount(item.mortgage_balance, privacy)}</Metric>
        <Metric label={tr("Rivalutazione cumulata")}>{item.cumulative_revaluation}</Metric>
        <Metric label={tr("LTV")}>{text(item.ltv)}</Metric>
        <Metric label={tr("Quota patrimonio")}>{text(item.share_of_net_worth)}</Metric>
        <Metric label={tr("Quota liquidità")}>{text(item.share_of_liquid_assets)}</Metric>
        <Metric label={tr("Plusvalenza")}>{amount(item.value_gain, privacy)}</Metric>
        <Metric label={tr("Rendimento lordo")}>
          {item.gross_yield ?? <span className="text-muted">{tr("Non calcolabile")}</span>}
        </Metric>
        <Metric label={tr("Rendimento netto da locazione")}>
          {item.net_yield ?? <span className="text-muted">{tr("Non calcolabile")}</span>}
        </Metric>
        <Metric label={tr("Reddito operativo netto")}>
          {amount(item.net_operating_income, privacy)}
        </Metric>
        <Metric label={tr("Rivalutazione annua composta")}>
          {text(item.revaluation_cagr)}
        </Metric>
        <Metric label={tr("Età immobile")}>
          {item.age_years === null ? "—" : tr("{n} anni", { n: item.age_years })}
        </Metric>
      </div>

      <div className="mt-4 border-t border-line pt-3">
        <h4 className="text-[12px] font-semibold">{tr("Scenario ristrutturazione")}</h4>
        <div className="mt-2 grid grid-cols-2 gap-3 md:grid-cols-3 xl:grid-cols-6">
          <Metric label={tr("Costo ristrutturazione")}>
            {amount(item.renovation.cost, privacy)}
          </Metric>
          <Metric label={tr("Rivalutazione attesa %")}>
            {text(item.renovation.expected_uplift)}
          </Metric>
          <Metric label={tr("Valore dopo ristrutturazione")}>
            {amount(item.renovation.value_after, privacy)}
          </Metric>
          <Metric label={tr("Valore proiettato dopo intervento")}>
            {amount(item.projected_value_with_renovation, privacy)}
          </Metric>
          <Metric label={tr("Beneficio netto proiettato")}>
            {amount(item.renovation_net_benefit, privacy)}
          </Metric>
          <Metric label={tr("Valore creato")}>
            {amount(item.renovation.value_created, privacy)}
          </Metric>
          <Metric label={tr("ROI intervento")}>{text(item.renovation.roi)}</Metric>
          <Metric label={tr("Anni di rientro")}>
            {item.renovation.payback_years === null
              ? "—"
              : tr("{n} anni", { n: item.renovation.payback_years })}
          </Metric>
        </div>
        {item.renovation.reasons.length > 0 && (
          <ul className="mt-2 space-y-1 text-[11px] text-warn">
            {item.renovation.reasons.map((reason) => (
              <li key={reason} className="flex items-start gap-1.5">
                <Icon name="alert" size={12} />
                {reason}
              </li>
            ))}
          </ul>
        )}
      </div>

      {(item.missing.length > 0 || item.notes.length > 0) && (
        <div className="mt-3 space-y-1 text-[11px]">
          {item.missing.map((reason) => (
            <p key={reason} className="flex items-start gap-1.5 text-warn">
              <Icon name="alert" size={12} />
              {reason}
            </p>
          ))}
          {item.notes.map((note) => (
            <p key={note} className="text-muted">
              {note}
            </p>
          ))}
        </div>
      )}
    </section>
  );
}

export function PropertyAnalysisPanel({
  bundle,
  privacy,
  initialResult = null,
}: {
  bundle: DemoBundle;
  privacy: boolean;
  initialResult?: PropertyPortfolioDto | null;
}) {
  const [form, setForm] = useState<PropertyPortfolioRequest>(() => defaults(bundle));
  const [result, setResult] = useState<PropertyPortfolioDto | null>(initialResult);
  const [busy, setBusy] = useState(
    initialResult === null && form.properties.length > 0,
  );
  const [error, setError] = useState<string | null>(
    form.properties.length === 0
      ? tr(
          'Nessun immobile presente nell\'archivio. Aggiungi una voce patrimoniale di tipo "Immobile" per calcolare valore, proiezione ed equity.',
        )
      : null,
  );
  const [saved, setSaved] = useState<string | null>(null);

  useEffect(() => {
    if (initialResult !== null || form.properties.length === 0) return;
    let active = true;
    async function start() {
      let next = defaults(bundle);
      try {
        const config = await loadPropertyConfig();
        if (config) next = mergeConfig(next, config);
      } catch {
        if (active) {
          setError(
            tr(
              "Configurazione immobiliare non leggibile: uso i parametri predefiniti senza salvare.",
            ),
          );
        }
      }
      if (!active) return;
      setForm(next);
      if (next.properties.length === 0) return;
      setBusy(true);
      try {
        const value = await runPropertyPortfolioAnalysis(next);
        if (active) setResult(value);
      } catch (cause) {
        if (active) {
          setError(
            cause instanceof Error
              ? cause.message
              : tr("Analisi immobiliare non riuscita."),
          );
        }
      } finally {
        if (active) setBusy(false);
      }
    }
    void start();
    return () => {
      active = false;
    };
    // Il pannello carica la configurazione una volta per apertura della schermata.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  function update<K extends keyof PropertyPortfolioRequest>(
    key: K,
    value: PropertyPortfolioRequest[K],
  ) {
    setForm((current) => ({ ...current, [key]: value }));
    setSaved(null);
  }

  function updateProperty(
    index: number,
    key: keyof PropertyPortfolioHoldingRequest,
    value: string | number | null,
  ) {
    setForm((current) => ({
      ...current,
      properties: current.properties.map((property, position) =>
        position === index ? { ...property, [key]: value } : property,
      ),
    }));
    setSaved(null);
  }

  async function calculate(persist: boolean) {
    if (form.properties.length === 0) return;
    const invalid = validate(form);
    if (invalid) {
      setResult(null);
      setSaved(null);
      setError(invalid);
      return;
    }
    setBusy(true);
    setError(null);
    setSaved(null);
    try {
      const value = await runPropertyPortfolioAnalysis(form);
      setResult(value);
      if (persist) {
        try {
          await savePropertyConfig(configFrom(form, bundle));
          setSaved(tr("Configurazione immobiliare salvata nell'archivio."));
        } catch (cause) {
          setError(
            cause instanceof Error
              ? cause.message
              : tr("Salvataggio della configurazione immobiliare non riuscito."),
          );
        }
      }
    } catch (cause) {
      setResult(null);
      setError(
        cause instanceof Error
          ? cause.message
          : tr("Analisi immobiliare non riuscita."),
      );
    } finally {
      setBusy(false);
    }
  }

  return (
    <Card
      className="col-span-12"
      title={tr("Analisi immobiliare")}
      hint={tr(
        "Valori letti dal vault, proiezione nominale e reale, equity, incidenza e ristrutturazione. Le assunzioni vengono salvate nell'archivio.",
      )}
    >
      {form.properties.length === 0 ? (
        <p role="status" className="flex items-start gap-1.5 text-[12px] text-warn">
          <Icon name="alert" size={13} />
          {tr(
            'Nessun immobile presente nell\'archivio. Aggiungi una voce patrimoniale di tipo "Immobile" per calcolare valore, proiezione ed equity.',
          )}
        </p>
      ) : (
        <>
          <div className="mb-3 grid grid-cols-2 gap-3 rounded-lg border border-line p-3 text-[12px] md:grid-cols-4">
            <Metric label={tr("Patrimonio netto del vault")}>
              {amount(bundle.wealth.net_worth.net, privacy)}
            </Metric>
            <Metric label={tr("Liquidità del vault")}>
              {amount(bundle.wealth.net_worth.liquid, privacy)}
            </Metric>
            <Metric label={tr("Immobili nel vault")}>{form.properties.length}</Metric>
            <Metric label={tr("Data del vault")}>{bundle.wealth.as_of}</Metric>
          </div>

          <div className="grid grid-cols-2 gap-3 md:grid-cols-3 xl:grid-cols-6">
            <Field
              label={tr("Orizzonte (anni)")}
              value={form.projection_years}
              onChange={(value) => update("projection_years", Number(value) || 0)}
              numeric
            />
            <Field
              label={tr("Rivalutazione annua %")}
              value={form.annual_revaluation_percent}
              onChange={(value) => update("annual_revaluation_percent", value)}
              numeric
            />
            <Field
              label={tr("Inflazione annua %")}
              value={form.inflation_percent}
              onChange={(value) => update("inflation_percent", value)}
              numeric
            />
            <div className="flex items-end">
              <button
                type="button"
                className="btn h-8 w-full text-[12px]"
                disabled={busy}
                onClick={() => void calculate(true)}
              >
                {busy ? tr("Calcolo…") : tr("Calcola e salva")}
              </button>
            </div>
            <div className="flex items-end">
              <button
                type="button"
                className="btn btn-ghost h-8 w-full text-[12px]"
                disabled={busy}
                onClick={() => void calculate(false)}
              >
                {tr("Ricalcola senza salvare")}
              </button>
            </div>
          </div>

          <details className="mt-4 rounded-lg border border-line p-3">
            <summary className="cursor-pointer text-[12px] font-semibold">
              {tr("Dati immobili (modificabili)")}
            </summary>
            <p className="mt-1 text-[11px] text-muted">
              {tr(
                "Valore attuale, fonte e data arrivano dal vault e non sono modificabili qui. Prezzo di acquisto, mutuo e ristrutturazione sono assunzioni salvate nell'archivio; i campi vuoti restano non calcolabili, senza inventare valori.",
              )}{" "}
              {tr(
                "Mutuo: vuoto usa il prestito trovato nel vault, 0 lo azzera; un altro valore è un override salvato.",
              )}
            </p>
            {form.properties.map((property, index) => (
              <div key={`${property.label}-${index}`} className="mt-3 border-t border-line pt-3">
                <div className="flex flex-wrap items-baseline justify-between gap-2">
                  <strong className="text-[13px]">{property.label}</strong>
                  <span className="text-[11px] text-muted">
                    {amount(
                      {
                        minor: Math.round((parseDecimal(property.current_value) ?? 0) * 100),
                        currency: "EUR",
                        text: `${property.current_value} €`,
                      },
                      privacy,
                    )}
                    {property.value_source ? ` · ${property.value_source}` : ""}
                    {property.valued_on ? ` · ${property.valued_on}` : ""}
                  </span>
                </div>
                {property.mortgage_source && (
                  <p className="mt-1 text-[11px] text-muted">
                    {tr("Mutuo trovato nel vault: {name}. Puoi correggerlo o azzerarlo.", {
                      name: property.mortgage_source,
                    })}
                  </p>
                )}
                <div className="mt-2 grid grid-cols-2 gap-3 md:grid-cols-3 xl:grid-cols-5">
                  <Field
                    label={tr("Prezzo di acquisto")}
                    value={property.purchase_price}
                    onChange={(value) => updateProperty(index, "purchase_price", value)}
                    numeric
                  />
                  <Field
                    label={tr("Data di acquisto")}
                    value={property.purchase_date}
                    onChange={(value) => updateProperty(index, "purchase_date", value)}
                    placeholder={tr("gg/mm/aaaa")}
                  />
                  <Field
                    label={tr("Mutuo residuo")}
                    value={property.mortgage_balance}
                    onChange={(value) => updateProperty(index, "mortgage_balance", value)}
                    numeric
                  />
                  <Field
                    label={tr("Costo ristrutturazione")}
                    value={property.renovation_cost}
                    onChange={(value) => updateProperty(index, "renovation_cost", value)}
                    numeric
                  />
                  <Field
                    label={tr("Rivalutazione attesa %")}
                    value={property.renovation_uplift_percent}
                    onChange={(value) =>
                      updateProperty(index, "renovation_uplift_percent", value)
                    }
                    numeric
                  />
                  <Field
                    label={tr("Canone annuo")}
                    value={property.annual_rent}
                    onChange={(value) => updateProperty(index, "annual_rent", value)}
                    numeric
                  />
                  <Field
                    label={tr("Spese annue")}
                    value={property.annual_expenses}
                    onChange={(value) => updateProperty(index, "annual_expenses", value)}
                    numeric
                  />
                  <Field
                    label={tr("Anno di costruzione")}
                    value={property.construction_year ?? ""}
                    onChange={(value) =>
                      updateProperty(
                        index,
                        "construction_year",
                        value.trim() === "" ? null : Number(value) || null,
                      )
                    }
                    numeric
                  />
                  <Field
                    label={tr("Aumento canone annuo")}
                    value={property.renovation_annual_rent_uplift}
                    onChange={(value) =>
                      updateProperty(index, "renovation_annual_rent_uplift", value)
                    }
                    numeric
                  />
                </div>
              </div>
            ))}
          </details>

          {error && (
            <p role="alert" className="mt-3 flex items-start gap-1.5 text-[12px] text-neg">
              <Icon name="alert" size={13} />
              {error}
            </p>
          )}

          {saved && (
            <p role="status" className="mt-3 flex items-start gap-1.5 text-[12px] text-pos">
              <Icon name="check" size={13} />
              {saved}
            </p>
          )}

          {busy && !result && (
            <p role="status" className="mt-4 flex items-start gap-1.5 text-[12px] text-muted">
              <Icon name="analysis" size={13} />
              {tr("Analisi in corso…")}
            </p>
          )}

          {result && (
            <div className="mt-5 border-t border-line pt-4">
              {result.valued_count === 0 && (
                <p role="alert" className="mb-3 flex items-start gap-1.5 text-[12px] text-warn">
                  <Icon name="alert" size={13} />
                  {tr(
                    "Nessun immobile ha un valore positivo nel vault: la proiezione non è calcolabile.",
                  )}
                </p>
              )}
              <div className="grid grid-cols-2 gap-5 md:grid-cols-4">
                <Stat
                  label={tr("Totale immobili")}
                  value={amount(result.total_current_value, privacy)}
                  note={tr("{n} immobili, {v} con valore", {
                    n: result.property_count,
                    v: result.valued_count,
                  })}
                />
                <Stat
                  label={tr("Totale proiettato nominale")}
                  value={amount(result.total_projected_value, privacy)}
                  note={tr("Orizzonte {n} anni, rivalutazione {rate}", {
                    n: result.projection_years,
                    rate: result.annual_revaluation,
                  })}
                />
                <Stat
                  label={tr("Totale proiettato reale")}
                  value={amount(result.total_real_projected_value, privacy)}
                  note={tr("Al netto dell'inflazione {rate}", {
                    rate: result.inflation,
                  })}
                />
                <Stat
                  label={tr("Equity totale")}
                  value={amount(result.total_equity, privacy)}
                  note={tr("Mutuo residuo: {value}", {
                    value: privacy ? "•••••" : result.total_mortgage.text,
                  })}
                />
              </div>

              <div className="mt-4 grid grid-cols-2 gap-3 md:grid-cols-3 xl:grid-cols-6">
                <Metric label={tr("Equity proiettata")}>
                  {amount(result.total_projected_equity, privacy)}
                </Metric>
                <Metric label={tr("Incidenza sul patrimonio")}>
                  {text(result.share_of_net_worth)}
                </Metric>
                <Metric label={tr("Rivalutazione cumulata")}>
                  {result.cumulative_revaluation}
                </Metric>
                <Metric label={tr("Costo ristrutturazioni")}>
                  {amount(result.total_renovation_cost, privacy)}
                </Metric>
                <Metric label={tr("Beneficio netto ristrutturazioni")}>
                  {amount(result.total_renovation_net_benefit, privacy)}
                </Metric>
                <Metric label={tr("Totale proiettato dopo interventi")}>
                  {amount(result.total_projected_value_with_renovation, privacy)}
                </Metric>
                <Metric label={tr("Incidenza sulla liquidità")}>
                  {text(result.share_of_liquid_assets)}
                </Metric>
                <Metric label={tr("Canoni annui")}>
                  {amount(result.total_annual_rent, privacy)}
                </Metric>
                <Metric label={tr("Reddito operativo netto")}>
                  {amount(result.total_noi, privacy)}
                </Metric>
                <Metric label={tr("Spese annue")}>
                  {amount(result.total_annual_expenses, privacy)}
                </Metric>
                <Metric label={tr("Rendimento netto aggregato")}>
                  {result.total_net_yield ?? (
                    <span className="text-muted">{tr("Non calcolabile")}</span>
                  )}
                </Metric>
                <Metric label={tr("Rendimento lordo aggregato")}>
                  {result.total_gross_yield ?? (
                    <span className="text-muted">{tr("Non calcolabile")}</span>
                  )}
                </Metric>
              </div>

              {result.properties.map((item) => (
                <PropertyResult
                  key={item.label}
                  item={item}
                  privacy={privacy}
                  projectionYears={result.projection_years}
                />
              ))}

              {result.warnings.length > 0 && (
                <ul className="mt-4 space-y-1 text-[11px] text-warn">
                  {result.warnings.map((warning) => (
                    <li key={warning} className="flex items-start gap-1.5">
                      <Icon name="alert" size={12} />
                      {warning}
                    </li>
                  ))}
                </ul>
              )}

              <details className="mt-3 border-t border-line pt-3">
                <summary className="cursor-pointer text-[12px] font-semibold">
                  {tr("Assunzioni e fonti")}
                </summary>
                <ul className="mt-2 space-y-1 text-[11px] leading-relaxed text-muted">
                  {result.assumptions.map((assumption) => (
                    <li key={assumption}>{assumption}</li>
                  ))}
                </ul>
              </details>
            </div>
          )}
        </>
      )}
    </Card>
  );
}
