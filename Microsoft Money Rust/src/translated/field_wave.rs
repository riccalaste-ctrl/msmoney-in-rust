//! Ondata di accessor/setter scalari generata da `tools/generate_field_wave.py`.
//!
//! Ogni funzione conserva l'offset del decompilato e legge/scrive un tipo
//! scalare. Non contiene chiamate, tabelle o vtable. `compila` non significa
//! equivalenza runtime: i test verificano solo il layout e il valore.

#![allow(dead_code)]

unsafe fn read_at<T: Copy>(base: *const u8, offset: usize) -> T {
    (base.add(offset) as *const T).read_unaligned()
}

unsafe fn write_at<T: Copy>(base: *mut u8, offset: usize, value: T) {
    (base.add(offset) as *mut T).write_unaligned(value);
}

/// `dbcnv99:29021f82` — FUN_29021f82: *(undefined4 *)((int)this + 4) = param_1;
pub unsafe fn fn_dbcnv99_29021f82(this: *mut u8, value: u32) {
    write_at(this, 4, value);
}

/// `dbcnv99:2902c713` — FUN_2902c713: return *(undefined4 *)(param_1 + 0x6b);
pub unsafe fn fn_dbcnv99_2902c713(this: *const u8) -> u32 {
    read_at(this, 107)
}

/// `dbcnv99:2903623b` — FUN_2903623b: return *(undefined4 *)(param_1 + 8);
pub unsafe fn fn_dbcnv99_2903623b(this: *const u8) -> u32 {
    read_at(this, 8)
}

/// `dbcnv99:29036390` — FUN_29036390: return *(undefined4 *)(param_1 + 8);
pub unsafe fn fn_dbcnv99_29036390(this: *const u8) -> u32 {
    read_at(this, 8)
}

/// `dbcnv99:29036400` — FUN_29036400: return *(undefined4 *)(param_1 + 8);
pub unsafe fn fn_dbcnv99_29036400(this: *const u8) -> u32 {
    read_at(this, 8)
}

/// `dbcnv99:290364ac` — FUN_290364ac: return *(undefined4 *)(param_1 + 8);
pub unsafe fn fn_dbcnv99_290364ac(this: *const u8) -> u32 {
    read_at(this, 8)
}

/// `dbcnv99:290364ec` — FUN_290364ec: return *(undefined2 *)(param_1 + 8);
pub unsafe fn fn_dbcnv99_290364ec(this: *const u8) -> u16 {
    read_at(this, 8)
}

/// `dbcnv99:290365fb` — FUN_290365fb: return *(undefined2 *)(param_1 + 0xcd);
pub unsafe fn fn_dbcnv99_290365fb(this: *const u8) -> u16 {
    read_at(this, 205)
}

/// `dbcnv99:2903663b` — FUN_2903663b: *(undefined2 *)((int)this + 0xcd) = param_1;
pub unsafe fn fn_dbcnv99_2903663b(this: *mut u8, value: u16) {
    write_at(this, 205, value);
}

/// `dbcnv99:29036654` — FUN_29036654: return *(undefined2 *)(param_1 + 0xc);
pub unsafe fn fn_dbcnv99_29036654(this: *const u8) -> u16 {
    read_at(this, 12)
}

/// `dbcnv99:29036659` — FUN_29036659: *(undefined2 *)((int)this + 0xc) = param_1;
pub unsafe fn fn_dbcnv99_29036659(this: *mut u8, value: u16) {
    write_at(this, 12, value);
}

/// `hhctrl:5d31f07d` — FUN_5d31f07d: return *(undefined4 *)(param_1 + 0x218);
pub unsafe fn fn_hhctrl_5d31f07d(this: *const u8) -> u32 {
    read_at(this, 536)
}

/// `hhctrl:5d321423` — FUN_5d321423: *(undefined4 *)((int)this + 4) = param_1;
pub unsafe fn fn_hhctrl_5d321423(this: *mut u8, value: u32) {
    write_at(this, 4, value);
}

/// `hhctrl:5d33cc00` — FUN_5d33cc00: return *(undefined4 *)(param_1 + 0x18);
pub unsafe fn fn_hhctrl_5d33cc00(this: *const u8) -> u32 {
    read_at(this, 24)
}

/// `hhctrl:5d33f9d0` — FUN_5d33f9d0: return *(undefined4 *)(param_1 + 0x2c);
pub unsafe fn fn_hhctrl_5d33f9d0(this: *const u8) -> u32 {
    read_at(this, 44)
}

/// `hhctrl:5d33fb4e` — FUN_5d33fb4e: return *(undefined4 *)(param_1 + 0x1c);
pub unsafe fn fn_hhctrl_5d33fb4e(this: *const u8) -> u32 {
    read_at(this, 28)
}

/// `hhctrl:5d33fbba` — FUN_5d33fbba: return *(undefined2 *)(param_1 + 8);
pub unsafe fn fn_hhctrl_5d33fbba(this: *const u8) -> u16 {
    read_at(this, 8)
}

/// `hhctrl:5d33fcc2` — FUN_5d33fcc2: return *(undefined4 *)(param_1 + 4);
pub unsafe fn fn_hhctrl_5d33fcc2(this: *const u8) -> u32 {
    read_at(this, 4)
}

/// `hhctrl:5d33fcc6` — FUN_5d33fcc6: return *(undefined4 *)(param_1 + 0xc);
pub unsafe fn fn_hhctrl_5d33fcc6(this: *const u8) -> u32 {
    read_at(this, 12)
}

/// `hhctrl:5d33fcca` — FUN_5d33fcca: return *(undefined4 *)(param_1 + 0x20);
pub unsafe fn fn_hhctrl_5d33fcca(this: *const u8) -> u32 {
    read_at(this, 32)
}

/// `hhctrl:5d34143b` — FUN_5d34143b: return *(undefined4 *)(param_1 + 0x278);
pub unsafe fn fn_hhctrl_5d34143b(this: *const u8) -> u32 {
    read_at(this, 632)
}

/// `hhctrl:5d34a5ed` — FUN_5d34a5ed: return *(undefined4 *)(param_1 + 8);
pub unsafe fn fn_hhctrl_5d34a5ed(this: *const u8) -> u32 {
    read_at(this, 8)
}

/// `inv7:6001339f` — SetWindowStyle: *(ulong *)(this + 0x10c) = param_1;
pub unsafe fn fn_inv7_6001339f(this: *mut u8, value: u32) {
    write_at(this, 268, value);
}

/// `inv7:60033199` — SetDefaultButton: *(int *)(this + 0xc) = param_1;
pub unsafe fn fn_inv7_60033199(this: *mut u8, value: i32) {
    write_at(this, 12, value);
}

/// `inv7:6003474a` — SetLastBuySellTranDate: *(long *)(this + 300) = param_1;
pub unsafe fn fn_inv7_6003474a(this: *mut u8, value: i32) {
    write_at(this, 300, value);
}

/// `inv7:60034757` — SetLastTranDate: *(long *)(this + 0x130) = param_1;
pub unsafe fn fn_inv7_60034757(this: *mut u8, value: i32) {
    write_at(this, 304, value);
}

/// `inv7:60037911` — SetCurrentValue: *(double *)(this + 0x270) = param_1;
pub unsafe fn fn_inv7_60037911(this: *mut u8, value: f64) {
    write_at(this, 624, value);
}

/// `inv7:60038604` — GetCurrencyID: return *(CURID *)(this + 0x1b4);
pub unsafe fn fn_inv7_60038604(this: *const u8) -> u32 {
    read_at(this, 436)
}

/// `inv7:6003ba76` — MissingCurrencyRates: return *(int *)(this + 0x44);
pub unsafe fn fn_inv7_6003ba76(this: *const u8) -> i32 {
    read_at(this, 68)
}

/// `inv7:6003ba7a` — SetMissingCurrencyRates: *(int *)(this + 0x44) = param_1;
pub unsafe fn fn_inv7_6003ba7a(this: *mut u8, value: i32) {
    write_at(this, 68, value);
}

/// `inv7:60058247` — SetAdvisorFYIMode: *(int *)(this + 0x28) = param_1;
pub unsafe fn fn_inv7_60058247(this: *mut u8, value: i32) {
    write_at(this, 40, value);
}

/// `inv7:6005fb0f` — SetInnerWindowColor: *(ulong *)(this + 0x78) = param_1;
pub unsafe fn fn_inv7_6005fb0f(this: *mut u8, value: u32) {
    write_at(this, 120, value);
}

/// `inv7:6007d09b` — IsLastElement: return *(int *)(this + 0x14);
pub unsafe fn fn_inv7_6007d09b(this: *const u8) -> i32 {
    read_at(this, 20)
}

/// `inv7:6007d09f` — SetSectionId: *(int *)(this + 0x14) = param_1;
pub unsafe fn fn_inv7_6007d09f(this: *mut u8, value: i32) {
    write_at(this, 20, value);
}

/// `inv7:60083ad4` — SetHasBeenPrinted: *(int *)(this + 0x10) = param_1;
pub unsafe fn fn_inv7_60083ad4(this: *mut u8, value: i32) {
    write_at(this, 16, value);
}

/// `inv7:60083b25` — SetLastElement: *(int *)(this + 0x14) = param_1;
pub unsafe fn fn_inv7_60083b25(this: *mut u8, value: i32) {
    write_at(this, 20, value);
}

/// `inv7:6008d91b` — IsStarting: return *(int *)(this + 0x40);
pub unsafe fn fn_inv7_6008d91b(this: *const u8) -> i32 {
    read_at(this, 64)
}

/// `inv7:6008d923` — SetStarting: *(int *)(this + 0x40) = param_1;
pub unsafe fn fn_inv7_6008d923(this: *mut u8, value: i32) {
    write_at(this, 64, value);
}

/// `inv7:6008d92d` — InBeta: return *(int *)(this + 0x78);
pub unsafe fn fn_inv7_6008d92d(this: *const u8) -> i32 {
    read_at(this, 120)
}

/// `inv7:6008d931` — SetBeta: *(int *)(this + 0x78) = param_1;
pub unsafe fn fn_inv7_6008d931(this: *mut u8, value: i32) {
    write_at(this, 120, value);
}

/// `inv7:6008d97f` — IsIPK: return *(int *)(this + 0x58);
pub unsafe fn fn_inv7_6008d97f(this: *const u8) -> i32 {
    read_at(this, 88)
}

/// `inv7:6008d983` — SetPlatform: *(int *)(this + 0x58) = param_1;
pub unsafe fn fn_inv7_6008d983(this: *mut u8, value: i32) {
    write_at(this, 88, value);
}

/// `inv7:6008da1b` — GetIPKBrokerID: return *(int *)(this + 0x5c);
pub unsafe fn fn_inv7_6008da1b(this: *const u8) -> i32 {
    read_at(this, 92)
}

/// `inv7:6008da1f` — SetIPKBrokerID: *(int *)(this + 0x5c) = param_1;
pub unsafe fn fn_inv7_6008da1f(this: *mut u8, value: i32) {
    write_at(this, 92, value);
}

/// `inv7:6008da53` — GetAdvisorFYIMode: return *(int *)(this + 0x6c);
pub unsafe fn fn_inv7_6008da53(this: *const u8) -> i32 {
    read_at(this, 108)
}

/// `inv7:6008da57` — SetAdvisorFYIMode: *(int *)(this + 0x6c) = param_1;
pub unsafe fn fn_inv7_6008da57(this: *mut u8, value: i32) {
    write_at(this, 108, value);
}

/// `inv7:6008da61` — SuppressHelpMenu: return *(int *)(this + 0x74);
pub unsafe fn fn_inv7_6008da61(this: *const u8) -> i32 {
    read_at(this, 116)
}

/// `inv7:6008da8a` — IPKComponentModel: return *(int *)(this + 0x70);
pub unsafe fn fn_inv7_6008da8a(this: *const u8) -> i32 {
    read_at(this, 112)
}

/// `inv7:6008da8e` — SetIPKComponentModel: *(int *)(this + 0x70) = param_1;
pub unsafe fn fn_inv7_6008da8e(this: *mut u8, value: i32) {
    write_at(this, 112, value);
}

/// `inv7:6008db5a` — GetMenuPadTextColor: return *(ulong *)(this + 0x44);
pub unsafe fn fn_inv7_6008db5a(this: *const u8) -> u32 {
    read_at(this, 68)
}

/// `inv7:6008db5e` — SetMenuPadTextColor: *(ulong *)(this + 0x44) = param_1;
pub unsafe fn fn_inv7_6008db5e(this: *mut u8, value: u32) {
    write_at(this, 68, value);
}

/// `inv7:6008db68` — GetMenuPadTextColorMouseOver: return *(ulong *)(this + 0x48);
pub unsafe fn fn_inv7_6008db68(this: *const u8) -> u32 {
    read_at(this, 72)
}

/// `inv7:6008db6c` — SetMenuPadTextColorMouseOver: *(ulong *)(this + 0x48) = param_1;
pub unsafe fn fn_inv7_6008db6c(this: *mut u8, value: u32) {
    write_at(this, 72, value);
}

/// `inv7:6008db76` — GetMenuPadBkColor: return *(ulong *)(this + 0x4c);
pub unsafe fn fn_inv7_6008db76(this: *const u8) -> u32 {
    read_at(this, 76)
}

/// `inv7:6008dc02` — SetMenuPadBkColor: *(ulong *)(this + 0x4c) = param_1;
pub unsafe fn fn_inv7_6008dc02(this: *mut u8, value: u32) {
    write_at(this, 76, value);
}

/// `inv7:6008dc0c` — GetTitleTextColor: return *(ulong *)(this + 0x50);
pub unsafe fn fn_inv7_6008dc0c(this: *const u8) -> u32 {
    read_at(this, 80)
}

/// `inv7:6008dc10` — SetTitleTextColor: *(ulong *)(this + 0x50) = param_1;
pub unsafe fn fn_inv7_6008dc10(this: *mut u8, value: u32) {
    write_at(this, 80, value);
}

/// `inv7:6008dc1a` — GetTitleBackgroundColor: return *(ulong *)(this + 0x54);
pub unsafe fn fn_inv7_6008dc1a(this: *const u8) -> u32 {
    read_at(this, 84)
}

/// `inv7:6008dc1e` — SetTitleBackgroundColor: *(ulong *)(this + 0x54) = param_1;
pub unsafe fn fn_inv7_6008dc1e(this: *mut u8, value: u32) {
    write_at(this, 84, value);
}

/// `inv7:6008dc38` — UsesWosa: return *(int *)(this + 0x34);
pub unsafe fn fn_inv7_6008dc38(this: *const u8) -> i32 {
    read_at(this, 52)
}

/// `inv7:6008dc3c` — SetUsesWosa: *(int *)(this + 0x34) = param_1;
pub unsafe fn fn_inv7_6008dc3c(this: *mut u8, value: i32) {
    write_at(this, 52, value);
}

/// `inv7:6008dc46` — IsPlugIn: return *(int *)(this + 0x30);
pub unsafe fn fn_inv7_6008dc46(this: *const u8) -> i32 {
    read_at(this, 48)
}

/// `inv7:6008dc4a` — SetPlugIn: *(int *)(this + 0x30) = param_1;
pub unsafe fn fn_inv7_6008dc4a(this: *mut u8, value: i32) {
    write_at(this, 48, value);
}

/// `inv7:6008e5b8` — GetBackgroundColor: return *(ulong *)(this + 0x628);
pub unsafe fn fn_inv7_6008e5b8(this: *const u8) -> u32 {
    read_at(this, 1576)
}

/// `inv7:6008e5bf` — GetChartBackgroundColor: return *(ulong *)(this + 0x630);
pub unsafe fn fn_inv7_6008e5bf(this: *const u8) -> u32 {
    read_at(this, 1584)
}

/// `inv7:60094f7b` — GetSecurityLevel: return *(SECURITY_LEVEL *)(this + 0x718);
pub unsafe fn fn_inv7_60094f7b(this: *const u8) -> u32 {
    read_at(this, 1816)
}

/// `inv7:600bb6fd` — GetError: return *(long *)(this + 0x20);
pub unsafe fn fn_inv7_600bb6fd(this: *const u8) -> i32 {
    read_at(this, 32)
}

/// `inv7:600c1dcb` — SetTotal: *(double *)(this + 0x2c) = param_1;
pub unsafe fn fn_inv7_600c1dcb(this: *mut u8, value: f64) {
    write_at(this, 44, value);
}

/// `itircl:5d51beb8` — FUN_5d51beb8: *(undefined2 *)(param_1 + 0x22) = param_2;
pub unsafe fn fn_itircl_5d51beb8(this: *mut u8, value: u16) {
    write_at(this, 34, value);
}

/// `j3cvt:251030dc` — FUN_251030dc: return *(undefined4 *)(param_1 + 0x18);
pub unsafe fn fn_j3cvt_251030dc(this: *const u8) -> u32 {
    read_at(this, 24)
}

/// `j3cvt:2510a5d5` — FUN_2510a5d5: return *(undefined4 *)(param_1 + 4);
pub unsafe fn fn_j3cvt_2510a5d5(this: *const u8) -> u32 {
    read_at(this, 4)
}

/// `j3cvt:2510bb06` — FUN_2510bb06: return *(undefined4 *)(param_1 + 8);
pub unsafe fn fn_j3cvt_2510bb06(this: *const u8) -> u32 {
    read_at(this, 8)
}

/// `j3cvt:2510bb0a` — FUN_2510bb0a: *(undefined4 *)((int)this + 8) = param_1;
pub unsafe fn fn_j3cvt_2510bb0a(this: *mut u8, value: u32) {
    write_at(this, 8, value);
}

/// `mfc42:5f47f59f` — FUN_5f47f59f: *(undefined4 *)((int)this + 4) = param_1;
pub unsafe fn fn_mfc42_5f47f59f(this: *mut u8, value: u32) {
    write_at(this, 4, value);
}

/// `mnyagent:0040369d` — FUN_0040369d: *(undefined4 *)((int)this + 0xcc) = param_1;
pub unsafe fn fn_mnyagent_0040369d(this: *mut u8, value: u32) {
    write_at(this, 204, value);
}

/// `mnyinet:286e19d3` — FUN_286e19d3: return *(undefined4 *)(param_1 + 8);
pub unsafe fn fn_mnyinet_286e19d3(this: *const u8) -> u32 {
    read_at(this, 8)
}

/// `mnyinet:286e2afb` — FUN_286e2afb: return *(undefined4 *)(param_1 + 0x164);
pub unsafe fn fn_mnyinet_286e2afb(this: *const u8) -> u32 {
    read_at(this, 356)
}

/// `mnyinet:286e7488` — FUN_286e7488: return *(undefined4 *)(param_1 + 0x28);
pub unsafe fn fn_mnyinet_286e7488(this: *const u8) -> u32 {
    read_at(this, 40)
}

/// `mnyui:29466879` — FUN_29466879: *(undefined4 *)((int)this + 0xcc) = param_1;
pub unsafe fn fn_mnyui_29466879(this: *mut u8, value: u32) {
    write_at(this, 204, value);
}

/// `mnyui:29466886` — FUN_29466886: *(undefined4 *)((int)this + 0xd0) = param_1;
pub unsafe fn fn_mnyui_29466886(this: *mut u8, value: u32) {
    write_at(this, 208, value);
}

/// `mnyui:294668d4` — FUN_294668d4: *(undefined4 *)((int)this + 0xd4) = param_1;
pub unsafe fn fn_mnyui_294668d4(this: *mut u8, value: u32) {
    write_at(this, 212, value);
}

/// `mnyui:294668f4` — FUN_294668f4: *(undefined4 *)((int)this + 0xd8) = param_1;
pub unsafe fn fn_mnyui_294668f4(this: *mut u8, value: u32) {
    write_at(this, 216, value);
}

/// `mpacct:20002395` — FUN_20002395: return *(undefined4 *)(param_1 + 0x104);
pub unsafe fn fn_mpacct_20002395(this: *const u8) -> u32 {
    read_at(this, 260)
}

/// `mpacct:200029d9` — FUN_200029d9: *(undefined4 *)((int)this + 0xec) = param_1;
pub unsafe fn fn_mpacct_200029d9(this: *mut u8, value: u32) {
    write_at(this, 236, value);
}

/// `mpamgr:233073cb` — FUN_233073cb: return *(undefined4 *)(param_1 + 0x2c);
pub unsafe fn fn_mpamgr_233073cb(this: *const u8) -> u32 {
    read_at(this, 44)
}

/// `mpamgr:2330823d` — FUN_2330823d: return *(undefined4 *)(param_1 + 0x38);
pub unsafe fn fn_mpamgr_2330823d(this: *const u8) -> u32 {
    read_at(this, 56)
}

/// `mpamgr:23308241` — FUN_23308241: return *(undefined4 *)(param_1 + 0x3c);
pub unsafe fn fn_mpamgr_23308241(this: *const u8) -> u32 {
    read_at(this, 60)
}

/// `mpbank:2010b291` — FUN_2010b291: return *(undefined4 *)(param_1 + 0x2c);
pub unsafe fn fn_mpbank_2010b291(this: *const u8) -> u32 {
    read_at(this, 44)
}

/// `mpbdgt:20205548` — FUN_20205548: *(undefined4 *)((int)this + 0x8c) = param_1;
pub unsafe fn fn_mpbdgt_20205548(this: *mut u8, value: u32) {
    write_at(this, 140, value);
}

/// `mpbdgt:20205555` — FUN_20205555: *(undefined4 *)((int)this + 0x90) = param_1;
pub unsafe fn fn_mpbdgt_20205555(this: *mut u8, value: u32) {
    write_at(this, 144, value);
}

/// `mpbdgt:202055fc` — FUN_202055fc: *(undefined4 *)((int)this + 0x84) = param_1;
pub unsafe fn fn_mpbdgt_202055fc(this: *mut u8, value: u32) {
    write_at(this, 132, value);
}

/// `mpbdgt:20205609` — FUN_20205609: *(undefined4 *)((int)this + 0x88) = param_1;
pub unsafe fn fn_mpbdgt_20205609(this: *mut u8, value: u32) {
    write_at(this, 136, value);
}

/// `mpbdgt:2020cd31` — FUN_2020cd31: return *(undefined4 *)(param_1 + 300);
pub unsafe fn fn_mpbdgt_2020cd31(this: *const u8) -> u32 {
    read_at(this, 300)
}

/// `mpbill:2030ea48` — FUN_2030ea48: return *(undefined4 *)(param_1 + 0x380);
pub unsafe fn fn_mpbill_2030ea48(this: *const u8) -> u32 {
    read_at(this, 896)
}

/// `mpbill:20310455` — FUN_20310455: return *(undefined4 *)(param_1 + 0xc);
pub unsafe fn fn_mpbill_20310455(this: *const u8) -> u32 {
    read_at(this, 12)
}

/// `mpbill:20310459` — FUN_20310459: return *(undefined4 *)(param_1 + 0x34);
pub unsafe fn fn_mpbill_20310459(this: *const u8) -> u32 {
    read_at(this, 52)
}

/// `mpcshfn:2af0cf73` — FUN_2af0cf73: *(undefined4 *)((int)this + 0x120) = param_1;
pub unsafe fn fn_mpcshfn_2af0cf73(this: *mut u8, value: u32) {
    write_at(this, 288, value);
}

/// `mpcshfn:2af0d072` — FUN_2af0d072: *(undefined8 *)((int)this + 0x118) = param_1;
pub unsafe fn fn_mpcshfn_2af0d072(this: *mut u8, value: u64) {
    write_at(this, 280, value);
}

/// `mpcshfn:2af0e60a` — FUN_2af0e60a: *(undefined4 *)((int)this + 0x84) = param_1;
pub unsafe fn fn_mpcshfn_2af0e60a(this: *mut u8, value: u32) {
    write_at(this, 132, value);
}

/// `mpiue:2ac03c85` — FUN_2ac03c85: return *(undefined4 *)(param_1 + 0x2ec);
pub unsafe fn fn_mpiue_2ac03c85(this: *const u8) -> u32 {
    read_at(this, 748)
}

/// `mpiue:2ac03d96` — FUN_2ac03d96: return *(undefined4 *)(param_1 + 0x2f0);
pub unsafe fn fn_mpiue_2ac03d96(this: *const u8) -> u32 {
    read_at(this, 752)
}

/// `mploan:20d03abc` — FUN_20d03abc: *(undefined4 *)((int)this + 0xe8) = param_1;
pub unsafe fn fn_mploan_20d03abc(this: *mut u8, value: u32) {
    write_at(this, 232, value);
}

/// `mpplan:21106edb` — FUN_21106edb: *(undefined4 *)((int)this + 0x84) = param_1;
pub unsafe fn fn_mpplan_21106edb(this: *mut u8, value: u32) {
    write_at(this, 132, value);
}

/// `mpweb:22d5279a` — FUN_22d5279a: *(undefined4 *)((int)this + 0x2080) = param_1;
pub unsafe fn fn_mpweb_22d5279a(this: *mut u8, value: u32) {
    write_at(this, 8320, value);
}

/// `msinfo32:00442aaf` — FUN_00442aaf: return *(undefined4 *)(param_1 + 0x94);
pub unsafe fn fn_msinfo32_00442aaf(this: *const u8) -> u32 {
    read_at(this, 148)
}

/// `msisam10:1b0072ab` — FUN_1b0072ab: return *(undefined1 *)(param_1 + 2);
pub unsafe fn fn_msisam10_1b0072ab(this: *const u8) -> u8 {
    read_at(this, 2)
}

/// `msisam10:1b00cb2e` — FUN_1b00cb2e: *(undefined4 *)((int)this + 0x38) = param_1;
pub unsafe fn fn_msisam10_1b00cb2e(this: *mut u8, value: u32) {
    write_at(this, 56, value);
}

/// `msisam10:1b00cb5a` — FUN_1b00cb5a: *(undefined4 *)((int)this + 0x4c) = param_1;
pub unsafe fn fn_msisam10_1b00cb5a(this: *mut u8, value: u32) {
    write_at(this, 76, value);
}

/// `msisam10:1b00cb64` — FUN_1b00cb64: *(undefined4 *)((int)this + 0x50) = param_1;
pub unsafe fn fn_msisam10_1b00cb64(this: *mut u8, value: u32) {
    write_at(this, 80, value);
}

/// `msisam10:1b00cb6e` — FUN_1b00cb6e: *(undefined4 *)((int)this + 0x54) = param_1;
pub unsafe fn fn_msisam10_1b00cb6e(this: *mut u8, value: u32) {
    write_at(this, 84, value);
}

/// `msisam10:1b00cbc9` — FUN_1b00cbc9: *(undefined4 *)((int)this + 0x5c) = param_1;
pub unsafe fn fn_msisam10_1b00cbc9(this: *mut u8, value: u32) {
    write_at(this, 92, value);
}

/// `msisam10:1b0181a4` — FUN_1b0181a4: return *(undefined4 *)(param_1 + 0xe0);
pub unsafe fn fn_msisam10_1b0181a4(this: *const u8) -> u32 {
    read_at(this, 224)
}

/// `msjet35:04072d66` — FUN_04072d66: return *(undefined4 *)(param_1 + 0x810);
pub unsafe fn fn_msjet35_04072d66(this: *const u8) -> u32 {
    read_at(this, 2064)
}

/// `msjet35:040bc335` — FUN_040bc335: *(undefined4 *)((int)this + 0x38) = param_1;
pub unsafe fn fn_msjet35_040bc335(this: *mut u8, value: u32) {
    write_at(this, 56, value);
}

/// `msjet35:040bc35d` — FUN_040bc35d: *(undefined4 *)((int)this + 0x4c) = param_1;
pub unsafe fn fn_msjet35_040bc35d(this: *mut u8, value: u32) {
    write_at(this, 76, value);
}

/// `msjet35:040bc367` — FUN_040bc367: *(undefined4 *)((int)this + 0x50) = param_1;
pub unsafe fn fn_msjet35_040bc367(this: *mut u8, value: u32) {
    write_at(this, 80, value);
}

/// `msjet35:040bc371` — FUN_040bc371: *(undefined4 *)((int)this + 0x54) = param_1;
pub unsafe fn fn_msjet35_040bc371(this: *mut u8, value: u32) {
    write_at(this, 84, value);
}

/// `msjet35:040bc37b` — FUN_040bc37b: *(undefined4 *)((int)this + 0x58) = param_1;
pub unsafe fn fn_msjet35_040bc37b(this: *mut u8, value: u32) {
    write_at(this, 88, value);
}

/// `msjet35:040bc385` — FUN_040bc385: *(undefined4 *)((int)this + 0x5c) = param_1;
pub unsafe fn fn_msjet35_040bc385(this: *mut u8, value: u32) {
    write_at(this, 92, value);
}

/// `ocvt:02540f46` — FUN_02540f46: return *(undefined4 *)(param_1 + 0x18);
pub unsafe fn fn_ocvt_02540f46(this: *const u8) -> u32 {
    read_at(this, 24)
}

/// `ocvt:02547d36` — FUN_02547d36: return *(undefined4 *)(param_1 + 4);
pub unsafe fn fn_ocvt_02547d36(this: *const u8) -> u32 {
    read_at(this, 4)
}

/// `ocvt:02549da3` — FUN_02549da3: return *(undefined4 *)(param_1 + 8);
pub unsafe fn fn_ocvt_02549da3(this: *const u8) -> u32 {
    read_at(this, 8)
}

/// `ocvt:02549da7` — FUN_02549da7: *(undefined4 *)((int)this + 8) = param_1;
pub unsafe fn fn_ocvt_02549da7(this: *mut u8, value: u32) {
    write_at(this, 8, value);
}

/// `onlsetup:28927466` — FUN_28927466: *(undefined4 *)((int)this + 0xd0) = param_1;
pub unsafe fn fn_onlsetup_28927466(this: *mut u8, value: u32) {
    write_at(this, 208, value);
}

/// `planui:291694b7` — FUN_291694b7: return *(undefined4 *)(param_1 + 0x9c);
pub unsafe fn fn_planui_291694b7(this: *const u8) -> u32 {
    read_at(this, 156)
}

/// `planui:29176b90` — FUN_29176b90: return *(undefined4 *)(param_1 + 0x23c);
pub unsafe fn fn_planui_29176b90(this: *const u8) -> u32 {
    read_at(this, 572)
}

/// `qread:2a3466f8` — FUN_2a3466f8: return *(undefined4 *)(param_1 + 8);
pub unsafe fn fn_qread_2a3466f8(this: *const u8) -> u32 {
    read_at(this, 8)
}

/// `qread:2a346709` — FUN_2a346709: return *(undefined4 *)(param_1 + 0xc);
pub unsafe fn fn_qread_2a346709(this: *const u8) -> u32 {
    read_at(this, 12)
}

/// `qread:2a346732` — FUN_2a346732: return *(undefined4 *)(param_1 + 8);
pub unsafe fn fn_qread_2a346732(this: *const u8) -> u32 {
    read_at(this, 8)
}

/// `qread:2a369650` — FUN_2a369650: *(undefined4 *)((int)this + 4) = param_1;
pub unsafe fn fn_qread_2a369650(this: *mut u8, value: u32) {
    write_at(this, 4, value);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dbcnv99_29021f82() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            fn_dbcnv99_29021f82(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 4), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_dbcnv99_2902c713() {
        let mut b = vec![0u8; 0x7f];
        unsafe {
            write_at(b.as_mut_ptr(), 107, 0xA5A5_5A5Au32);
            assert_eq!(fn_dbcnv99_2902c713(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_dbcnv99_2903623b() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 8, 0xA5A5_5A5Au32);
            assert_eq!(fn_dbcnv99_2903623b(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_dbcnv99_29036390() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 8, 0xA5A5_5A5Au32);
            assert_eq!(fn_dbcnv99_29036390(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_dbcnv99_29036400() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 8, 0xA5A5_5A5Au32);
            assert_eq!(fn_dbcnv99_29036400(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_dbcnv99_290364ac() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 8, 0xA5A5_5A5Au32);
            assert_eq!(fn_dbcnv99_290364ac(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_dbcnv99_290364ec() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 8, 0xA5A5u16);
            assert_eq!(fn_dbcnv99_290364ec(b.as_ptr()), 0xA5A5u16);
        }
    }

    #[test]
    fn test_dbcnv99_290365fb() {
        let mut b = vec![0u8; 0xdf];
        unsafe {
            write_at(b.as_mut_ptr(), 205, 0xA5A5u16);
            assert_eq!(fn_dbcnv99_290365fb(b.as_ptr()), 0xA5A5u16);
        }
    }

    #[test]
    fn test_dbcnv99_2903663b() {
        let mut b = vec![0u8; 0xdf];
        unsafe {
            fn_dbcnv99_2903663b(b.as_mut_ptr(), 0xA5A5u16);
            assert_eq!(read_at::<u16>(b.as_ptr(), 205), 0xA5A5u16);
        }
    }

    #[test]
    fn test_dbcnv99_29036654() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 12, 0xA5A5u16);
            assert_eq!(fn_dbcnv99_29036654(b.as_ptr()), 0xA5A5u16);
        }
    }

    #[test]
    fn test_dbcnv99_29036659() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            fn_dbcnv99_29036659(b.as_mut_ptr(), 0xA5A5u16);
            assert_eq!(read_at::<u16>(b.as_ptr(), 12), 0xA5A5u16);
        }
    }

    #[test]
    fn test_hhctrl_5d31f07d() {
        let mut b = vec![0u8; 0x22c];
        unsafe {
            write_at(b.as_mut_ptr(), 536, 0xA5A5_5A5Au32);
            assert_eq!(fn_hhctrl_5d31f07d(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_hhctrl_5d321423() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            fn_hhctrl_5d321423(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 4), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_hhctrl_5d33cc00() {
        let mut b = vec![0u8; 0x2c];
        unsafe {
            write_at(b.as_mut_ptr(), 24, 0xA5A5_5A5Au32);
            assert_eq!(fn_hhctrl_5d33cc00(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_hhctrl_5d33f9d0() {
        let mut b = vec![0u8; 0x40];
        unsafe {
            write_at(b.as_mut_ptr(), 44, 0xA5A5_5A5Au32);
            assert_eq!(fn_hhctrl_5d33f9d0(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_hhctrl_5d33fb4e() {
        let mut b = vec![0u8; 0x30];
        unsafe {
            write_at(b.as_mut_ptr(), 28, 0xA5A5_5A5Au32);
            assert_eq!(fn_hhctrl_5d33fb4e(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_hhctrl_5d33fbba() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 8, 0xA5A5u16);
            assert_eq!(fn_hhctrl_5d33fbba(b.as_ptr()), 0xA5A5u16);
        }
    }

    #[test]
    fn test_hhctrl_5d33fcc2() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0xA5A5_5A5Au32);
            assert_eq!(fn_hhctrl_5d33fcc2(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_hhctrl_5d33fcc6() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 12, 0xA5A5_5A5Au32);
            assert_eq!(fn_hhctrl_5d33fcc6(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_hhctrl_5d33fcca() {
        let mut b = vec![0u8; 0x34];
        unsafe {
            write_at(b.as_mut_ptr(), 32, 0xA5A5_5A5Au32);
            assert_eq!(fn_hhctrl_5d33fcca(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_hhctrl_5d34143b() {
        let mut b = vec![0u8; 0x28c];
        unsafe {
            write_at(b.as_mut_ptr(), 632, 0xA5A5_5A5Au32);
            assert_eq!(fn_hhctrl_5d34143b(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_hhctrl_5d34a5ed() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 8, 0xA5A5_5A5Au32);
            assert_eq!(fn_hhctrl_5d34a5ed(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_inv7_6001339f() {
        let mut b = vec![0u8; 0x120];
        unsafe {
            fn_inv7_6001339f(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 268), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_inv7_60033199() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            fn_inv7_60033199(b.as_mut_ptr(), -123456789i32);
            assert_eq!(read_at::<i32>(b.as_ptr(), 12), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6003474a() {
        let mut b = vec![0u8; 0x140];
        unsafe {
            fn_inv7_6003474a(b.as_mut_ptr(), -123456789i32);
            assert_eq!(read_at::<i32>(b.as_ptr(), 300), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_60034757() {
        let mut b = vec![0u8; 0x144];
        unsafe {
            fn_inv7_60034757(b.as_mut_ptr(), -123456789i32);
            assert_eq!(read_at::<i32>(b.as_ptr(), 304), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_60037911() {
        let mut b = vec![0u8; 0x288];
        unsafe {
            fn_inv7_60037911(b.as_mut_ptr(), -3.25f64);
            assert_eq!(read_at::<f64>(b.as_ptr(), 624), -3.25f64);
        }
    }

    #[test]
    fn test_inv7_60038604() {
        let mut b = vec![0u8; 0x1c8];
        unsafe {
            write_at(b.as_mut_ptr(), 436, 0xA5A5_5A5Au32);
            assert_eq!(fn_inv7_60038604(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_inv7_6003ba76() {
        let mut b = vec![0u8; 0x58];
        unsafe {
            write_at(b.as_mut_ptr(), 68, -123456789i32);
            assert_eq!(fn_inv7_6003ba76(b.as_ptr()), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6003ba7a() {
        let mut b = vec![0u8; 0x58];
        unsafe {
            fn_inv7_6003ba7a(b.as_mut_ptr(), -123456789i32);
            assert_eq!(read_at::<i32>(b.as_ptr(), 68), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_60058247() {
        let mut b = vec![0u8; 0x3c];
        unsafe {
            fn_inv7_60058247(b.as_mut_ptr(), -123456789i32);
            assert_eq!(read_at::<i32>(b.as_ptr(), 40), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6005fb0f() {
        let mut b = vec![0u8; 0x8c];
        unsafe {
            fn_inv7_6005fb0f(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 120), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_inv7_6007d09b() {
        let mut b = vec![0u8; 0x28];
        unsafe {
            write_at(b.as_mut_ptr(), 20, -123456789i32);
            assert_eq!(fn_inv7_6007d09b(b.as_ptr()), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6007d09f() {
        let mut b = vec![0u8; 0x28];
        unsafe {
            fn_inv7_6007d09f(b.as_mut_ptr(), -123456789i32);
            assert_eq!(read_at::<i32>(b.as_ptr(), 20), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_60083ad4() {
        let mut b = vec![0u8; 0x24];
        unsafe {
            fn_inv7_60083ad4(b.as_mut_ptr(), -123456789i32);
            assert_eq!(read_at::<i32>(b.as_ptr(), 16), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_60083b25() {
        let mut b = vec![0u8; 0x28];
        unsafe {
            fn_inv7_60083b25(b.as_mut_ptr(), -123456789i32);
            assert_eq!(read_at::<i32>(b.as_ptr(), 20), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6008d91b() {
        let mut b = vec![0u8; 0x54];
        unsafe {
            write_at(b.as_mut_ptr(), 64, -123456789i32);
            assert_eq!(fn_inv7_6008d91b(b.as_ptr()), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6008d923() {
        let mut b = vec![0u8; 0x54];
        unsafe {
            fn_inv7_6008d923(b.as_mut_ptr(), -123456789i32);
            assert_eq!(read_at::<i32>(b.as_ptr(), 64), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6008d92d() {
        let mut b = vec![0u8; 0x8c];
        unsafe {
            write_at(b.as_mut_ptr(), 120, -123456789i32);
            assert_eq!(fn_inv7_6008d92d(b.as_ptr()), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6008d931() {
        let mut b = vec![0u8; 0x8c];
        unsafe {
            fn_inv7_6008d931(b.as_mut_ptr(), -123456789i32);
            assert_eq!(read_at::<i32>(b.as_ptr(), 120), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6008d97f() {
        let mut b = vec![0u8; 0x6c];
        unsafe {
            write_at(b.as_mut_ptr(), 88, -123456789i32);
            assert_eq!(fn_inv7_6008d97f(b.as_ptr()), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6008d983() {
        let mut b = vec![0u8; 0x6c];
        unsafe {
            fn_inv7_6008d983(b.as_mut_ptr(), -123456789i32);
            assert_eq!(read_at::<i32>(b.as_ptr(), 88), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6008da1b() {
        let mut b = vec![0u8; 0x70];
        unsafe {
            write_at(b.as_mut_ptr(), 92, -123456789i32);
            assert_eq!(fn_inv7_6008da1b(b.as_ptr()), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6008da1f() {
        let mut b = vec![0u8; 0x70];
        unsafe {
            fn_inv7_6008da1f(b.as_mut_ptr(), -123456789i32);
            assert_eq!(read_at::<i32>(b.as_ptr(), 92), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6008da53() {
        let mut b = vec![0u8; 0x80];
        unsafe {
            write_at(b.as_mut_ptr(), 108, -123456789i32);
            assert_eq!(fn_inv7_6008da53(b.as_ptr()), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6008da57() {
        let mut b = vec![0u8; 0x80];
        unsafe {
            fn_inv7_6008da57(b.as_mut_ptr(), -123456789i32);
            assert_eq!(read_at::<i32>(b.as_ptr(), 108), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6008da61() {
        let mut b = vec![0u8; 0x88];
        unsafe {
            write_at(b.as_mut_ptr(), 116, -123456789i32);
            assert_eq!(fn_inv7_6008da61(b.as_ptr()), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6008da8a() {
        let mut b = vec![0u8; 0x84];
        unsafe {
            write_at(b.as_mut_ptr(), 112, -123456789i32);
            assert_eq!(fn_inv7_6008da8a(b.as_ptr()), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6008da8e() {
        let mut b = vec![0u8; 0x84];
        unsafe {
            fn_inv7_6008da8e(b.as_mut_ptr(), -123456789i32);
            assert_eq!(read_at::<i32>(b.as_ptr(), 112), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6008db5a() {
        let mut b = vec![0u8; 0x58];
        unsafe {
            write_at(b.as_mut_ptr(), 68, 0xA5A5_5A5Au32);
            assert_eq!(fn_inv7_6008db5a(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_inv7_6008db5e() {
        let mut b = vec![0u8; 0x58];
        unsafe {
            fn_inv7_6008db5e(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 68), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_inv7_6008db68() {
        let mut b = vec![0u8; 0x5c];
        unsafe {
            write_at(b.as_mut_ptr(), 72, 0xA5A5_5A5Au32);
            assert_eq!(fn_inv7_6008db68(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_inv7_6008db6c() {
        let mut b = vec![0u8; 0x5c];
        unsafe {
            fn_inv7_6008db6c(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 72), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_inv7_6008db76() {
        let mut b = vec![0u8; 0x60];
        unsafe {
            write_at(b.as_mut_ptr(), 76, 0xA5A5_5A5Au32);
            assert_eq!(fn_inv7_6008db76(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_inv7_6008dc02() {
        let mut b = vec![0u8; 0x60];
        unsafe {
            fn_inv7_6008dc02(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 76), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_inv7_6008dc0c() {
        let mut b = vec![0u8; 0x64];
        unsafe {
            write_at(b.as_mut_ptr(), 80, 0xA5A5_5A5Au32);
            assert_eq!(fn_inv7_6008dc0c(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_inv7_6008dc10() {
        let mut b = vec![0u8; 0x64];
        unsafe {
            fn_inv7_6008dc10(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 80), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_inv7_6008dc1a() {
        let mut b = vec![0u8; 0x68];
        unsafe {
            write_at(b.as_mut_ptr(), 84, 0xA5A5_5A5Au32);
            assert_eq!(fn_inv7_6008dc1a(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_inv7_6008dc1e() {
        let mut b = vec![0u8; 0x68];
        unsafe {
            fn_inv7_6008dc1e(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 84), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_inv7_6008dc38() {
        let mut b = vec![0u8; 0x48];
        unsafe {
            write_at(b.as_mut_ptr(), 52, -123456789i32);
            assert_eq!(fn_inv7_6008dc38(b.as_ptr()), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6008dc3c() {
        let mut b = vec![0u8; 0x48];
        unsafe {
            fn_inv7_6008dc3c(b.as_mut_ptr(), -123456789i32);
            assert_eq!(read_at::<i32>(b.as_ptr(), 52), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6008dc46() {
        let mut b = vec![0u8; 0x44];
        unsafe {
            write_at(b.as_mut_ptr(), 48, -123456789i32);
            assert_eq!(fn_inv7_6008dc46(b.as_ptr()), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6008dc4a() {
        let mut b = vec![0u8; 0x44];
        unsafe {
            fn_inv7_6008dc4a(b.as_mut_ptr(), -123456789i32);
            assert_eq!(read_at::<i32>(b.as_ptr(), 48), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_6008e5b8() {
        let mut b = vec![0u8; 0x63c];
        unsafe {
            write_at(b.as_mut_ptr(), 1576, 0xA5A5_5A5Au32);
            assert_eq!(fn_inv7_6008e5b8(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_inv7_6008e5bf() {
        let mut b = vec![0u8; 0x644];
        unsafe {
            write_at(b.as_mut_ptr(), 1584, 0xA5A5_5A5Au32);
            assert_eq!(fn_inv7_6008e5bf(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_inv7_60094f7b() {
        let mut b = vec![0u8; 0x72c];
        unsafe {
            write_at(b.as_mut_ptr(), 1816, 0xA5A5_5A5Au32);
            assert_eq!(fn_inv7_60094f7b(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_inv7_600bb6fd() {
        let mut b = vec![0u8; 0x34];
        unsafe {
            write_at(b.as_mut_ptr(), 32, -123456789i32);
            assert_eq!(fn_inv7_600bb6fd(b.as_ptr()), -123456789i32);
        }
    }

    #[test]
    fn test_inv7_600c1dcb() {
        let mut b = vec![0u8; 0x44];
        unsafe {
            fn_inv7_600c1dcb(b.as_mut_ptr(), -3.25f64);
            assert_eq!(read_at::<f64>(b.as_ptr(), 44), -3.25f64);
        }
    }

    #[test]
    fn test_itircl_5d51beb8() {
        let mut b = vec![0u8; 0x34];
        unsafe {
            fn_itircl_5d51beb8(b.as_mut_ptr(), 0xA5A5u16);
            assert_eq!(read_at::<u16>(b.as_ptr(), 34), 0xA5A5u16);
        }
    }

    #[test]
    fn test_j3cvt_251030dc() {
        let mut b = vec![0u8; 0x2c];
        unsafe {
            write_at(b.as_mut_ptr(), 24, 0xA5A5_5A5Au32);
            assert_eq!(fn_j3cvt_251030dc(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_j3cvt_2510a5d5() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0xA5A5_5A5Au32);
            assert_eq!(fn_j3cvt_2510a5d5(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_j3cvt_2510bb06() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 8, 0xA5A5_5A5Au32);
            assert_eq!(fn_j3cvt_2510bb06(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_j3cvt_2510bb0a() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            fn_j3cvt_2510bb0a(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 8), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mfc42_5f47f59f() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            fn_mfc42_5f47f59f(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 4), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mnyagent_0040369d() {
        let mut b = vec![0u8; 0xe0];
        unsafe {
            fn_mnyagent_0040369d(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 204), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mnyinet_286e19d3() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 8, 0xA5A5_5A5Au32);
            assert_eq!(fn_mnyinet_286e19d3(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mnyinet_286e2afb() {
        let mut b = vec![0u8; 0x178];
        unsafe {
            write_at(b.as_mut_ptr(), 356, 0xA5A5_5A5Au32);
            assert_eq!(fn_mnyinet_286e2afb(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mnyinet_286e7488() {
        let mut b = vec![0u8; 0x3c];
        unsafe {
            write_at(b.as_mut_ptr(), 40, 0xA5A5_5A5Au32);
            assert_eq!(fn_mnyinet_286e7488(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mnyui_29466879() {
        let mut b = vec![0u8; 0xe0];
        unsafe {
            fn_mnyui_29466879(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 204), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mnyui_29466886() {
        let mut b = vec![0u8; 0xe4];
        unsafe {
            fn_mnyui_29466886(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 208), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mnyui_294668d4() {
        let mut b = vec![0u8; 0xe8];
        unsafe {
            fn_mnyui_294668d4(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 212), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mnyui_294668f4() {
        let mut b = vec![0u8; 0xec];
        unsafe {
            fn_mnyui_294668f4(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 216), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mpacct_20002395() {
        let mut b = vec![0u8; 0x118];
        unsafe {
            write_at(b.as_mut_ptr(), 260, 0xA5A5_5A5Au32);
            assert_eq!(fn_mpacct_20002395(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mpacct_200029d9() {
        let mut b = vec![0u8; 0x100];
        unsafe {
            fn_mpacct_200029d9(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 236), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mpamgr_233073cb() {
        let mut b = vec![0u8; 0x40];
        unsafe {
            write_at(b.as_mut_ptr(), 44, 0xA5A5_5A5Au32);
            assert_eq!(fn_mpamgr_233073cb(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mpamgr_2330823d() {
        let mut b = vec![0u8; 0x4c];
        unsafe {
            write_at(b.as_mut_ptr(), 56, 0xA5A5_5A5Au32);
            assert_eq!(fn_mpamgr_2330823d(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mpamgr_23308241() {
        let mut b = vec![0u8; 0x50];
        unsafe {
            write_at(b.as_mut_ptr(), 60, 0xA5A5_5A5Au32);
            assert_eq!(fn_mpamgr_23308241(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mpbank_2010b291() {
        let mut b = vec![0u8; 0x40];
        unsafe {
            write_at(b.as_mut_ptr(), 44, 0xA5A5_5A5Au32);
            assert_eq!(fn_mpbank_2010b291(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mpbdgt_20205548() {
        let mut b = vec![0u8; 0xa0];
        unsafe {
            fn_mpbdgt_20205548(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 140), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mpbdgt_20205555() {
        let mut b = vec![0u8; 0xa4];
        unsafe {
            fn_mpbdgt_20205555(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 144), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mpbdgt_202055fc() {
        let mut b = vec![0u8; 0x98];
        unsafe {
            fn_mpbdgt_202055fc(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 132), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mpbdgt_20205609() {
        let mut b = vec![0u8; 0x9c];
        unsafe {
            fn_mpbdgt_20205609(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 136), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mpbdgt_2020cd31() {
        let mut b = vec![0u8; 0x140];
        unsafe {
            write_at(b.as_mut_ptr(), 300, 0xA5A5_5A5Au32);
            assert_eq!(fn_mpbdgt_2020cd31(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mpbill_2030ea48() {
        let mut b = vec![0u8; 0x394];
        unsafe {
            write_at(b.as_mut_ptr(), 896, 0xA5A5_5A5Au32);
            assert_eq!(fn_mpbill_2030ea48(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mpbill_20310455() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 12, 0xA5A5_5A5Au32);
            assert_eq!(fn_mpbill_20310455(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mpbill_20310459() {
        let mut b = vec![0u8; 0x48];
        unsafe {
            write_at(b.as_mut_ptr(), 52, 0xA5A5_5A5Au32);
            assert_eq!(fn_mpbill_20310459(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mpcshfn_2af0cf73() {
        let mut b = vec![0u8; 0x134];
        unsafe {
            fn_mpcshfn_2af0cf73(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 288), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mpcshfn_2af0d072() {
        let mut b = vec![0u8; 0x130];
        unsafe {
            fn_mpcshfn_2af0d072(b.as_mut_ptr(), 0xA5A5_5A5A_5A5A_5A5Au64);
            assert_eq!(read_at::<u64>(b.as_ptr(), 280), 0xA5A5_5A5A_5A5A_5A5Au64);
        }
    }

    #[test]
    fn test_mpcshfn_2af0e60a() {
        let mut b = vec![0u8; 0x98];
        unsafe {
            fn_mpcshfn_2af0e60a(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 132), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mpiue_2ac03c85() {
        let mut b = vec![0u8; 0x300];
        unsafe {
            write_at(b.as_mut_ptr(), 748, 0xA5A5_5A5Au32);
            assert_eq!(fn_mpiue_2ac03c85(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mpiue_2ac03d96() {
        let mut b = vec![0u8; 0x304];
        unsafe {
            write_at(b.as_mut_ptr(), 752, 0xA5A5_5A5Au32);
            assert_eq!(fn_mpiue_2ac03d96(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mploan_20d03abc() {
        let mut b = vec![0u8; 0xfc];
        unsafe {
            fn_mploan_20d03abc(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 232), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mpplan_21106edb() {
        let mut b = vec![0u8; 0x98];
        unsafe {
            fn_mpplan_21106edb(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 132), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_mpweb_22d5279a() {
        let mut b = vec![0u8; 0x2094];
        unsafe {
            fn_mpweb_22d5279a(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 8320), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msinfo32_00442aaf() {
        let mut b = vec![0u8; 0xa8];
        unsafe {
            write_at(b.as_mut_ptr(), 148, 0xA5A5_5A5Au32);
            assert_eq!(fn_msinfo32_00442aaf(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b0072ab() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 2, 0xA5u8);
            assert_eq!(fn_msisam10_1b0072ab(b.as_ptr()), 0xA5u8);
        }
    }

    #[test]
    fn test_msisam10_1b00cb2e() {
        let mut b = vec![0u8; 0x4c];
        unsafe {
            fn_msisam10_1b00cb2e(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 56), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b00cb5a() {
        let mut b = vec![0u8; 0x60];
        unsafe {
            fn_msisam10_1b00cb5a(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 76), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b00cb64() {
        let mut b = vec![0u8; 0x64];
        unsafe {
            fn_msisam10_1b00cb64(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 80), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b00cb6e() {
        let mut b = vec![0u8; 0x68];
        unsafe {
            fn_msisam10_1b00cb6e(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 84), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b00cbc9() {
        let mut b = vec![0u8; 0x70];
        unsafe {
            fn_msisam10_1b00cbc9(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 92), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b0181a4() {
        let mut b = vec![0u8; 0xf4];
        unsafe {
            write_at(b.as_mut_ptr(), 224, 0xA5A5_5A5Au32);
            assert_eq!(fn_msisam10_1b0181a4(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_04072d66() {
        let mut b = vec![0u8; 0x824];
        unsafe {
            write_at(b.as_mut_ptr(), 2064, 0xA5A5_5A5Au32);
            assert_eq!(fn_msjet35_04072d66(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_040bc335() {
        let mut b = vec![0u8; 0x4c];
        unsafe {
            fn_msjet35_040bc335(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 56), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_040bc35d() {
        let mut b = vec![0u8; 0x60];
        unsafe {
            fn_msjet35_040bc35d(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 76), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_040bc367() {
        let mut b = vec![0u8; 0x64];
        unsafe {
            fn_msjet35_040bc367(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 80), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_040bc371() {
        let mut b = vec![0u8; 0x68];
        unsafe {
            fn_msjet35_040bc371(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 84), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_040bc37b() {
        let mut b = vec![0u8; 0x6c];
        unsafe {
            fn_msjet35_040bc37b(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 88), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_040bc385() {
        let mut b = vec![0u8; 0x70];
        unsafe {
            fn_msjet35_040bc385(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 92), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_ocvt_02540f46() {
        let mut b = vec![0u8; 0x2c];
        unsafe {
            write_at(b.as_mut_ptr(), 24, 0xA5A5_5A5Au32);
            assert_eq!(fn_ocvt_02540f46(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_ocvt_02547d36() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0xA5A5_5A5Au32);
            assert_eq!(fn_ocvt_02547d36(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_ocvt_02549da3() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 8, 0xA5A5_5A5Au32);
            assert_eq!(fn_ocvt_02549da3(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_ocvt_02549da7() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            fn_ocvt_02549da7(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 8), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_onlsetup_28927466() {
        let mut b = vec![0u8; 0xe4];
        unsafe {
            fn_onlsetup_28927466(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 208), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_planui_291694b7() {
        let mut b = vec![0u8; 0xb0];
        unsafe {
            write_at(b.as_mut_ptr(), 156, 0xA5A5_5A5Au32);
            assert_eq!(fn_planui_291694b7(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_planui_29176b90() {
        let mut b = vec![0u8; 0x250];
        unsafe {
            write_at(b.as_mut_ptr(), 572, 0xA5A5_5A5Au32);
            assert_eq!(fn_planui_29176b90(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_qread_2a3466f8() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 8, 0xA5A5_5A5Au32);
            assert_eq!(fn_qread_2a3466f8(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_qread_2a346709() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 12, 0xA5A5_5A5Au32);
            assert_eq!(fn_qread_2a346709(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_qread_2a346732() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 8, 0xA5A5_5A5Au32);
            assert_eq!(fn_qread_2a346732(b.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_qread_2a369650() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            fn_qread_2a369650(b.as_mut_ptr(), 0xA5A5_5A5Au32);
            assert_eq!(read_at::<u32>(b.as_ptr(), 4), 0xA5A5_5A5Au32);
        }
    }

}
