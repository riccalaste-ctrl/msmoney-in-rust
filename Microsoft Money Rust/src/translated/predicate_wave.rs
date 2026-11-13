//! Ondata `1B-91`: predicati, getter annidati e costanti.
//!
//! Ogni funzione conserva l'offset del decompilato. I getter annidati
//! leggono il primo puntatore con la larghezza del target e poi il campo
//! scalare. `compila` non significa equivalenza runtime.

#![allow(dead_code)]

unsafe fn read_at<T: Copy>(base: *const u8, offset: usize) -> T {
    (base.add(offset) as *const T).read_unaligned()
}

unsafe fn write_at<T: Copy>(base: *mut u8, offset: usize, value: T) {
    (base.add(offset) as *mut T).write_unaligned(value);
}

unsafe fn read_ptr(base: *const u8, offset: usize) -> *const u8 {
    (base.add(offset) as *const *const u8).read_unaligned()
}

unsafe fn write_ptr(base: *mut u8, offset: usize, value: *mut u8) {
    (base.add(offset) as *mut *mut u8).write_unaligned(value);
}

/// `aw:31535258` — FUN_31535258: return *(undefined2 *)(*(int *)(param_1 + 0x20) + 0x80);
pub unsafe fn fn_aw_31535258(this: *const u8) -> u16 {
    let inner = read_ptr(this, 32);
    read_at(inner, 128)
}

/// `cabinet:012e1240` — FUN_012e1240: return 0xffffffff;
pub fn fn_cabinet_012e1240() -> u32 {
    0xffffffff as u32
}

/// `cabinet:012e1250` — FUN_012e1250: return 0;
pub fn fn_cabinet_012e1250() -> u32 {
    0 as u32
}

/// `compdll:2935c480` — FUN_2935c480: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_compdll_2935c480(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `dbcnv99:2901f823` — FUN_2901f823: return 1;
pub fn fn_dbcnv99_2901f823() -> u32 {
    1 as u32
}

/// `dbcnv99:29021fa6` — FUN_29021fa6: return 0;
pub fn fn_dbcnv99_29021fa6() -> u32 {
    0 as u32
}

/// `dbcnv99:290365ca` — FUN_290365ca: return 0x29053784;
pub fn fn_dbcnv99_290365ca() -> u32 {
    0x29053784 as u32
}

/// `hhctrl:5d301ff8` — FUN_5d301ff8: return 0;
pub fn fn_hhctrl_5d301ff8() -> u32 {
    0 as u32
}

/// `hhctrl:5d337999` — FUN_5d337999: return *(undefined4 *)(*(int *)(param_1 + 0x6c) + 4);
pub unsafe fn fn_hhctrl_5d337999(this: *const u8) -> u32 {
    let inner = read_ptr(this, 108);
    read_at(inner, 4)
}

/// `inv7:6008bf55` — IsUpToDate: return 0;
pub fn fn_inv7_6008bf55() -> i32 {
    0 as i32
}

/// `itircl:5d5047d4` — FUN_5d5047d4: return 0;
pub fn fn_itircl_5d5047d4() -> u32 {
    0 as u32
}

/// `itircl:5d504c22` — FUN_5d504c22: return 0;
pub fn fn_itircl_5d504c22() -> u32 {
    0 as u32
}

/// `itircl:5d511a7a` — FUN_5d511a7a: return 0;
pub fn fn_itircl_5d511a7a() -> u32 {
    0 as u32
}

/// `itss:5d48b842` — FUN_5d48b842: return 0;
pub fn fn_itss_5d48b842() -> u32 {
    0 as u32
}

/// `itss:5d48ebf9` — FUN_5d48ebf9: return 0;
pub fn fn_itss_5d48ebf9() -> u32 {
    0 as u32
}

/// `itss:5d48f6d8` — FUN_5d48f6d8: return 0;
pub fn fn_itss_5d48f6d8() -> u32 {
    0 as u32
}

/// `mcsync:2a88d010` — FUN_2a88d010: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mcsync_2a88d010(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mfc42:5f405b5e` — FUN_5f405b5e: return 0;
pub fn fn_mfc42_5f405b5e() -> u32 {
    0 as u32
}

/// `mfc42:5f49042c` — FUN_5f49042c: return 0xffffffff;
pub fn fn_mfc42_5f49042c() -> u32 {
    0xffffffff as u32
}

/// `mnyadv:27303280` — FUN_27303280: return 0;
pub fn fn_mnyadv_27303280() -> u32 {
    0 as u32
}

/// `mnyadv:2730d61c` — FUN_2730d61c: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mnyadv_2730d61c(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mnyagent:0040ad40` — FUN_0040ad40: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mnyagent_0040ad40(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mpacct:200102fc` — FUN_200102fc: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mpacct_200102fc(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mpamgr:2330d1d6` — FUN_2330d1d6: return *(int *)(param_1 + 0xc) == 0;
pub unsafe fn fn_mpamgr_2330d1d6(this: *const u8) -> bool {
    read_at::<i32>(this, 12) == 0
}

/// `mpamgr:2330dc7f` — FUN_2330dc7f: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mpamgr_2330dc7f(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mpbank:2011ac13` — FUN_2011ac13: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mpbank_2011ac13(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mpbdgt:202024e9` — FUN_202024e9: return 0x4418;
pub fn fn_mpbdgt_202024e9() -> u32 {
    0x4418 as u32
}

/// `mpbdgt:20211b60` — FUN_20211b60: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mpbdgt_20211b60(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mpbill:2030bdf9` — FUN_2030bdf9: return *(int *)(param_1 + 0xd8) + 0x128;
pub unsafe fn fn_mpbill_2030bdf9(this: *const u8) -> i32 {
    read_at::<i32>(this, 216).wrapping_add(0x128 as i32)
}

/// `mpbill:2030f737` — FUN_2030f737: return *(int *)(param_1 + 0xcc) == 1;
pub unsafe fn fn_mpbill_2030f737(this: *const u8) -> bool {
    read_at::<i32>(this, 204) == 1 as i32
}

/// `mpbill:20310e97` — FUN_20310e97: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mpbill_20310e97(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mpcarhm:2ad04996` — FUN_2ad04996: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mpcarhm_2ad04996(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mpcont:20407d06` — FUN_20407d06: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mpcont_20407d06(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mpcshfn:2af11341` — FUN_2af11341: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mpcshfn_2af11341(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mpctcls:2050526c` — FUN_2050526c: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mpctcls_2050526c(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mpguide:2090382c` — FUN_2090382c: return 0x6217;
pub fn fn_mpguide_2090382c() -> u32 {
    0x6217 as u32
}

/// `mpguide:20903e24` — FUN_20903e24: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mpguide_20903e24(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mpiad:20a14cb0` — FUN_20a14cb0: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mpiad_20a14cb0(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mpinv:20b0d571` — FUN_20b0d571: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mpinv_20b0d571(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mpinvtr:20c03b85` — FUN_20c03b85: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mpinvtr_20c03b85(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mpiue:2ac15bcb` — FUN_2ac15bcb: return 1;
pub fn fn_mpiue_2ac15bcb() -> u32 {
    1 as u32
}

/// `mpiue:2ac17b3b` — FUN_2ac17b3b: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mpiue_2ac17b3b(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mploan:20d05f32` — FUN_20d05f32: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mploan_20d05f32(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mplplan:2252c893` — FUN_2252c893: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mplplan_2252c893(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mplst:20e08406` — FUN_20e08406: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mplst_20e08406(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mppay:21003b1b` — FUN_21003b1b: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mppay_21003b1b(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mpplan:2110dbd8` — FUN_2110dbd8: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mpplan_2110dbd8(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mprpt:21312017` — FUN_21312017: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mprpt_21312017(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mpukbiz:2423e8fe` — FUN_2423e8fe: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mpukbiz_2423e8fe(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mpweb:22d5441c` — FUN_22d5441c: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mpweb_22d5441c(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mpwshm:2150678d` — FUN_2150678d: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mpwshm_2150678d(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mpwsln:216086de` — FUN_216086de: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_mpwsln_216086de(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `mscps:10002e1b` — FUN_10002e1b: return 0x80020009;
pub fn fn_mscps_10002e1b() -> u32 {
    0x80020009 as u32
}

/// `msfdpb:2883aeef` — FUN_2883aeef: return 1;
pub fn fn_msfdpb_2883aeef() -> u32 {
    1 as u32
}

/// `msinfo32:004096b0` — FUN_004096b0: return 1;
pub fn fn_msinfo32_004096b0() -> u32 {
    1 as u32
}

/// `msinfo32:004285de` — FUN_004285de: return 0;
pub fn fn_msinfo32_004285de() -> u8 {
    0 as u8
}

/// `msinfo32:00447c0c` — FUN_00447c0c: return 800;
pub fn fn_msinfo32_00447c0c() -> u32 {
    800 as u32
}

/// `msisam10:1b015fa8` — FUN_1b015fa8: return *(undefined4 *)(*(int *)(param_1 + 4) + 8);
pub unsafe fn fn_msisam10_1b015fa8(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 8)
}

/// `msisam10:1b017094` — FUN_1b017094: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x14);
pub unsafe fn fn_msisam10_1b017094(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 20)
}

/// `msisam10:1b0170e2` — FUN_1b0170e2: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x18);
pub unsafe fn fn_msisam10_1b0170e2(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 24)
}

/// `msisam10:1b0170e9` — FUN_1b0170e9: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x1c);
pub unsafe fn fn_msisam10_1b0170e9(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 28)
}

/// `msisam10:1b0170f0` — FUN_1b0170f0: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x6a);
pub unsafe fn fn_msisam10_1b0170f0(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 106)
}

/// `msisam10:1b01717c` — FUN_1b01717c: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x20);
pub unsafe fn fn_msisam10_1b01717c(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 32)
}

/// `msisam10:1b017183` — FUN_1b017183: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x24);
pub unsafe fn fn_msisam10_1b017183(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 36)
}

/// `msisam10:1b01718a` — FUN_1b01718a: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x28);
pub unsafe fn fn_msisam10_1b01718a(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 40)
}

/// `msisam10:1b017191` — FUN_1b017191: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x2c);
pub unsafe fn fn_msisam10_1b017191(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 44)
}

/// `msisam10:1b017198` — FUN_1b017198: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x30);
pub unsafe fn fn_msisam10_1b017198(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 48)
}

/// `msisam10:1b01719f` — FUN_1b01719f: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x34);
pub unsafe fn fn_msisam10_1b01719f(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 52)
}

/// `msisam10:1b0171a6` — FUN_1b0171a6: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x3e);
pub unsafe fn fn_msisam10_1b0171a6(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 62)
}

/// `msisam10:1b0171ad` — FUN_1b0171ad: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x6e);
pub unsafe fn fn_msisam10_1b0171ad(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 110)
}

/// `msisam10:1b01ec1d` — FUN_1b01ec1d: return 0x1030401;
pub fn fn_msisam10_1b01ec1d() -> u32 {
    0x1030401 as u32
}

/// `msisam10:1b01f55f` — FUN_1b01f55f: return *(undefined4 *)(*(int *)(param_1 + 4) + 4);
pub unsafe fn fn_msisam10_1b01f55f(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 4)
}

/// `msisam10:1b01f573` — FUN_1b01f573: return *(undefined4 *)(*(int *)(param_1 + 4) + 0xc);
pub unsafe fn fn_msisam10_1b01f573(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 12)
}

/// `msisam10:1b01f587` — FUN_1b01f587: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x10);
pub unsafe fn fn_msisam10_1b01f587(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 16)
}

/// `msisam10:1b034d35` — FUN_1b034d35: return 0xfc;
pub fn fn_msisam10_1b034d35() -> u8 {
    0xfc as u8
}

/// `msjet35:04006cc8` — FUN_04006cc8: return *(undefined4 *)(*(int *)(param_1 + 4) + 0xc);
pub unsafe fn fn_msjet35_04006cc8(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 12)
}

/// `msjet35:0400d814` — FUN_0400d814: return 1;
pub fn fn_msjet35_0400d814() -> u32 {
    1 as u32
}

/// `msjet35:0401060a` — FUN_0401060a: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x14);
pub unsafe fn fn_msjet35_0401060a(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 20)
}

/// `msjet35:0401062b` — FUN_0401062b: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x18);
pub unsafe fn fn_msjet35_0401062b(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 24)
}

/// `msjet35:04010632` — FUN_04010632: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x1c);
pub unsafe fn fn_msjet35_04010632(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 28)
}

/// `msjet35:04010639` — FUN_04010639: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x3e);
pub unsafe fn fn_msjet35_04010639(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 62)
}

/// `msjet35:04010640` — FUN_04010640: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x56);
pub unsafe fn fn_msjet35_04010640(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 86)
}

/// `msjet35:04010647` — FUN_04010647: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x20);
pub unsafe fn fn_msjet35_04010647(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 32)
}

/// `msjet35:0401064e` — FUN_0401064e: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x24);
pub unsafe fn fn_msjet35_0401064e(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 36)
}

/// `msjet35:04010655` — FUN_04010655: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x28);
pub unsafe fn fn_msjet35_04010655(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 40)
}

/// `msjet35:0401065c` — FUN_0401065c: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x2c);
pub unsafe fn fn_msjet35_0401065c(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 44)
}

/// `msjet35:04010663` — FUN_04010663: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x30);
pub unsafe fn fn_msjet35_04010663(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 48)
}

/// `msjet35:0401066a` — FUN_0401066a: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x34);
pub unsafe fn fn_msjet35_0401066a(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 52)
}

/// `msjet35:0401277d` — __ms_p5_test_fdiv: return 0;
pub fn fn_msjet35_0401277d() -> u8 {
    0 as u8
}

/// `msjet35:04014a72` — FUN_04014a72: return 0;
pub fn fn_msjet35_04014a72() -> u32 {
    0 as u32
}

/// `msjet35:0401608b` — FUN_0401608b: return *(undefined4 *)(*(int *)(param_1 + 4) + 4);
pub unsafe fn fn_msjet35_0401608b(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 4)
}

/// `msjet35:0401a4f1` — FUN_0401a4f1: return *(undefined4 *)(*(int *)(param_1 + 4) + 0x10);
pub unsafe fn fn_msjet35_0401a4f1(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 16)
}

/// `msjet35:0401d3c8` — FUN_0401d3c8: return 1;
pub fn fn_msjet35_0401d3c8() -> u32 {
    1 as u32
}

/// `msjet35:04027d44` — FUN_04027d44: return 0xbd8;
pub fn fn_msjet35_04027d44() -> u32 {
    0xbd8 as u32
}

/// `msjet35:04055366` — FUN_04055366: return *(undefined4 *)(*(int *)(param_1 + 4) + 4);
pub unsafe fn fn_msjet35_04055366(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 4)
}

/// `msjet35:0405901e` — FUN_0405901e: return 0;
pub fn fn_msjet35_0405901e() -> u32 {
    0 as u32
}

/// `msjet35:0405db2a` — FUN_0405db2a: return *(undefined4 *)(*(int *)(param_1 + 4) + 8);
pub unsafe fn fn_msjet35_0405db2a(this: *const u8) -> u32 {
    let inner = read_ptr(this, 4);
    read_at(inner, 8)
}

/// `msjet35:0406bada` — FUN_0406bada: return 1;
pub fn fn_msjet35_0406bada() -> u32 {
    1 as u32
}

/// `msjet35:04079091` — FUN_04079091: return 0;
pub fn fn_msjet35_04079091() -> u32 {
    0 as u32
}

/// `msjet35:0407df92` — caseD_22: return 0;
pub fn fn_msjet35_0407df92() -> u32 {
    0 as u32
}

/// `msjet35:0408183a` — FUN_0408183a: return 0xfffff1ec;
pub fn fn_msjet35_0408183a() -> u32 {
    0xfffff1ec as u32
}

/// `msjet35:04088fc3` — FUN_04088fc3: return 0xfffffc15;
pub fn fn_msjet35_04088fc3() -> u32 {
    0xfffffc15 as u32
}

/// `msjet35:0408c924` — FUN_0408c924: return 0xffffffff;
pub fn fn_msjet35_0408c924() -> u32 {
    0xffffffff as u32
}

/// `msjet35:04090ee1` — FUN_04090ee1: return 0x66;
pub fn fn_msjet35_04090ee1() -> u32 {
    0x66 as u32
}

/// `msjet35:040970f0` — FUN_040970f0: return 0xfffff3f7;
pub fn fn_msjet35_040970f0() -> u32 {
    0xfffff3f7 as u32
}

/// `msjet35:040971a1` — FUN_040971a1: return 0xfffff9bf;
pub fn fn_msjet35_040971a1() -> u32 {
    0xfffff9bf as u32
}

/// `msjet35:0409bb81` — FUN_0409bb81: return 0xfffffc15;
pub fn fn_msjet35_0409bb81() -> u32 {
    0xfffffc15 as u32
}

/// `msjet35:0409dc7e` — FUN_0409dc7e: return 0xfffffc15;
pub fn fn_msjet35_0409dc7e() -> u32 {
    0xfffffc15 as u32
}

/// `msjet35:0409f9c5` — FUN_0409f9c5: return 0xfffffbac;
pub fn fn_msjet35_0409f9c5() -> u32 {
    0xfffffbac as u32
}

/// `msjet35:040a1edc` — FUN_040a1edc: return 0xfffffc15;
pub fn fn_msjet35_040a1edc() -> u32 {
    0xfffffc15 as u32
}

/// `msjet35:040a7a2c` — FUN_040a7a2c: return 0;
pub fn fn_msjet35_040a7a2c() -> u32 {
    0 as u32
}

/// `msjet35:040aae69` — FUN_040aae69: return 1;
pub fn fn_msjet35_040aae69() -> u32 {
    1 as u32
}

/// `msjet35:040bdaf7` — FUN_040bdaf7: return 0xffffffff;
pub fn fn_msjet35_040bdaf7() -> u32 {
    0xffffffff as u32
}

/// `msjet35:040bdaff` — FUN_040bdaff: return 0;
pub fn fn_msjet35_040bdaff() -> u32 {
    0 as u32
}

/// `msjet35:040bdb04` — FUN_040bdb04: return 0;
pub fn fn_msjet35_040bdb04() -> u32 {
    0 as u32
}

/// `msjet35:040cd335` — FUN_040cd335: return 1;
pub fn fn_msjet35_040cd335() -> u32 {
    1 as u32
}

/// `msrepl35:041863a1` — FUN_041863a1: return 0;
pub fn fn_msrepl35_041863a1() -> u32 {
    0 as u32
}

/// `msrepl35:04194469` — __ms_p5_test_fdiv: return 0;
pub fn fn_msrepl35_04194469() -> u8 {
    0 as u8
}

/// `msvcrt:78005db6` — FUN_78005db6: return 0;
pub fn fn_msvcrt_78005db6() -> u32 {
    0 as u32
}

/// `ofdutil:294ab702` — FUN_294ab702: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_ofdutil_294ab702(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `planui:29106f58` — FUN_29106f58: return 1;
pub fn fn_planui_29106f58() -> u32 {
    1 as u32
}

/// `planui:29106f5c` — FUN_29106f5c: return 1;
pub fn fn_planui_29106f5c() -> u32 {
    1 as u32
}

/// `planui:29143742` — FUN_29143742: return 1;
pub fn fn_planui_29143742() -> u32 {
    1 as u32
}

/// `planui:29143746` — FUN_29143746: return 1;
pub fn fn_planui_29143746() -> u32 {
    1 as u32
}

/// `planui:291492d0` — FUN_291492d0: return 1;
pub fn fn_planui_291492d0() -> u32 {
    1 as u32
}

/// `planui:29159bc0` — FUN_29159bc0: return 1;
pub fn fn_planui_29159bc0() -> u32 {
    1 as u32
}

/// `planui:2916b337` — FUN_2916b337: return 1;
pub fn fn_planui_2916b337() -> u32 {
    1 as u32
}

/// `planui:2916b33b` — FUN_2916b33b: return 1;
pub fn fn_planui_2916b33b() -> u32 {
    1 as u32
}

/// `planui:29172542` — FUN_29172542: return 1;
pub fn fn_planui_29172542() -> u32 {
    1 as u32
}

/// `planui:29172546` — FUN_29172546: return 1;
pub fn fn_planui_29172546() -> u32 {
    1 as u32
}

/// `planui:29177009` — FUN_29177009: return *(int *)(param_1 + 0xa8) + 0x1fc;
pub unsafe fn fn_planui_29177009(this: *const u8) -> i32 {
    read_at::<i32>(this, 168).wrapping_add(0x1fc as i32)
}

/// `planui:291898f0` — FUN_291898f0: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_planui_291898f0(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `q2mny:2a2f530a` — FUN_2a2f530a: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_q2mny_2a2f530a(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `qread:2a3504ff` — FUN_2a3504ff: return 0;
pub fn fn_qread_2a3504ff() -> u32 {
    0 as u32
}

/// `qread:2a3646ae` — FUN_2a3646ae: return 0;
pub fn fn_qread_2a3646ae() -> u32 {
    0 as u32
}

/// `qread:2a3746f6` — FUN_2a3746f6: return 1;
pub fn fn_qread_2a3746f6() -> u32 {
    1 as u32
}

/// `rnaph:00401042` — entry: return 1;
pub fn fn_rnaph_00401042() -> u32 {
    1 as u32
}

/// `taxutil:295c2632` — FUN_295c2632: return (*(uint *)(param_1 + 4) & 0x7fff0000) != 0;
pub unsafe fn fn_taxutil_295c2632(this: *const u8) -> bool {
    (read_at::<u32>(this, 4) & 0x7fff0000 as u32) != 0
}

/// `workssvc:67e314c8` — FUN_67e314c8: return 1;
pub fn fn_workssvc_67e314c8() -> u32 {
    1 as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aw_31535258() {
        let mut outer = vec![0u8; 0x38];
        let mut inner = vec![0u8; 0x92];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                32, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 128, 0xA5A5u16);
            assert_eq!(fn_aw_31535258(outer.as_ptr()), 0xA5A5u16);
        }
    }

    #[test]
    fn test_cabinet_012e1240() {
        assert_eq!(fn_cabinet_012e1240(), 0xffffffff as u32);
    }

    #[test]
    fn test_cabinet_012e1250() {
        assert_eq!(fn_cabinet_012e1250(), 0 as u32);
    }

    #[test]
    fn test_compdll_2935c480() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_compdll_2935c480(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_compdll_2935c480(b.as_ptr()));
        }
    }

    #[test]
    fn test_dbcnv99_2901f823() {
        assert_eq!(fn_dbcnv99_2901f823(), 1 as u32);
    }

    #[test]
    fn test_dbcnv99_29021fa6() {
        assert_eq!(fn_dbcnv99_29021fa6(), 0 as u32);
    }

    #[test]
    fn test_dbcnv99_290365ca() {
        assert_eq!(fn_dbcnv99_290365ca(), 0x29053784 as u32);
    }

    #[test]
    fn test_hhctrl_5d301ff8() {
        assert_eq!(fn_hhctrl_5d301ff8(), 0 as u32);
    }

    #[test]
    fn test_hhctrl_5d337999() {
        let mut outer = vec![0u8; 0x84];
        let mut inner = vec![0u8; 0x20];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                108, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 4, 0xA5A5_5A5Au32);
            assert_eq!(fn_hhctrl_5d337999(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_inv7_6008bf55() {
        assert_eq!(fn_inv7_6008bf55(), 0 as i32);
    }

    #[test]
    fn test_itircl_5d5047d4() {
        assert_eq!(fn_itircl_5d5047d4(), 0 as u32);
    }

    #[test]
    fn test_itircl_5d504c22() {
        assert_eq!(fn_itircl_5d504c22(), 0 as u32);
    }

    #[test]
    fn test_itircl_5d511a7a() {
        assert_eq!(fn_itircl_5d511a7a(), 0 as u32);
    }

    #[test]
    fn test_itss_5d48b842() {
        assert_eq!(fn_itss_5d48b842(), 0 as u32);
    }

    #[test]
    fn test_itss_5d48ebf9() {
        assert_eq!(fn_itss_5d48ebf9(), 0 as u32);
    }

    #[test]
    fn test_itss_5d48f6d8() {
        assert_eq!(fn_itss_5d48f6d8(), 0 as u32);
    }

    #[test]
    fn test_mcsync_2a88d010() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mcsync_2a88d010(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mcsync_2a88d010(b.as_ptr()));
        }
    }

    #[test]
    fn test_mfc42_5f405b5e() {
        assert_eq!(fn_mfc42_5f405b5e(), 0 as u32);
    }

    #[test]
    fn test_mfc42_5f49042c() {
        assert_eq!(fn_mfc42_5f49042c(), 0xffffffff as u32);
    }

    #[test]
    fn test_mnyadv_27303280() {
        assert_eq!(fn_mnyadv_27303280(), 0 as u32);
    }

    #[test]
    fn test_mnyadv_2730d61c() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mnyadv_2730d61c(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mnyadv_2730d61c(b.as_ptr()));
        }
    }

    #[test]
    fn test_mnyagent_0040ad40() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mnyagent_0040ad40(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mnyagent_0040ad40(b.as_ptr()));
        }
    }

    #[test]
    fn test_mpacct_200102fc() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mpacct_200102fc(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mpacct_200102fc(b.as_ptr()));
        }
    }

    #[test]
    fn test_mpamgr_2330d1d6() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 12, 0 as i32);
            assert!(true == fn_mpamgr_2330d1d6(b.as_ptr()));
            write_at(b.as_mut_ptr(), 12, 1 as i32);
            assert!(false == fn_mpamgr_2330d1d6(b.as_ptr()));
        }
    }

    #[test]
    fn test_mpamgr_2330dc7f() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mpamgr_2330dc7f(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mpamgr_2330dc7f(b.as_ptr()));
        }
    }

    #[test]
    fn test_mpbank_2011ac13() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mpbank_2011ac13(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mpbank_2011ac13(b.as_ptr()));
        }
    }

    #[test]
    fn test_mpbdgt_202024e9() {
        assert_eq!(fn_mpbdgt_202024e9(), 0x4418 as u32);
    }

    #[test]
    fn test_mpbdgt_20211b60() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mpbdgt_20211b60(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mpbdgt_20211b60(b.as_ptr()));
        }
    }

    #[test]
    fn test_mpbill_2030bdf9() {
        let mut b = vec![0u8; 0xec];
        unsafe {
            write_at(b.as_mut_ptr(), 216, 5 as i32);
            assert_eq!(fn_mpbill_2030bdf9(b.as_ptr()), (5 as i32).wrapping_add(0x128 as i32));
        }
    }

    #[test]
    fn test_mpbill_2030f737() {
        let mut b = vec![0u8; 0xe0];
        unsafe {
            write_at(b.as_mut_ptr(), 204, 1 as i32);
            assert!(true == fn_mpbill_2030f737(b.as_ptr()));
            write_at(b.as_mut_ptr(), 204, (1 as i32).wrapping_add(1));
            assert!(false == fn_mpbill_2030f737(b.as_ptr()));
        }
    }

    #[test]
    fn test_mpbill_20310e97() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mpbill_20310e97(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mpbill_20310e97(b.as_ptr()));
        }
    }

    #[test]
    fn test_mpcarhm_2ad04996() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mpcarhm_2ad04996(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mpcarhm_2ad04996(b.as_ptr()));
        }
    }

    #[test]
    fn test_mpcont_20407d06() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mpcont_20407d06(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mpcont_20407d06(b.as_ptr()));
        }
    }

    #[test]
    fn test_mpcshfn_2af11341() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mpcshfn_2af11341(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mpcshfn_2af11341(b.as_ptr()));
        }
    }

    #[test]
    fn test_mpctcls_2050526c() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mpctcls_2050526c(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mpctcls_2050526c(b.as_ptr()));
        }
    }

    #[test]
    fn test_mpguide_2090382c() {
        assert_eq!(fn_mpguide_2090382c(), 0x6217 as u32);
    }

    #[test]
    fn test_mpguide_20903e24() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mpguide_20903e24(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mpguide_20903e24(b.as_ptr()));
        }
    }

    #[test]
    fn test_mpiad_20a14cb0() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mpiad_20a14cb0(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mpiad_20a14cb0(b.as_ptr()));
        }
    }

    #[test]
    fn test_mpinv_20b0d571() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mpinv_20b0d571(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mpinv_20b0d571(b.as_ptr()));
        }
    }

    #[test]
    fn test_mpinvtr_20c03b85() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mpinvtr_20c03b85(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mpinvtr_20c03b85(b.as_ptr()));
        }
    }

    #[test]
    fn test_mpiue_2ac15bcb() {
        assert_eq!(fn_mpiue_2ac15bcb(), 1 as u32);
    }

    #[test]
    fn test_mpiue_2ac17b3b() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mpiue_2ac17b3b(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mpiue_2ac17b3b(b.as_ptr()));
        }
    }

    #[test]
    fn test_mploan_20d05f32() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mploan_20d05f32(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mploan_20d05f32(b.as_ptr()));
        }
    }

    #[test]
    fn test_mplplan_2252c893() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mplplan_2252c893(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mplplan_2252c893(b.as_ptr()));
        }
    }

    #[test]
    fn test_mplst_20e08406() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mplst_20e08406(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mplst_20e08406(b.as_ptr()));
        }
    }

    #[test]
    fn test_mppay_21003b1b() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mppay_21003b1b(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mppay_21003b1b(b.as_ptr()));
        }
    }

    #[test]
    fn test_mpplan_2110dbd8() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mpplan_2110dbd8(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mpplan_2110dbd8(b.as_ptr()));
        }
    }

    #[test]
    fn test_mprpt_21312017() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mprpt_21312017(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mprpt_21312017(b.as_ptr()));
        }
    }

    #[test]
    fn test_mpukbiz_2423e8fe() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mpukbiz_2423e8fe(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mpukbiz_2423e8fe(b.as_ptr()));
        }
    }

    #[test]
    fn test_mpweb_22d5441c() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mpweb_22d5441c(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mpweb_22d5441c(b.as_ptr()));
        }
    }

    #[test]
    fn test_mpwshm_2150678d() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mpwshm_2150678d(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mpwshm_2150678d(b.as_ptr()));
        }
    }

    #[test]
    fn test_mpwsln_216086de() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_mpwsln_216086de(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_mpwsln_216086de(b.as_ptr()));
        }
    }

    #[test]
    fn test_mscps_10002e1b() {
        assert_eq!(fn_mscps_10002e1b(), 0x80020009 as u32);
    }

    #[test]
    fn test_msfdpb_2883aeef() {
        assert_eq!(fn_msfdpb_2883aeef(), 1 as u32);
    }

    #[test]
    fn test_msinfo32_004096b0() {
        assert_eq!(fn_msinfo32_004096b0(), 1 as u32);
    }

    #[test]
    fn test_msinfo32_004285de() {
        assert_eq!(fn_msinfo32_004285de(), 0 as u8);
    }

    #[test]
    fn test_msinfo32_00447c0c() {
        assert_eq!(fn_msinfo32_00447c0c(), 800 as u32);
    }

    #[test]
    fn test_msisam10_1b015fa8() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x20];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 8, 0xA5A5_5A5Au32);
            assert_eq!(fn_msisam10_1b015fa8(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b017094() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x28];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 20, 0xA5A5_5A5Au32);
            assert_eq!(fn_msisam10_1b017094(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b0170e2() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x2c];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 24, 0xA5A5_5A5Au32);
            assert_eq!(fn_msisam10_1b0170e2(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b0170e9() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x30];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 28, 0xA5A5_5A5Au32);
            assert_eq!(fn_msisam10_1b0170e9(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b0170f0() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x7e];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 106, 0xA5A5_5A5Au32);
            assert_eq!(fn_msisam10_1b0170f0(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b01717c() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x34];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 32, 0xA5A5_5A5Au32);
            assert_eq!(fn_msisam10_1b01717c(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b017183() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x38];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 36, 0xA5A5_5A5Au32);
            assert_eq!(fn_msisam10_1b017183(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b01718a() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x3c];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 40, 0xA5A5_5A5Au32);
            assert_eq!(fn_msisam10_1b01718a(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b017191() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x40];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 44, 0xA5A5_5A5Au32);
            assert_eq!(fn_msisam10_1b017191(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b017198() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x44];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 48, 0xA5A5_5A5Au32);
            assert_eq!(fn_msisam10_1b017198(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b01719f() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x48];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 52, 0xA5A5_5A5Au32);
            assert_eq!(fn_msisam10_1b01719f(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b0171a6() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x52];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 62, 0xA5A5_5A5Au32);
            assert_eq!(fn_msisam10_1b0171a6(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b0171ad() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x82];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 110, 0xA5A5_5A5Au32);
            assert_eq!(fn_msisam10_1b0171ad(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b01ec1d() {
        assert_eq!(fn_msisam10_1b01ec1d(), 0x1030401 as u32);
    }

    #[test]
    fn test_msisam10_1b01f55f() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x20];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 4, 0xA5A5_5A5Au32);
            assert_eq!(fn_msisam10_1b01f55f(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b01f573() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x20];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 12, 0xA5A5_5A5Au32);
            assert_eq!(fn_msisam10_1b01f573(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b01f587() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x24];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 16, 0xA5A5_5A5Au32);
            assert_eq!(fn_msisam10_1b01f587(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msisam10_1b034d35() {
        assert_eq!(fn_msisam10_1b034d35(), 0xfc as u8);
    }

    #[test]
    fn test_msjet35_04006cc8() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x20];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 12, 0xA5A5_5A5Au32);
            assert_eq!(fn_msjet35_04006cc8(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_0400d814() {
        assert_eq!(fn_msjet35_0400d814(), 1 as u32);
    }

    #[test]
    fn test_msjet35_0401060a() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x28];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 20, 0xA5A5_5A5Au32);
            assert_eq!(fn_msjet35_0401060a(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_0401062b() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x2c];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 24, 0xA5A5_5A5Au32);
            assert_eq!(fn_msjet35_0401062b(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_04010632() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x30];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 28, 0xA5A5_5A5Au32);
            assert_eq!(fn_msjet35_04010632(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_04010639() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x52];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 62, 0xA5A5_5A5Au32);
            assert_eq!(fn_msjet35_04010639(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_04010640() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x6a];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 86, 0xA5A5_5A5Au32);
            assert_eq!(fn_msjet35_04010640(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_04010647() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x34];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 32, 0xA5A5_5A5Au32);
            assert_eq!(fn_msjet35_04010647(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_0401064e() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x38];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 36, 0xA5A5_5A5Au32);
            assert_eq!(fn_msjet35_0401064e(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_04010655() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x3c];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 40, 0xA5A5_5A5Au32);
            assert_eq!(fn_msjet35_04010655(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_0401065c() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x40];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 44, 0xA5A5_5A5Au32);
            assert_eq!(fn_msjet35_0401065c(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_04010663() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x44];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 48, 0xA5A5_5A5Au32);
            assert_eq!(fn_msjet35_04010663(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_0401066a() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x48];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 52, 0xA5A5_5A5Au32);
            assert_eq!(fn_msjet35_0401066a(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_0401277d() {
        assert_eq!(fn_msjet35_0401277d(), 0 as u8);
    }

    #[test]
    fn test_msjet35_04014a72() {
        assert_eq!(fn_msjet35_04014a72(), 0 as u32);
    }

    #[test]
    fn test_msjet35_0401608b() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x20];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 4, 0xA5A5_5A5Au32);
            assert_eq!(fn_msjet35_0401608b(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_0401a4f1() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x24];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 16, 0xA5A5_5A5Au32);
            assert_eq!(fn_msjet35_0401a4f1(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_0401d3c8() {
        assert_eq!(fn_msjet35_0401d3c8(), 1 as u32);
    }

    #[test]
    fn test_msjet35_04027d44() {
        assert_eq!(fn_msjet35_04027d44(), 0xbd8 as u32);
    }

    #[test]
    fn test_msjet35_04055366() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x20];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 4, 0xA5A5_5A5Au32);
            assert_eq!(fn_msjet35_04055366(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_0405901e() {
        assert_eq!(fn_msjet35_0405901e(), 0 as u32);
    }

    #[test]
    fn test_msjet35_0405db2a() {
        let mut outer = vec![0u8; 0x20];
        let mut inner = vec![0u8; 0x20];
        unsafe {
            write_ptr(outer.as_mut_ptr(),
                4, inner.as_mut_ptr());
            write_at(inner.as_mut_ptr(), 8, 0xA5A5_5A5Au32);
            assert_eq!(fn_msjet35_0405db2a(outer.as_ptr()), 0xA5A5_5A5Au32);
        }
    }

    #[test]
    fn test_msjet35_0406bada() {
        assert_eq!(fn_msjet35_0406bada(), 1 as u32);
    }

    #[test]
    fn test_msjet35_04079091() {
        assert_eq!(fn_msjet35_04079091(), 0 as u32);
    }

    #[test]
    fn test_msjet35_0407df92() {
        assert_eq!(fn_msjet35_0407df92(), 0 as u32);
    }

    #[test]
    fn test_msjet35_0408183a() {
        assert_eq!(fn_msjet35_0408183a(), 0xfffff1ec as u32);
    }

    #[test]
    fn test_msjet35_04088fc3() {
        assert_eq!(fn_msjet35_04088fc3(), 0xfffffc15 as u32);
    }

    #[test]
    fn test_msjet35_0408c924() {
        assert_eq!(fn_msjet35_0408c924(), 0xffffffff as u32);
    }

    #[test]
    fn test_msjet35_04090ee1() {
        assert_eq!(fn_msjet35_04090ee1(), 0x66 as u32);
    }

    #[test]
    fn test_msjet35_040970f0() {
        assert_eq!(fn_msjet35_040970f0(), 0xfffff3f7 as u32);
    }

    #[test]
    fn test_msjet35_040971a1() {
        assert_eq!(fn_msjet35_040971a1(), 0xfffff9bf as u32);
    }

    #[test]
    fn test_msjet35_0409bb81() {
        assert_eq!(fn_msjet35_0409bb81(), 0xfffffc15 as u32);
    }

    #[test]
    fn test_msjet35_0409dc7e() {
        assert_eq!(fn_msjet35_0409dc7e(), 0xfffffc15 as u32);
    }

    #[test]
    fn test_msjet35_0409f9c5() {
        assert_eq!(fn_msjet35_0409f9c5(), 0xfffffbac as u32);
    }

    #[test]
    fn test_msjet35_040a1edc() {
        assert_eq!(fn_msjet35_040a1edc(), 0xfffffc15 as u32);
    }

    #[test]
    fn test_msjet35_040a7a2c() {
        assert_eq!(fn_msjet35_040a7a2c(), 0 as u32);
    }

    #[test]
    fn test_msjet35_040aae69() {
        assert_eq!(fn_msjet35_040aae69(), 1 as u32);
    }

    #[test]
    fn test_msjet35_040bdaf7() {
        assert_eq!(fn_msjet35_040bdaf7(), 0xffffffff as u32);
    }

    #[test]
    fn test_msjet35_040bdaff() {
        assert_eq!(fn_msjet35_040bdaff(), 0 as u32);
    }

    #[test]
    fn test_msjet35_040bdb04() {
        assert_eq!(fn_msjet35_040bdb04(), 0 as u32);
    }

    #[test]
    fn test_msjet35_040cd335() {
        assert_eq!(fn_msjet35_040cd335(), 1 as u32);
    }

    #[test]
    fn test_msrepl35_041863a1() {
        assert_eq!(fn_msrepl35_041863a1(), 0 as u32);
    }

    #[test]
    fn test_msrepl35_04194469() {
        assert_eq!(fn_msrepl35_04194469(), 0 as u8);
    }

    #[test]
    fn test_msvcrt_78005db6() {
        assert_eq!(fn_msvcrt_78005db6(), 0 as u32);
    }

    #[test]
    fn test_ofdutil_294ab702() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_ofdutil_294ab702(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_ofdutil_294ab702(b.as_ptr()));
        }
    }

    #[test]
    fn test_planui_29106f58() {
        assert_eq!(fn_planui_29106f58(), 1 as u32);
    }

    #[test]
    fn test_planui_29106f5c() {
        assert_eq!(fn_planui_29106f5c(), 1 as u32);
    }

    #[test]
    fn test_planui_29143742() {
        assert_eq!(fn_planui_29143742(), 1 as u32);
    }

    #[test]
    fn test_planui_29143746() {
        assert_eq!(fn_planui_29143746(), 1 as u32);
    }

    #[test]
    fn test_planui_291492d0() {
        assert_eq!(fn_planui_291492d0(), 1 as u32);
    }

    #[test]
    fn test_planui_29159bc0() {
        assert_eq!(fn_planui_29159bc0(), 1 as u32);
    }

    #[test]
    fn test_planui_2916b337() {
        assert_eq!(fn_planui_2916b337(), 1 as u32);
    }

    #[test]
    fn test_planui_2916b33b() {
        assert_eq!(fn_planui_2916b33b(), 1 as u32);
    }

    #[test]
    fn test_planui_29172542() {
        assert_eq!(fn_planui_29172542(), 1 as u32);
    }

    #[test]
    fn test_planui_29172546() {
        assert_eq!(fn_planui_29172546(), 1 as u32);
    }

    #[test]
    fn test_planui_29177009() {
        let mut b = vec![0u8; 0xbc];
        unsafe {
            write_at(b.as_mut_ptr(), 168, 5 as i32);
            assert_eq!(fn_planui_29177009(b.as_ptr()), (5 as i32).wrapping_add(0x1fc as i32));
        }
    }

    #[test]
    fn test_planui_291898f0() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_planui_291898f0(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_planui_291898f0(b.as_ptr()));
        }
    }

    #[test]
    fn test_q2mny_2a2f530a() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_q2mny_2a2f530a(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_q2mny_2a2f530a(b.as_ptr()));
        }
    }

    #[test]
    fn test_qread_2a3504ff() {
        assert_eq!(fn_qread_2a3504ff(), 0 as u32);
    }

    #[test]
    fn test_qread_2a3646ae() {
        assert_eq!(fn_qread_2a3646ae(), 0 as u32);
    }

    #[test]
    fn test_qread_2a3746f6() {
        assert_eq!(fn_qread_2a3746f6(), 1 as u32);
    }

    #[test]
    fn test_rnaph_00401042() {
        assert_eq!(fn_rnaph_00401042(), 1 as u32);
    }

    #[test]
    fn test_taxutil_295c2632() {
        let mut b = vec![0u8; 0x20];
        unsafe {
            write_at(b.as_mut_ptr(), 4, 0 as u32);
            assert!(!fn_taxutil_295c2632(b.as_ptr()));
            write_at(b.as_mut_ptr(), 4, 0x7fff0000 as u32);
            assert!(fn_taxutil_295c2632(b.as_ptr()));
        }
    }

    #[test]
    fn test_workssvc_67e314c8() {
        assert_eq!(fn_workssvc_67e314c8(), 1 as u32);
    }

}
