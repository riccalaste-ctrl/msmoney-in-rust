// Esporta il Raw P-Code di un programma in JSONL, una funzione per riga.
//
// Uso (Ghidra headless):
//   -postScript ExportPcodeRaw.java <out.jsonl>
//
// La prima riga e' un record "program" con spazi di indirizzamento e lingua;
// le righe successive sono record "function" con CFG Raw, operazioni, Varnode,
// firma Ghidra e chiamate. Non usa il decompiler: e' il percorso massivo.
//
// Il file e' pensato per il generatore P-Code -> Rust, non per la validazione
// High: niente provenienza, niente SSA, niente C decompilato.

import java.io.BufferedWriter;
import java.io.File;
import java.io.FileWriter;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.Iterator;
import java.util.List;
import java.util.Map;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;

import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.address.AddressSpace;
import ghidra.program.model.block.BasicBlockModel;
import ghidra.program.model.block.CodeBlock;
import ghidra.program.model.block.CodeBlockIterator;
import ghidra.program.model.block.CodeBlockReference;
import ghidra.program.model.block.CodeBlockReferenceIterator;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.FunctionIterator;
import ghidra.program.model.listing.Instruction;
import ghidra.program.model.listing.InstructionIterator;
import ghidra.program.model.listing.Parameter;
import ghidra.program.model.pcode.PcodeOp;
import ghidra.program.model.pcode.Varnode;

public class ExportPcodeRaw extends GhidraScript {

    private Gson gson;
    private BasicBlockModel blockModel;
    private Map<String, Integer> blockByStart;
    private Map<Integer, AddressSpace> allSpaces;

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 1) {
            println("uso: ExportPcodeRaw.java <out.jsonl>");
            return;
        }
        File out = new File(args[0]);
        File parent = out.getParentFile();
        if (parent != null) {
            parent.mkdirs();
        }
        gson = new GsonBuilder().disableHtmlEscaping().create();
        blockModel = new BasicBlockModel(currentProgram);
        collectSpaces();

        long functions = 0;
        long ops = 0;
        long unsupported = 0;

        try (BufferedWriter writer = new BufferedWriter(new FileWriter(out), 1 << 20)) {
            writer.write(gson.toJson(programRecord()));
            writer.newLine();

            FunctionIterator fit = currentProgram.getFunctionManager().getFunctions(true);
            while (fit.hasNext() && !getMonitor().isCancelled()) {
                Function f = fit.next();
                if (f.isExternal() || f.isThunk()) {
                    continue;
                }
                JsonObject rec = functionRecord(f);
                if (rec == null) {
                    continue;
                }
                writer.write(gson.toJson(rec));
                writer.newLine();
                functions++;
                ops += rec.getAsJsonObject("stats").get("ops").getAsLong();
                unsupported += rec.getAsJsonObject("stats").get("unsupported").getAsLong();
            }
        }

        println("EXPORT functions=" + functions + " ops=" + ops + " unsupported=" + unsupported);
    }

    private JsonObject programRecord() {
        JsonObject o = new JsonObject();
        o.addProperty("type", "program");
        o.addProperty("name", currentProgram.getName());
        o.addProperty("executable_path", currentProgram.getExecutablePath());
        o.addProperty("language_id", currentProgram.getLanguageID().getIdAsString());
        o.addProperty("compiler", currentProgram.getCompilerSpec().getCompilerSpecID().getIdAsString());
        o.addProperty("image_base", currentProgram.getImageBase().toString());
        o.addProperty("big_endian", currentProgram.getLanguage().isBigEndian());
        o.addProperty("pointer_size", currentProgram.getDefaultPointerSize());
        o.addProperty("ghidra_version", ghidra.framework.Application.getApplicationVersion());
        o.add("spaces", spacesRecord());
        return o;
    }

    private void collectSpaces() throws Exception {
        allSpaces = new java.util.TreeMap<>();
        for (AddressSpace space : currentProgram.getAddressFactory().getAddressSpaces()) {
            allSpaces.put(space.getSpaceID(), space);
        }
        for (AddressSpace space : currentProgram.getLanguage().getAddressFactory().getAddressSpaces()) {
            allSpaces.put(space.getSpaceID(), space);
        }
        FunctionIterator fit = currentProgram.getFunctionManager().getFunctions(true);
        while (fit.hasNext()) {
            Function f = fit.next();
            if (f.isExternal() || f.isThunk() || f.getBody() == null) {
                continue;
            }
            InstructionIterator iit = currentProgram.getListing().getInstructions(f.getBody(), true);
            while (iit.hasNext()) {
                PcodeOp[] pcode = iit.next().getPcode();
                if (pcode == null) {
                    continue;
                }
                for (PcodeOp op : pcode) {
                    Varnode out = op.getOutput();
                    if (out != null) {
                        addSpace(out);
                    }
                    for (Varnode vn : op.getInputs()) {
                        addSpace(vn);
                    }
                }
            }
        }
    }

    private void addSpace(Varnode vn) {
        AddressSpace space = vn.getAddress().getAddressSpace();
        allSpaces.put(space.getSpaceID(), space);
    }

    private JsonArray spacesRecord() {
        JsonArray a = new JsonArray();
        for (AddressSpace space : allSpaces.values()) {
            JsonObject s = new JsonObject();
            s.addProperty("id", space.getSpaceID());
            s.addProperty("name", space.getName());
            s.addProperty("type", space.getType());
            s.addProperty("size", space.getSize());
            s.addProperty("addressable_unit_size", space.getAddressableUnitSize());
            a.add(s);
        }
        return a;
    }

    private JsonObject functionRecord(Function f) throws Exception {
        if (f.getBody() == null || f.getBody().getNumAddresses() == 0) {
            return null;
        }
        JsonObject o = new JsonObject();
        o.addProperty("type", "function");
        o.addProperty("entry", f.getEntryPoint().toString());
        o.addProperty("name", f.getName());
        o.addProperty("size", f.getBody().getNumAddresses());
        o.addProperty("signature", safePrototype(f));
        o.addProperty("calling_convention", safeCallingConvention(f));
        o.addProperty("signature_source", f.getSignatureSource() == null ? "" : f.getSignatureSource().toString());
        o.add("return", returnRecord(f));
        o.add("params", paramsRecord(f));
        o.add("spaces", spacesRecord());

        JsonArray blocks = new JsonArray();
        JsonArray calls = new JsonArray();
        long opCount = 0;
        long unsupported = 0;

        blockByStart = new HashMap<>();
        List<CodeBlock> blockList = new ArrayList<>();
        CodeBlockIterator bit = blockModel.getCodeBlocksContaining(f.getBody(), getMonitor());
        while (bit.hasNext()) {
            CodeBlock b = bit.next();
            blockList.add(b);
            blockByStart.put(b.getMinAddress().toString(), blockList.size() - 1);
        }

        for (int bi = 0; bi < blockList.size(); bi++) {
            CodeBlock b = blockList.get(bi);
            JsonObject bo = new JsonObject();
            bo.addProperty("id", bi);
            bo.addProperty("start", b.getMinAddress().toString());
            bo.addProperty("end", b.getMaxAddress().toString());
            bo.add("successors", successorsRecord(b));

            JsonArray ops = new JsonArray();
            InstructionIterator iit = currentProgram.getListing().getInstructions(b, true);
            while (iit.hasNext()) {
                Instruction ins = iit.next();
                PcodeOp[] pcode = ins.getPcode();
                if (pcode == null) {
                    continue;
                }
                for (PcodeOp op : pcode) {
                    JsonObject oo = opRecord(op, opCount++);
                    ops.add(oo);
                    String mnemonic = op.getMnemonic();
                    if (isUnsupported(mnemonic)) {
                        unsupported++;
                    }
                    if ("CALL".equals(mnemonic) || "CALLIND".equals(mnemonic)) {
                        calls.add(callRecord(op, oo.get("id").getAsLong()));
                    }
                }
            }
            bo.add("ops", ops);
            blocks.add(bo);
        }

        JsonObject stats = new JsonObject();
        stats.addProperty("blocks", blockList.size());
        stats.addProperty("ops", opCount);
        stats.addProperty("unsupported", unsupported);
        stats.addProperty("calls", calls.size());
        o.add("stats", stats);
        o.add("blocks", blocks);
        o.add("calls", calls);
        return o;
    }

    private JsonArray successorsRecord(CodeBlock block) throws Exception {
        JsonArray a = new JsonArray();
        CodeBlockReferenceIterator it = blockModel.getDestinations(block, getMonitor());
        while (it.hasNext()) {
            CodeBlockReference ref = it.next();
            if (ref.getFlowType() != null && ref.getFlowType().isCall()) {
                continue;
            }
            JsonObject s = new JsonObject();
            String dest = ref.getDestinationAddress() == null ? "" : ref.getDestinationAddress().toString();
            Integer id = dest.isEmpty() ? null : blockByStart.get(dest);
            if (id == null) {
                s.add("block", JsonNull.INSTANCE);
            } else {
                s.addProperty("block", id);
            }
            s.addProperty("address", dest);
            s.addProperty("flow", ref.getFlowType() == null ? "" : ref.getFlowType().toString());
            a.add(s);
        }
        return a;
    }

    private JsonObject opRecord(PcodeOp op, long id) {
        JsonObject o = new JsonObject();
        o.addProperty("id", id);
        o.addProperty("opcode", op.getMnemonic());
        if (op.getSeqnum() != null) {
            o.addProperty("seq", op.getSeqnum().getTarget().toString());
            o.addProperty("time", op.getSeqnum().getTime());
        } else {
            o.addProperty("seq", "");
            o.addProperty("time", 0);
        }
        Varnode out = op.getOutput();
        o.add("out", out == null ? JsonNull.INSTANCE : varnodeRecord(out));
        JsonArray ins = new JsonArray();
        for (Varnode vn : op.getInputs()) {
            ins.add(varnodeRecord(vn));
        }
        o.add("in", ins);
        return o;
    }

    private JsonObject varnodeRecord(Varnode vn) {
        JsonObject v = new JsonObject();
        AddressSpace space = vn.getAddress().getAddressSpace();
        v.addProperty("space", space.getSpaceID());
        v.addProperty("space_name", space.getName());
        v.addProperty("offset", Long.toUnsignedString(vn.getOffset(), 16));
        v.addProperty("size", vn.getSize());
        return v;
    }

    private JsonObject callRecord(PcodeOp op, long opId) {
        JsonObject c = new JsonObject();
        c.addProperty("op", opId);
        c.addProperty("opcode", op.getMnemonic());
        Varnode target = op.getNumInputs() > 0 ? op.getInput(0) : null;
        c.add("target", target == null ? JsonNull.INSTANCE : varnodeRecord(target));
        String kind = "indirect";
        String name = "";
        String address = "";
        if (target != null && target.isAddress()) {
            Address addr = target.getAddress();
            address = addr.toString();
            Function callee = currentProgram.getFunctionManager().getFunctionAt(addr);
            if (callee != null) {
                name = callee.getName();
                if (callee.isExternal()) {
                    kind = "external";
                } else if (callee.isThunk()) {
                    kind = "thunk";
                } else {
                    kind = "internal";
                }
            } else {
                kind = "address";
            }
        } else if (target != null && target.isConstant()) {
            kind = "constant";
        }
        c.addProperty("kind", kind);
        c.addProperty("address", address);
        c.addProperty("name", name);
        return c;
    }

    private JsonObject returnRecord(Function f) {
        JsonObject r = new JsonObject();
        try {
            r.addProperty("type", f.getReturnType() == null ? "" : f.getReturnType().getName());
        } catch (Exception e) {
            r.addProperty("type", "");
        }
        Parameter ret = f.getReturn();
        try {
            r.addProperty("storage", ret == null ? "" : ret.getVariableStorage().getSerializationString());
            r.addProperty("source", ret == null || ret.getSource() == null ? "" : ret.getSource().toString());
        } catch (Exception e) {
            r.addProperty("storage", "");
            r.addProperty("source", "");
        }
        return r;
    }

    private JsonArray paramsRecord(Function f) {
        JsonArray a = new JsonArray();
        for (Parameter p : f.getParameters()) {
            JsonObject o = new JsonObject();
            o.addProperty("ordinal", p.getOrdinal());
            o.addProperty("name", p.getName());
            try {
                o.addProperty("type", p.getDataType() == null ? "" : p.getDataType().getName());
            } catch (Exception e) {
                o.addProperty("type", "");
            }
            try {
                o.addProperty("storage", p.getVariableStorage().getSerializationString());
            } catch (Exception e) {
                o.addProperty("storage", "");
            }
            o.addProperty("source", p.getSource() == null ? "" : p.getSource().toString());
            o.addProperty("length", p.getLength());
            a.add(o);
        }
        return a;
    }

    private String safePrototype(Function f) {
        try {
            return f.getPrototypeString(false, false);
        } catch (Exception e) {
            return f.getName();
        }
    }

    private String safeCallingConvention(Function f) {
        try {
            return f.getCallingConventionName();
        } catch (Exception e) {
            return "";
        }
    }

    private static boolean isUnsupported(String mnemonic) {
        // Elenco volutamente esplicito: il generatore decide cosa tradurre.
        // Qui si contano solo gli opcode che il prototipo non copre.
        switch (mnemonic) {
            case "COPY":
            case "LOAD":
            case "STORE":
            case "BRANCH":
            case "CBRANCH":
            case "BRANCHIND":
            case "CALL":
            case "CALLIND":
            case "RETURN":
            case "INT_EQUAL":
            case "INT_NOTEQUAL":
            case "INT_LESS":
            case "INT_LESSEQUAL":
            case "INT_SLESS":
            case "INT_SLESSEQUAL":
            case "INT_ZEXT":
            case "INT_SEXT":
            case "INT_ADD":
            case "INT_SUB":
            case "INT_CARRY":
            case "INT_SCARRY":
            case "INT_SBORROW":
            case "INT_2COMP":
            case "INT_NEGATE":
            case "INT_XOR":
            case "INT_AND":
            case "INT_OR":
            case "INT_LEFT":
            case "INT_RIGHT":
            case "INT_SRIGHT":
            case "INT_MULT":
            case "INT_DIV":
            case "INT_SDIV":
            case "INT_REM":
            case "INT_SREM":
            case "BOOL_NEGATE":
            case "BOOL_XOR":
            case "BOOL_AND":
            case "BOOL_OR":
            case "FLOAT_EQUAL":
            case "FLOAT_NOTEQUAL":
            case "FLOAT_LESS":
            case "FLOAT_LESSEQUAL":
            case "FLOAT_ADD":
            case "FLOAT_SUB":
            case "FLOAT_MULT":
            case "FLOAT_DIV":
            case "FLOAT_NEG":
            case "FLOAT_ABS":
            case "FLOAT_SQRT":
            case "FLOAT_CEIL":
            case "FLOAT_FLOOR":
            case "FLOAT_ROUND":
            case "FLOAT_NAN":
            case "FLOAT_INT2FLOAT":
            case "FLOAT_FLOAT2FLOAT":
            case "FLOAT_TRUNC":
            case "PIECE":
            case "SUBPIECE":
            case "POPCOUNT":
                return false;
            default:
                return true;
        }
    }
}
