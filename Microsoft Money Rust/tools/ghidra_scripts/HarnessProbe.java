import ghidra.app.emulator.EmulatorHelper;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.lang.ProcessorContext;

import java.util.Arrays;

public class HarnessProbe extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] a = getScriptArgs();
        long entry = Long.parseUnsignedLong(a[0], 16);
        long stackBase = Long.parseUnsignedLong(a[1], 16);
        long stackTop = Long.parseUnsignedLong(a[2], 16);
        long heapBase = Long.parseUnsignedLong(a[3], 16);
        long sentinel = Long.parseUnsignedLong(a[4], 16);
        int stackSize = (int) (stackTop - stackBase);
        int heapSize = 0x1000;

        EmulatorHelper emu = new EmulatorHelper(currentProgram);
        try {
            byte[] stack = new byte[stackSize + 4];
            Arrays.fill(stack, (byte) 0x5a);
            emu.writeMemory(toAddr(stackBase), stack);
            byte[] heap = new byte[heapSize];
            Arrays.fill(heap, (byte) 0x3c);
            emu.writeMemory(toAddr(heapBase), heap);
            emu.writeMemoryValue(toAddr(stackTop), 4, sentinel);
            emu.writeRegister("ESP", stackTop);
            emu.writeRegister("EBP", stackTop - 0x100);
            emu.writeRegister("ECX", heapBase);
            emu.writeRegister("EAX", 0x11111111L);
            emu.writeRegister("EBX", 0x22222222L);
            emu.writeRegister("EDX", 0x33333333L);
            emu.writeRegister("ESI", 0x44444444L);
            emu.writeRegister("EDI", 0x55555555L);
            emu.setBreakpoint(toAddr(sentinel));
            boolean ok = emu.run(toAddr(entry), (ProcessorContext) null, getMonitor());
            println("PROBE ok=" + ok + " err=" + emu.getLastError() + " eip=" + emu.getExecutionAddress());
            for (String r : new String[] {"EAX", "EBX", "ECX", "EDX", "ESI", "EDI", "EBP", "ESP"}) {
                try {
                    println("REG " + r + "=" + emu.readRegister(r).toString(16));
                } catch (Throwable t) {
                    println("REGERR " + r + " " + t);
                }
            }
            byte[] after = emu.readMemory(toAddr(stackBase), stackSize + 4);
            println("STACK " + toHex(after));
            byte[] hafter = emu.readMemory(toAddr(heapBase), heapSize);
            println("HEAP " + toHex(hafter));
        } catch (Throwable t) {
            println("PROBE_EXC " + t);
            t.printStackTrace();
        } finally {
            emu.dispose();
        }
    }

    private static String toHex(byte[] b) {
        StringBuilder s = new StringBuilder(b.length * 2);
        for (byte x : b) {
            s.append(String.format("%02x", x & 0xff));
        }
        return s.toString();
    }
}
