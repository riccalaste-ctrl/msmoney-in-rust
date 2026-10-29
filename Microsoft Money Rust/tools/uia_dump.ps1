param([int]$ProcId, [int]$Max = 400)
Add-Type -AssemblyName UIAutomationClient
$root = [System.Windows.Automation.AutomationElement]::RootElement
$cond = New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcId)
$win = $root.FindFirst([System.Windows.Automation.TreeScope]::Children, $cond)
if (-not $win) { Write-Output "finestra UIA non trovata"; exit 1 }
Write-Output ("WINDOW: " + $win.Current.Name)
$all = $win.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
$i = 0
foreach ($e in $all) {
    if ($i -ge $Max) { break }
    $r = $e.Current.BoundingRectangle
    $name = $e.Current.Name
    if ($name) {
        Write-Output ("{0,4} {1,-22} x={2,4} y={3,4} w={4,4} h={5,3}  {6}" -f $i, $e.Current.ControlType.ProgrammaticName.Replace("ControlType.",""), [int]$r.X, [int]$r.Y, [int]$r.Width, [int]$r.Height, $name)
    }
    $i++
}
