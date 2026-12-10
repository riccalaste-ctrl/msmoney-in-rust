import { tr } from "../lib/i18n";
import type { Locale } from "../lib/i18n";
import { Tavola } from "../components/EditorialTemplates";
import {
  DENSITY_VALUES,
  DATE_STYLE_VALUES,
  NUMBER_STYLE_VALUES,
  TEXT_SIZE_VALUES,
  THEME_VALUES,
  dateStylePattern,
  numberStylePattern,
  type DateStyle,
  type Density,
  type NumberStyle,
  type TextSize,
  type Theme,
} from "../lib/preferences";
import { formatDateWith, formatNumberWith } from "../lib/format";

export interface AppearanceProps {
  theme: Theme;
  onTheme: (theme: Theme) => void;
  density: Density;
  onDensity: (density: Density) => void;
  textSize: TextSize;
  onTextSize: (size: TextSize) => void;
  dateStyle: DateStyle;
  onDateStyle: (style: DateStyle) => void;
  numberStyle: NumberStyle;
  onNumberStyle: (style: NumberStyle) => void;
  locale: Locale;
}

const THEME_LABELS: Record<Theme, string> = {
  light: "Chiaro",
  dark: "Scuro",
  system: "Segui il sistema",
};

const DENSITY_LABELS: Record<Density, string> = {
  comfortable: "Ampia",
  compact: "Compatta",
};

const TEXT_SIZE_LABELS: Record<TextSize, string> = {
  normal: "Normale",
  large: "Grande",
  xlarge: "Molto grande",
};

const DATE_STYLE_LABELS: Record<DateStyle, string> = {
  it: "Giorno prima",
  iso: "Anno prima",
  long: "In lettere",
};

const NUMBER_STYLE_LABELS: Record<NumberStyle, string> = {
  it: "1.234,56",
  en: "1,234.56",
};

function Group({
  title,
  hint,
  children,
}: {
  title: string;
  hint: string;
  children: React.ReactNode;
}) {
  return (
    <section className="mb-6" aria-label={title}>
      <h2 className="mb-1">{title}</h2>
      <p className="mb-2 text-[12px] leading-relaxed text-muted">{hint}</p>
      {children}
    </section>
  );
}

function Choice({
  testId,
  active,
  onClick,
  children,
}: {
  testId: string;
  active: boolean;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      className="ed-button"
      aria-pressed={active}
      data-appearance-option={testId}
      onClick={onClick}
    >
      {children}
    </button>
  );
}

/**
 * IMP-5 — «Aspetto». Modello T1 `Tavola`: i controlli a sinistra, l'anteprima
 * nel flusso di lettura e le regole a margine. Le scelte valgono subito e
 * restano su questo dispositivo.
 */
export function Appearance({
  theme,
  onTheme,
  density,
  onDensity,
  textSize,
  onTextSize,
  dateStyle,
  onDateStyle,
  numberStyle,
  onNumberStyle,
  locale,
}: AppearanceProps) {
  const previewDate = formatDateWith("2026-11-30", dateStyle, locale);
  const previewNumber = formatNumberWith(1234567.891, numberStyle, locale);
  const previewPercent = `${formatNumberWith(12.34, numberStyle, locale)} %`;

  return (
    <Tavola
      embedded
      title={tr("Aspetto")}
      question={tr("Come voglio leggere le cifre e le date?")}
      period={tr("Preferenze di questo dispositivo")}
      margin={
        <>
          <p data-appearance-summary="1">
            {tr("Tema {theme}, densità {density}, testo {size}.", {
              theme: tr(THEME_LABELS[theme]),
              density: tr(DENSITY_LABELS[density]),
              size: tr(TEXT_SIZE_LABELS[textSize]),
            })}
          </p>
          <p>
            {tr("Date {date}, numeri {number}.", {
              date: dateStylePattern(dateStyle),
              number: numberStylePattern(numberStyle),
            })}
          </p>
          <p>
            {tr(
              "Le preferenze restano su questo dispositivo: non entrano nell'archivio cifrato e non partono verso la rete.",
            )}
          </p>
        </>
      }
    >
      <div data-appearance-ready="1">
        <Group title={tr("Tema")} hint={tr("Il colore della superficie di lavoro.")}>
          <div className="flex flex-wrap gap-2">
            {THEME_VALUES.map((value) => (
              <Choice
                key={value}
                testId={`theme:${value}`}
                active={theme === value}
                onClick={() => onTheme(value)}
              >
                {tr(THEME_LABELS[value])}
              </Choice>
            ))}
          </div>
        </Group>

        <Group
          title={tr("Densità")}
          hint={tr("Quanto spazio lascia ogni riga di tabella.")}
        >
          <div className="flex flex-wrap gap-2">
            {DENSITY_VALUES.map((value) => (
              <Choice
                key={value}
                testId={`density:${value}`}
                active={density === value}
                onClick={() => onDensity(value)}
              >
                {tr(DENSITY_LABELS[value])}
              </Choice>
            ))}
          </div>
        </Group>

        <Group
          title={tr("Dimensione del testo")}
          hint={tr("Ingrandisce tutta l'interfaccia, non solo i titoli.")}
        >
          <div className="flex flex-wrap gap-2">
            {TEXT_SIZE_VALUES.map((value) => (
              <Choice
                key={value}
                testId={`textSize:${value}`}
                active={textSize === value}
                onClick={() => onTextSize(value)}
              >
                {tr(TEXT_SIZE_LABELS[value])}
              </Choice>
            ))}
          </div>
        </Group>

        <Group
          title={tr("Formato delle date")}
          hint={tr("Vale in ogni tabella e in ogni rendiconto.")}
        >
          <div className="flex flex-wrap gap-2">
            {DATE_STYLE_VALUES.map((value) => (
              <Choice
                key={value}
                testId={`dateStyle:${value}`}
                active={dateStyle === value}
                onClick={() => onDateStyle(value)}
              >
                {tr(DATE_STYLE_LABELS[value])} · {dateStylePattern(value)}
              </Choice>
            ))}
          </div>
        </Group>

        <Group
          title={tr("Formato dei numeri")}
          hint={tr("Separatore delle migliaia e dei decimali.")}
        >
          <div className="flex flex-wrap gap-2">
            {NUMBER_STYLE_VALUES.map((value) => (
              <Choice
                key={value}
                testId={`numberStyle:${value}`}
                active={numberStyle === value}
                onClick={() => onNumberStyle(value)}
              >
                {NUMBER_STYLE_LABELS[value]}
              </Choice>
            ))}
          </div>
        </Group>

        <section aria-label={tr("Anteprima")} data-appearance-preview="1">
          <h2 className="mb-2">{tr("Anteprima")}</h2>
          <table className="ed-lines">
            <caption className="text-[11px] text-muted">
              {tr("Le stesse cifre con le preferenze attive.")}
            </caption>
            <tbody>
              <tr>
                <th scope="row">{tr("Data")}</th>
                <td className="tnum" data-appearance-sample="date">
                  {previewDate}
                </td>
              </tr>
              <tr>
                <th scope="row">{tr("Numero")}</th>
                <td className="tnum" data-appearance-sample="number">
                  {previewNumber}
                </td>
              </tr>
              <tr>
                <th scope="row">{tr("Percentuale")}</th>
                <td className="tnum" data-appearance-sample="percent">
                  {previewPercent}
                </td>
              </tr>
            </tbody>
          </table>
        </section>
      </div>
    </Tavola>
  );
}
