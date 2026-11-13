// Client DDE minimo per Microsoft Money (x86).
//
// Perché un eseguibile a parte: DDE non attraversa il confine 32/64 bit. Money
// è un processo x86 e un client x64 riceve DMLERR_NO_CONV_ESTABLISHED
// (0x400A) — misurato il 9/11/2026 con ctypes da Python a 64 bit, mentre lo
// stesso comando da un client x86 risponde "esito=ok".
//
// Uso: dde_send.exe "money://navigate/Portfolio/"
using System;
using System.Runtime.InteropServices;
using System.Text;

public class DdeSend
{
    [DllImport("user32.dll", CharSet = CharSet.Ansi)]
    static extern int DdeInitialize(ref int id, IntPtr callback, int flags, int reserved);

    [DllImport("user32.dll", CharSet = CharSet.Ansi)]
    static extern IntPtr DdeCreateStringHandle(int id, string s, int codepage);

    [DllImport("user32.dll")]
    static extern IntPtr DdeConnect(int id, IntPtr service, IntPtr topic, IntPtr ctx);

    [DllImport("user32.dll")]
    static extern bool DdeDisconnect(IntPtr conv);

    [DllImport("user32.dll")]
    static extern IntPtr DdeClientTransaction(byte[] data, int len, IntPtr conv,
        IntPtr item, IntPtr fmt, int type, int timeout, out int result);

    [DllImport("user32.dll")]
    static extern bool DdeFreeStringHandle(int id, IntPtr h);

    [DllImport("user32.dll")]
    static extern bool DdeUninitialize(int id);

    const int CP_WINANSI = 1004;
    const int XTYP_EXECUTE = 0x4050;
    const int TIMEOUT = 5000;

    public static int Main(string[] args)
    {
        if (args.Length < 1)
        {
            Console.WriteLine("uso: dde_send.exe <url>");
            return 2;
        }
        int id = 0;
        if (DdeInitialize(ref id, IntPtr.Zero, 0, 0) != 0)
        {
            Console.WriteLine("esito=ko init");
            return 1;
        }
        IntPtr svc = DdeCreateStringHandle(id, "MoneyApp", CP_WINANSI);
        IntPtr top = DdeCreateStringHandle(id, "OpenURL", CP_WINANSI);
        IntPtr conv = DdeConnect(id, svc, top, IntPtr.Zero);
        if (conv == IntPtr.Zero)
        {
            Console.WriteLine("esito=ko connect");
            DdeFreeStringHandle(id, svc);
            DdeFreeStringHandle(id, top);
            DdeUninitialize(id);
            return 1;
        }
        byte[] payload = Encoding.Default.GetBytes(args[0] + "\0");
        int result;
        IntPtr done = DdeClientTransaction(payload, payload.Length, conv, IntPtr.Zero,
            IntPtr.Zero, XTYP_EXECUTE, TIMEOUT, out result);
        Console.WriteLine(done != IntPtr.Zero ? "esito=ok" : "esito=ko tx");
        DdeDisconnect(conv);
        DdeFreeStringHandle(id, svc);
        DdeFreeStringHandle(id, top);
        DdeUninitialize(id);
        return done != IntPtr.Zero ? 0 : 1;
    }
}
