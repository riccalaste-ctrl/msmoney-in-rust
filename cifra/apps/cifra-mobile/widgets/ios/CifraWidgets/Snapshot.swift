import Foundation

/// Lo snapshot che l'app scrive nel contenitore condiviso.
///
/// Contiene solo i numeri già formattati: saldi dei conti scelti, totale di
/// tutti i conti, valore e composizione del portafoglio. Niente note,
/// movimenti o chiavi. L'estensione non fa rete: legge questo file.
struct WidgetSnapshot: Decodable {
    let version: Int
    let generatedAt: String
    let asOf: String
    let currency: String
    let liquidityTotalMinor: Int
    let liquidityTotalText: String
    let accounts: [WidgetAccount]
    let portfolio: WidgetPortfolio

    enum CodingKeys: String, CodingKey {
        case version
        case generatedAt = "generated_at"
        case asOf = "as_of"
        case currency
        case liquidityTotalMinor = "liquidity_total_minor"
        case liquidityTotalText = "liquidity_total_text"
        case accounts
        case portfolio
    }
}

struct WidgetAccount: Decodable, Identifiable {
    let id: String
    let name: String
    let balanceMinor: Int
    let balanceText: String

    enum CodingKeys: String, CodingKey {
        case id
        case name
        case balanceMinor = "balance_minor"
        case balanceText = "balance_text"
    }
}

struct WidgetPortfolio: Decodable {
    let valueMinor: Int
    let valueText: String
    let costMinor: Int
    let gainMinor: Int
    let gainText: String
    let gainPct: String
    let holdings: [WidgetHolding]
    let series: [WidgetPoint]
    let empty: Bool

    enum CodingKeys: String, CodingKey {
        case valueMinor = "value_minor"
        case valueText = "value_text"
        case costMinor = "cost_minor"
        case gainMinor = "gain_minor"
        case gainText = "gain_text"
        case gainPct = "gain_pct"
        case holdings
        case series
        case empty
    }
}

struct WidgetHolding: Decodable {
    let name: String
    let kind: String
    let valueMinor: Int
    /// Peso da 0 a 1, serializzato come stringa decimale dal core Rust.
    let weight: String

    enum CodingKeys: String, CodingKey {
        case name
        case kind
        case valueMinor = "value_minor"
        case weight
    }

    var share: Double {
        max(0, min(1, Double(weight) ?? 0))
    }
}

struct WidgetPoint: Decodable {
    let date: String
    let valueMinor: Int

    enum CodingKeys: String, CodingKey {
        case date
        case valueMinor = "value_minor"
    }
}

enum SnapshotStore {
    static let appGroup = "group.it.cifra.mobile"
    static let fileName = "widget/snapshot.json"

    static func fileURL() -> URL? {
        FileManager.default
            .containerURL(forSecurityApplicationGroupIdentifier: appGroup)?
            .appendingPathComponent(fileName)
    }

    static func load() -> WidgetSnapshot? {
        guard let url = fileURL(),
              let data = try? Data(contentsOf: url),
              let snapshot = try? JSONDecoder().decode(WidgetSnapshot.self, from: data),
              snapshot.version == 1
        else {
            return nil
        }
        return snapshot
    }

    static func updatedAt(_ snapshot: WidgetSnapshot) -> Date? {
        let formatter = ISO8601DateFormatter()
        formatter.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        if let date = formatter.date(from: snapshot.generatedAt) {
            return date
        }
        formatter.formatOptions = [.withInternetDateTime]
        return formatter.date(from: snapshot.generatedAt)
    }

    static func compact(_ minor: Int) -> String {
        let value = Double(minor) / 100
        let abs = Swift.abs(value)
        if abs >= 1_000_000 {
            return String(format: "%.1fM €", value / 1_000_000)
        }
        if abs >= 10_000 {
            return String(format: "%.0fk €", value / 1_000)
        }
        return String(format: "%.0f €", value)
    }
}
