// Ritenta la decompilazione di funzioni specifiche con un timeout piu' alto.
//
// Uso (Ghidra headless):
//   -postScript RetryFunctions.java <out.jsonl> <modulo> <timeoutSecondi> <addr1,addr2,...>
//
// Produce una riga JSONL nello stesso formato di ExportFunctions.java, solo per
// gli indirizzi richiesti. Se una funzione non viene decompilata, la riga ha
// decompiled=null e il merge non la sostituisce.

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
import ghidra.program.model.symbol.ReferenceIterator;

public class RetryFunctions extends GhidraScript {

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 4) {
            println("uso: RetryFunctions.java <out.jsonl> <modulo> <timeout> <addr1,addr2,...>");
            return;
        }
        File out = new File(args[0]);
        String module = args[1];
        int timeout = Integer.parseInt(args[2]);
        String[] addresses = args[3].split(",");
        File parent = out.getParentFile();
        if (parent != null) {
            parent.mkdirs();
        }

        DecompInterface decompiler = new DecompInterface();
        decompiler.toggleCCode(true);
        decompiler.toggleSyntaxTree(false);
        if (!decompiler.openProgram(currentProgram)) {
            println("decompilatore non disponibile: " + decompiler.getLastMessage());
            return;
        }

        int found = 0;
        int decompiled = 0;
        BufferedWriter writer = new BufferedWriter(new FileWriter(out));
        try {
            for (String raw : addresses) {
                String text = raw.trim();
                if (text.isEmpty()) {
                    continue;
                }
                Address entry;
                try {
                    entry = toAddr(text);
                } catch (Exception e) {
                    println("indirizzo non valido: " + text);
                    continue;
                }
                Function f = currentProgram.getFunctionManager().getFunctionAt(entry);
                if (f == null) {
                    println("funzione non trovata: " + text);
                    continue;
                }
                found++;

                boolean thunk = f.isThunk();
                boolean external = f.isExternal();
                long size = f.getBody() == null ? 0 : f.getBody().getNumAddresses();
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
                    // Un call graph incompleto non deve fermare il retry.
                }
                Collections.sort(callees);

                String code = null;
                try {
                    DecompileResults result = decompiler.decompileFunction(f, timeout, getMonitor());
                    if (result != null && result.decompileCompleted()
                            && result.getDecompiledFunction() != null) {
                        code = result.getDecompiledFunction().getC();
                        decompiled++;
                        println("decompilata: " + text);
                    } else {
                        println("decompilazione incompleta: " + text);
                    }
                } catch (Exception e) {
                    println("errore decompilazione: " + text + " " + e.getMessage());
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
            decompiler.dispose();
        }
        println("richieste=" + addresses.length + " trovate=" + found + " decompilate=" + decompiled);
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
