import ghidra.app.script.GhidraScript;
import ghidra.pcode.floatformat.FloatFormat;
import ghidra.pcode.floatformat.FloatFormatFactory;

import java.io.FileWriter;
import java.io.PrintWriter;

public class FloatOracle extends GhidraScript {
    private static FloatFormat f32;
    private static FloatFormat f64;
    private static PrintWriter out;

    private static String hex(long value, int width) {
        return String.format("%0" + width + "x", value);
    }

    private static void p2(String name, long a, long b, long r, int width) {
        out.printf("%s|%s|%s|%s%n", name, hex(a, width), hex(b, width), hex(r, width));
    }

    private static void p1(String name, long a, long r, int width) {
        out.printf("%s|%s||%s%n", name, hex(a, width), hex(r, width));
    }

    @Override
    public void run() throws Exception {
        f32 = FloatFormatFactory.getFloatFormat(4);
        f64 = FloatFormatFactory.getFloatFormat(8);
        String[] args = getScriptArgs();
        if (args.length < 1) {
            println("FloatOracle: manca il file di output");
            return;
        }
        out = new PrintWriter(new FileWriter(args[0]));
        try {
            out.println("GHIDRA_FLOAT_ORACLE");
            f32Cases();
            f64Cases();
        } finally {
            out.close();
        }
    }

    private static void f32Cases() {
        long P = 0x3f800000L;      // 1.0
        long N = 0xbf800000L;      // -1.0
        long Z = 0x00000000L;      // +0.0
        long INF = 0x7f800000L;
        long QNAN = 0x7fc00000L;
        long SUBN = 0x00000001L;
        long MAXF = 0x7f7fffffL;
        long HALF = 0x3f000000L;
        long NHALF = 0xbf000000L;
        p2("f32_add", P, P, f32.opAdd(P, P), 8);
        p2("f32_div_1_0", P, Z, f32.opDiv(P, Z), 8);
        p2("f32_div_0_0", Z, Z, f32.opDiv(Z, Z), 8);
        p2("f32_mul_inf_0", INF, Z, f32.opMult(INF, Z), 8);
        p1("f32_sqrt_neg", N, f32.opSqrt(N), 8);
        p2("f32_sub_inf_inf", INF, INF, f32.opSub(INF, INF), 8);
        p1("f32_nan_nan", QNAN, f32.opNan(QNAN), 8);
        p1("f32_nan_one", P, f32.opNan(P), 8);
        p2("f32_eq_nan", QNAN, QNAN, f32.opEqual(QNAN, QNAN), 8);
        p2("f32_ne_nan", QNAN, QNAN, f32.opNotEqual(QNAN, QNAN), 8);
        p2("f32_lt_nan", QNAN, P, f32.opLess(QNAN, P), 8);
        p2("f32_le_nan", QNAN, P, f32.opLessEqual(QNAN, P), 8);
        p1("f32_neg_zero", Z, f32.opNeg(Z), 8);
        p1("f32_abs_neg", N, f32.opAbs(N), 8);
        p1("f32_round_half", HALF, f32.opRound(HALF), 8);
        p1("f32_round_nhalf", NHALF, f32.opRound(NHALF), 8);
        p1("f32_round_neg1_5", 0xbfc00000L, f32.opRound(0xbfc00000L), 8);
        p1("f32_round_neg2_5", 0xc0200000L, f32.opRound(0xc0200000L), 8);
        p1("f32_round_pos1_5", 0x3fc00000L, f32.opRound(0x3fc00000L), 8);
        p1("f32_round_pos2_5", 0x40200000L, f32.opRound(0x40200000L), 8);
        p1("f32_round_neg_zero", 0x80000000L, f32.opRound(0x80000000L), 8);
        p1("f32_round_nan", QNAN, f32.opRound(QNAN), 8);
        p1("f32_round_inf", INF, f32.opRound(INF), 8);
        p1("f32_ceil_half", HALF, f32.opCeil(HALF), 8);
        p1("f32_floor_half", HALF, f32.opFloor(HALF), 8);
        p1("f32_int2f_neg1", 0xffffffffL, f32.opInt2Float(0xffffffffL, 4), 8);
        p1("f32_int2f_min", 0x80000000L, f32.opInt2Float(0x80000000L, 4), 8);
        p1("f32_to_f64", P, f32.opFloat2Float(P, f64), 16);
        p1("f32_trunc_3", 0x40400000L, f32.opTrunc(0x40400000L, 4), 8);
        p1("f32_trunc_nan", QNAN, f32.opTrunc(QNAN, 4), 8);
        p1("f32_trunc_inf", INF, f32.opTrunc(INF, 4), 8);
        p2("f32_subnormal_add", SUBN, SUBN, f32.opAdd(SUBN, SUBN), 8);
        p2("f32_overflow", MAXF, MAXF, f32.opAdd(MAXF, MAXF), 8);
    }

    private static void f64Cases() {
        long P = 0x3ff0000000000000L;
        long N = 0xbff0000000000000L;
        long Z = 0x0000000000000000L;
        long INF = 0x7ff0000000000000L;
        long QNAN = 0x7ff8000000000000L;
        long SUBN = 0x0000000000000001L;
        long MAXF = 0x7fefffffffffffffL;
        long HALF = 0x3fe0000000000000L;
        long NHALF = 0xbfe0000000000000L;
        p2("f64_add", P, P, f64.opAdd(P, P), 16);
        p2("f64_div_1_0", P, Z, f64.opDiv(P, Z), 16);
        p2("f64_div_0_0", Z, Z, f64.opDiv(Z, Z), 16);
        p2("f64_mul_inf_0", INF, Z, f64.opMult(INF, Z), 16);
        p1("f64_sqrt_neg", N, f64.opSqrt(N), 16);
        p2("f64_sub_inf_inf", INF, INF, f64.opSub(INF, INF), 16);
        p1("f64_nan_nan", QNAN, f64.opNan(QNAN), 16);
        p1("f64_nan_one", P, f64.opNan(P), 16);
        p2("f64_eq_nan", QNAN, QNAN, f64.opEqual(QNAN, QNAN), 16);
        p2("f64_ne_nan", QNAN, QNAN, f64.opNotEqual(QNAN, QNAN), 16);
        p2("f64_lt_nan", QNAN, P, f64.opLess(QNAN, P), 16);
        p2("f64_le_nan", QNAN, P, f64.opLessEqual(QNAN, P), 16);
        p1("f64_neg_zero", Z, f64.opNeg(Z), 16);
        p1("f64_abs_neg", N, f64.opAbs(N), 16);
        p1("f64_round_half", HALF, f64.opRound(HALF), 16);
        p1("f64_round_nhalf", NHALF, f64.opRound(NHALF), 16);
        p1("f64_round_neg1_5", 0xbff8000000000000L, f64.opRound(0xbff8000000000000L), 16);
        p1("f64_round_neg2_5", 0xc004000000000000L, f64.opRound(0xc004000000000000L), 16);
        p1("f64_round_pos1_5", 0x3ff8000000000000L, f64.opRound(0x3ff8000000000000L), 16);
        p1("f64_round_pos2_5", 0x4004000000000000L, f64.opRound(0x4004000000000000L), 16);
        p1("f64_round_neg_zero", 0x8000000000000000L, f64.opRound(0x8000000000000000L), 16);
        p1("f64_round_nan", QNAN, f64.opRound(QNAN), 16);
        p1("f64_round_inf", INF, f64.opRound(INF), 16);
        p1("f64_ceil_half", HALF, f64.opCeil(HALF), 16);
        p1("f64_floor_half", HALF, f64.opFloor(HALF), 16);
        p1("f64_int2f_neg1", 0xffffffffffffffffL, f64.opInt2Float(0xffffffffffffffffL, 8), 16);
        p1("f64_to_f32", P, f64.opFloat2Float(P, f32), 8);
        p1("f64_trunc_3", 0x4008000000000000L, f64.opTrunc(0x4008000000000000L, 8), 16);
        p1("f64_trunc_nan", QNAN, f64.opTrunc(QNAN, 8), 16);
        p1("f64_trunc_inf", INF, f64.opTrunc(INF, 8), 16);
        p2("f64_subnormal_add", SUBN, SUBN, f64.opAdd(SUBN, SUBN), 16);
        p2("f64_overflow", MAXF, MAXF, f64.opAdd(MAXF, MAXF), 16);
    }
}
