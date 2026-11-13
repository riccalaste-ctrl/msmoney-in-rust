// Esporta l'inventario delle funzioni di un binario in JSON Lines.
//
// Uso (Ghidra headless):
//   -postScript ExportFunctions.java <out.jsonl> <modulo> [full|meta]
//
// Una riga per funzione, con l'indirizzo di ingresso come chiave stabile.
// "meta" salta la decompilazione e serve per una prima enumerazione veloce.
// Il file prodotto e' la base della matrice FUNZIONI_1_1.md: non va modificato
// a mano, si rigenera con tools/build_corpus.py.

import java.io.BufferedWriter;
import java.io.File;
import java.io.FileWriter;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Set;

import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.FunctionIterator;
import ghidra.program.model.symbol.ReferenceIterator;

public class ExportFunctions extends GhidraScript {

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) {
            println("uso: ExportFunctions.java <out.jsonl> <modulo> [full|meta]");
            return;
        }
        File out = new File(args[0]);
        String module = args[1];
        boolean decompile = args.length < 3 || !"meta".equalsIgnoreCase(args[2]);
        File parent = out.getParentFile();
        if (parent != null) {
            parent.mkdirs();
        }

        DecompInterface decompiler = null;
        if (decompile) {
            decompiler = new DecompInterface();
            decompiler.toggleCCode(true);
            decompiler.toggleSyntaxTree(false);
            if (!decompiler.openProgram(currentProgram)) {
                println("decompilatore non disponibile: " + decompiler.getLastMessage());
                decompiler = null;
            }
        }

        long total = 0;
        long withBody = 0;
        long thunks = 0;
        long externals = 0;
        long decompiled = 0;

        BufferedWriter writer = new BufferedWriter(new FileWriter(out));
        try {
            FunctionIterator functions = currentProgram.getFunctionManager().getFunctions(true);
            while (functions.hasNext() && !getMonitor().isCancelled()) {
                Function f = functions.next();
                total++;

                boolean thunk = f.isThunk();
                boolean external = f.isExternal();
                if (thunk) {
                    thunks++;
                }
                if (external) {
                    externals++;
                }

                long size = f.getBody() == null ? 0 : f.getBody().getNumAddresses();
                if (size > 0) {
                    withBody++;
                }

                Address entry = f.getEntryPoint();
                int xrefs = 0;
                ReferenceIterator refs = currentProgram.getReferenceManager().getReferencesTo(entry);
                while (refs.hasNext()) {
                    refs.next();
                    xrefs++;
                }

                List<String> callees = new ArrayList<>();
                try {
                    Set<Function> called = f.getCalledFunctions(getMonitor());
                    for (Function c : called) {
                        callees.add(c.getEntryPoint().toString());
                    }
                } catch (Exception ignored) {
                    // Un call graph incompleto non deve fermare l'esportazione.
                }
                Collections.sort(callees);

                String code = null;
                if (decompile && decompiler != null && !thunk && !external && size > 0) {
                    try {
                        DecompileResults result = decompiler.decompileFunction(f, 60, getMonitor());
                        if (result != null && result.decompileCompleted()
                                && result.getDecompiledFunction() != null) {
                            code = result.getDecompiledFunction().getC();
                            decompiled++;
                        }
                    } catch (Exception ignored) {
                        // La funzione resta nella matrice con decompiled=null.
                    }
                }

                StringBuilder line = new StringBuilder(512);
                line.append('{');
                line.append("\"module\":").append(quote(module)).append(',');
                line.append("\"address\":").append(quote(entry.toString())).append(',');
                line.append("\"name\":").append(quote(f.getName())).append(',');
                line.append("\"size\":").append(size).append(',');
                line.append("\"signature\":").append(quote(prototype(f))).append(',');
                line.append("\"params\":").append(f.getParameterCount()).append(',');
                line.append("\"thunk\":").append(thunk).append(',');
                line.append("\"external\":").append(external).append(',');
                line.append("\"xrefs\":").append(xrefs).append(',');
                line.append("\"callees\":[");
                for (int i = 0; i < callees.size(); i++) {
                    if (i > 0) {
                        line.append(',');
                    }
                    line.append(quote(callees.get(i)));
                }
                line.append("],");
                line.append("\"decompiled\":").append(code == null ? "null" : quote(code));
                line.append('}');

                writer.write(line.toString());
                writer.newLine();
            }
        } finally {
            writer.close();
            if (decompiler != null) {
                decompiler.dispose();
            }
        }

        println("funzioni=" + total + " corpo=" + withBody + " thunk=" + thunks
                + " esterne=" + externals + " decompilate=" + decompiled);
    }

    private String prototype(Function f) {
        try {
            return f.getPrototypeString(false, false);
        } catch (Exception e) {
            return f.getName();
        }
    }

    private static String quote(String value) {
        if (value == null) {
            return "null";
        }
        StringBuilder out = new StringBuilder(value.length() + 16);
        out.append('"');
        for (int i = 0; i < value.length(); i++) {
            char c = value.charAt(i);
            switch (c) {
                case '"':
                    out.append("\\\"");
                    break;
                case '\\':
                    out.append("\\\\");
                    break;
                case '\n':
                    out.append("\\n");
                    break;
                case '\r':
                    out.append("\\r");
                    break;
                case '\t':
                    out.append("\\t");
                    break;
                default:
                    if (c < 0x20) {
                        out.append(String.format("\\u%04x", (int) c));
                    } else {
                        out.append(c);
                    }
            }
        }
        return out.append('"').toString();
    }
}
