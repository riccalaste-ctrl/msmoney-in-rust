import Darwin
import Dispatch
import Foundation
import WidgetKit

/// Sorveglia la cartella dello snapshot nel gruppo condiviso.
///
/// Ogni salvataggio dell'archivio riscrive `widget/snapshot.json`; il cambio
/// della cartella fa scattare la ricarica delle timeline. Nessun simbolo del
/// core Rust: il percorso arriva dal costruttore in `WidgetBridge.m`.
private var cifraWatcher: DispatchSourceFileSystemObject?

@_cdecl("cifra_widgets_watch")
public func cifraWidgetsWatch(_ path: UnsafePointer<CChar>) {
    let root = URL(fileURLWithPath: String(cString: path))
    let directory = root.appendingPathComponent("widget", isDirectory: true)
    try? FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)

    let descriptor = open(directory.path, O_EVTONLY)
    guard descriptor >= 0 else { return }

    let source = DispatchSource.makeFileSystemObjectSource(
        fileDescriptor: descriptor,
        eventMask: [.write, .rename, .extend],
        queue: DispatchQueue.global(qos: .utility)
    )
    source.setEventHandler {
        WidgetCenter.shared.reloadAllTimelines()
    }
    source.setCancelHandler {
        close(descriptor)
    }
    cifraWatcher = source
    source.resume()
}
