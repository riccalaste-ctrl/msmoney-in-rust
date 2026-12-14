import SwiftUI
import WidgetKit

struct SnapshotEntry: TimelineEntry {
    let date: Date
    let snapshot: WidgetSnapshot?
    let updated: Date?
}

private func makeEntry() -> SnapshotEntry {
    let snapshot = SnapshotStore.load()
    return SnapshotEntry(
        date: Date(),
        snapshot: snapshot,
        updated: snapshot.flatMap(SnapshotStore.updatedAt)
    )
}

/// Liquidità: si riallinea a ogni salvataggio dell'archivio (l'app ricarica le
/// timeline) e comunque ogni 15 minuti.
struct LiquidityProvider: TimelineProvider {
    func placeholder(in context: Context) -> SnapshotEntry {
        SnapshotEntry(date: Date(), snapshot: nil, updated: nil)
    }

    func getSnapshot(in context: Context, completion: @escaping (SnapshotEntry) -> Void) {
        completion(makeEntry())
    }

    func getTimeline(in context: Context, completion: @escaping (Timeline<SnapshotEntry>) -> Void) {
        let entry = makeEntry()
        completion(Timeline(entries: [entry], policy: .after(Date().addingTimeInterval(15 * 60))))
    }
}

struct LiquidityWidgetView: View {
    @Environment(\.widgetFamily) private var family
    let entry: SnapshotEntry

    var body: some View {
        switch family {
        case .accessoryInline:
            inlineBody
        case .accessoryCircular:
            circularBody
        case .accessoryRectangular:
            rectangularBody
        default:
            smallBody
        }
    }

    private var inlineBody: some View {
        Text("Liquidità \(entry.snapshot?.liquidityTotalText ?? "—")")
    }

    private var circularBody: some View {
        ZStack {
            AccessoryWidgetBackground()
            VStack(spacing: 0) {
                Text(entry.snapshot.map { SnapshotStore.compact($0.liquidityTotalMinor) } ?? "—")
                    .font(.system(size: 13, weight: .bold, design: .rounded))
                    .minimumScaleFactor(0.5)
                    .widgetAccentable()
                Text("Liquidità")
                    .font(.system(size: 8))
                    .foregroundStyle(.secondary)
            }
            .padding(2)
        }
        .widgetURL(URL(string: "cifra://portfolio"))
    }

    private var rectangularBody: some View {
        VStack(alignment: .leading, spacing: 2) {
            HStack(spacing: 4) {
                Image(systemName: "eurosign.circle")
                Text("Liquidità").font(.system(size: 10, weight: .semibold))
            }
            .widgetAccentable()
            Text(entry.snapshot?.liquidityTotalText ?? "Apri Cifra")
                .font(.system(size: 17, weight: .bold, design: .rounded))
                .minimumScaleFactor(0.6)
                .lineLimit(1)
            if let portfolio = entry.snapshot?.portfolio {
                Text("Portafoglio \(portfolio.valueText)")
                    .font(.system(size: 10))
                    .foregroundStyle(.secondary)
                    .lineLimit(1)
            }
            UpdateFooter(date: entry.updated)
        }
        .widgetURL(URL(string: "cifra://portfolio"))
    }

    private var smallBody: some View {
        VStack(alignment: .leading, spacing: 3) {
            HStack(spacing: 4) {
                Text("Liquidità")
                    .font(.system(size: 11, weight: .semibold))
                    .foregroundStyle(.secondary)
                Spacer(minLength: 0)
                RefreshButton()
            }

            if let snapshot = entry.snapshot {
                MoneyText(text: snapshot.liquidityTotalText, size: 24)
                Text("su tutti i conti")
                    .font(.system(size: 9))
                    .foregroundStyle(.secondary)

                Spacer(minLength: 2)

                ForEach(snapshot.accounts.prefix(3)) { account in
                    HStack(spacing: 4) {
                        Text(account.name)
                            .font(.system(size: 10))
                            .foregroundStyle(.secondary)
                            .lineLimit(1)
                        Spacer(minLength: 2)
                        Text(account.balanceText)
                            .font(.system(size: 10, weight: .semibold, design: .rounded))
                            .lineLimit(1)
                            .minimumScaleFactor(0.7)
                    }
                }
            } else {
                Spacer(minLength: 0)
                Text("Apri Cifra")
                    .font(.system(size: 17, weight: .bold))
                    .foregroundStyle(.primary)
                Text("Attiva il consenso e salva un movimento.")
                    .font(.system(size: 9))
                    .foregroundStyle(.secondary)
                    .lineLimit(2)
                Spacer(minLength: 0)
            }

            UpdateFooter(date: entry.updated)
        }
        .containerBackground(for: .widget) {
            Rectangle().fill(.thinMaterial)
        }
        .widgetURL(URL(string: "cifra://portfolio"))
    }
}

struct CifraLiquidityWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: "CifraLiquidity", provider: LiquidityProvider()) { entry in
            LiquidityWidgetView(entry: entry)
        }
        .configurationDisplayName("Liquidità")
        .description("I conti scelti e il totale di tutta la liquidità.")
        .supportedFamilies([
            .systemSmall,
            .accessoryCircular,
            .accessoryRectangular,
            .accessoryInline,
        ])
    }
}
