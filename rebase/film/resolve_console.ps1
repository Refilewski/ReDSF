# The hand of resolve_server.py. It types a line of Lua into the Console of DaVinci Resolve and reads the answer there, through UI Automation: what Windows gives to screen readers.
# Nothing is put into Resolve's process, the keyboard, the clipboard and the window in front stay the user's. The Console has to be open (Workspace > Console), it may lie behind other windows.
# In: number, seconds to wait, line of Lua (base64), or - to wait only for the answer to a line typed before. Out: ok or bad, words (base64). The answer in the Console stands between "redsf-<number> " and "redsf-<number> end".
$ErrorActionPreference = "Stop"; Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -Namespace Win -Name User -MemberDefinition '[DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);'
$A = [System.Windows.Automation.AutomationElement]; $walk = [System.Windows.Automation.TreeWalker]::RawViewWalker; $value = [System.Windows.Automation.ValuePattern]::Pattern; $text = [System.Windows.Automation.TextPattern]::Pattern; $utf = [Text.Encoding]::UTF8
function Get-Child($e, $name) { $c = $walk.GetFirstChild($e); while ($c -and $c.Current.ClassName -ne $name) { $c = $walk.GetNextSibling($c) }; $c }
function Get-View {
    $all = @(Get-Process Resolve -ErrorAction SilentlyContinue); if (-not $all) { throw "Resolve does not run" }
    foreach ($p in $all) { foreach ($w in $A::RootElement.FindAll("Children", (New-Object System.Windows.Automation.PropertyCondition($A::ProcessIdProperty, $p.Id)))) { if ($w.Current.ClassName -eq "Fusion::ConsoleView") { return $w }; $c = Get-Child $w "Fusion::ConsoleView"; if ($c) { return $c } } }
    throw "the Console of Resolve is closed. The user opens it: any project, then Workspace > Console"
}
function Send-Line($n, $seconds, $line) {
    $view = Get-View; $in = Get-Child $view "Fusion::ConsoleEdit"; $out = Get-Child $view "QTextEdit"; $h = [IntPtr]$view.Current.NativeWindowHandle; $field = $in.GetCurrentPattern($value); $theirs = $field.Current.Value
    if (-not $line) { if ($theirs -match 'redsf" \.\. "-') { $field.SetValue("") }; $theirs = "" }
    else { $field.SetValue($line); $r = $in.GetCurrentPattern($text).DocumentRange; $r.MoveEndpointByRange("Start", $r, "End"); $r.Select()  # the cursor to the end: anywhere else Enter only breaks the line
    [void][Win.User]::PostMessage($h, 0x100, [IntPtr]13, [IntPtr]0x1C0001); [void][Win.User]::PostMessage($h, 0x101, [IntPtr]13, [IntPtr]0xC01C0001L) }
    $t = [Diagnostics.Stopwatch]::StartNew(); $said = ""
    while ($t.Elapsed.TotalSeconds -lt $seconds) {
        Start-Sleep -Milliseconds 40
        try { $said = [string]$out.GetCurrentPattern($value).Current.Value } catch { continue }  # while it works, its window does not answer
        $i = $said.LastIndexOf("redsf-$n "); if ($i -lt 0) { continue }; $said = $said.Substring(0, $i).TrimEnd(); $j = $said.LastIndexOf("redsf-$n "); if ($j -lt 0) { continue }
        if ($theirs) { $field.SetValue($theirs) }; return $said.Substring($j + "redsf-$n ".Length)
    }
    $left = try { $field.Current.Value } catch { "" }; if ($line -and $left.Trim() -eq $line.Trim()) { $field.SetValue($theirs); throw "the Console took the line, but Enter did nothing: a message window may be open in Resolve (it opens one when a render fails). The user closes it" }
    throw "Resolve did not answer in $seconds s: it is busy, shows a question to the user, or its Console stands on Python (choose Lua). Last in the Console: $($said.Substring([Math]::Max(0, $said.Length - 300)))"
}
while ($null -ne ($l = [Console]::In.ReadLine())) {
    $n, $s, $code = $l.Split(" ")
    try { $said = Send-Line $n ([double]$s) $(if ($code -ne "-") { $utf.GetString([Convert]::FromBase64String($code)) }); $how = "ok" } catch { $said = $_.Exception.Message; $how = "bad" }
    [Console]::Out.WriteLine("$how $([Convert]::ToBase64String($utf.GetBytes($said)))"); [Console]::Out.Flush()
}
