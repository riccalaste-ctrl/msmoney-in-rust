param(
    [Parameter(Mandatory = $true)][Int64]$Hwnd,
    [int]$Max = 1200
)
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName UIAutomationClient
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$element = [System.Windows.Automation.AutomationElement]::FromHandle([IntPtr]$Hwnd)
if (-not $element) {
    Write-Output "UIA non trovata"
    exit 1
}
Write-Output ("WINDOW: " + $element.Current.Name)
$all = $element.FindAll(
    [System.Windows.Automation.TreeScope]::Descendants,
    [System.Windows.Automation.Condition]::TrueCondition
)
$i = 0
foreach ($e in $all) {
    if ($i -ge $Max) { break }
    $r = $e.Current.BoundingRectangle
    $name = [string]$e.Current.Name
    $type = [string]$e.Current.ControlType.ProgrammaticName
    $type = $type.Replace("ControlType.", "")
    Write-Output ("{0,4} {1,-22} x={2,4} y={3,4} w={4,4} h={5,3}  {6}" -f `
        $i, $type, [int]$r.X, [int]$r.Y, [int]$r.Width, [int]$r.Height, $name)
    $i++
}
