package it.cifra.mobile

import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.Context
import android.widget.RemoteViews

/**
 * Widget "cattura rapida".
 *
 * Mostra solo tre pulsanti: nessun saldo, nessun importo, nessun esercente.
 * Funziona anche a vault chiuso perché non legge nulla: apre l'app.
 */
class CaptureWidgetProvider : AppWidgetProvider() {
    override fun onUpdate(
        context: Context,
        appWidgetManager: AppWidgetManager,
        appWidgetIds: IntArray,
    ) {
        for (widgetId in appWidgetIds) {
            val views = RemoteViews(context.packageName, R.layout.widget_capture)
            views.setOnClickPendingIntent(
                R.id.widget_expense,
                CaptureIntents.pending(context, "widget_quick"),
            )
            views.setOnClickPendingIntent(
                R.id.widget_voice,
                CaptureIntents.pending(context, "voice"),
            )
            views.setOnClickPendingIntent(
                R.id.widget_receipt,
                CaptureIntents.pending(context, "receipt"),
            )
            appWidgetManager.updateAppWidget(widgetId, views)
        }
    }
}
