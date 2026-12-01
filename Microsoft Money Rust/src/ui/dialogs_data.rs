//! dialogs_data — il modello dei 676 template di dialogo originali.
//!
//! Una volta sola, condiviso dal catalogo egui e dal motore nativo del guscio:
//! titolo, dimensione in DLU e controlli con classe e stile Win32 veri. Il file
//! `assets/dialogs.json` è incorporato nel binario, come nel catalogo.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
pub struct DialogTemplate {
    pub module: String,
    pub id: i64,
    #[serde(default)]
    pub lang: u32,
    #[serde(default)]
    pub help_id: u32,
    #[serde(default)]
    pub style: u32,
    #[serde(default)]
    pub ex_style: u32,
    #[serde(default)]
    pub x: i32,
    #[serde(default)]
    pub y: i32,
    pub title: String,
    pub w: i32,
    pub h: i32,
    pub font: String,
    pub font_size: f32,
    #[serde(default)]
    pub font_weight: u32,
    #[serde(default)]
    pub font_italic: bool,
    #[serde(default)]
    pub font_charset: u8,
    #[serde(default)]
    pub controls: Vec<TemplateControl>,
}

/// Un controllo del template, con i bit di stile Win32 esatti letti dal
/// `RT_DIALOG`.
#[derive(Deserialize, Clone, Debug)]
pub struct TemplateControl {
    pub id: i64,
    pub class: String,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    #[serde(default)]
    pub text: String,
    #[serde(default, rename = "style")]
    pub style_bits: u32,
    #[serde(default)]
    pub ex_style: u32,
    #[serde(default)]
    pub help_id: u32,
}

static TEMPLATES: OnceLock<Vec<DialogTemplate>> = OnceLock::new();

/// Dimensioni cliente misurate sulle catture originali. Il template dice i
/// DLU, non l'ingombro reale della finestra: senza questa tabella il motore
/// disegna un dialogo più piccolo e il ritaglio di parità prende anche la
/// pagina che sta dietro.
static CLIENTS: OnceLock<HashMap<String, [i32; 2]>> = OnceLock::new();

pub fn dialog_client(module: &str, id: i64) -> Option<[i32; 2]> {
    CLIENTS
        .get_or_init(|| {
            serde_json::from_str(include_str!("../../assets/dialog_clients.json"))
                .unwrap_or_default()
        })
        .get(&format!("{module}:{id}"))
        .copied()
}

pub fn templates() -> &'static [DialogTemplate] {
    TEMPLATES.get_or_init(|| {
        #[derive(Deserialize)]
        struct File {
            templates: Vec<DialogTemplate>,
        }
        serde_json::from_str::<File>(include_str!("../../assets/dialogs.json"))
            .map(|file| file.templates)
            .unwrap_or_default()
    })
}

pub fn template(id: i64) -> Option<&'static DialogTemplate> {
    templates().iter().find(|template| template.id == id)
}

/// Cerca un template dal titolo, senza distinzione fra maiuscole e minuscole.
/// Serve ai comandi della Guida: se l'argomento è una finestra vera, si apre
/// quella, non un messaggio che la descrive.
pub fn find_title(fragment: &str) -> Option<&'static DialogTemplate> {
    let needle = fragment.to_lowercase();
    templates()
        .iter()
        .find(|template| template.title.to_lowercase().contains(&needle))
}

/// Toglie i marcatori di formattazione del dump (`{{fnts=6}}`, `&` di
/// accesso) lasciando il testo che l'utente legge.
pub fn visible_text(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        match rest[start..].find("}}") {
            Some(end) => rest = &rest[start + end + 2..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out.replace('&', "")
}
