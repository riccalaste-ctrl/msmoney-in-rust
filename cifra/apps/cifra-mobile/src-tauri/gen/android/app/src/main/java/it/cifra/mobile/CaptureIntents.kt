package it.cifra.mobile

import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.net.Uri

/**
 * Collegamento tra widget, scorciatoie e schermata di cattura.
 *
 * Regola dell'ADR 0014: le estensioni non hanno chiavi e non scrivono eventi.
 * Il widget è solo un pulsante che apre l'app sulla sorgente giusta; la coda
 * cifrata si scrive nel processo principale, con la chiave pubblica del vault.
 */
object CaptureIntents {
    const val SCHEME = "cifra"
    const val HOST = "capture"
    const val EXTRA_SOURCE = "cifra_capture_source"

    /** Ultima sorgente richiesta da un widget (letta dalla schermata di cattura). */
    @Volatile
    var pendingSource: String? = null

    /** URI stabile: `cifra://capture?source=widget_quick`. */
    fun uri(source: String): Uri =
        Uri.Builder()
            .scheme(SCHEME)
            .authority(HOST)
            .appendQueryParameter("source", source)
            .build()

    /** Intent che porta alla schermata di cattura senza dati finanziari. */
    fun intent(context: Context, source: String): Intent =
        Intent(Intent.ACTION_VIEW, uri(source), context, MainActivity::class.java)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
            .putExtra(EXTRA_SOURCE, source)

    /** PendingIntent immutabile per un pulsante del widget. */
    fun pending(context: Context, source: String): PendingIntent =
        PendingIntent.getActivity(
            context,
            source.hashCode(),
            intent(context, source),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

    /** Legge la sorgente da un intent di cattura, se presente. */
    fun sourceFrom(intent: Intent?): String? {
        val data = intent?.data ?: return null
        if (data.scheme != SCHEME || data.host != HOST) return null
        return data.getQueryParameter("source")
            ?: intent.getStringExtra(EXTRA_SOURCE)
    }
}
