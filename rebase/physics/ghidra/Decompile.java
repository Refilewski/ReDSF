// Pseudo-C of chosen functions of Driver.exe. decompile.ps1 runs it.
// Arguments: output folder, then addresses (hex) of the functions.
import ghidra.app.decompiler.*;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;

public class Decompile extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] a = getScriptArgs();
        Path out = Files.createDirectories(Paths.get(a[0]));
        DecompInterface d = new DecompInterface();
        d.toggleCCode(true);
        if (!d.openProgram(currentProgram)) throw new Exception(d.getLastMessage());
        int bad = 0;
        for (int i = 1; i < a.length; i++) {
            Address at = toAddr(Long.decode(a[i].startsWith("0x") ? a[i] : "0x" + a[i]));
            Function f = getFunctionContaining(at);
            if (f == null) { disassemble(at); f = createFunction(at, null); }
            DecompileResults r = f == null ? null : d.decompileFunction(f, 120, monitor);
            if (r == null || !r.decompileCompleted()) { println("ERROR " + a[i] + " " + (r == null ? "no function" : r.getErrorMessage())); bad++; continue; }
            StringBuilder s = new StringBuilder("// " + f.getEntryPoint() + ", called by:");
            for (Function c : f.getCallingFunctions(monitor)) s.append(' ').append(c.getEntryPoint());
            s.append("\n").append(r.getDecompiledFunction().getC());
            Path p = out.resolve(f.getEntryPoint().toString() + ".c");
            Files.write(p, s.toString().getBytes(StandardCharsets.UTF_8));
            println("OK " + p);
        }
        d.dispose();
        println("DONE, errors " + bad);
    }
}
