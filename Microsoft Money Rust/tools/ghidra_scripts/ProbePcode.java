// Sonda diagnostica: verifica i sequence number Raw e High e la presenza di Gson.
import java.util.Iterator;

import com.google.gson.JsonObject;

import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.Instruction;
import ghidra.program.model.listing.InstructionIterator;
import ghidra.program.model.pcode.HighFunction;
import ghidra.program.model.pcode.PcodeOp;
import ghidra.program.model.pcode.PcodeOpAST;
import ghidra.program.model.pcode.VarnodeAST;

public class ProbePcode extends GhidraScript {

    @Override
    public void run() throws Exception {
        JsonObject probe = new JsonObject();
        probe.addProperty("gson", true);
        println("GSON_OK " + probe.toString());

        Function f = null;
        java.util.Iterator<Function> fit = currentProgram.getFunctionManager().getFunctions(true);
        while (fit.hasNext()) {
            Function candidate = fit.next();
            long sz = candidate.getBody().getNumAddresses();
            if (sz >= 100 && sz <= 600) {
                f = candidate;
                break;
            }
        }
        if (f == null) {
            f = currentProgram.getFunctionManager().getFunctions(true).next();
        }
        println("FUNC " + f.getName() + " " + f.getEntryPoint() + " size=" + f.getBody().getNumAddresses());

        InstructionIterator it = currentProgram.getListing().getInstructions(f.getBody(), true);
        int n = 0;
        while (it.hasNext() && n < 4) {
            Instruction ins = it.next();
            n++;
            PcodeOp[] ops = ins.getPcode();
            println("INSTR " + ins.getAddress() + " ops=" + ops.length);
            for (PcodeOp op : ops) {
                println("  RAW " + op.getMnemonic()
                        + " addr=" + op.getSeqnum().getTarget()
                        + " time=" + op.getSeqnum().getTime());
            }
        }

        DecompInterface d = new DecompInterface();
        d.toggleCCode(false);
        d.toggleSyntaxTree(true);
        if (!d.openProgram(currentProgram)) {
            println("DECOMP_OPEN_FAIL " + d.getLastMessage());
            return;
        }
        DecompileResults r = d.decompileFunction(f, 60, getMonitor());
        println("DECOMP completed=" + r.decompileCompleted()
                + " timedout=" + r.isTimedOut()
                + " err=" + r.getErrorMessage());
        HighFunction hf = r.getHighFunction();
        if (hf != null) {
            Iterator<PcodeOpAST> ho = hf.getPcodeOps();
            int c = 0;
            while (ho.hasNext() && c < 12) {
                PcodeOpAST op = ho.next();
                c++;
                int vnid = -1;
                if (op.getOutput() instanceof VarnodeAST) {
                    vnid = ((VarnodeAST) op.getOutput()).getUniqueId();
                }
                println("  HIGH " + op.getMnemonic()
                        + " addr=" + op.getSeqnum().getTarget()
                        + " time=" + op.getSeqnum().getTime()
                        + " vnid=" + vnid);
            }
        }
        d.dispose();
    }
}
