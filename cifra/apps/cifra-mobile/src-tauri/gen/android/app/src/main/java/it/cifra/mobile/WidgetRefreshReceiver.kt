package it.cifra.mobile

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.widget.Toast

/**
 * Pulsante «aggiorna» dei widget.
 *
 * Rilegge lo snapshot già decifrato che l'app ha scritto e ridisegna i widget.
 * Non apre il vault e non fa rete: senza chiave non può ricalcolare i prezzi.
 * Per quello serve Cifra aperta, che riallinea lo snapshot e i prezzi solo se
 * l'utente ha dato il consenso.
 */
class WidgetRefreshReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action != ACTION) return
        SnapshotWidgets.refreshAll(context)
        Toast.makeText(context, R.string.widget_refreshed, Toast.LENGTH_SHORT).show()
    }

    companion object {
        const val ACTION = "it.cifra.mobile.WIDGET_REFRESH"
    }
}
