//! Adapter del dominio conti.
//!
//! Per ora espone solo il calcolo ROI già ricostruito e verificato. Gli
//! accessor di `CAccount` restano nel modulo `inv7_corretto_0002` finché non
//! esiste un percorso di prodotto che li richieda.

pub use crate::translated::api::calculate_roi;
