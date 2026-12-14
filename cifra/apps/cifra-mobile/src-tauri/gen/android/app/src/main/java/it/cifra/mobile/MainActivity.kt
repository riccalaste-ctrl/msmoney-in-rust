package it.cifra.mobile

import android.content.Intent
import android.os.Bundle
import androidx.activity.enableEdgeToEdge

/**
 * Attività principale.
 *
 * Non contiene chiavi: la UI parla con il core Rust tramite i comandi Tauri.
 * I widget aprono questa attività con `cifra://capture?source=...`; la sorgente
 * viene esposta alla pagina come parametro (nessun dato finanziario passa
 * nell'intent).
 */
class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    handleCaptureIntent(intent)
  }

  override fun onResume() {
    super.onResume()
    // Ogni volta che l'app torna in primo piano i widget rileggono lo snapshot:
    // nessun dato vecchio dopo un cambio di saldo.
    SnapshotWidgets.refreshAll(this)
  }

  override fun onPause() {
    super.onPause()
    // Uscendo dall'app i widget mostrano subito lo snapshot appena scritto
    // dopo l'ultima modifica: niente saldo vecchio sulla home.
    SnapshotWidgets.refreshAll(this)
  }

  override fun onNewIntent(intent: Intent) {
    super.onNewIntent(intent)
    setIntent(intent)
    handleCaptureIntent(intent)
  }

  private fun handleCaptureIntent(intent: Intent?) {
    val source = CaptureIntents.sourceFrom(intent) ?: return
    CaptureIntents.pendingSource = source
  }
}
