import SwiftUI

/// Colori e materiali semantici: chiaro, scuro e tinta iOS si adattano da soli.
enum CifraTheme {
    static let card = Material.thin
    static let positive = Color.green
    static let negative = Color.red
    static let track = Color.secondary.opacity(0.18)
}

struct MoneyText: View {
    let text: String
    var size: CGFloat = 24

    var body: some View {
        Text(text)
            .font(.system(size: size, weight: .bold, design: .rounded))
            .foregroundStyle(.primary)
            .lineLimit(1)
            .minimumScaleFactor(0.55)
            .widgetAccentable()
    }
}

struct UpdateFooter: View {
    let date: Date?

    var body: some View {
        HStack(spacing: 4) {
            Image(systemName: "clock")
                .font(.system(size: 8))
            Text(date.map { "Aggiornato \($0.formatted(date: .omitted, time: .shortened))" } ?? "Apri Cifra")
                .font(.system(size: 9))
                .lineLimit(1)
        }
        .foregroundStyle(.secondary)
    }
}

struct RefreshButton: View {
    var body: some View {
        Button(intent: CifraRefreshIntent()) {
            Image(systemName: "arrow.clockwise")
                .font(.system(size: 12, weight: .semibold))
                .foregroundStyle(.secondary)
                .padding(4)
        }
        .buttonStyle(.plain)
        .accessibilityLabel("Aggiorna il widget")
    }
}

struct WeightBar: View {
    let share: Double

    var body: some View {
        GeometryReader { geometry in
            ZStack(alignment: .leading) {
                Capsule().fill(CifraTheme.track)
                Capsule()
                    .fill(Color.accentColor)
                    .frame(width: max(2, geometry.size.width * share))
            }
        }
        .frame(height: 4)
    }
}

struct Sparkline: View {
    let points: [Int]

    var body: some View {
        GeometryReader { geometry in
            if points.count >= 2,
               let low = points.min(),
               let high = points.max(),
               high > low {
                let span = CGFloat(high - low)
                let step = geometry.size.width / CGFloat(points.count - 1)
                Path { path in
                    for (index, point) in points.enumerated() {
                        let x = CGFloat(index) * step
                        let y = geometry.size.height * (1 - CGFloat(point - low) / span)
                        if index == 0 {
                            path.move(to: CGPoint(x: x, y: y))
                        } else {
                            path.addLine(to: CGPoint(x: x, y: y))
                        }
                    }
                }
                .stroke(Color.accentColor, style: StrokeStyle(lineWidth: 1.6, lineCap: .round, lineJoin: .round))
            }
        }
    }
}
