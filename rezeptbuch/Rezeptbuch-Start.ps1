<#
.SYNOPSIS
  Rezeptbuch mit Fenster: Ordner, Film und Jahrzehnt auswaehlen, dann rechnet
  Rezeptbuch.ps1. Gestartet wird ueber "Rezeptbuch starten.cmd" (Doppelklick).
#>
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
[System.Windows.Forms.Application]::EnableVisualStyles()

$hier = Split-Path -Parent $MyInvocation.MyCommand.Path
$skript = Join-Path $hier "Rezeptbuch.ps1"
$rezeptOrdner = Join-Path $hier "rezepte"
$kamera = "k20d"

# Filme und Jahrzehnte aus den Dateinamen lesen: <Kamera>_<Film>[_<Jahrzehnt>].json
$filme = New-Object System.Collections.ArrayList
$jahrzehnte = New-Object System.Collections.ArrayList
Get-ChildItem -LiteralPath $rezeptOrdner -Filter "${kamera}_*.json" | Sort-Object Name | ForEach-Object {
    $teile = $_.BaseName.Split("_")
    if ($teile.Length -ge 2 -and -not $filme.Contains($teile[1])) { [void]$filme.Add($teile[1]) }
    if ($teile.Length -ge 3 -and -not $jahrzehnte.Contains($teile[2])) { [void]$jahrzehnte.Add($teile[2]) }
}
if ($filme.Count -eq 0) {
    [void][System.Windows.Forms.MessageBox]::Show("Keine Rezepte gefunden in: $rezeptOrdner", "Rezeptbuch")
    exit 1
}
[void]$jahrzehnte.Sort()
$ohne = "(ohne Jahrzehnt)"

$fenster = New-Object System.Windows.Forms.Form
$fenster.Text = "Rezeptbuch (Pentax K20D)"
$fenster.StartPosition = "CenterScreen"
$fenster.FormBorderStyle = "FixedDialog"
$fenster.MaximizeBox = $false
$fenster.ClientSize = New-Object System.Drawing.Size(560, 250)
$fenster.Font = New-Object System.Drawing.Font("Segoe UI", 10)

function Neu-Text([string]$text, [int]$y) {
    $l = New-Object System.Windows.Forms.Label
    $l.Text = $text
    $l.Location = New-Object System.Drawing.Point(15, $y)
    $l.Size = New-Object System.Drawing.Size(110, 24)
    $fenster.Controls.Add($l)
}

Neu-Text "Bilderordner" 22
$feldOrdner = New-Object System.Windows.Forms.TextBox
$feldOrdner.Location = New-Object System.Drawing.Point(130, 19)
$feldOrdner.Size = New-Object System.Drawing.Size(300, 26)
$fenster.Controls.Add($feldOrdner)
$knopfOrdner = New-Object System.Windows.Forms.Button
$knopfOrdner.Text = "Waehlen ..."
$knopfOrdner.Location = New-Object System.Drawing.Point(440, 17)
$knopfOrdner.Size = New-Object System.Drawing.Size(105, 30)
$knopfOrdner.Add_Click({
    $dialog = New-Object System.Windows.Forms.FolderBrowserDialog
    $dialog.Description = "Ordner mit den Bildern (wird nur gelesen)"
    $dialog.ShowNewFolderButton = $false
    if ($feldOrdner.Text -and (Test-Path -LiteralPath $feldOrdner.Text)) { $dialog.SelectedPath = $feldOrdner.Text }
    if ($dialog.ShowDialog() -eq "OK") { $feldOrdner.Text = $dialog.SelectedPath }
})
$fenster.Controls.Add($knopfOrdner)

Neu-Text "Film" 67
$wahlFilm = New-Object System.Windows.Forms.ComboBox
$wahlFilm.DropDownStyle = "DropDownList"
$wahlFilm.Location = New-Object System.Drawing.Point(130, 64)
$wahlFilm.Size = New-Object System.Drawing.Size(300, 26)
foreach ($f in $filme) { [void]$wahlFilm.Items.Add($f) }
$wahlFilm.SelectedIndex = 0
$fenster.Controls.Add($wahlFilm)

Neu-Text "Jahrzehnt" 112
$wahlJahr = New-Object System.Windows.Forms.ComboBox
$wahlJahr.DropDownStyle = "DropDownList"
$wahlJahr.Location = New-Object System.Drawing.Point(130, 109)
$wahlJahr.Size = New-Object System.Drawing.Size(300, 26)
[void]$wahlJahr.Items.Add($ohne)
foreach ($j in $jahrzehnte) { [void]$wahlJahr.Items.Add($j) }
$wahlJahr.SelectedIndex = 0
$fenster.Controls.Add($wahlJahr)

$hinweis = New-Object System.Windows.Forms.Label
$hinweis.Text = "Die Originale werden nur gelesen. Die Ergebnisse liegen danach im Unterordner GRADED des gewaehlten Ordners."
$hinweis.Location = New-Object System.Drawing.Point(15, 150)
$hinweis.Size = New-Object System.Drawing.Size(530, 44)
$fenster.Controls.Add($hinweis)

$knopfStart = New-Object System.Windows.Forms.Button
$knopfStart.Text = "Entwickeln"
$knopfStart.Location = New-Object System.Drawing.Point(320, 202)
$knopfStart.Size = New-Object System.Drawing.Size(110, 34)
$knopfStart.Add_Click({
    if (-not $feldOrdner.Text -or -not (Test-Path -LiteralPath $feldOrdner.Text -PathType Container)) {
        [void][System.Windows.Forms.MessageBox]::Show("Bitte zuerst einen vorhandenen Bilderordner waehlen.", "Rezeptbuch")
        return
    }
    $fenster.DialogResult = "OK"
    $fenster.Close()
})
$fenster.Controls.Add($knopfStart)
$fenster.AcceptButton = $knopfStart

$knopfEnde = New-Object System.Windows.Forms.Button
$knopfEnde.Text = "Schliessen"
$knopfEnde.Location = New-Object System.Drawing.Point(440, 202)
$knopfEnde.Size = New-Object System.Drawing.Size(105, 34)
$knopfEnde.Add_Click({ $fenster.DialogResult = "Cancel"; $fenster.Close() })
$fenster.Controls.Add($knopfEnde)
$fenster.CancelButton = $knopfEnde

if ($fenster.ShowDialog() -ne "OK") { exit 0 }

$ordner = $feldOrdner.Text
$film = [string]$wahlFilm.SelectedItem
$jahr = [string]$wahlJahr.SelectedItem
if ($jahr -eq $ohne) { $jahr = "" }

Write-Host "Rezeptbuch: $film $jahr"
Write-Host "Ordner:     $ordner"
Write-Host ""

$aufruf = @("-NoProfile", "-ExecutionPolicy", "Bypass", "-File", $skript, "-Ordner", $ordner, "-Film", $film)
if ($jahr) { $aufruf += @("-Jahrzehnt", $jahr) }
# Zwischenkopien auf die externe SSD legen, wenn sie angesteckt ist. Sonst bleibt es bei %TEMP%.
if (Test-Path -LiteralPath "S:\Bau") { $aufruf += @("-Zwischenordner", "S:\Bau\rezeptbuch-temp") }
& powershell.exe @aufruf
$code = $LASTEXITCODE

$graded = Join-Path $ordner "GRADED"
if ($code -eq 0) {
    if (Test-Path -LiteralPath $graded) { Start-Process explorer.exe -ArgumentList ('"' + $graded + '"') }
    [void][System.Windows.Forms.MessageBox]::Show("Fertig. Die Ergebnisse liegen in:`n$graded", "Rezeptbuch")
} else {
    [void][System.Windows.Forms.MessageBox]::Show("Es gab einen Fehler. Die Meldung steht im schwarzen Fenster dahinter.", "Rezeptbuch")
    Read-Host "Eingabetaste zum Schliessen"
}
exit $code
