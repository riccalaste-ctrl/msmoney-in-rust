import SwiftUI
import WidgetKit

@main
struct CifraWidgetsBundle: WidgetBundle {
    var body: some Widget {
        CifraLiquidityWidget()
        CifraPortfolioWidget()
    }
}
