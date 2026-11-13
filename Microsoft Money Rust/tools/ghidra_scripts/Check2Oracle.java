import ghidra.app.emulator.EmulatorHelper;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.lang.ProcessorContext;
import ghidra.program.model.mem.Memory;
import ghidra.program.model.mem.MemoryBlock;

import java.io.BufferedReader;
import java.io.BufferedWriter;
import java.io.FileReader;
import java.io.FileWriter;
import java.math.BigInteger;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

public class Check2Oracle extends GhidraScript {
    static class Stub {
        long addr;
        byte[] code;

        Stub(long addr, byte[] code) {
            this.addr = addr;
            this.code = code;
        }
    }

    static class Sec {
        String name;
        long addr;
        int size;

        Sec(String name, long addr, int size) {
            this.name = name;
            this.addr = addr;
            this.size = size;
        }
    }

    static class Case {
        long entry, eax, ebx, ecx, edx, esi, edi, ebp, esp;

        Case(long[] v) {
            entry = v[0];
            eax = v[1];
            ebx = v[2];
            ecx = v[3];
            edx = v[4];
            esi = v[5];
            edi = v[6];
            ebp = v[7];
            esp = v[8];
        }
    }

    @Override
    public void run() throws Exception {
        String[] a = getScriptArgs();
        if (a.length < 7) {
            println("uso: Check2Oracle.java <config> <cases> <sections> <imports> <image> <out> <stubs>");
            return;
        }
        Map<String, Long> cfg = new HashMap<>();
        for (String line : Files.readAllLines(Paths.get(a[0]))) {
            int eq = line.indexOf('=');
            if (eq > 0) {
                cfg.put(line.substring(0, eq).trim(), Long.parseUnsignedLong(line.substring(eq + 1).trim(), 16));
            }
        }
        List<Sec> secs = new ArrayList<>();
        for (String line : Files.readAllLines(Paths.get(a[2]))) {
            String[] p = line.trim().split("\\s+");
            if (p.length == 3) {
                secs.add(new Sec(p[0], Long.parseUnsignedLong(p[1], 16), Integer.parseUnsignedInt(p[2], 16)));
            }
        }
        List<long[]> imports = new ArrayList<>();
        for (String line : Files.readAllLines(Paths.get(a[3]))) {
            String[] p = line.trim().split("\\s+");
            if (p.length >= 2) {
                imports.add(new long[] {Long.parseUnsignedLong(p[0], 16), Long.parseUnsignedLong(p[1], 16)});
            }
        }
        List<Stub> stubs = new ArrayList<>();
        for (String line : Files.readAllLines(Paths.get(a[6]))) {
            String[] p = line.trim().split("\\s+");
            if (p.length >= 2) {
                int n = p[1].length() / 2;
                byte[] code = new byte[n];
                for (int i = 0; i < n; i++) {
                    code[i] = (byte) Integer.parseInt(p[1].substring(2 * i, 2 * i + 2), 16);
                }
                stubs.add(new Stub(Long.parseUnsignedLong(p[0], 16), code));
            }
        }
        List<Case> cases = new ArrayList<>();
        for (String line : Files.readAllLines(Paths.get(a[1]))) {
            String[] p = line.trim().split("\\s+");
            if (p.length == 9) {
                long[] v = new long[9];
                for (int i = 0; i < 9; i++) {
                    v[i] = Long.parseUnsignedLong(p[i], 16);
                }
                cases.add(new Case(v));
            }
        }
        byte[] image = Files.readAllBytes(Paths.get(a[4]));
        long imageBase = cfg.get("image_base");
        long stackBase = cfg.get("stack_base");
        long heapBase = cfg.get("heap_base");
        long sentinel = cfg.get("sentinel");
        int stackSize = cfg.get("stack_size").intValue();
        int heapSize = cfg.get("heap_size").intValue();
        long memSize = cfg.get("mem_size");

        // EmulatorHelper non inizializza affidabilmente RAM fuori dalle sezioni PE:
        // creiamo un blocco esplicito per stack/heap/sentinel, fuori dall'immagine.
        Memory memory = currentProgram.getMemory();
        long need = memSize - stackBase;
        MemoryBlock harnessBlock = memory.getBlock("HARNESS_MEM");
        if (harnessBlock != null && harnessBlock.getSize() < need) {
            int tx = currentProgram.startTransaction("harness-memory-resize");
            try {
                memory.removeBlock(harnessBlock, getMonitor());
            } finally {
                currentProgram.endTransaction(tx, true);
            }
            harnessBlock = null;
        }
        if (harnessBlock == null) {
            int tx = currentProgram.startTransaction("harness-memory");
            try {
                memory.createInitializedBlock("HARNESS_MEM", toAddr(stackBase), need, (byte) 0, getMonitor(), false);
            } finally {
                currentProgram.endTransaction(tx, true);
            }
        }

        try (BufferedWriter w = new BufferedWriter(new FileWriter(a[5]), 1 << 20)) {
            for (Sec s : secs) {
                long start = s.addr - imageBase;
                if (start < 0 || start + s.size > image.length) {
                    continue;
                }
                w.write("PRE|" + s.name + "|" + String.format("%016x", fnv(image, (int) start, s.size)) + "\n");
            }

            byte[] stack = new byte[stackSize];
            fillWords(stack, heapBase);
            byte[] heap = new byte[heapSize];
            fillWords(heap, heapBase);
            for (Case c : cases) {
                EmulatorHelper emu = new EmulatorHelper(currentProgram);
                try {
                    writeChunked(emu, imageBase, image);
                    writeChunked(emu, stackBase, stack);
                    writeChunked(emu, heapBase, heap);
                    for (Stub s : stubs) {
                        emu.writeMemory(toAddr(s.addr), s.code);
                    }
                    for (long[] imp : imports) {
                        emu.writeMemoryValue(toAddr(imp[0]), 4, imp[1]);
                    }
                    emu.writeMemoryValue(toAddr(c.esp), 4, sentinel);
                    emu.writeMemoryValue(toAddr(c.ebp + 4), 4, sentinel);
                    emu.writeRegister("EAX", c.eax);
                    emu.writeRegister("EBX", c.ebx);
                    emu.writeRegister("ECX", c.ecx);
                    emu.writeRegister("EDX", c.edx);
                    emu.writeRegister("ESI", c.esi);
                    emu.writeRegister("EDI", c.edi);
                    emu.writeRegister("EBP", c.ebp);
                    emu.writeRegister("ESP", c.esp);
                    emu.setBreakpoint(toAddr(sentinel));
                    boolean ok = emu.run(toAddr(c.entry), (ProcessorContext) null, getMonitor());
                    if (!ok) {
                        w.write("CASE|" + hex8(c.entry) + "|ERR|" + String.valueOf(emu.getLastError()) + "\n");
                        continue;
                    }
                    byte[] st = emu.readMemory(toAddr(stackBase), stackSize);
                    byte[] hp = emu.readMemory(toAddr(heapBase), heapSize);
                    StringBuilder hashes = new StringBuilder();
                    for (Sec s : secs) {
                        long start = s.addr - imageBase;
                        if (start < 0 || start + s.size > image.length) {
                            continue;
                        }
                        if (hashes.length() > 0) {
                            hashes.append(',');
                        }
                        byte[] section = emu.readMemory(toAddr(s.addr), s.size);
                        hashes.append(s.name).append(':').append(String.format("%016x", fnv(section, 0, section.length)));
                    }
                    w.write("CASE|" + hex8(c.entry) + "|OK|"
                        + hex8(reg(emu, "EAX")) + "|" + hex8(reg(emu, "EBX")) + "|"
                        + hex8(reg(emu, "ECX")) + "|" + hex8(reg(emu, "EDX")) + "|"
                        + hex8(reg(emu, "ESI")) + "|" + hex8(reg(emu, "EDI")) + "|"
                        + hex8(reg(emu, "EBP")) + "|" + hex8(reg(emu, "ESP")) + "|"
                        + hex(st) + "|" + hex(hp) + "|" + hashes + "\n");
                } catch (Throwable t) {
                    w.write("CASE|" + hex8(c.entry) + "|ERR|EXC:" + t + "\n");
                    t.printStackTrace();
                } finally {
                    emu.dispose();
                }
            }
        }
    }

    private void writeChunked(EmulatorHelper emu, long addr, byte[] bytes) {
        for (int off = 0; off < bytes.length; off += 0x1000) {
            int n = Math.min(0x1000, bytes.length - off);
            emu.writeMemory(toAddr(addr + off), Arrays.copyOfRange(bytes, off, off + n));
        }
    }

    private static long reg(EmulatorHelper emu, String name) {
        try {
            BigInteger v = emu.readRegister(name);
            return v.longValue() & 0xffffffffL;
        } catch (Throwable t) {
            return 0;
        }
    }

    private static String hex8(long v) {
        return String.format("%08x", v & 0xffffffffL);
    }

    private static void fillWords(byte[] buf, long value) {
        for (int i = 0; i + 4 <= buf.length; i += 4) {
            buf[i] = (byte) (value & 0xff);
            buf[i + 1] = (byte) ((value >>> 8) & 0xff);
            buf[i + 2] = (byte) ((value >>> 16) & 0xff);
            buf[i + 3] = (byte) ((value >>> 24) & 0xff);
        }
    }

    private static String hex(byte[] b) {
        StringBuilder s = new StringBuilder(b.length * 2);
        for (byte x : b) {
            s.append(String.format("%02x", x & 0xff));
        }
        return s.toString();
    }

    private static long fnv(byte[] b, int off, int len) {
        long h = 0xcbf29ce484222325L;
        for (int i = 0; i < len; i++) {
            h ^= (b[off + i] & 0xffL);
            h *= 0x100000001b3L;
        }
        return h;
    }
}
