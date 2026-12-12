// Widget di Cifra per iOS.
//
// Legge lo snapshot che l'app scrive nel contenitore condiviso (App Group) e
// non tocca mai l'archivio cifrato. I colori sono semantici (.primary,
// .secondary, Color(.systemBackground)): chiaro, scuro e vetro tinto li
// cambiano da soli, senza colori fissi.
//
// L'App Group non è un requisito: con un Apple ID gratuito (Sideloadly) il
// contenitore non esiste, `containerURL` restituisce nil e il widget mostra
// «Apri Cifra». Nessuna capability, quindi nessun errore di firma.
import SwiftUI
import WidgetKit

let appGroup = "group.it.cifra.mobile"
let snapshotName = "widget/snapshot.json"

struct WidgetAccount: Codable, Identifiable {
    let id: String
    let name: String
    let balance_minor: Int64
    let balance_text: String
}

struct WidgetHolding: Codable {
    let name: String
    let kind: String
    let value_minor: Int64
    let weight: String
}

struct WidgetPoint: Codable {
    let date: String
    let value_minor: Int64
}

struct WidgetPortfolio: Codable {
    let value_minor: Int64
    let value_text: String
    let cost_minor: Int64
    let gain_minor: Int64
    let gain_text: String
    let gain_pct: String
    let holdings: [WidgetHolding]
    let series: [WidgetPoint]
    let empty: Bool
}

struct WidgetSnapshot: Codable {
    let version: Int
    let generated_at: String
    let as_of: String
    let currency: String
    let liquidity_total_minor: Int64
    let liquidity_total_text: String
    let accounts: [WidgetAccount]
    let selected: [String]
    let portfolio: WidgetPortfolio
}

enum SnapshotStore {
    /// Cartella condivisa, se questa firma la prevede. Con un profilo gratuito
    /// `containerURL` restituisce nil: si esce con nil, senza errori.
    static func sharedContainer() -> URL? {
        FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: appGroup)
    }

    /// Snapshot pronto, oppure nil: il widget lo dice invece di inventare numeri.
    static func load() -> WidgetSnapshot? {
        guard let container = sharedContainer() else { return nil }
        guard
            let data = try? Data(contentsOf: container.appendingPathComponent(snapshotName))
        else { return nil }
        guard let snapshot = try? JSONDecoder().decode(WidgetSnapshot.self, from: data)
        else { return nil }
        // Una versione futura non si interpreta: meglio il segnaposto.
        guard snapshot.version <= 1 else { return nil }
        return snapshot
    }
}

struct Entry: TimelineEntry {
    let date: Date
    let snapshot: WidgetSnapshot?
}

struct Provider: TimelineProvider {
    func placeholder(in context: Context) -> Entry {
        Entry(date: Date(), snapshot: nil)
    }

    func getSnapshot(in context: Context, completion: @escaping (Entry) -> Void) {
        completion(Entry(date: Date(), snapshot: SnapshotStore.load()))
    }

    func getTimeline(in context: Context, completion: @escaping (Timeline<Entry>) -> Void) {
        let entry = Entry(date: Date(), snapshot: SnapshotStore.load())
        let next = Calendar.current.date(byAdding: .minute, value: 15, to: Date()) ?? Date()
        completion(Timeline(entries: [entry], policy: .after(next)))
    }
}

extension View {
    /// Vetro del widget: stesso codice per chiaro, scuro e tinto. Su iOS 17+
    /// usa il fondo di sistema, che iOS adatta al tema e alla modalità tinta.
    @ViewBuilder
    func widgetGlass() -> some View {
        if #available(iOS 17.0, *) {
            self.containerBackground(for: .widget) {
                ZStack {
                    Color(.systemBackground).opacity(0.72)
                    Rectangle().fill(.ultraThinMaterial).opacity(0.35)
                }
            }
        } else {
            self.background(Color(.systemBackground).opacity(0.82))
        }
    }
}

struct AccountRow: View {
    let account: WidgetAccount
    var body: some View {
        HStack(alignment: .firstTextBaseline) {
            Text(account.name)
                .font(.caption)
                .foregroundStyle(.secondary)
                .lineLimit(1)
            Spacer(minLength: 6)
            Text(account.balance_text)
                .font(.caption.weight(.semibold))
                .monospacedDigit()
        }
    }
}

struct LiquidityView: View {
    let entry: Entry

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            Text("Liquidità")
                .font(.caption2.weight(.medium))
                .foregroundStyle(.secondary)
                .textCase(.uppercase)
            if let snapshot = entry.snapshot {
                Text(snapshot.liquidity_total_text)
                    .font(.system(size: 22, weight: .bold, design: .rounded))
                    .monospacedDigit()
                    .lineLimit(1)
                    .minimumScaleFactor(0.6)
                ForEach(snapshot.accounts.prefix(3)) { account in
                    AccountRow(account: account)
                }
                Spacer(minLength: 0)
                Text("Totale di tutti i conti")
                    .font(.system(size: 9))
                    .foregroundStyle(.tertiary)
                    .lineLimit(1)
            } else {
                Text("Apri Cifra")
                    .font(.headline)
                Text("I saldi arrivano dal telefono, non dal cloud.")
                    .font(.caption2)
                    .foregroundStyle(.secondary)
                Spacer(minLength: 0)
                Text("Il widget legge i dati solo se la firma include l'App Group.")
                    .font(.system(size: 9))
                    .foregroundStyle(.tertiary)
                    .lineLimit(2)
            }
        }
        .widgetURL(URL(string: "cifra://capture?source=widget_portfolio"))
        .widgetGlass()
    }
}

struct HoldingRow: View {
    let holding: WidgetHolding

    private var share: Double {
        (Double(holding.weight) ?? 0).clamped(to: 0...1)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            HStack {
                Text(holding.name)
                    .font(.caption)
                    .lineLimit(1)
                Spacer(minLength: 6)
                Text("\(Int((share * 100).rounded()))%")
                    .font(.caption2)
                    .monospacedDigit()
                    .foregroundStyle(.secondary)
            }
            GeometryReader { proxy in
                Capsule()
                    .fill(.secondary.opacity(0.18))
                    .overlay(alignment: .leading) {
                        Capsule()
                            .fill(.tint)
                            .frame(width: max(2, proxy.size.width * share))
                    }
            }
            .frame(height: 3)
        }
    }
}

struct PortfolioView: View {
    @Environment(\.widgetFamily) private var family
    let entry: Entry

    private var limit: Int {
        family == .systemLarge || family == .systemExtraLarge ? 5 : 2
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack {
                Text("Portafoglio")
                    .font(.caption2.weight(.medium))
                    .foregroundStyle(.secondary)
                    .textCase(.uppercase)
                Spacer()
                if let snapshot = entry.snapshot, let trend = Self.trend(snapshot) {
                    Text(trend)
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                        .monospacedDigit()
                }
            }
            if let snapshot = entry.snapshot {
                Text(snapshot.portfolio.value_text)
                    .font(.system(size: family == .systemMedium ? 24 : 30, weight: .bold, design: .rounded))
                    .monospacedDigit()
                    .lineLimit(1)
                    .minimumScaleFactor(0.6)
                Text("\(snapshot.portfolio.gain_text)  \(snapshot.portfolio.gain_pct)")
                    .font(.caption)
                    .foregroundStyle(.green)
                    .lineLimit(1)
                ForEach(snapshot.portfolio.holdings.prefix(limit), id: \.name) { holding in
                    HoldingRow(holding: holding)
                }
                Spacer(minLength: 0)
                Text("Aggiornato al \(snapshot.as_of)")
                    .font(.system(size: 9))
                    .foregroundStyle(.tertiary)
            } else {
                Text("Apri Cifra")
                    .font(.headline)
                Text("Il portafoglio arriva dallo snapshot sul telefono.")
                    .font(.caption2)
                    .foregroundStyle(.secondary)
                Spacer(minLength: 0)
                Text("Il widget legge i dati solo se la firma include l'App Group.")
                    .font(.system(size: 9))
                    .foregroundStyle(.tertiary)
                    .lineLimit(2)
            }
        }
        .widgetURL(URL(string: "cifra://capture?source=widget_portfolio"))
        .widgetGlass()
    }

    /// Differenza fra il primo e l'ultimo punto della serie breve.
    static func trend(_ snapshot: WidgetSnapshot) -> String? {
        guard let first = snapshot.portfolio.series.first,
              let last = snapshot.portfolio.series.last,
              first.value_minor != 0
        else { return nil }
        let delta = Double(last.value_minor - first.value_minor) / 100
        let sign = delta > 0 ? "+" : ""
        return "\(sign)\(String(format: "%.0f", delta)) € / 6 sett."
    }
}

struct LiquidityWidget: Widget {
    let kind = "CifraLiquidity"

    var body: some WidgetConfiguration {
        StaticConfiguration(kind: kind, provider: Provider()) { entry in
            LiquidityView(entry: entry)
        }
        .configurationDisplayName("Liquidità")
        .description("I conti che scegli e il totale di tutta la liquidità.")
        .supportedFamilies([.systemSmall])
    }
}

struct PortfolioWidget: Widget {
    let kind = "CifraPortfolio"

    var body: some WidgetConfiguration {
        StaticConfiguration(kind: kind, provider: Provider()) { entry in
            PortfolioView(entry: entry)
        }
        .configurationDisplayName("Portafoglio")
        .description("Valore, guadagno e composizione del portafoglio.")
        .supportedFamilies([.systemMedium, .systemLarge, .systemExtraLarge])
    }
}

@main
struct CifraWidgets: WidgetBundle {
    var body: some Widget {
        LiquidityWidget()
        PortfolioWidget()
    }
}

extension Double {
    func clamped(to range: ClosedRange<Double>) -> Double {
        min(max(self, range.lowerBound), range.upperBound)
    }
}
