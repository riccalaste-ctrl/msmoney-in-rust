// Diagnostica mirata per msvcrt: perche' 78006400 e 780064e1 non producono C.
//
// Uso:
//   -postScript DiagnoseMsvcrt.java <out.txt>
//
// Il programma viene modificato solo nel progetto Ghidra temporaneo (merge dei
// corpi); il JSONL del corpus non viene toccato.

import java.io.File;
import java.io.FileWriter;
import java.io.PrintWriter;
import java.io.Writer;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Set;

import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.decompiler.DecompiledFunction;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.address.AddressSet;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.FunctionManager;

public class DiagnoseMsvcrt extends GhidraScript {

    private DecompInterface decompiler;
    private PrintWriter report;
    private File outputDir;

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        File out = new File(args.length > 0 ? args[0] : "msvcrt_diagnose.txt");
        outputDir = out.getParentFile() == null ? new File(".") : out.getParentFile();
        outputDir.mkdirs();
        report = new PrintWriter(new FileWriter(out));
        try {
            report.println("program=" + currentProgram.getName());
            decompiler = new DecompInterface();
            decompiler.toggleCCode(true);
            decompiler.toggleSyntaxTree(true);
            if (!decompiler.openProgram(currentProgram)) {
                report.println("openProgram failed: " + decompiler.getLastMessage());
                return;
            }

            FunctionManager fm = currentProgram.getFunctionManager();
            Address aParent = toAddr("780017f5");
            Address aBlock = toAddr("78006400");
            Address aCase = toAddr("780064e1");

            printFunction("getFunctionAt parent", aParent, fm.getFunctionAt(aParent));
            printFunction("getFunctionContaining parent", aParent, fm.getFunctionContaining(aParent));
            printFunction("getFunctionAt block", aBlock, fm.getFunctionAt(aBlock));
            printFunction("getFunctionContaining block", aBlock, fm.getFunctionContaining(aBlock));
            printFunction("getFunctionAt case", aCase, fm.getFunctionAt(aCase));
            printFunction("getFunctionContaining case", aCase, fm.getFunctionContaining(aCase));

            Function parent = fm.getFunctionAt(aParent);
            Function block = fm.getFunctionAt(aBlock);
            Function caseFn = fm.getFunctionAt(aCase);

            tryDecompile("parent_before", parent);
            tryDecompile("block_before", block);
            tryDecompile("case_before", caseFn);

            mergeAndDecompile(parent, block, caseFn);
            report.println("done");
        } finally {
            report.close();
            if (decompiler != null) {
                decompiler.dispose();
            }
        }
    }

    private void printFunction(String label, Address address, Function f) {
        report.println("=== " + label + " @ " + address + " ===");
        if (f == null) {
            report.println("null");
            return;
        }
        report.println("name=" + f.getName());
        report.println("entry=" + f.getEntryPoint());
        report.println("body=" + f.getBody());
        report.println("bodyRanges=" + f.getBody().getNumAddressRanges()
                + " bodyAddresses=" + f.getBody().getNumAddresses());
        report.println("thunk=" + f.isThunk() + " external=" + f.isExternal()
                + " params=" + f.getParameterCount());
        report.println("prototype=" + f.getPrototypeString(false, false));
        try {
            report.println("called=" + entryNames(f.getCalledFunctions(getMonitor())));
        } catch (Exception e) {
            report.println("called error=" + e);
        }
        try {
            report.println("calling=" + entryNames(f.getCallingFunctions(getMonitor())));
        } catch (Exception e) {
            report.println("calling error=" + e);
        }
    }

    private void tryDecompile(String label, Function f) {
        if (f == null) {
            report.println("--- " + label + ": funzione nulla ---");
            return;
        }
        String[] styles = {"decompile", "normalize", "paramid"};
        for (String style : styles) {
            report.println("--- " + label + " style=" + style + " ---");
            try {
                boolean styleSet = decompiler.setSimplificationStyle(style);
                report.println("styleSet=" + styleSet);
                DecompileResults result = decompiler.decompileFunction(f, 180, getMonitor());
                if (result == null) {
                    report.println("result=null lastMessage=" + decompiler.getLastMessage());
                    continue;
                }
                report.println("completed=" + result.decompileCompleted()
                        + " timedOut=" + result.isTimedOut()
                        + " cancelled=" + result.isCancelled()
                        + " failedToStart=" + result.failedToStart()
                        + " valid=" + result.isValid());
                report.println("error=" + result.getErrorMessage());
                DecompiledFunction df = result.getDecompiledFunction();
                if (df == null) {
                    report.println("decompiledFunction=null");
                    continue;
                }
                String c = df.getC();
                report.println("C=" + (c == null ? 0 : c.length()));
                if (c != null && !c.isEmpty()) {
                    File cf = new File(outputDir,
                            "diag_" + safe(label) + "_" + style + ".c");
                    try (Writer writer = new FileWriter(cf)) {
                        writer.write(c);
                    }
                    report.println("Cfile=" + cf.getAbsolutePath());
                    report.println("Chead=" + c.substring(0, Math.min(700, c.length()))
                            .replace("\r", "").replace("\n", " | "));
                }
            } catch (Exception e) {
                report.println("exception=" + e);
                e.printStackTrace(report);
            }
        }
    }

    private void mergeAndDecompile(Function parent, Function block, Function caseFn) {
        report.println("=== merge experiment ===");
        if (parent == null || block == null || caseFn == null) {
            report.println("merge skipped: parent/block/case null");
            return;
        }
        AddressSet merged = new AddressSet(parent.getBody());
        merged.add(block.getBody());
        merged.add(caseFn.getBody());
        report.println("merged ranges=" + merged.getNumAddressRanges()
                + " addresses=" + merged.getNumAddresses());

        int tx = currentProgram.startTransaction("DiagnoseMsvcrt merge blocks");
        boolean commit = false;
        try {
            FunctionManager fm = currentProgram.getFunctionManager();
            boolean removedBlock = fm.removeFunction(block.getEntryPoint());
            boolean removedCase = fm.removeFunction(caseFn.getEntryPoint());
            report.println("removed block=" + removedBlock + " case=" + removedCase);
            parent.setBody(merged);
            commit = true;
        } catch (Exception e) {
            report.println("merge exception=" + e);
            e.printStackTrace(report);
        } finally {
            currentProgram.endTransaction(tx, commit);
        }
        if (!commit) {
            report.println("merge aborted");
            return;
        }

        Function mergedParent = currentProgram.getFunctionManager().getFunctionAt(toAddr("780017f5"));
        Function containingBlock = currentProgram.getFunctionManager()
                .getFunctionContaining(toAddr("78006400"));
        Function containingCase = currentProgram.getFunctionManager()
                .getFunctionContaining(toAddr("780064e1"));
        printFunction("parent after merge", toAddr("780017f5"), mergedParent);
        printFunction("containing block after merge", toAddr("78006400"), containingBlock);
        printFunction("containing case after merge", toAddr("780064e1"), containingCase);
        tryDecompile("parent_after_merge", mergedParent);
    }

    private static List<String> entryNames(Set<Function> functions) {
        List<String> result = new ArrayList<>();
        if (functions != null) {
            for (Function f : functions) {
                result.add(f.getEntryPoint().toString());
            }
        }
        Collections.sort(result);
        return result;
    }

    private static String safe(String value) {
        return value.replaceAll("[^A-Za-z0-9_.-]", "_");
    }
}
