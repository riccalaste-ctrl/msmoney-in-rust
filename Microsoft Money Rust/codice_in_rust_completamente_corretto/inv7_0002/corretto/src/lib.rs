//! Correzioni manuali del batch P-Code `batch_inv7_0002`.
//!
//! Il batch grezzo contiene 500 funzioni generate da `pcode_to_rust.py`; qui
//! sono riscritte in Rust tipizzato le 36 funzioni di accesso elencate sotto.
//! Gli offset sono quelli del decompilato 32-bit originale, ma le viste non
//! rappresentano l'intero oggetto C++: coprono solo i campi letti o scritti
//! dalle funzioni corrette. I puntatori interni non vengono modellati qui,
//! perché sul target x64 la loro larghezza cambia.
//!
//! Ogni funzione conserva l'indirizzo originale nel commento. Il test
//! `inv7_corretto_0002` verifica i valori e i flag; non dichiara ancora
//! l'equivalenza runtime con l'originale.

#![allow(dead_code)]

/// `inv7:6003f329` — `_GetRoiInvElement(int base, int index)`.
///
/// Legge il `double` all'indice richiesto dalla base. L'originale restituisce
/// un valore x87 `float10`, ma il dato memorizzato è un `double`: qui non si
/// finge una precisione a 80 bit che il tipo Rust non conserva.
pub unsafe fn roi_inv_element(base: *const u8, index: usize) -> f64 {
    *(base.add(index * 8) as *const f64)
}

/// `inv7:6003f335` — `_GetRoiRetElement(int base, int index)`.
///
/// Come `roi_inv_element`, con la base spostata di `0x38`.
pub unsafe fn roi_ret_element(base: *const u8, index: usize) -> f64 {
    *(base.add(0x38 + index * 8) as *const f64)
}

/// `inv7:6003f44d` — `_CalculateROI(double iniziale, double finale)`.
///
/// L'originale restituisce zero quando il capitale iniziale è zero; non
/// introduce una divisione per zero.
pub fn calculate_roi(initial: f64, final_value: f64) -> f64 {
    if initial == 0.0 {
        0.0
    } else {
        (final_value - initial) / initial
    }
}

/// Vista dei campi di `CAccount` usati dalle funzioni di questo blocco.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CAccount {
    pub _pad0: [u8; 0x148],
    /// `GetID` e `GetAccountNumber` leggono la stessa word a `+0x148`.
    pub account_number: i16,
    pub _pad1: [u8; 0x16],
    /// `IsHidden` / `SetHidden`, `+0x160`.
    pub hidden: i32,
    pub _pad2: [u8; 0x5c],
    /// `GetBuyingPower`, `+0x1c0`.
    pub buying_power: f64,
    /// `GetMarginBalance`, `+0x1c8`.
    pub margin_balance: f64,
}

impl Default for CAccount {
    fn default() -> Self {
        Self {
            _pad0: [0; 0x148],
            account_number: 0,
            _pad1: [0; 0x16],
            hidden: 0,
            _pad2: [0; 0x5c],
            buying_power: 0.0,
            margin_balance: 0.0,
        }
    }
}

impl CAccount {
    /// `inv7:6003f911` — `CAccount::GetID()`.
    pub fn get_id(&self) -> i32 {
        i32::from(self.account_number)
    }

    /// `inv7:6003f8e8` — `CAccount::GetAccountNumber()`.
    pub fn get_account_number(&self) -> i16 {
        self.account_number
    }

    /// `inv7:6003f8e1` — `CAccount::IsHidden()`.
    pub fn is_hidden(&self) -> i32 {
        self.hidden
    }

    /// `inv7:6003f8d4` — `CAccount::SetHidden(int)`.
    pub fn set_hidden(&mut self, value: i32) {
        self.hidden = value;
    }

    /// `inv7:6003f903` — `CAccount::GetBuyingPower()`.
    pub fn get_buying_power(&self) -> f64 {
        self.buying_power
    }

    /// `inv7:6003f90a` — `CAccount::GetMarginBalance()`.
    pub fn get_margin_balance(&self) -> f64 {
        self.margin_balance
    }
}

/// Vista dei campi di `CPosition` usati dalle funzioni di questo blocco.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CPosition {
    pub _pad0: [u8; 0xc],
    /// `GetAccountNumber`, `+0xc`.
    pub account_number: i16,
    pub _pad1: [u8; 0x2],
    /// `GetQuant`, `+0x10`.
    pub quantity: f64,
    pub _pad2: [u8; 0x18],
    /// `GetIRR`, `+0x30`.
    pub irr: f64,
    /// `GetCurrencyRate` / `SetCurrencyRate`, `+0x38`.
    pub currency_rate: f64,
    pub _pad3: [u8; 0x58],
    /// `GetVestedQuant`, `+0x98`.
    pub vested_quantity: f64,
    /// `GetShortQuant`, `+0xa0`.
    pub short_quantity: f64,
    pub _pad4: [u8; 0x58],
    /// `GetUserNameMode`, byte a `+0x100`.
    pub user_name_mode: u8,
    pub _pad5: [u8; 0x3],
    /// `GetCurrencyID`, `+0x104`.
    pub currency_id: u32,
    pub _pad6: [u8; 0x4],
    /// Flag di posizione, `+0x10c`.
    pub flags: u32,
    pub _pad7: [u8; 0x2c],
}

impl Default for CPosition {
    fn default() -> Self {
        Self {
            _pad0: [0; 0xc],
            account_number: 0,
            _pad1: [0; 0x2],
            quantity: 0.0,
            _pad2: [0; 0x18],
            irr: 0.0,
            currency_rate: 0.0,
            _pad3: [0; 0x58],
            vested_quantity: 0.0,
            short_quantity: 0.0,
            _pad4: [0; 0x58],
            user_name_mode: 0,
            _pad5: [0; 0x3],
            currency_id: 0,
            _pad6: [0; 0x4],
            flags: 0,
            _pad7: [0; 0x2c],
        }
    }
}

impl CPosition {
    /// `inv7:6003f74d` — `CPosition::GetAccountNumber()`.
    pub fn get_account_number(&self) -> i16 {
        self.account_number
    }

    /// `inv7:6003f752` — `CPosition::GetQuant()`.
    pub fn get_quantity(&self) -> f64 {
        self.quantity
    }

    /// `inv7:6003f78b` — `CPosition::GetShortQuant()`.
    pub fn get_short_quantity(&self) -> f64 {
        self.short_quantity
    }

    /// `inv7:6003f784` — `CPosition::GetVestedQuant()`.
    pub fn get_vested_quantity(&self) -> f64 {
        self.vested_quantity
    }

    /// `inv7:6003f76f` — `CPosition::GetIRR()`.
    pub fn get_irr(&self) -> f64 {
        self.irr
    }

    /// `inv7:6003f79f` — `CPosition::GetCurrencyRate()`.
    pub fn get_currency_rate(&self) -> f64 {
        self.currency_rate
    }

    /// `inv7:6003f7a3` — `CPosition::SetCurrencyRate(double)`.
    pub fn set_currency_rate(&mut self, value: f64) {
        self.currency_rate = value;
    }

    /// `inv7:6003f7ad` — `CPosition::GetCurrencyID()`.
    pub fn get_currency_id(&self) -> u32 {
        self.currency_id
    }

    /// `inv7:6003f6c4` — `CPosition::GetUserNameMode()`.
    pub fn get_user_name_mode(&self) -> i32 {
        i32::from(self.user_name_mode)
    }

    /// `inv7:6003f733` — `CPosition::HasPR()`, bit 5.
    pub fn has_pr(&self) -> i32 {
        ((self.flags >> 5) & 1) as i32
    }

    /// `inv7:6003f740` — `CPosition::HasFYI()`, bit 6.
    pub fn has_fyi(&self) -> i32 {
        ((self.flags >> 6) & 1) as i32
    }

    /// `inv7:6003f726` — `CPosition::HasNews()`, bit 4.
    pub fn has_news(&self) -> i32 {
        ((self.flags >> 4) & 1) as i32
    }

    /// `inv7:6003f70a` — `CPosition::IsTransacted()`, bit 7.
    pub fn is_transacted(&self) -> i32 {
        ((self.flags >> 7) & 1) as i32
    }

    /// `inv7:6003f6cc` — `CPosition::CanAggregate()`, bit 12.
    pub fn can_aggregate(&self) -> i32 {
        ((self.flags >> 12) & 1) as i32
    }

    /// `inv7:6003f7c1` — `CPosition::ConvertedToEuro()`, bit 18.
    pub fn converted_to_euro(&self) -> i32 {
        ((self.flags >> 18) & 1) as i32
    }

    /// `inv7:6003f7ce` — `CPosition::SetConvertedToEuro(int)`.
    pub fn set_converted_to_euro(&mut self, value: i32) {
        self.flags = (self.flags & 0xfffb_ffff) | (((value & 1) as u32) << 18);
    }

    /// `inv7:6003f7b4` — `CPosition::SetCurrencyID(CURID, int)`.
    /// Il secondo parametro non viene usato dall'originale.
    pub fn set_currency_id(&mut self, value: u32) {
        self.currency_id = value;
    }

    /// `inv7:6003f717` — `CPosition::IsDragTarget()`, bit 8 del complemento.
    pub fn is_drag_target(&self) -> i32 {
        ((!self.flags >> 8) & 1) as i32
    }
}

/// Vista dei campi di `CHeading` usati dalle funzioni di questo blocco.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CHeading {
    pub _pad0: [u8; 0x14],
    /// Nome inline a `+0x14`; il metodo espone il puntatore come l'originale.
    pub name: [u8; 0x104],
    /// `GetIRR`, `+0x118`.
    pub irr: f64,
    pub _pad1: [u8; 0x20],
    /// `GetSortOrder` / `SetSortOrder`, `+0x140`.
    pub sort_order: i32,
}

impl Default for CHeading {
    fn default() -> Self {
        Self {
            _pad0: [0; 0x14],
            name: [0; 0x104],
            irr: 0.0,
            _pad1: [0; 0x20],
            sort_order: 0,
        }
    }
}

impl CHeading {
    /// `inv7:6003f8c2` — `CHeading::GetID()`; la classe base non ha id.
    pub fn get_id(&self) -> i32 {
        -1
    }

    /// `inv7:6003f857` — `CHeading::GetAccountNumber()`; la classe base non
    /// ha un conto.
    pub fn get_account_number(&self) -> i16 {
        -1
    }

    /// `inv7:6003f893` — `CHeading::GetIRR()`.
    pub fn get_irr(&self) -> f64 {
        self.irr
    }

    /// `inv7:6003f8bb` — `CHeading::GetSortOrder()`.
    pub fn get_sort_order(&self) -> i32 {
        self.sort_order
    }

    /// `inv7:6003f8ae` — `CHeading::SetSortOrder(int)`.
    pub fn set_sort_order(&mut self, value: i32) {
        self.sort_order = value;
    }

    /// `inv7:6003f875` — `CHeading::GetHeadingNamePtr()`: `this + 0x14`.
    pub fn heading_name_ptr(&self) -> *const u8 {
        self.name.as_ptr()
    }
}

/// Vista di `CCurrencyHeading`: `GetID` legge `+0x248`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CCurrencyHeading {
    pub _pad0: [u8; 0x248],
    pub id: i32,
}

impl Default for CCurrencyHeading {
    fn default() -> Self {
        Self {
            _pad0: [0; 0x248],
            id: 0,
        }
    }
}

impl CCurrencyHeading {
    /// `inv7:6003f8cd` — `CCurrencyHeading::GetID()`.
    pub fn get_id(&self) -> i32 {
        self.id
    }
}

/// Vista di `CMyDrag`: il flag di trascinamento è a `+8`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CMyDrag {
    pub _pad0: [u8; 8],
    pub flags: u32,
}

impl CMyDrag {
    /// `inv7:60043d33` — `CMyDrag::IsDragging()`.
    pub fn is_dragging(&self) -> i32 {
        i32::from(self.flags != 0)
    }

    /// `inv7:60043d3c` — `CMyDrag::IsLeftDragging()`.
    pub fn is_left_dragging(&self) -> i32 {
        (self.flags & 1) as i32
    }

    /// `inv7:60043d43` — `CMyDrag::IsRightDragging()`.
    pub fn is_right_dragging(&self) -> i32 {
        (self.flags & 2) as i32
    }
}

/// Vista di `CPortData`: `GetLoadTime` legge `+0x10`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CPortData {
    pub _pad0: [u8; 0x10],
    pub load_time: f64,
}

impl CPortData {
    /// `inv7:6003f919` — `CPortData::GetLoadTime()`.
    pub fn get_load_time(&self) -> f64 {
        self.load_time
    }
}

/// Vista di `CDataRecord`: `GetRecordType` legge il byte a `+4`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CDataRecord {
    pub _pad0: [u8; 4],
    pub record_type: u8,
}

impl CDataRecord {
    /// `inv7:6003f69f` — `CDataRecord::GetRecordType()`.
    pub fn get_record_type(&self) -> u8 {
        self.record_type
    }

    /// `inv7:6003f695` — `CDataRecord::SetRecordType(uchar)`.
    pub fn set_record_type(&mut self, value: u8) {
        self.record_type = value;
    }
}

/// Vista di `CCapitalizationHeading`: `GetID` legge `+0x148`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CCapitalizationHeading {
    pub _pad0: [u8; 0x148],
    pub id: i32,
}

impl Default for CCapitalizationHeading {
    fn default() -> Self {
        Self {
            _pad0: [0; 0x148],
            id: 0,
        }
    }
}

impl CCapitalizationHeading {
    /// `inv7:6003f8c6` — `CCapitalizationHeading::GetID()`.
    pub fn get_id(&self) -> i32 {
        self.id
    }
}

/// Vista di `CInvestorRoot`: `GetServerRoot` legge il puntatore a `+0x10`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CInvestorRoot {
    pub _pad0: [u8; 0x10],
    pub server_root: *mut u8,
}

impl Default for CInvestorRoot {
    fn default() -> Self {
        Self {
            _pad0: [0; 0x10],
            server_root: std::ptr::null_mut(),
        }
    }
}

impl CInvestorRoot {
    /// `inv7:6003f88f` — `CInvestorRoot::GetServerRoot()`.
    pub fn get_server_root(&self) -> *mut u8 {
        self.server_root
    }
}

/// Vista di `CFinderScreen`: `GetMaxResults` legge `+0x2c`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFinderScreen {
    pub _pad0: [u8; 0x2c],
    pub max_results: i32,
}

impl Default for CFinderScreen {
    fn default() -> Self {
        Self {
            _pad0: [0; 0x2c],
            max_results: 0,
        }
    }
}

impl CFinderScreen {
    /// `inv7:60050c88` — `CFinderScreen::GetMaxResults()`.
    pub fn get_max_results(&self) -> i32 {
        self.max_results
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conto_conserva_numero_flag_e_saldi() {
        let mut account = CAccount::default();
        account.account_number = 123;
        account.hidden = 1;
        account.buying_power = 1_234.5;
        account.margin_balance = -42.25;

        assert_eq!(account.get_id(), 123);
        assert_eq!(account.get_account_number(), 123);
        assert_eq!(account.is_hidden(), 1);
        assert_eq!(account.get_buying_power(), 1_234.5);
        assert_eq!(account.get_margin_balance(), -42.25);

        account.set_hidden(0);
        assert_eq!(account.is_hidden(), 0);
    }

    #[test]
    fn posizione_conserva_quantita_cambio_e_flag() {
        let mut position = CPosition::default();
        position.account_number = 7;
        position.quantity = 2.5;
        position.short_quantity = 1.25;
        position.vested_quantity = 2.0;
        position.irr = 0.125;
        position.currency_rate = 1.5;
        position.currency_id = 43;
        position.user_name_mode = 2;
        position.flags = (1 << 4) | (1 << 5) | (1 << 6) | (1 << 7) | (1 << 12) | (1 << 18);

        assert_eq!(position.get_account_number(), 7);
        assert_eq!(position.get_quantity(), 2.5);
        assert_eq!(position.get_short_quantity(), 1.25);
        assert_eq!(position.get_vested_quantity(), 2.0);
        assert_eq!(position.get_irr(), 0.125);
        assert_eq!(position.get_currency_rate(), 1.5);
        assert_eq!(position.get_currency_id(), 43);
        assert_eq!(position.get_user_name_mode(), 2);
        assert_eq!(position.has_pr(), 1);
        assert_eq!(position.has_fyi(), 1);
        assert_eq!(position.has_news(), 1);
        assert_eq!(position.is_transacted(), 1);
        assert_eq!(position.can_aggregate(), 1);
        assert_eq!(position.converted_to_euro(), 1);

        position.set_currency_rate(1.75);
        assert_eq!(position.get_currency_rate(), 1.75);
    }

    #[test]
    fn posizione_senza_flag_restituisce_zero() {
        let position = CPosition::default();
        assert_eq!(position.has_pr(), 0);
        assert_eq!(position.has_fyi(), 0);
        assert_eq!(position.has_news(), 0);
        assert_eq!(position.is_transacted(), 0);
        assert_eq!(position.can_aggregate(), 0);
        assert_eq!(position.converted_to_euro(), 0);
    }

    #[test]
    fn intestazione_conserva_irr_ordine_e_nome() {
        let mut heading = CHeading::default();
        heading.irr = 0.25;
        heading.sort_order = 4;
        heading.name[0] = b'X';

        assert_eq!(heading.get_id(), -1);
        assert_eq!(heading.get_account_number(), -1);
        assert_eq!(heading.get_irr(), 0.25);
        assert_eq!(heading.get_sort_order(), 4);
        unsafe {
            assert_eq!(*heading.heading_name_ptr(), b'X');
        }

        heading.set_sort_order(9);
        assert_eq!(heading.get_sort_order(), 9);
    }

    #[test]
    fn valuta_e_classi_accessorie() {
        let mut currency = CCurrencyHeading::default();
        currency.id = 43;
        assert_eq!(currency.get_id(), 43);

        let mut drag = CMyDrag::default();
        assert_eq!(drag.is_dragging(), 0);
        assert_eq!(drag.is_left_dragging(), 0);
        assert_eq!(drag.is_right_dragging(), 0);
        drag.flags = 3;
        assert_eq!(drag.is_dragging(), 1);
        assert_eq!(drag.is_left_dragging(), 1);
        assert_eq!(drag.is_right_dragging(), 2);

        let mut port = CPortData::default();
        port.load_time = 12.5;
        assert_eq!(port.get_load_time(), 12.5);

        let mut record = CDataRecord::default();
        record.record_type = 9;
        assert_eq!(record.get_record_type(), 9);
        record.set_record_type(11);
        assert_eq!(record.get_record_type(), 11);

        let mut finder = CFinderScreen::default();
        finder.max_results = 50;
        assert_eq!(finder.get_max_results(), 50);

        let mut capitalization = CCapitalizationHeading::default();
        capitalization.id = 77;
        assert_eq!(capitalization.get_id(), 77);

        let mut investor = CInvestorRoot::default();
        assert!(investor.get_server_root().is_null());
        investor.server_root = 0x1234 as *mut u8;
        assert_eq!(investor.get_server_root(), 0x1234 as *mut u8);
    }

    #[test]
    fn roi_e_flag_di_convertibilita() {
        assert_eq!(calculate_roi(0.0, 10.0), 0.0);
        assert_eq!(calculate_roi(100.0, 125.0), 0.25);

        let mut position = CPosition::default();
        position.flags = 1 << 8;
        assert_eq!(position.is_drag_target(), 0);
        position.flags = 0;
        assert_eq!(position.is_drag_target(), 1);

        position.set_converted_to_euro(1);
        assert_eq!(position.converted_to_euro(), 1);
        position.set_converted_to_euro(0);
        assert_eq!(position.converted_to_euro(), 0);

        position.set_currency_id(24);
        assert_eq!(position.get_currency_id(), 24);
    }

    #[test]
    fn helper_roi_leggono_i_double_alla_base_giusta() {
        let values = [1.25_f64, 9.5];
        unsafe {
            assert_eq!(roi_inv_element(values.as_ptr() as *const u8, 0), 1.25);
            assert_eq!(roi_inv_element(values.as_ptr() as *const u8, 1), 9.5);
        }

        let mut buffer = [0_u8; 0x50];
        unsafe {
            (buffer.as_mut_ptr().add(0x38 + 8) as *mut f64).write(3.5);
            assert_eq!(roi_ret_element(buffer.as_ptr(), 1), 3.5);
        }
    }
}
