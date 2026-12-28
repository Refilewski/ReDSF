// Work on all functions of Driver.exe at once, for ../gamecode.py (which runs it without a window, through index.ps1).
//   list <out>                     functions and names that Ghidra knows
//   fill <starts> [parameters]     makes functions at the given addresses; "parameters": then works out the arguments of all of them. Changes the project
//   code <out> <threads> [only]    pseudo-C of all functions, or of those whose addresses are in the file "only"
import ghidra.app.cmd.disassemble.DisassembleCommand;
import ghidra.app.cmd.function.*;
import ghidra.app.decompiler.*;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.symbol.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;

public class Index extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] a = getScriptArgs();
        switch (a[0]) {
            case "list" -> list(Paths.get(a[1]));
            case "fill" -> fill(Paths.get(a[1]), a.length > 2);
            case "code" -> code(Paths.get(a[1]), Integer.parseInt(a[2]), a.length > 3 ? Paths.get(a[3]) : null);
            default -> throw new IllegalArgumentException(a[0]);
        }
        println("DONE " + a[0]);
    }

    private PrintWriter writer(Path p) throws IOException { return new PrintWriter(Files.newBufferedWriter(p, StandardCharsets.UTF_8)); }

    private void list(Path out) throws Exception {
        int n = 0, names = 0;
        try (PrintWriter w = writer(out)) {
            for (Function f : currentProgram.getFunctionManager().getFunctions(true)) {
                StringBuilder parts = new StringBuilder();
                for (AddressRange r : f.getBody()) parts.append(parts.length() > 0 ? "," : "").append(r.getMinAddress()).append('-').append(r.getMaxAddress());
                Function to = f.isThunk() ? f.getThunkedFunction(true) : null;
                w.println(String.join("\t", "F", f.getEntryPoint().toString(), f.getName(true).replace('\t', ' '), f.getSymbol().getSource().toString(), String.valueOf(f.getCallingConventionName()), String.valueOf(f.getStackPurgeSize()), to == null ? "" : to.isExternal() ? to.getName(true) : to.getEntryPoint().toString(), parts));
                n++;
            }
            for (Symbol s : currentProgram.getSymbolTable().getAllSymbols(false)) {
                if (s.getSource() == SourceType.DEFAULT || s.getSymbolType() != SymbolType.LABEL || !s.getAddress().isMemoryAddress()) continue;
                w.println(String.join("\t", "S", s.getAddress().toString(), s.getName(true).replace('\t', ' '), s.getSource().toString())); names++;
            }
        }
        println("functions " + n + ", names of data " + names);
    }

    private void fill(Path starts, boolean parameters) throws Exception {
        FunctionManager all = currentProgram.getFunctionManager(); int made = 0, there = 0, inside = 0, bad = 0;
        for (String line : Files.readAllLines(starts)) {
            Address at = toAddr(Long.parseLong(line.trim(), 16));
            if (all.getFunctionAt(at) != null) { there++; continue; }
            if (all.getFunctionContaining(at) != null) { inside++; continue; }
            if (getInstructionAt(at) == null) {
                Data d = getDataContaining(at); if (d != null && d.isDefined()) clearListing(d.getMinAddress(), d.getMaxAddress());
                new DisassembleCommand(at, null, true).applyTo(currentProgram, monitor);
            }
            if (getInstructionAt(at) != null && new CreateFunctionCmd(at).applyTo(currentProgram, monitor)) made++; else { bad++; println("NOT MADE " + at); }
        }
        println("made " + made + ", there before " + there + ", inside another " + inside + ", not made " + bad);
        if (parameters) {
            long t = System.currentTimeMillis(); AddressSet entries = new AddressSet();
            for (Function f : all.getFunctions(true)) if (!f.isThunk() && f.getSignatureSource() == SourceType.DEFAULT) entries.add(f.getEntryPoint());
            boolean ok = new DecompilerParameterIdCmd("arguments", entries, SourceType.ANALYSIS, true, false, 30).applyTo(currentProgram, monitor);
            println("arguments of " + entries.getNumAddresses() + " functions: " + ok + ", " + (System.currentTimeMillis() - t) / 1000 + " s");
        }
    }

    /** Records: address, tab, number of characters, line end, the text, line end */
    private void code(Path out, int threads, Path only) throws Exception {
        List<Function> todo = new ArrayList<>(); Set<String> want = only == null ? null : new HashSet<>(Files.readAllLines(only));
        for (Function f : currentProgram.getFunctionManager().getFunctions(true)) if (!f.isThunk() && (want == null || want.contains(f.getEntryPoint().toString()))) todo.add(f);
        AtomicInteger next = new AtomicInteger(), bad = new AtomicInteger(); long start = System.currentTimeMillis(); ExecutorService pool = Executors.newFixedThreadPool(threads); List<Future<?>> jobs = new ArrayList<>();
        try (PrintWriter w = writer(out)) {
            for (int k = 0; k < threads; k++) jobs.add(pool.submit(() -> {
                DecompInterface d = new DecompInterface(); DecompileOptions o = new DecompileOptions(); o.grabFromProgram(currentProgram); o.setMaxWidth(4000); d.setOptions(o); d.toggleCCode(true); d.toggleSyntaxTree(false); d.setSimplificationStyle("decompile");
                if (!d.openProgram(currentProgram)) throw new RuntimeException(d.getLastMessage());
                for (int i; (i = next.getAndIncrement()) < todo.size() && !monitor.isCancelled(); ) {
                    Function f = todo.get(i); DecompileResults r = d.decompileFunction(f, 20, monitor); String c = r.decompileCompleted() && r.getDecompiledFunction() != null ? r.getDecompiledFunction().getC() : null;
                    if (c == null) { bad.incrementAndGet(); c = "// not decompiled: " + r.getErrorMessage(); }
                    c = c.replace("\r", "").strip(); synchronized (w) { w.print(f.getEntryPoint() + "\t" + c.length() + "\n" + c + "\n"); }
                    if (i % 5000 == 0) println(i + " of " + todo.size() + ", " + (System.currentTimeMillis() - start) / 1000 + " s");
                }
                d.dispose(); return null;
            }));
            for (Future<?> j : jobs) j.get();
        } finally { pool.shutdownNow(); }
        println("pseudo-C of " + todo.size() + " functions, not done " + bad + ", " + (System.currentTimeMillis() - start) / 1000 + " s");
    }
}
