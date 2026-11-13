//! Confine degli adapter UI/Win32/COM.
//!
//! Le funzioni UI e COM non vengono chiamate direttamente dal codice della
//! GUI: richiedono handle, messaggi, vtable e un ambiente headless di prova.
//! Questo modulo è lo stub esplicito del confine; non contiene ancora wrapper
//! e non viene conteggiato come integrazione completata.

/// Stato dichiarato dell'adapter UI/COM.
pub const STATUS: &str = "stub: adapter UI/COM non ancora implementato";
