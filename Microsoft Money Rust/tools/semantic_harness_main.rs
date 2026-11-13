use pcode_bench::generated::lookup;
use pcode_bench::runtime::{vn, State};
use pcode_bench::CONST_SPACE;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{BufWriter, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};

const REG: u32 = 548;
const EAX: u64 = 0;
const ECX: u64 = 4;
const EDX: u64 = 8;
const EBX: u64 = 12;
const ESP: u64 = 16;
const EBP: u64 = 20;
const ESI: u64 = 24;
const EDI: u64 = 28;

#[derive(Clone)]
struct Section {
    name: String,
    addr: usize,
    size: usize,
}

#[derive(Clone, Copy)]
struct Case {
    entry: u64,
    eax: u64,
    ebx: u64,
    ecx: u64,
    edx: u64,
    esi: u64,
    edi: u64,
    ebp: u64,
    esp: u64,
}

fn hex(s: &str) -> u64 {
    u64::from_str_radix(s.trim().trim_start_matches("0x"), 16).expect("hex")
}

fn fnv(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn hex_bytes(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

fn write_u32(mem: &mut [u8], addr: usize, value: u64) {
    let b = (value as u32).to_le_bytes();
    mem[addr..addr + 4].copy_from_slice(&b);
}

fn fill_words(mem: &mut [u8], start: usize, size: usize, value: u64) {
    let b = (value as u32).to_le_bytes();
    for off in (0..size).step_by(4) {
        mem[start + off..start + off + 4].copy_from_slice(&b);
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 7 && args.len() != 8 {
        eprintln!("uso: harness <config> <sections> <imports> <cases> <image> <out> [stubs]");
        std::process::exit(2);
    }
    let cfg: HashMap<String, u64> = fs::read_to_string(&args[1])
        .unwrap()
        .lines()
        .filter_map(|l| {
            let (k, v) = l.split_once('=')?;
            Some((k.trim().to_string(), hex(v)))
        })
        .collect();
    let image_base = cfg["image_base"] as usize;
    let stack_base = cfg["stack_base"] as usize;
    let stack_size = cfg["stack_size"] as usize;
    let heap_base = cfg["heap_base"] as usize;
    let heap_size = cfg["heap_size"] as usize;
    let sentinel = cfg["sentinel"];
    let mem_size = cfg["mem_size"] as usize;

    let sections: Vec<Section> = fs::read_to_string(&args[2])
        .unwrap()
        .lines()
        .filter_map(|l| {
            let mut p = l.split_whitespace();
            Some(Section {
                name: p.next()?.to_string(),
                addr: hex(p.next()?) as usize,
                size: hex(p.next()?) as usize,
            })
        })
        .collect();
    let imports: Vec<(usize, u64)> = fs::read_to_string(&args[3])
        .unwrap()
        .lines()
        .filter_map(|l| {
            let mut p = l.split_whitespace();
            Some((hex(p.next()?) as usize, hex(p.next()?)))
        })
        .collect();
    let cases: Vec<Case> = fs::read_to_string(&args[4])
        .unwrap()
        .lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.split_whitespace().collect();
            if p.len() != 9 {
                return None;
            }
            Some(Case {
                entry: hex(p[0]),
                eax: hex(p[1]),
                ebx: hex(p[2]),
                ecx: hex(p[3]),
                edx: hex(p[4]),
                esi: hex(p[5]),
                edi: hex(p[6]),
                ebp: hex(p[7]),
                esp: hex(p[8]),
            })
        })
        .collect();
    let image = fs::read(&args[5]).unwrap();
    let stubs: Vec<(usize, Vec<u8>)> = if args.len() == 8 {
        fs::read_to_string(&args[7])
            .unwrap()
            .lines()
            .filter_map(|line| {
                let mut p = line.split_whitespace();
                let addr = hex(p.next()?) as usize;
                let bytes = p.next()?;
                let mut data = Vec::with_capacity(bytes.len() / 2);
                let mut i = 0;
                while i + 2 <= bytes.len() {
                    data.push(u8::from_str_radix(&bytes[i..i + 2], 16).ok()?);
                    i += 2;
                }
                Some((addr, data))
            })
            .collect()
    } else {
        Vec::new()
    };
    let mut out = BufWriter::new(fs::File::create(&args[6]).unwrap());

    for sec in &sections {
        if sec.addr < image_base || sec.addr + sec.size > image_base + image.len() {
            continue;
        }
        let start = sec.addr - image_base;
        writeln!(out, "PRE|{}|{:016x}", sec.name, fnv(&image[start..start + sec.size])).unwrap();
    }

    for c in cases {
        let mut st = State::new(CONST_SPACE, mem_size);
        st.mem[image_base..image_base + image.len()].copy_from_slice(&image);
        fill_words(&mut st.mem, stack_base, stack_size, heap_base as u64);
        fill_words(&mut st.mem, heap_base, heap_size, heap_base as u64);
        if c.esp < mem_size as u64 && c.esp >= stack_base as u64 {
            write_u32(&mut st.mem, c.esp as usize, sentinel);
        }
        if c.ebp + 4 < mem_size as u64 && c.ebp >= stack_base as u64 {
            write_u32(&mut st.mem, c.ebp as usize + 4, sentinel);
        }
        for (addr, value) in &imports {
            if *addr + 4 <= mem_size && *addr >= image_base {
                write_u32(&mut st.mem, *addr, *value);
            }
        }
        for (addr, bytes) in &stubs {
            if addr.checked_add(bytes.len()).map_or(false, |end| end <= mem_size) {
                st.mem[*addr..*addr + bytes.len()].copy_from_slice(bytes);
            }
        }
        let mut stub_addrs = Vec::with_capacity(imports.len() * 2);
        for (addr, value) in &imports {
            stub_addrs.push(*addr as u64);
            stub_addrs.push(*value);
        }
        st.set_import_stubs(&stub_addrs);
        let _ = st.set(vn(REG, EAX, 4), c.eax);
        let _ = st.set(vn(REG, EBX, 4), c.ebx);
        let _ = st.set(vn(REG, ECX, 4), c.ecx);
        let _ = st.set(vn(REG, EDX, 4), c.edx);
        let _ = st.set(vn(REG, ESI, 4), c.esi);
        let _ = st.set(vn(REG, EDI, 4), c.edi);
        let _ = st.set(vn(REG, EBP, 4), c.ebp);
        let _ = st.set(vn(REG, ESP, 4), c.esp);

        let f = match lookup(c.entry) {
            Some(f) => f,
            None => {
                writeln!(out, "CASE|{:08x}|ERR|missing-entry", c.entry).unwrap();
                continue;
            }
        };
        let result = catch_unwind(AssertUnwindSafe(|| f(&mut st)));
        match result {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                writeln!(out, "CASE|{:08x}|ERR|{:?}", c.entry, e).unwrap();
                continue;
            }
            Err(_) => {
                writeln!(out, "CASE|{:08x}|ERR|panic", c.entry).unwrap();
                continue;
            }
        }

        let read = |st: &State, off: u64| st.get(vn(REG, off, 4)).unwrap_or(0);
        let stack = &st.mem[stack_base..stack_base + stack_size];
        let heap = &st.mem[heap_base..heap_base + heap_size];
        let mut hashes = Vec::new();
        for sec in &sections {
            if sec.addr < image_base || sec.addr + sec.size > image_base + image.len() {
                continue;
            }
            hashes.push(format!("{}:{:016x}", sec.name, fnv(&st.mem[sec.addr..sec.addr + sec.size])));
        }
        writeln!(
            out,
            "CASE|{:08x}|OK|{:08x}|{:08x}|{:08x}|{:08x}|{:08x}|{:08x}|{:08x}|{:08x}|{}|{}|{}",
            c.entry,
            read(&st, EAX),
            read(&st, EBX),
            read(&st, ECX),
            read(&st, EDX),
            read(&st, ESI),
            read(&st, EDI),
            read(&st, EBP),
            read(&st, ESP),
            hex_bytes(stack),
            hex_bytes(heap),
            hashes.join(",")
        )
        .unwrap();
    }
}
