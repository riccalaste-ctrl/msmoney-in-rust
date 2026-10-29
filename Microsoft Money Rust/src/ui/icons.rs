//! ui/icons.rs — icone originali estratte da `mnyob99.dll` di Microsoft Money 2000.
//!
//! Ogni asset è un file `.rgba` prodotto da `tools/make_icon_assets.py`:
//! larghezza e altezza in little endian seguite dai pixel RGBA. Evita di
//! aggiungere una dipendenza per decodificare PNG e resta deterministico.

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions, Vec2};

/// Nome logico → byte dell'asset incorporato nel binario.
const ASSETS: &[(&str, &[u8])] = &[
    ("logo", include_bytes!("../../assets/icons/logo.rgba")),
    ("register", include_bytes!("../../assets/icons/register.rgba")),
    ("money", include_bytes!("../../assets/icons/money.rgba")),
    ("overdue", include_bytes!("../../assets/icons/overdue.rgba")),
    ("chart", include_bytes!("../../assets/icons/chart.rgba")),
    ("invest", include_bytes!("../../assets/icons/invest.rgba")),
    ("home", include_bytes!("../../assets/icons/home.rgba")),
    ("invoice", include_bytes!("../../assets/icons/invoice.rgba")),
    ("tips", include_bytes!("../../assets/icons/tips.rgba")),
    ("tips_alert", include_bytes!("../../assets/icons/tips_alert.rgba")),
    // Arte del pannello laterale ritagliata dalla cattura dell'originale
    // (zona sotto i collegamenti, senza testo sovrapposto).
    ("nav_art", include_bytes!("../../assets/icons/nav_art.rgba")),
];

fn decode(data: &[u8]) -> Option<ColorImage> {
    if data.len() < 8 {
        return None;
    }
    let width = i32::from_le_bytes(data[0..4].try_into().ok()?) as usize;
    let height = i32::from_le_bytes(data[4..8].try_into().ok()?) as usize;
    let pixels = width.checked_mul(height)?.checked_mul(4)?;
    if width == 0 || height == 0 || data.len() < 8 + pixels {
        return None;
    }
    Some(ColorImage::from_rgba_unmultiplied(
        [width, height],
        &data[8..8 + pixels],
    ))
}

/// Restituisce la texture dell'icona, caricandola una sola volta nel contesto.
pub fn texture(ctx: &egui::Context, name: &str) -> Option<TextureHandle> {
    let id = egui::Id::new(("money_icon", name));
    if let Some(handle) = ctx.data(|data| data.get_temp::<TextureHandle>(id)) {
        return Some(handle);
    }
    let (_, bytes) = ASSETS.iter().find(|(key, _)| *key == name)?;
    let image = decode(bytes)?;
    let handle = ctx.load_texture(name.to_owned(), image, TextureOptions::LINEAR);
    ctx.data_mut(|data| data.insert_temp(id, handle.clone()));
    Some(handle)
}

/// Disegna l'icona alla dimensione richiesta; se manca non occupa spazio.
pub fn image(ui: &mut egui::Ui, name: &str, size: f32) -> Option<egui::Response> {
    let handle = texture(ui.ctx(), name)?;
    Some(ui.add(egui::Image::new(&handle).fit_to_exact_size(Vec2::splat(size))))
}

/// Disegna l'icona con proporzioni libere (usata per i banner testuali).
pub fn banner(ui: &mut egui::Ui, name: &str, height: f32) -> Option<egui::Response> {
    let handle = texture(ui.ctx(), name)?;
    let ratio = handle.size_vec2().x / handle.size_vec2().y.max(1.0);
    Some(ui.add(egui::Image::new(&handle).fit_to_exact_size(Vec2::new(height * ratio, height))))
}
