import Darwin
import Foundation
import WidgetKit

/// Ponte tra il core Rust e iOS.
///
/// Il core scrive lo snapshot nel contenitore del gruppo e poi ricarica le
/// timeline. Se il profilo di firma non ha il gruppo, il percorso è nil e il
/// widget mostra «Apri Cifra»: nessun dato inventato.

private let cifraGroup = "group.it.cifra.mobile"

private let cifraGroupPath: UnsafeMutablePointer<CChar>? = {
    guard let url = FileManager.default.containerURL(
        forSecurityApplicationGroupIdentifier: cifraGroup
    ) else {
        return nil
    }
    return strdup(url.path)
}()

@_cdecl("cifra_widget_group_path")
public func cifraWidgetGroupPath() -> UnsafePointer<CChar>? {
    guard let path = cifraGroupPath else { return nil }
    return UnsafePointer(path)
}

@_cdecl("cifra_widgets_reload")
public func cifraWidgetsReload() {
    WidgetCenter.shared.reloadAllTimelines()
}
