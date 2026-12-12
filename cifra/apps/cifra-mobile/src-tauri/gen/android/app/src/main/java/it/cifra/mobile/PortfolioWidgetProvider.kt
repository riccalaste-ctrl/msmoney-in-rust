package it.cifra.mobile

import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.Context
import android.os.Bundle

/**
 * Widget del portafoglio: 4x2 medio e 4x4 grande.
 *
 * Valore, guadagno, andamento breve e composizione con i pesi. La variante
 * dipende dall'altezza che Android assegna al widget.
 */
class PortfolioWidgetProvider : AppWidgetProvider() {
    override fun onUpdate(
        context: Context,
        appWidgetManager: AppWidgetManager,
        appWidgetIds: IntArray,
    ) {
        appWidgetIds.forEach { widgetId ->
            SnapshotWidgets.renderPortfolio(
                context,
                appWidgetManager,
                widgetId,
                isLarge(context, appWidgetManager, widgetId),
            )
        }
    }

    override fun onAppWidgetOptionsChanged(
        context: Context,
        appWidgetManager: AppWidgetManager,
        appWidgetId: Int,
        newOptions: Bundle,
    ) {
        val height = newOptions.getInt(AppWidgetManager.OPTION_APPWIDGET_MIN_HEIGHT, 0)
        SnapshotWidgets.renderPortfolio(context, appWidgetManager, appWidgetId, height >= 200)
    }

    private fun isLarge(
        context: Context,
        manager: AppWidgetManager,
        widgetId: Int,
    ): Boolean {
        val options = manager.getAppWidgetOptions(widgetId) ?: return false
        return options.getInt(AppWidgetManager.OPTION_APPWIDGET_MIN_HEIGHT, 0) >= 200
    }
}
