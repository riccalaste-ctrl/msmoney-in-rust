//! surface — la superficie comune dei rendiconti aperti.
//!
//! Il selettore aveva già il nuovo linguaggio; i corpi dei rendiconti no.
//! Questa superficie dà a ogni corpo la stessa cornice: una scheda chiara,
//! un filo d'accento, l'etichetta del rendiconto e il periodo. I fogli
//! continuano a usare le coordinate certificate per i dati, ma non devono più
//! disegnare una cornice propria né tornare al crema del vecchio gestionale.

use super::super::paint::Canvas;
use super::super::*;

pub(super) fn begin(shell: &Shell, c: &Canvas, client: Rect, title: &str, period: &str) {
    // Il rendiconto aperto usa tutta la larghezza: la vecchia striscia nera
    // sotto la fascia non deve restare scoperta accanto alla scheda.
    c.fill(
        Rect {
            left: 0,
            top: 67,
            right: client.right.max(400),
            bottom: client.bottom.max(725),
        },
        PAGE_BG,
    );
    let right = client.right.max(400) - 12;
    let card = Rect {
        left: 148,
        top: 76,
        right,
        bottom: 682,
    };
    shell.soft_card(c.hdc(), card);
    c.fill(
        Rect {
            left: card.left + 16,
            top: card.top,
            right: card.left + 54,
            bottom: card.top + 3,
        },
        ACCENT,
    );
    c.text_clipped(card.left + 16, 82, title, Style::Small, ACCENT_DARK);
    c.text_right(card.right - 18, 82, period, Style::Small, MUTED);
}

pub(super) fn empty(c: &Canvas, client: Rect, message: &str) {
    let right = client.right.max(400) - 12;
    c.text(172, 140, message, Style::Body, MUTED);
    c.hline(172, right - 24, 160, BORDER);
}
