package it.cifra.mobile

import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.Context

/**
 * Widget piccolo (2x2): liquidità dei conti scelti e totale di tutti i conti.
 *
 * Legge lo snapshot scritto dall'app. Se l'app non l'ha ancora scritto, mostra
 * «Apri Cifra»: meglio un invito che un saldo vecchio.
 */
class LiquidityWidgetProvider : AppWidgetProvider() {
    override fun onUpdate(
        context: Context,
        appWidgetManager: AppWidgetManager,
        appWidgetIds: IntArray,
    ) {
        appWidgetIds.forEach { widgetId ->
            SnapshotWidgets.renderLiquidity(context, appWidgetManager, widgetId)
        }
    }
}
