//! Adapter del dominio rendiconti.
//!
//! Il ROI è l'unico calcolo tradotto già disponibile in questa area. I report
//! continuano a usare i motori Rust esistenti finché le funzioni del corpus
//! non hanno una prova di comportamento.

pub use crate::translated::api::calculate_roi;
