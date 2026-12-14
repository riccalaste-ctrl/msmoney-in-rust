import SwiftUI
import WidgetKit

/// Portafoglio: timeline di un'ora, con il pulsante che ricarica subito.
struct PortfolioProvider: TimelineProvider {
    func placeholder(in context: Context) -> SnapshotEntry {
        SnapshotEntry(date: Date(), snapshot: nil, updated: nil)
    }

    func getSnapshot(in context: Context, completion: @escaping (SnapshotEntry) -> Void) {
        completion(makeEntry())
    }

    func getTimeline(in context: Context, completion: @escaping (Timeline<SnapshotEntry>) -> Void) {
        let entry = makeEntry()
        completion(Timeline(entries: [entry], policy: .after(Date().addingTimeInterval(60 * 60))))
    }
}

struct PortfolioWidgetView: View {
    @Environment(\.widgetFamily) private var family
    let entry: SnapshotEntry

    private var limit: Int {
        family == .systemMedium ? 2 : 5
    }

    private var valueSize: CGFloat {
        family == .systemMedium ? 26 : 34
    }

    var body: some View {
        VStack(alignment: .leading, spacing: family == .systemMedium ? 4 : 7) {
            HStack(spacing: 4) {
                Text("Portafoglio")
                    .font(.system(size: 11, weight: .semibold))
                    .foregroundStyle(.secondary)
                Spacer(minLength: 0)
                if let snapshot = entry.snapshot, !snapshot.portfolio.empty {
                    Text(snapshot.portfolio.gainPct)
                        .font(.system(size: 11, weight: .semibold, design: .rounded))
                        .foregroundStyle(snapshot.portfolio.gainMinor >= 0 ? CifraTheme.positive : CifraTheme.negative)
                }
                RefreshButton()
            }

            if let portfolio = entry.snapshot?.portfolio, !portfolio.empty {
                MoneyText(text: portfolio.valueText, size: valueSize)
                HStack(spacing: 6) {
                    Text(portfolio.gainText)
                        .font(.system(size: 11, weight: .semibold, design: .rounded))
                        .foregroundStyle(portfolio.gainMinor >= 0 ? CifraTheme.positive : CifraTheme.negative)
                    Spacer(minLength: 0)
                    Sparkline(points: portfolio.series.map(\.valueMinor))
                        .frame(width: 90, height: 18)
                }

                Spacer(minLength: 2)

                ForEach(Array(portfolio.holdings.prefix(limit)), id: \.name) { holding in
                    VStack(alignment: .leading, spacing: 2) {
                        HStack(spacing: 4) {
                            Text(holding.name)
                                .font(.system(size: 11))
                                .lineLimit(1)
                            Spacer(minLength: 2)
                            Text(holding.valueTextOrCompact)
                                .font(.system(size: 10, weight: .semibold, design: .rounded))
                                .foregroundStyle(.secondary)
                                .lineLimit(1)
                            Text("\(Int((holding.share * 100).rounded()))%")
                                .font(.system(size: 9))
                                .foregroundStyle(.secondary)
                                .frame(width: 28, alignment: .trailing)
                        }
                        WeightBar(share: holding.share)
                    }
                }
            } else {
                Spacer(minLength: 0)
                Text(entry.snapshot == nil ? "Apri Cifra" : "Nessuna posizione")
                    .font(.system(size: 20, weight: .bold))
                Text(entry.snapshot == nil
                     ? "I widget leggono lo snapshot dell'app."
                     : "Aggiungi titoli e lotti nell'archivio.")
                    .font(.system(size: 10))
                    .foregroundStyle(.secondary)
                    .lineLimit(2)
                Spacer(minLength: 0)
            }

            HStack {
                UpdateFooter(date: entry.updated)
                Spacer(minLength: 0)
                if family != .systemMedium {
                    Text("Valore di mercato")
                        .font(.system(size: 9))
                        .foregroundStyle(.secondary)
                }
            }
        }
        .containerBackground(for: .widget) {
            Rectangle().fill(.thinMaterial)
        }
        .widgetURL(URL(string: "cifra://portfolio"))
    }
}

private extension WidgetHolding {
    var valueTextOrCompact: String {
        SnapshotStore.compact(valueMinor)
    }
}

struct CifraPortfolioWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: "CifraPortfolio", provider: PortfolioProvider()) { entry in
            PortfolioWidgetView(entry: entry)
        }
        .configurationDisplayName("Portafoglio")
        .description("Valore, andamento e composizione del portafoglio.")
        .supportedFamilies([.systemMedium, .systemLarge, .systemExtraLarge])
    }
}
