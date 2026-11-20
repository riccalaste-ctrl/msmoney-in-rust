//! Stato condiviso della finestra principale, tema e cambio pagina.
//!
//! Questo modulo non dipende da Win32: descrive *cosa* mostrare, non come
//! disegnarlo. Il guscio GDI (`ui::native`) legge questi dati e li rende.

use crate::translated::msofd_1b68::{fn_29906398, fn_299063a7};

pub use super::paint::Theme;
