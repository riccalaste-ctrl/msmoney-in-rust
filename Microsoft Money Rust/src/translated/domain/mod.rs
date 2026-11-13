//! Adapter di dominio tra il modello Rust e le funzioni tradotte.
//!
//! I moduli di questo albero sono il punto in cui le funzioni binarie
//! diventano API comprensibili al prodotto. Un adapter senza funzioni resta
//! uno stub dichiarato: non viene presentato come integrazione completata.

pub mod accounts;
pub mod planning;
pub mod portfolio;
pub mod reports;
pub mod ui_com;
