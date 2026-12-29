# Opens DaVinci Resolve for resolve_server.py without the user: a new project and Workspace > Console, pressed through UI Automation, what Windows gives to screen readers.
# No mouse, no keyboard, nothing in Resolve's process. Found out on 2026-12-29 with the free 21.2.2: minimised, Resolve hides its Console too; pushed off the screen it says "Your GPU memory is full" as soon as clips come.
# So its window stays on the screen, behind all others.  open NAME: until the Console is there. behind: only puts the window there.
param($do = "open", $name = "ReDSF start", $seconds = 90)
$ErrorActionPreference = "Stop"; Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -Namespace Win -Name U -MemberDefinition '[DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int w, int t, uint f); [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int n); [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);'
$A = [System.Windows.Automation.AutomationElement]; $C = [System.Windows.Automation.PropertyCondition]; $W = [System.Windows.Automation.TreeWalker]::RawViewWalker
$press = [System.Windows.Automation.InvokePattern]::Pattern; $value = [System.Windows.Automation.ValuePattern]::Pattern; $fold = [System.Windows.Automation.ExpandCollapsePattern]::Pattern
function Get-Tops { $ids = @((Get-Process Resolve -ErrorAction SilentlyContinue).Id); $A::RootElement.FindAll("Children", [System.Windows.Automation.Condition]::TrueCondition) | Where-Object { $ids -contains $_.Current.ProcessId } }
function Get-Top($class) { Get-Tops | Where-Object { $_.Current.ClassName -eq $class } | Select-Object -First 1 }
function Get-Kids($e) { $k = $W.GetFirstChild($e); while ($k) { $k; $k = $W.GetNextSibling($k) } }
function Find-Name($e, $n) { $e.FindFirst("Descendants", (New-Object $C($A::NameProperty, $n))) }
function Move-Behind($m) {
    $h = [IntPtr]$m.Current.NativeWindowHandle; if ([Win.U]::IsIconic($h)) { [void][Win.U]::ShowWindow($h, 4); Start-Sleep -Milliseconds 600 }
    [void][Win.U]::SetWindowPos($h, [IntPtr]1, 0, 0, 0, 0, 0x13)  # place and size stay, nothing comes to the front
}
$main = Get-Top "UiMainWindowImp"
if ($do -ne "open") { if ($main) { Move-Behind $main; "moved" } else { "no window" }; exit }
$t = [Diagnostics.Stopwatch]::StartNew(); $asked = $false; $named = $false
while ($t.Elapsed.TotalSeconds -lt $seconds) {
    if ($main = Get-Top "UiMainWindowImp") {
        if (Get-Kids $main | Where-Object { $_.Current.ClassName -eq "Fusion::ConsoleView" }) { Move-Behind $main; "ready"; exit }
        if (Get-Top "Fusion::ConsoleView") { Move-Behind $main; "ready"; exit }
        Move-Behind $main; Start-Sleep -Milliseconds 600
        $bar = Get-Kids $main | Where-Object { $_.Current.ClassName -eq "UiMainMenuBar" } | Select-Object -First 1; $menu = if ($bar) { Get-Kids $bar | Where-Object { $_.Current.Name -eq "Workspace" } | Select-Object -First 1 }
        if ($menu) { $menu.GetCurrentPattern($fold).Expand(); Start-Sleep -Milliseconds 500; $item = Get-Kids $menu | ForEach-Object { Get-Kids $_ } | Where-Object { $_.Current.Name -eq "Console" } | Select-Object -First 1; if ($item) { $item.GetCurrentPattern($press).Invoke() } }  # pressed once it shows, once more would hide it: the next round looks first
        Start-Sleep -Seconds 2; continue
    }
    if ($d = Get-Top "UiNewProjectOptionsDlgImp") { if (-not $named) { $d.FindFirst("Descendants", (New-Object $C($A::ClassNameProperty, "QLineEdit"))).GetCurrentPattern($value).SetValue($name); (Find-Name $d "Create").GetCurrentPattern($press).Invoke(); $named = $true } }
    elseif (-not $asked -and ($d = Get-Top "ProjectManager::UiProjectManagerDialogImp")) { $b = Find-Name $d "New Project"; if ($b) { $b.GetCurrentPattern($press).Invoke(); $asked = $true } }
    Start-Sleep -Milliseconds 700
}
throw "Resolve did not come up in $seconds s. Its windows: $((Get-Tops | ForEach-Object { $_.Current.Name }) -join ', ')"
