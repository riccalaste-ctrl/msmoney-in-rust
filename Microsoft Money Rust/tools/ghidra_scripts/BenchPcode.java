// Benchmark usa-e-getta: misura la velocita' di enumerazione del Raw P-Code.
import ghidra.app.script.GhidraScript;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.FunctionIterator;
import ghidra.program.model.listing.Instruction;
import ghidra.program.model.listing.InstructionIterator;
import ghidra.program.model.pcode.PcodeOp;

public class BenchPcode extends GhidraScript {

    @Override
    public void run() throws Exception {
        long t0 = System.nanoTime();
        long funcs = 0;
        long instrs = 0;
        long ops = 0;
        FunctionIterator fit = currentProgram.getFunctionManager().getFunctions(true);
        while (fit.hasNext()) {
            Function f = fit.next();
            funcs++;
            InstructionIterator it = currentProgram.getListing().getInstructions(f.getBody(), true);
            while (it.hasNext()) {
                Instruction ins = it.next();
                instrs++;
                PcodeOp[] pcode = ins.getPcode();
                ops += pcode.length;
            }
        }
        long ms = (System.nanoTime() - t0) / 1_000_000L;
        println("BENCH funcs=" + funcs
                + " instrs=" + instrs
                + " ops=" + ops
                + " ms=" + ms
                + " funcs_per_s=" + String.format("%.1f", funcs * 1000.0 / Math.max(1, ms)));
    }
}
