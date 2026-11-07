//! ui — interfaccia desktop nativa (egui/eframe) di Microsoft Money 2000.

pub mod app;
pub mod dialogs;
pub mod dialogs_catalog;
pub mod dialogs_data;
pub mod icons;
#[cfg(windows)]
pub mod native_dlg;
#[cfg(windows)]
pub mod native;
pub mod session;
#[cfg(windows)]
pub mod shell;
pub mod template_dialog;
pub mod theme;
pub mod views;
pub mod views_finance;
pub mod views_more;

pub use app::run;
