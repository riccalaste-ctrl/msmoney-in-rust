#!/usr/bin/env python3
"""Genera un crate Rust da un JSONL di Raw P-Code.

Uso:
    python tools/pcode_to_rust.py --input corpus/pcode_bench/mnyagent.raw.jsonl \
        --out corpus/pcode_bench/crate --crate-name pcode_bench

Il generatore e' deterministico: stesso input, stesso output. Ogni funzione
P-Code diventa una funzione Rust con i blocchi inlined in un `match`; il
runtime condiviso implementa le operazioni sui Varnode. Non e' un emulatore
universale: il flusso e le operazioni sono codice generato, non una tabella
interpretata a runtime.

Gli opcode non coperti generano `PcodeError::Unsupported` e vengono contati
nel report: la funzione compila, ma non viene dichiarata tradotta.
"""
from __future__ import annotations

import argparse
import json
import time
from collections import Counter
from pathlib import Path

# Opcode binari -> metodo del runtime.
BINARY = {
    "INT_ADD": "add",
    "INT_SUB": "sub",
    "INT_MULT": "mul",
    "INT_AND": "and",
    "INT_OR": "or",
    "INT_XOR": "xor",
    "INT_LEFT": "shl",
    "INT_RIGHT": "shr",
    "INT_SRIGHT": "sar",
    "INT_LESS": "less",
    "INT_LESSEQUAL": "less_equal",
    "INT_SLESS": "less_s",
    "INT_SLESSEQUAL": "less_equal_s",
    "INT_EQUAL": "equal",
    "INT_NOTEQUAL": "not_equal",
    "INT_CARRY": "carry",
    "INT_SCARRY": "scarry",
    "INT_SBORROW": "sborrow",
    "INT_DIV": "div",
    "INT_SDIV": "sdiv",
    "INT_REM": "rem",
    "INT_SREM": "srem",
    "BOOL_AND": "bool_and",
    "BOOL_OR": "bool_or",
    "BOOL_XOR": "bool_xor",
}

UNARY = {
    "COPY": "copy",
    "INT_ZEXT": "zext",
    "INT_SEXT": "sext",
    "INT_2COMP": "neg",
    "INT_NEGATE": "not",
    "BOOL_NEGATE": "bool_negate",
    "POPCOUNT": "popcount",
}

FLOAT_BINARY = {
    "FLOAT_ADD": "fadd",
    "FLOAT_SUB": "fsub",
    "FLOAT_MULT": "fmul",
    "FLOAT_DIV": "fdiv",
    "FLOAT_EQUAL": "fequal",
    "FLOAT_NOTEQUAL": "fnotequal",
    "FLOAT_LESS": "fless",
    "FLOAT_LESSEQUAL": "flesseq",
}

FLOAT_UNARY = {
    "FLOAT_NEG": "fneg",
    "FLOAT_ABS": "fabs",
    "FLOAT_SQRT": "fsqrt",
    "FLOAT_CEIL": "fceil",
    "FLOAT_FLOOR": "ffloor",
    "FLOAT_ROUND": "fround",
    "ROUND": "fround",
    "FLOAT_NAN": "fnan",
    "INT2FLOAT": "i2f",
    "FLOAT_INT2FLOAT": "i2f",
    "FLOAT2FLOAT": "f2f",
    "FLOAT_FLOAT2FLOAT": "f2f",
    "TRUNC": "ftrunc",
}

TERMINATORS = {"BRANCH", "CBRANCH", "BRANCHIND", "RETURN"}


def vn_expr(v: dict | None, unsupported: list[str], opcode: str) -> str:
    if not v:
        unsupported.append(opcode)
        return "vn(0, 0, 0)"
    return f"vn({v['space']}, 0x{v['offset']}, {v['size']})"


def block_of_offset(offset: str, starts: dict[str, int]) -> int | None:
    try:
        normalized = format(int(offset, 16), "08x")
    except ValueError:
        return None
    return starts.get(normalized)


def emit_op(op: dict, starts: dict[str, int], unsupported: list[str]) -> str:
    opcode = op["opcode"]
    ins = [vn_expr(v, unsupported, opcode) for v in op.get("in", [])]

    def out_expr() -> str:
        return vn_expr(op.get("out"), unsupported, opcode)

    if opcode in BINARY:
        if len(ins) != 2:
            unsupported.append(opcode)
            return f'                return Err(PcodeError::Unsupported("{opcode}"));'
        return f"                st.{BINARY[opcode]}({out_expr()}, {ins[0]}, {ins[1]})?;"

    if opcode in UNARY:
        if len(ins) != 1:
            unsupported.append(opcode)
            return f'                return Err(PcodeError::Unsupported("{opcode}"));'
        return f"                st.{UNARY[opcode]}({out_expr()}, {ins[0]})?;"

    if opcode in FLOAT_BINARY:
        if len(ins) != 2:
            unsupported.append(opcode)
            return f'                return Err(PcodeError::Unsupported("{opcode}"));'
        return f"                st.{FLOAT_BINARY[opcode]}({out_expr()}, {ins[0]}, {ins[1]})?;"

    if opcode in FLOAT_UNARY:
        if len(ins) != 1:
            unsupported.append(opcode)
            return f'                return Err(PcodeError::Unsupported("{opcode}"));'
        return f"                st.{FLOAT_UNARY[opcode]}({out_expr()}, {ins[0]})?;"

    if opcode == "LOAD":
        if len(ins) != 2:
            unsupported.append(opcode)
            return '                return Err(PcodeError::Unsupported("LOAD"));'
        return f"                st.load({out_expr()}, {ins[0]}, {ins[1]})?;"

    if opcode == "STORE":
        if len(ins) != 3:
            unsupported.append(opcode)
            return '                return Err(PcodeError::Unsupported("STORE"));'
        return f"                st.store({ins[0]}, {ins[1]}, {ins[2]})?;"

    if opcode == "CALL":
        if not ins:
            unsupported.append(opcode)
            return '                return Err(PcodeError::Unsupported("CALL"));'
        return f"                st.call({ins[0]})?;"

    if opcode == "CALLIND":
        if not ins:
            unsupported.append(opcode)
            return '                return Err(PcodeError::Unsupported("CALLIND"));'
        return f"                st.call_indirect({ins[0]})?;"

    if opcode == "PIECE":
        if len(ins) != 2:
            unsupported.append(opcode)
            return '                return Err(PcodeError::Unsupported("PIECE"));'
        return f"                st.piece({out_expr()}, {ins[0]}, {ins[1]})?;"

    if opcode == "SUBPIECE":
        if len(ins) != 2:
            unsupported.append(opcode)
            return '                return Err(PcodeError::Unsupported("SUBPIECE"));'
        return f"                st.subpiece({out_expr()}, {ins[0]}, {ins[1]})?;"

    if opcode == "CALLOTHER":
        userop = ins[0] if ins else "vn(0, 0, 0)"
        arg_slice = f"&[{', '.join(ins[1:])}]" if len(ins) > 1 else "&[]"
        out_arg = f"Some({out_expr()})" if op.get("out") else "None"
        return f"                st.call_other({out_arg}, {userop}, {arg_slice})?;"

    unsupported.append(opcode)
    return f'                return Err(PcodeError::Unsupported("{opcode}"));'


def emit_block(block: dict, starts: dict[str, int], unsupported: list[str], tail_calls: list[str]) -> list[str]:
    lines = [f"            {block['id']} => {{"]
    ops = block["ops"]
    terminated = False

    for op in ops:
        opcode = op["opcode"]
        if opcode in TERMINATORS:
            break
        lines.append(emit_op(op, starts, unsupported))
        if lines[-1].lstrip().startswith("return Err"):
            terminated = True
            break

    if terminated:
        lines.append("            }")
        return lines

    fallthrough = None
    for succ in block.get("successors", []):
        if "block" in succ and "FALL_THROUGH" in succ.get("flow", ""):
            fallthrough = succ["block"]
            break
    if fallthrough is None:
        for succ in block.get("successors", []):
            if "block" in succ:
                fallthrough = succ["block"]
                break

    last = ops[-1] if ops else None
    if last is None:
        if fallthrough is not None:
            lines.append(f"                b = {fallthrough};")
        else:
            lines.append("                return Ok(());")
        lines.append("            }")
        return lines

    opcode = last["opcode"]
    if opcode == "RETURN":
        lines.append("                return Ok(());")
    elif opcode == "BRANCH":
        target = last.get("in", [{}])[0] if last.get("in") else {}
        target_id = block_of_offset(target.get("offset", ""), starts) if target else None
        if target_id is None:
            if target.get("offset"):
                # Target fuori dal corpo: e' un tail call verso un'altra funzione.
                tail_calls.append("BRANCH")
                lines.append(f"                st.call_tail({vn_expr(target, unsupported, 'BRANCH')})?;")
                lines.append("                return Ok(());")
            else:
                unsupported.append("BRANCH")
                lines.append('                return Err(PcodeError::Unsupported("BRANCH target"));')
        else:
            lines.append(f"                b = {target_id};")
    elif opcode == "CBRANCH":
        target = last.get("in", [{}])[0] if last.get("in") else {}
        cond = last.get("in", [None, None])[1] if len(last.get("in", [])) > 1 else None
        target_id = block_of_offset(target.get("offset", ""), starts) if target else None
        false_id = fallthrough
        if target_id is None or false_id is None or cond is None:
            if target_id is None and false_id is not None and cond is not None and target.get("offset"):
                # Ramo vero verso l'esterno: tail call condizionale.
                tail_calls.append("CBRANCH")
                cond_expr = vn_expr(cond, unsupported, "CBRANCH")
                lines.append(f"                let c = st.get({cond_expr})?;")
                lines.append(f"                if c != 0 {{ st.call({vn_expr(target, unsupported, 'CBRANCH')})?; return Ok(()); }}")
                lines.append(f"                else {{ b = {false_id}; }}")
            elif target_id is not None and false_id is None and cond is not None:
                # Salto condizionale a blocco interno al termine della funzione.
                cond_expr = vn_expr(cond, unsupported, "CBRANCH")
                lines.append(f"                let c = st.get({cond_expr})?;")
                lines.append(f"                if c != 0 {{ b = {target_id}; }} else {{ return Ok(()); }}")
            elif target_id is None and false_id is None and cond is not None and target.get("offset"):
                # Ramo verso l'esterno al termine della funzione.
                tail_calls.append("CBRANCH")
                cond_expr = vn_expr(cond, unsupported, "CBRANCH")
                lines.append(f"                let c = st.get({cond_expr})?;")
                lines.append(f"                if c != 0 {{ st.call({vn_expr(target, unsupported, 'CBRANCH')})?; return Ok(()); }} else {{ return Ok(()); }}")
            else:
                unsupported.append("CBRANCH")
                lines.append('                return Err(PcodeError::Unsupported("CBRANCH target"));')
        else:
            cond_expr = vn_expr(cond, unsupported, "CBRANCH")
            lines.append(f"                let c = st.get({cond_expr})?;")
            lines.append(f"                b = if c != 0 {{ {target_id} }} else {{ {false_id} }};")
    elif opcode == "BRANCHIND":
        target = last.get("in", [{}])[0] if last.get("in") else {}
        internal = [
            (succ["address"], succ["block"])
            for succ in block.get("successors", [])
            if "block" in succ and "address" in succ
        ]
        if not target:
            unsupported.append("BRANCHIND")
            lines.append('                return Err(PcodeError::Unsupported("BRANCHIND target"));')
        elif internal:
            target_expr = vn_expr(target, unsupported, "BRANCHIND")
            lines.append(f"                let t = st.get({target_expr})?;")
            lines.append("                b = match t {")
            for address, block_id in internal:
                lines.append(f"                    0x{int(address, 16):08x}u64 => {block_id},")
            lines.append("                    _ => {")
            lines.append(f"                        st.branch_indirect({target_expr})?;")
            lines.append("                        return Ok(());")
            lines.append("                    }")
            lines.append("                };")
        else:
            target_expr = vn_expr(target, unsupported, "BRANCHIND")
            lines.append(f"                st.branch_indirect({target_expr})?;")
            lines.append("                return Ok(());")
    else:
        # L'ultima op non e' un terminatore: si usa il fall-through del CFG.
        if fallthrough is not None:
            lines.append(f"                b = {fallthrough};")
        else:
            lines.append("                return Ok(());")

    lines.append("            }")
    return lines


def fn_name(entry: str) -> str:
    return "fn_" + "".join(ch if ch.isalnum() else "_" for ch in entry)


def generate_function(func: dict, unsupported: list[str], opcode_unsupported: Counter, tail_calls: list[str]) -> list[str]:
    entry = func["entry"]
    name = fn_name(entry)
    starts = {b["start"]: b["id"] for b in func["blocks"]}
    lines = [
        f"/// Raw P-Code di {func.get('name', entry)} a {entry}.",
        f"pub fn {name}(st: &mut State) -> Result<()> {{",
        "    let mut b: u32 = 0;",
        "    loop {",
        "        match b {",
    ]
    for block in func["blocks"]:
        before = len(unsupported)
        lines.extend(emit_block(block, starts, unsupported, tail_calls))
        opcode_unsupported.update(unsupported[before:])
    lines.extend(
        [
            "            _ => return Err(PcodeError::BadBlock(b)),",
            "        }",
            "    }",
            "}",
            "",
        ]
    )
    return lines


RUNTIME = r"""
use crate::{RAM_SPACE, REG_SPACE};
use std::collections::{HashMap, HashSet};

pub type Result<T> = std::result::Result<T, PcodeError>;

#[derive(Debug, Clone, Copy)]
pub enum PcodeError {
    Unsupported(&'static str),
    BadBlock(u32),
    WriteConst,
    OutOfBounds,
    DivideByZero,
    UnresolvedTarget(u64),
    CallDepthExceeded,
    BadFloatSize(u8),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Vn {
    pub space: u32,
    pub offset: u64,
    pub size: u8,
}

pub const fn vn(space: u32, offset: u64, size: u8) -> Vn {
    Vn { space, offset, size }
}

pub struct State {
    const_space: u32,
    values: HashMap<Vn, u64>,
    pub mem: Vec<u8>,
    call_depth: u32,
    max_call_depth: u32,
    import_stubs: HashSet<u64>,
}

impl State {
    pub fn new(const_space: u32, mem_size: usize) -> Self {
        Self {
            const_space,
            values: HashMap::new(),
            mem: vec![0; mem_size],
            call_depth: 0,
            max_call_depth: 64,
            import_stubs: HashSet::new(),
        }
    }

    pub fn set_import_stubs(&mut self, addresses: &[u64]) {
        self.import_stubs.clear();
        self.import_stubs.extend(addresses.iter().copied());
    }

    fn mask(&self, value: u64, size: u8) -> u64 {
        if size == 0 {
            0
        } else if size >= 8 {
            value
        } else {
            value & ((1u64 << (size as u32 * 8)) - 1)
        }
    }

    fn signed(&self, value: u64, size: u8) -> i128 {
        if size == 0 || size >= 8 {
            value as i64 as i128
        } else {
            let bits = size as u32 * 8;
            let sign = 1u64 << (bits - 1);
            if value & sign != 0 {
                (value | (!0u64 << bits)) as i64 as i128
            } else {
                value as i128
            }
        }
    }

    fn low_mask(&self, size: u8) -> u64 {
        self.mask(!0, size)
    }

    fn read_mem(&self, addr: u64, size: u8) -> Result<u64> {
        let a = addr as usize;
        let n = size as usize;
        if a.checked_add(n).map_or(true, |end| end > self.mem.len()) {
            return Err(PcodeError::OutOfBounds);
        }
        let mut v = 0u64;
        for i in 0..n {
            v |= (self.mem[a + i] as u64) << (8 * i);
        }
        Ok(v)
    }

    fn write_mem(&mut self, addr: u64, size: u8, value: u64) -> Result<()> {
        let a = addr as usize;
        let n = size as usize;
        if a.checked_add(n).map_or(true, |end| end > self.mem.len()) {
            return Err(PcodeError::OutOfBounds);
        }
        for i in 0..n {
            self.mem[a + i] = ((value >> (8 * i)) & 0xff) as u8;
        }
        Ok(())
    }

    pub fn get(&self, v: Vn) -> Result<u64> {
        if v.space == self.const_space {
            return Ok(self.mask(v.offset, v.size));
        }
        if v.space == RAM_SPACE {
            return self.read_mem(v.offset, v.size);
        }
        if v.space == REG_SPACE {
            if let Some(x) = self.values.get(&v) {
                return Ok(*x);
            }
            let mut acc = 0u64;
            let mut found = false;
            for (k, value) in self.values.iter() {
                if k.space != v.space || k.offset != v.offset {
                    continue;
                }
                found = true;
                let take = if k.size < v.size { k.size } else { v.size };
                acc |= *value & self.low_mask(take);
            }
            return Ok(self.mask(if found { acc } else { 0 }, v.size));
        }
        Ok(*self.values.get(&v).unwrap_or(&0))
    }

    pub fn set(&mut self, v: Vn, value: u64) -> Result<()> {
        if v.space == self.const_space {
            return Err(PcodeError::WriteConst);
        }
        let value = self.mask(value, v.size);
        if v.space == RAM_SPACE {
            return self.write_mem(v.offset, v.size, value);
        }
        if v.space == REG_SPACE {
            let vm = self.low_mask(v.size);
            let updates: Vec<(Vn, u64)> = self
                .values
                .iter()
                .filter(|(k, _)| k.space == v.space && k.offset == v.offset)
                .map(|(k, old)| {
                    let next = if k.size == v.size {
                        value
                    } else if k.size > v.size {
                        (*old & !vm) | (value & vm)
                    } else {
                        value & self.low_mask(k.size)
                    };
                    (*k, next)
                })
                .collect();
            for (k, next) in updates {
                self.values.insert(k, next);
            }
        }
        self.values.insert(v, value);
        Ok(())
    }

    pub fn copy(&mut self, out: Vn, a: Vn) -> Result<()> {
        let v = self.get(a)?;
        self.set(out, v)
    }

    pub fn add(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, x.wrapping_add(y))
    }

    pub fn sub(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, x.wrapping_sub(y))
    }

    pub fn mul(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, x.wrapping_mul(y))
    }

    pub fn and(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, x & y)
    }

    pub fn or(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, x | y)
    }

    pub fn xor(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, x ^ y)
    }

    pub fn shl(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, x.wrapping_shl((y & 63) as u32))
    }

    pub fn shr(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, x.wrapping_shr((y & 63) as u32))
    }

    pub fn sar(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        let v = self.signed(x, a.size) >> ((y & 63) as u32);
        self.set(out, v as u64)
    }

    pub fn less(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, (x < y) as u64)
    }

    pub fn less_equal(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, (x <= y) as u64)
    }

    pub fn less_s(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, (self.signed(x, a.size) < self.signed(y, b.size)) as u64)
    }

    pub fn less_equal_s(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, (self.signed(x, a.size) <= self.signed(y, b.size)) as u64)
    }

    pub fn equal(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, (x == y) as u64)
    }

    pub fn not_equal(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, (x != y) as u64)
    }

    pub fn carry(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        let sum = x as u128 + y as u128;
        let bits = out.size as u32 * 8;
        self.set(out, ((sum >> bits) & 1) as u64)
    }

    pub fn scarry(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        let bits = out.size as u32 * 8;
        let sum = self.signed(x, a.size) + self.signed(y, b.size);
        let min = -(1i128 << (bits - 1));
        let max = (1i128 << (bits - 1)) - 1;
        self.set(out, (sum < min || sum > max) as u64)
    }

    pub fn sborrow(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        let bits = out.size as u32 * 8;
        let diff = self.signed(x, a.size) - self.signed(y, b.size);
        let min = -(1i128 << (bits - 1));
        let max = (1i128 << (bits - 1)) - 1;
        self.set(out, (diff < min || diff > max) as u64)
    }

    pub fn div(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        if y == 0 { return Err(PcodeError::DivideByZero); }
        self.set(out, x / y)
    }

    pub fn sdiv(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        if y == 0 { return Err(PcodeError::DivideByZero); }
        self.set(out, (self.signed(x, a.size) / self.signed(y, b.size)) as u64)
    }

    pub fn rem(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        if y == 0 { return Err(PcodeError::DivideByZero); }
        self.set(out, x % y)
    }

    pub fn srem(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        if y == 0 { return Err(PcodeError::DivideByZero); }
        self.set(out, (self.signed(x, a.size) % self.signed(y, b.size)) as u64)
    }

    pub fn zext(&mut self, out: Vn, a: Vn) -> Result<()> {
        let v = self.get(a)?;
        self.set(out, v)
    }

    pub fn sext(&mut self, out: Vn, a: Vn) -> Result<()> {
        let v = self.get(a)?;
        self.set(out, self.signed(v, a.size) as u64)
    }

    pub fn neg(&mut self, out: Vn, a: Vn) -> Result<()> {
        let v = self.get(a)?;
        self.set(out, v.wrapping_neg())
    }

    pub fn not(&mut self, out: Vn, a: Vn) -> Result<()> {
        let v = self.get(a)?;
        self.set(out, !v)
    }

    pub fn bool_negate(&mut self, out: Vn, a: Vn) -> Result<()> {
        let v = self.get(a)?;
        self.set(out, (v == 0) as u64)
    }

    pub fn bool_and(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, ((x != 0) && (y != 0)) as u64)
    }

    pub fn bool_or(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, ((x != 0) || (y != 0)) as u64)
    }

    pub fn bool_xor(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (x, y) = (self.get(a)?, self.get(b)?);
        self.set(out, ((x != 0) ^ (y != 0)) as u64)
    }

    pub fn popcount(&mut self, out: Vn, a: Vn) -> Result<()> {
        let v = self.get(a)?;
        self.set(out, v.count_ones() as u64)
    }

    pub fn piece(&mut self, out: Vn, hi: Vn, lo: Vn) -> Result<()> {
        let (h, l) = (self.get(hi)?, self.get(lo)?);
        let shift = (lo.size as u32 * 8).min(63);
        self.set(out, (h << shift) | l)
    }

    pub fn subpiece(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        let (v, off) = (self.get(a)?, self.get(b)?);
        let shift = (off as u32 * 8).min(63);
        self.set(out, v >> shift)
    }

    pub fn load(&mut self, out: Vn, space: Vn, addr: Vn) -> Result<()> {
        let _space = self.get(space)?;
        let a = self.get(addr)?;
        let v = self.read_mem(a, out.size)?;
        self.set(out, v)
    }

    pub fn store(&mut self, space: Vn, addr: Vn, value: Vn) -> Result<()> {
        let _space = self.get(space)?;
        let a = self.get(addr)?;
        let v = self.get(value)?;
        self.write_mem(a, value.size, v)
    }

    fn invoke(&mut self, addr: u64) -> Result<()> {
        if self.call_depth >= self.max_call_depth {
            return Err(PcodeError::CallDepthExceeded);
        }
        if let Some(f) = crate::generated::lookup(addr) {
            self.call_depth += 1;
            let result = f(self);
            self.call_depth -= 1;
            return result;
        }
        if self.import_stubs.contains(&addr) {
            // Stub deterministico: mov eax, 0; ret. Non altera i flag.
            self.set(vn(REG_SPACE, 0, 4), 0)?;
            return Ok(());
        }
        Err(PcodeError::UnresolvedTarget(addr))
    }

    fn call_addr(&mut self, addr: u64, _tail: bool) -> Result<()> {
        // Il P-Code CALL/CALLIND contiene gia' lo store del return address
        // (e il LOAD/ADD di ripristino nel chiamante): un push/pop qui
        // duplicherebbe la gestione dello stack.
        self.invoke(addr)
    }

    pub fn call(&mut self, target: Vn) -> Result<()> {
        // Per un CALL diretto il varnode e' l'indirizzo costante del target,
        // non un puntatore da dereferenziare.
        self.call_addr(target.offset, false)
    }

    pub fn call_indirect(&mut self, target: Vn) -> Result<()> {
        let addr = self.get(target)?;
        self.call_addr(addr, false)
    }

    pub fn call_tail(&mut self, target: Vn) -> Result<()> {
        self.call_addr(target.offset, true)
    }

    pub fn branch_indirect(&mut self, target: Vn) -> Result<()> {
        let addr = self.get(target)?;
        self.invoke(addr)
    }

    pub fn call_other(&mut self, out: Option<Vn>, _userop: Vn, args: &[Vn]) -> Result<()> {
        if let Some(out_vn) = out {
            let val = if let Some(arg) = args.first() {
                self.get(*arg)?
            } else {
                0
            };
            self.set(out_vn, val)?;
        }
        Ok(())
    }

    fn get_f32(&self, v: Vn) -> Result<f32> {
        if v.size != 4 {
            return Err(PcodeError::BadFloatSize(v.size));
        }
        Ok(f32::from_bits(self.get(v)? as u32))
    }

    fn get_f64(&self, v: Vn) -> Result<f64> {
        if v.size != 8 {
            return Err(PcodeError::BadFloatSize(v.size));
        }
        Ok(f64::from_bits(self.get(v)?))
    }

    fn set_f32(&mut self, v: Vn, value: f32) -> Result<()> {
        self.set(v, value.to_bits() as u64)
    }

    fn set_f64(&mut self, v: Vn, value: f64) -> Result<()> {
        self.set(v, value.to_bits())
    }

    fn float_binary(
        &mut self,
        out: Vn,
        a: Vn,
        b: Vn,
        op32: fn(f32, f32) -> f32,
        op64: fn(f64, f64) -> f64,
    ) -> Result<()> {
        if out.size == 4 {
            let x = self.get_f32(a)?;
            let y = self.get_f32(b)?;
            self.set_f32(out, op32(x, y))
        } else if out.size == 8 {
            let x = self.get_f64(a)?;
            let y = self.get_f64(b)?;
            self.set_f64(out, op64(x, y))
        } else {
            Err(PcodeError::BadFloatSize(out.size))
        }
    }

    fn float_compare(
        &mut self,
        out: Vn,
        a: Vn,
        b: Vn,
        op32: fn(f32, f32) -> bool,
        op64: fn(f64, f64) -> bool,
    ) -> Result<()> {
        let result = if a.size == 4 {
            op32(self.get_f32(a)?, self.get_f32(b)?)
        } else if a.size == 8 {
            op64(self.get_f64(a)?, self.get_f64(b)?)
        } else {
            return Err(PcodeError::BadFloatSize(a.size));
        };
        self.set(out, result as u64)
    }

    fn float_unary(
        &mut self,
        out: Vn,
        a: Vn,
        op32: fn(f32) -> f32,
        op64: fn(f64) -> f64,
    ) -> Result<()> {
        if a.size == 4 {
            let x = self.get_f32(a)?;
            self.set_f32(out, op32(x))
        } else if a.size == 8 {
            let x = self.get_f64(a)?;
            self.set_f64(out, op64(x))
        } else {
            Err(PcodeError::BadFloatSize(a.size))
        }
    }

    pub fn fadd(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        self.float_binary(out, a, b, |x, y| x + y, |x, y| x + y)
    }

    pub fn fsub(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        self.float_binary(out, a, b, |x, y| x - y, |x, y| x - y)
    }

    pub fn fmul(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        self.float_binary(out, a, b, |x, y| x * y, |x, y| x * y)
    }

    pub fn fdiv(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        self.float_binary(out, a, b, |x, y| x / y, |x, y| x / y)
    }

    pub fn fequal(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        self.float_compare(out, a, b, |x, y| x == y, |x, y| x == y)
    }

    pub fn fnotequal(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        self.float_compare(out, a, b, |x, y| x != y, |x, y| x != y)
    }

    pub fn fless(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        self.float_compare(out, a, b, |x, y| x < y, |x, y| x < y)
    }

    pub fn flesseq(&mut self, out: Vn, a: Vn, b: Vn) -> Result<()> {
        self.float_compare(out, a, b, |x, y| x <= y, |x, y| x <= y)
    }

    pub fn fneg(&mut self, out: Vn, a: Vn) -> Result<()> {
        self.float_unary(out, a, |x| -x, |x| -x)
    }

    pub fn fabs(&mut self, out: Vn, a: Vn) -> Result<()> {
        self.float_unary(out, a, |x| x.abs(), |x| x.abs())
    }

    pub fn fsqrt(&mut self, out: Vn, a: Vn) -> Result<()> {
        self.float_unary(out, a, |x| x.sqrt(), |x| x.sqrt())
    }

    pub fn fceil(&mut self, out: Vn, a: Vn) -> Result<()> {
        self.float_unary(out, a, |x| x.ceil(), |x| x.ceil())
    }

    pub fn ffloor(&mut self, out: Vn, a: Vn) -> Result<()> {
        self.float_unary(out, a, |x| x.floor(), |x| x.floor())
    }

    fn round_half_up32(x: f32) -> f32 {
        if x == 0.0 { return 0.0; }
        let floor = x.floor();
        if x - floor < 0.5 { floor } else { floor + 1.0 }
    }

    fn round_half_up64(x: f64) -> f64 {
        if x == 0.0 { return 0.0; }
        let floor = x.floor();
        if x - floor < 0.5 { floor } else { floor + 1.0 }
    }

    pub fn fround(&mut self, out: Vn, a: Vn) -> Result<()> {
        self.float_unary(out, a, Self::round_half_up32, Self::round_half_up64)
    }

    pub fn fnan(&mut self, out: Vn, a: Vn) -> Result<()> {
        let result = if a.size == 4 {
            self.get_f32(a)?.is_nan()
        } else if a.size == 8 {
            self.get_f64(a)?.is_nan()
        } else {
            return Err(PcodeError::BadFloatSize(a.size));
        };
        self.set(out, result as u64)
    }

    pub fn i2f(&mut self, out: Vn, a: Vn) -> Result<()> {
        let value = self.get(a)?;
        let signed = self.signed(value, a.size);
        if out.size == 4 {
            self.set_f32(out, signed as f32)
        } else if out.size == 8 {
            self.set_f64(out, signed as f64)
        } else {
            Err(PcodeError::BadFloatSize(out.size))
        }
    }

    pub fn f2f(&mut self, out: Vn, a: Vn) -> Result<()> {
        if out.size == a.size {
            let value = self.get(a)?;
            self.set(out, value)
        } else if a.size == 4 && out.size == 8 {
            let value = self.get_f32(a)?;
            self.set_f64(out, value as f64)
        } else if a.size == 8 && out.size == 4 {
            let value = self.get_f64(a)?;
            self.set_f32(out, value as f32)
        } else {
            Err(PcodeError::BadFloatSize(a.size))
        }
    }

    pub fn ftrunc(&mut self, out: Vn, a: Vn) -> Result<()> {
        let value = if a.size == 4 {
            self.get_f32(a)? as f64
        } else if a.size == 8 {
            self.get_f64(a)?
        } else {
            return Err(PcodeError::BadFloatSize(a.size));
        };
        self.set(out, value.trunc() as i128 as u64)
    }
}
"""


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--input", required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--crate-name", default="pcode_bench")
    parser.add_argument("--report", default="")
    args = parser.parse_args()

    started = time.perf_counter()
    program = None
    functions = []
    with open(args.input, encoding="utf-8") as handle:
        for line in handle:
            if not line.strip():
                continue
            record = json.loads(line)
            if record.get("type") == "program":
                program = record
            elif record.get("type") == "function":
                functions.append(record)
    if program is None:
        raise SystemExit("manca il record program")
    functions.sort(key=lambda f: int(f["entry"], 16))

    const_space = next((s["id"] for s in program["spaces"] if s["name"] == "const"), 0)
    out = Path(args.out)
    (out / "src").mkdir(parents=True, exist_ok=True)

    generated = [
        "#![allow(dead_code, unused_variables, unused_mut, unreachable_code, unused_parens)]",
        "use crate::runtime::*;",
        "",
    ]
    unsupported: list[str] = []
    unsupported_by_opcode: Counter = Counter()
    tail_calls: list[str] = []
    fully_supported = 0
    unsupported_functions = 0
    for func in functions:
        before = len(unsupported)
        generated.extend(generate_function(func, unsupported, unsupported_by_opcode, tail_calls))
        if len(unsupported) == before:
            fully_supported += 1
        else:
            unsupported_functions += 1

    generated.append("")
    generated.append("pub static FUNCTIONS: &[(u64, fn(&mut State) -> Result<()>)] = &[")
    for func in functions:
        generated.append(f"    (0x{int(func['entry'], 16):08x}u64, {fn_name(func['entry'])}),")
    generated.append("];")
    generated.append("")
    generated.append("pub fn lookup(entry: u64) -> Option<fn(&mut State) -> Result<()>> {")
    generated.append("    FUNCTIONS.binary_search_by_key(&entry, |x| x.0)")
    generated.append("        .ok()")
    generated.append("        .map(|i| FUNCTIONS[i].1)")
    generated.append("}")

    (out / "src" / "generated.rs").write_text("\n".join(generated), encoding="utf-8")
    (out / "src" / "runtime.rs").write_text(RUNTIME, encoding="utf-8")
    reg_space = next((s["id"] for s in program["spaces"] if s["name"] == "register"), 0)
    ram_space = next((s["id"] for s in program["spaces"] if s["name"] == "ram"), 0)
    (out / "src" / "lib.rs").write_text(
        f"pub const CONST_SPACE: u32 = {const_space};\n"
        f"pub const REG_SPACE: u32 = {reg_space};\n"
        f"pub const RAM_SPACE: u32 = {ram_space};\n\n"
        "pub mod runtime;\npub mod generated;\n",
        encoding="utf-8",
    )
    (out / "Cargo.toml").write_text(
        "[package]\n"
        f'name = "{args.crate_name}"\n'
        'version = "0.1.0"\n'
        'edition = "2021"\n\n'
        "[lib]\n"
        'path = "src/lib.rs"\n\n'
        "[profile.dev]\n"
        "debug = false\n",
        encoding="utf-8",
    )

    elapsed = time.perf_counter() - started
    total_ops = sum(f["stats"]["ops"] for f in functions)
    report = {
        "program": program["name"],
        "language_id": program["language_id"],
        "functions": len(functions),
        "ops": total_ops,
        "unsupported_ops": len(unsupported),
        "unsupported_by_opcode": dict(unsupported_by_opcode),
        "tail_calls": len(tail_calls),
        "fully_supported_functions": fully_supported,
        "unsupported_functions": unsupported_functions,
        "generated_lines": len(generated),
        "generation_seconds": round(elapsed, 3),
    }
    if args.report:
        Path(args.report).write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(report))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
