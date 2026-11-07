//! products — catalogo di prodotti e servizi usato dalle fatture.
//!
//! Non è una tabella nuova: il catalogo vive nella chiave `products` delle
//! impostazioni, come i preferiti e le scelte di visualizzazione. Così un
//! archivio vecchio si apre senza migrazioni e il backup lo porta con sé.

use serde::{Deserialize, Serialize};

use crate::money::Money;

pub const SETTING_KEY: &str = "products";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub unit: String,
    pub price: Money,
    pub vat: f64,
}

impl Product {
    pub fn new(name: impl Into<String>, unit: impl Into<String>, price: Money, vat: f64) -> Self {
        Product {
            id: 0,
            name: name.into(),
            unit: unit.into(),
            price,
            vat,
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("Il nome del prodotto è obbligatorio.".into());
        }
        if self.unit.trim().is_empty() {
            return Err("Indicare l'unità di misura.".into());
        }
        if self.price.cents() < 0 {
            return Err("Il prezzo non può essere negativo.".into());
        }
        if !self.vat.is_finite() || !(0.0..=100.0).contains(&self.vat) {
            return Err("L'aliquota IVA deve essere compresa tra 0 e 100.".into());
        }
        Ok(())
    }
}

/// Legge il catalogo. Un valore assente o illeggibile è un catalogo vuoto:
/// un archivio con una riga rotta non deve impedire di aprire Fatturazione.
pub fn parse(json: &str) -> Vec<Product> {
    serde_json::from_str(json).unwrap_or_default()
}

pub fn to_json(products: &[Product]) -> String {
    serde_json::to_string(products).unwrap_or_else(|_| "[]".into())
}

/// Inserisce o aggiorna un prodotto, assegnando l'id successivo ai nuovi.
pub fn upsert(products: &mut Vec<Product>, mut product: Product) -> i64 {
    if product.id == 0 {
        product.id = products.iter().map(|p| p.id).max().unwrap_or(0) + 1;
        let id = product.id;
        products.push(product);
        id
    } else {
        let id = product.id;
        if let Some(existing) = products.iter_mut().find(|p| p.id == id) {
            *existing = product;
        } else {
            products.push(product);
        }
        id
    }
}

pub fn remove(products: &mut Vec<Product>, id: i64) -> bool {
    let before = products.len();
    products.retain(|p| p.id != id);
    products.len() != before
}

pub fn find<'a>(products: &'a [Product], id: i64) -> Option<&'a Product> {
    products.iter().find(|p| p.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn il_catalogo_fa_il_giro_json_e_conserva_i_campi() {
        let mut catalog = Vec::new();
        let id = upsert(
            &mut catalog,
            Product::new("Consulenza", "ora", Money::from_cents(12_500), 22.0),
        );
        assert_eq!(id, 1);
        let printed = to_json(&catalog);
        let read = parse(&printed);
        assert_eq!(read, catalog);
        assert_eq!(read[0].price, Money::from_cents(12_500));
        assert_eq!(read[0].vat, 22.0);
    }

    #[test]
    fn un_nuovo_prodotto_prende_l_id_successivo() {
        let mut catalog = vec![
            Product { id: 4, ..Product::new("A", "unità", Money::ZERO, 0.0) },
            Product { id: 7, ..Product::new("B", "unità", Money::ZERO, 0.0) },
        ];
        let id = upsert(&mut catalog, Product::new("C", "kg", Money::from_units(3), 10.0));
        assert_eq!(id, 8);
        assert_eq!(catalog.len(), 3);
    }

    #[test]
    fn modifica_ed_eliminazione_lavorano_sull_id() {
        let mut catalog = Vec::new();
        let id = upsert(&mut catalog, Product::new("A", "unità", Money::ZERO, 0.0));
        let mut edited = catalog[0].clone();
        edited.name = "B".into();
        assert_eq!(upsert(&mut catalog, edited), id);
        assert_eq!(catalog[0].name, "B");
        assert!(remove(&mut catalog, id));
        assert!(catalog.is_empty());
        assert!(!remove(&mut catalog, id));
    }

    #[test]
    fn i_dati_invalidi_non_si_salvano() {
        assert!(Product::new("", "ora", Money::ZERO, 22.0).validate().is_err());
        assert!(Product::new("A", "", Money::ZERO, 22.0).validate().is_err());
        assert!(Product::new("A", "ora", Money::from_cents(-1), 22.0).validate().is_err());
        assert!(Product::new("A", "ora", Money::ZERO, 101.0).validate().is_err());
        assert!(Product::new("A", "ora", Money::ZERO, 22.0).validate().is_ok());
    }

    #[test]
    fn un_json_rotto_non_impedisce_di_aprire_il_catalogo() {
        assert!(parse("non json").is_empty());
        assert!(parse("").is_empty());
    }
}
