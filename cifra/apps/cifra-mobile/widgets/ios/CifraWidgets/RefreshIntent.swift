import AppIntents
import WidgetKit

/// Pulsante dentro il widget: ricarica la timeline senza aprire l'app.
///
/// Non apre il vault e non fa rete: rilegge lo snapshot già scritto. Se
/// l'archivio non è aperto, i numeri restano quelli dell'ultima scrittura e
/// l'ora mostrata lo dice.
struct CifraRefreshIntent: AppIntent {
    static var title: LocalizedStringResource = "Aggiorna il widget"
    static var description = IntentDescription("Rilegge i dati già salvati da Cifra.")
    static var openAppWhenRun: Bool = false

    func perform() async throws -> some IntentResult {
        WidgetCenter.shared.reloadAllTimelines()
        return .result()
    }
}
