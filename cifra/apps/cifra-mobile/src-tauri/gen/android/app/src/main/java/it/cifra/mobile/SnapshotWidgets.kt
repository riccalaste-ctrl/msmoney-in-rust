package it.cifra.mobile

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.view.View
import android.widget.RemoteViews
import org.json.JSONObject
import java.io.File

/**
 * Lettura dello snapshot dei widget.
 *
 * I widget girano nello stesso processo e con lo stesso UID dell'app: leggono
 * un file già decifrato che l'app scrive quando i dati cambiano. Il file
 * contiene solo saldi, valore del portafoglio, pesi e una serie breve: niente
 * note, niente movimenti, niente chiavi. Se il file manca (primo avvio, vault
 * chiuso, dati cambiati nel frattempo) il widget mostra un invito ad aprire
 * l'app invece di numeri vecchi spacciati per attuali.
 */
object SnapshotWidgets {
    private const val SNAPSHOT_FILE = "widget/snapshot.json"

    /** Numeri già formattati dall'app: il widget non fa conti sui soldi. */
    class Snapshot(
        val total: String,
        val accounts: List<Pair<String, String>>,
        val value: String,
        val gain: String,
        val gainPct: String,
        val holdings: List<Triple<String, String, Int>>,
        val series: List<Long>,
    )

    fun read(context: Context): Snapshot? {
        val file = File(context.filesDir, SNAPSHOT_FILE)
        if (!file.isFile) return null
        return try {
            val root = JSONObject(file.readText())
            if (root.optInt("version", 0) != 1) return null
            val accounts = mutableListOf<Pair<String, String>>()
            val rows = root.optJSONArray("accounts") ?: return null
            for (index in 0 until rows.length()) {
                val row = rows.optJSONObject(index) ?: continue
                accounts.add(row.optString("name") to row.optString("balance_text"))
            }
            val portfolio = root.optJSONObject("portfolio") ?: return null
            val holdings = mutableListOf<Triple<String, String, Int>>()
            val positions = portfolio.optJSONArray("holdings")
            if (positions != null) {
                for (index in 0 until positions.length()) {
                    val row = positions.optJSONObject(index) ?: continue
                    val weight = (row.optString("weight").toDoubleOrNull() ?: 0.0) * 100.0
                    holdings.add(
                        Triple(
                            row.optString("name"),
                            row.optString("kind"),
                            weight.coerceIn(0.0, 100.0).toInt(),
                        ),
                    )
                }
            }
            val series = mutableListOf<Long>()
            val points = portfolio.optJSONArray("series")
            if (points != null) {
                for (index in 0 until points.length()) {
                    val row = points.optJSONObject(index) ?: continue
                    series.add(row.optLong("value_minor"))
                }
            }
            Snapshot(
                total = root.optString("liquidity_total_text"),
                accounts = accounts,
                value = portfolio.optString("value_text"),
                gain = portfolio.optString("gain_text"),
                gainPct = portfolio.optString("gain_pct"),
                holdings = holdings,
                series = series,
            )
        } catch (error: Exception) {
            null
        }
    }

    /** Chiede a tutti i widget di ridisegnarsi: si chiama quando l'app cambia i dati. */
    fun refreshAll(context: Context) {
        val manager = AppWidgetManager.getInstance(context) ?: return
        listOf(
            LiquidityWidgetProvider::class.java,
            PortfolioWidgetProvider::class.java,
        ).forEach { provider ->
            val ids = manager.getAppWidgetIds(ComponentName(context, provider))
            if (ids.isEmpty()) return@forEach
            val intent = Intent(context, provider).apply {
                action = AppWidgetManager.ACTION_APPWIDGET_UPDATE
                putExtra(AppWidgetManager.EXTRA_APPWIDGET_IDS, ids)
            }
            context.sendBroadcast(intent)
        }
    }

    /** PendingIntent del pulsante «aggiorna»: rilegge lo snapshot, niente rete. */
    fun refreshPending(context: Context): PendingIntent =
        PendingIntent.getBroadcast(
            context,
            "widget_refresh".hashCode(),
            Intent(context, WidgetRefreshReceiver::class.java)
                .setAction(WidgetRefreshReceiver.ACTION),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

    /** PendingIntent verso il portafoglio: il widget è solo una finestra. */
    fun openPortfolio(context: Context): PendingIntent =
        PendingIntent.getActivity(
            context,
            "portfolio".hashCode(),
            Intent(context, MainActivity::class.java)
                .setAction(Intent.ACTION_VIEW)
                .setData(CaptureIntents.uri("widget_portfolio"))
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

    fun renderLiquidity(context: Context, manager: AppWidgetManager, widgetId: Int) {
        val views = RemoteViews(context.packageName, R.layout.widget_liquidity)
        val snapshot = read(context)
        if (snapshot == null) {
            views.setTextViewText(R.id.liquidity_total, context.getString(R.string.widget_open_hint))
            views.setViewVisibility(R.id.liquidity_row_1, View.GONE)
            views.setViewVisibility(R.id.liquidity_row_2, View.GONE)
            views.setViewVisibility(R.id.liquidity_row_3, View.GONE)
        } else {
            views.setTextViewText(R.id.liquidity_total, snapshot.total)
            val rows = intArrayOf(R.id.liquidity_row_1, R.id.liquidity_row_2, R.id.liquidity_row_3)
            val names = intArrayOf(R.id.liquidity_name_1, R.id.liquidity_name_2, R.id.liquidity_name_3)
            val amounts = intArrayOf(R.id.liquidity_amount_1, R.id.liquidity_amount_2, R.id.liquidity_amount_3)
            rows.indices.forEach { index ->
                val account = snapshot.accounts.getOrNull(index)
                if (account == null) {
                    views.setViewVisibility(rows[index], View.GONE)
                } else {
                    views.setViewVisibility(rows[index], View.VISIBLE)
                    views.setTextViewText(names[index], account.first)
                    views.setTextViewText(amounts[index], account.second)
                }
            }
        }
        views.setOnClickPendingIntent(R.id.liquidity_root, openPortfolio(context))
        views.setOnClickPendingIntent(R.id.widget_refresh, refreshPending(context))
        manager.updateAppWidget(widgetId, views)
    }

    fun renderPortfolio(
        context: Context,
        manager: AppWidgetManager,
        widgetId: Int,
        large: Boolean,
    ) {
        val views = RemoteViews(
            context.packageName,
            if (large) R.layout.widget_portfolio_large else R.layout.widget_portfolio,
        )
        val snapshot = read(context)
        if (snapshot == null) {
            views.setTextViewText(R.id.portfolio_value, context.getString(R.string.widget_open_hint))
            views.setTextViewText(R.id.portfolio_gain, "")
        } else {
            views.setTextViewText(R.id.portfolio_value, snapshot.value)
            views.setTextViewText(
                R.id.portfolio_gain,
                "${snapshot.gain}  ${snapshot.gainPct}",
            )
            val rows = if (large) {
                intArrayOf(
                    R.id.position_row_1,
                    R.id.position_row_2,
                    R.id.position_row_3,
                    R.id.position_row_4,
                    R.id.position_row_5,
                )
            } else {
                intArrayOf(R.id.position_row_1, R.id.position_row_2)
            }
            val bars = if (large) {
                intArrayOf(
                    R.id.position_bar_1,
                    R.id.position_bar_2,
                    R.id.position_bar_3,
                    R.id.position_bar_4,
                    R.id.position_bar_5,
                )
            } else {
                intArrayOf(R.id.position_bar_1, R.id.position_bar_2)
            }
            rows.indices.forEach { index ->
                val holding = snapshot.holdings.getOrNull(index)
                if (holding == null) {
                    views.setViewVisibility(rows[index], View.GONE)
                } else {
                    views.setViewVisibility(rows[index], View.VISIBLE)
                    views.setTextViewText(rows[index], "${holding.first}  ${holding.third}%")
                    views.setProgressBar(bars[index], 100, holding.third, false)
                }
            }
        }
        // Andamento breve: differenza fra primo e ultimo punto della serie.
        if (snapshot != null && snapshot.series.size >= 2) {
            val first = snapshot.series.first()
            val last = snapshot.series.last()
            val delta = last - first
            val sign = if (delta > 0) "+" else ""
            views.setTextViewText(
                R.id.portfolio_trend,
                "$sign${delta / 100},${kotlin.math.abs(delta % 100).toString().padStart(2, '0')}",
            )
        } else {
            views.setTextViewText(R.id.portfolio_trend, "")
        }
        views.setOnClickPendingIntent(R.id.portfolio_root, openPortfolio(context))
        views.setOnClickPendingIntent(R.id.widget_refresh, refreshPending(context))
        manager.updateAppWidget(widgetId, views)
    }
}
