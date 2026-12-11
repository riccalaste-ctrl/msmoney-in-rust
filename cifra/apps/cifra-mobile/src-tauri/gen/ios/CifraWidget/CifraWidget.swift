// Widget di cattura per iOS (WidgetKit).
//
// Regola ADR 0014: nessuna chiave e nessun dato nel widget. Mostra solo
// pulsanti che aprono l'app sulla schermata di cattura; la coda cifrata si
// scrive nell'app, con la chiave pubblica del vault.

import SwiftUI
import WidgetKit

private let captureURL = URL(string: "cifra://capture?source=widget_quick")!
private let voiceURL = URL(string: "cifra://capture?source=voice")!
private let receiptURL = URL(string: "cifra://capture?source=receipt")!

struct CaptureEntry: TimelineEntry {
    let date: Date
}

struct CaptureProvider: TimelineProvider {
    func placeholder(in context: Context) -> CaptureEntry {
        CaptureEntry(date: Date())
    }

    func getSnapshot(in context: Context, completion: @escaping (CaptureEntry) -> Void) {
        completion(CaptureEntry(date: Date()))
    }

    func getTimeline(in context: Context, completion: @escaping (Timeline<CaptureEntry>) -> Void) {
        // Nessun aggiornamento periodico: il widget non mostra dati.
        completion(Timeline(entries: [CaptureEntry(date: Date())], policy: .never))
    }
}

struct CaptureWidgetView: View {
    @Environment(\.widgetFamily) private var family

    var body: some View {
        HStack(spacing: 10) {
            captureButton(title: "+ Spesa", url: captureURL)
            if family != .systemSmall {
                captureButton(title: "Voce", url: voiceURL)
                captureButton(title: "Scontrino", url: receiptURL)
            }
        }
        .padding(10)
        .containerBackground(for: .widget) {
            Color(red: 0.08, green: 0.13, blue: 0.11)
        }
    }

    private func captureButton(title: String, url: URL) -> some View {
        Link(destination: url) {
            Text(title)
                .font(.system(size: 13, weight: .semibold))
                .frame(maxWidth: .infinity, minHeight: 44)
                .foregroundStyle(Color(red: 0.97, green: 0.95, blue: 0.90))
        }
    }
}

struct CifraCaptureWidget: Widget {
    let kind = "CifraCaptureWidget"

    var body: some WidgetConfiguration {
        StaticConfiguration(kind: kind, provider: CaptureProvider()) { _ in
            CaptureWidgetView()
        }
        .configurationDisplayName("Cifra: cattura rapida")
        .description("Registra una spesa senza aprire l'app. Nessun dato mostrato.")
        .supportedFamilies([.systemSmall, .systemMedium])
    }
}

@main
struct CifraWidgetBundle: WidgetBundle {
    var body: some Widget {
        CifraCaptureWidget()
    }
}
