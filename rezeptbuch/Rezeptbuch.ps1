<#
.SYNOPSIS
  Rezeptbuch: wendet ein Rezept auf alle Bilder eines Ordners an und legt die Ergebnisse
  als JPEG im Unterordner GRADED ab. Die Originale werden nur gelesen.

.DESCRIPTION
  Ablauf:
    1. Bilder des Ordners suchen (der Unterordner GRADED wird ausgelassen).
    2. Die Bilder in einen Zwischenordner kopieren. Gerechnet wird nur auf den Kopien.
    3. RapidRAW / Raw-o-mat ohne Fenster starten (eingebauter Export "export").
    4. Ergebnis: <Ordner>\GRADED\<Rezept>\<Bildname>_edited.jpg, Metadaten bleiben erhalten.
    5. Zwischenordner wieder leeren.

.EXAMPLE
  .\Rezeptbuch.ps1 -Liste
.EXAMPLE
  .\Rezeptbuch.ps1 -Ordner "D:\DCIM" -Film negativ-warm
.EXAMPLE
  .\Rezeptbuch.ps1 -Ordner "D:\DCIM" -Film negativ-warm -Jahrzehnt 1970er-verblasst
#>
param(
    [string]$Ordner,
    [string]$Film = "negativ-warm",
    [string]$Jahrzehnt = "",
    [string]$Kamera = "k20d",
    [string]$Programm = "C:\rapidraw\app\RapidRAW.exe",
    [string]$Zwischenordner = (Join-Path $env:TEMP "Rezeptbuch"),
    [ValidateSet("Auto", "RAW", "JPEG")]
    [string]$Quelle = "Auto",
    [ValidateRange(1, 100)]
    [int]$Qualitaet = 92,
    [switch]$Liste
)

$ErrorActionPreference = "Stop"
$hier = Split-Path -Parent $MyInvocation.MyCommand.Path
$rezeptOrdner = Join-Path $hier "rezepte"
$lutMarke = "@@FILM_LUT@@"
$rawEndungen = @(".pef", ".dng", ".arw", ".mrw", ".nef", ".cr2", ".orf", ".rw2", ".raf", ".srw")
$jpegEndungen = @(".jpg", ".jpeg")

function Abbruch([string]$text) {
    Write-Host ""
    Write-Host "Abbruch: $text" -ForegroundColor Red
    exit 1
}

if ($Liste) {
    Write-Host "Vorhandene Rezepte (Kamera_Film oder Kamera_Film_Jahrzehnt):"
    Get-ChildItem -LiteralPath $rezeptOrdner -Filter "*.json" | Sort-Object Name | ForEach-Object {
        Write-Host ("  " + $_.BaseName)
    }
    exit 0
}

if (-not $Ordner) { Abbruch "Bitte einen Ordner angeben, zum Beispiel: -Ordner D:\DCIM" }
if (-not (Test-Path -LiteralPath $Ordner -PathType Container)) { Abbruch "Ordner nicht gefunden: $Ordner" }
if (-not (Test-Path -LiteralPath $Programm -PathType Leaf)) { Abbruch "Programm nicht gefunden: $Programm (mit -Programm angeben)" }

$rezeptName = "${Kamera}_${Film}"
if ($Jahrzehnt) { $rezeptName = "${rezeptName}_${Jahrzehnt}" }
$rezeptDatei = Join-Path $rezeptOrdner "$rezeptName.json"
if (-not (Test-Path -LiteralPath $rezeptDatei -PathType Leaf)) {
    Abbruch "Rezept nicht gefunden: $rezeptName  (alle Rezepte zeigt: .\Rezeptbuch.ps1 -Liste)"
}

# --- LUT-Pfad einsetzen ---------------------------------------------------------------
$utf8 = New-Object System.Text.UTF8Encoding($false)
$rezeptText = [System.IO.File]::ReadAllText($rezeptDatei, $utf8)
$treffer = [regex]::Match($rezeptText, [regex]::Escape($lutMarke) + '([^"]+)"')
if ($treffer.Success) {
    $lutDatei = $treffer.Groups[1].Value
    $lutOrdner = Join-Path (Split-Path -Parent $Programm) "resources\film_luts"
    $lutPfad = Join-Path $lutOrdner $lutDatei
    if (-not (Test-Path -LiteralPath $lutPfad -PathType Leaf)) {
        Abbruch "LUT-Datei nicht gefunden: $lutPfad"
    }
    $lutJson = $lutPfad.Replace('\', '\\')
    $rezeptText = $rezeptText.Replace($lutMarke + $lutDatei, $lutJson)
}

# --- Bilder suchen --------------------------------------------------------------------
$quellOrdner = (Resolve-Path -LiteralPath $Ordner).Path.TrimEnd('\')
$zielOrdner = Join-Path (Join-Path $quellOrdner "GRADED") $rezeptName
$gradedTeil = "\GRADED\"

$alle = Get-ChildItem -LiteralPath $quellOrdner -Recurse -File | Where-Object {
    ($_.FullName + "\").IndexOf($gradedTeil, [System.StringComparison]::OrdinalIgnoreCase) -lt 0
}
$raws = @($alle | Where-Object { $rawEndungen -contains $_.Extension.ToLower() })
$jpegs = @($alle | Where-Object { $jpegEndungen -contains $_.Extension.ToLower() })

if ($Quelle -eq "RAW") {
    $bilder = $raws
} elseif ($Quelle -eq "JPEG") {
    $bilder = $jpegs
} else {
    # Auto: RAW bevorzugen, JPEG nur, wenn es kein RAW mit gleichem Namen gibt
    $mitRaw = @{}
    foreach ($r in $raws) { $mitRaw[(Join-Path $r.DirectoryName $r.BaseName).ToLower()] = $true }
    $bilder = @($raws) + @($jpegs | Where-Object { -not $mitRaw.ContainsKey((Join-Path $_.DirectoryName $_.BaseName).ToLower()) })
}

# schon gerechnete Bilder auslassen
$offen = @()
foreach ($b in $bilder) {
    $rel = $b.DirectoryName.Substring($quellOrdner.Length).TrimStart('\')
    $fertig = Join-Path (Join-Path $zielOrdner $rel) ($b.BaseName + "_edited.jpg")
    if (-not (Test-Path -LiteralPath $fertig)) { $offen += $b }
}

Write-Host "Rezept:   $rezeptName"
Write-Host "Ordner:   $quellOrdner"
Write-Host "Ziel:     $zielOrdner"
Write-Host ("Bilder:   {0} gefunden, {1} schon fertig, {2} zu rechnen" -f $bilder.Count, ($bilder.Count - $offen.Count), $offen.Count)
if ($offen.Count -eq 0) {
    Write-Host "Nichts zu tun."
    exit 0
}

# --- Zwischenordner -------------------------------------------------------------------
$bedarf = ($offen | Measure-Object -Property Length -Sum).Sum
New-Item -ItemType Directory -Force -Path $Zwischenordner | Out-Null
$laufwerk = [System.IO.Path]::GetPathRoot((Resolve-Path -LiteralPath $Zwischenordner).Path)
$frei = (New-Object System.IO.DriveInfo($laufwerk)).AvailableFreeSpace
if ($frei -lt ($bedarf + 500MB)) {
    Abbruch ("Zu wenig Platz im Zwischenordner {0}: frei {1:N0} MB, gebraucht {2:N0} MB. Anderen Ort mit -Zwischenordner angeben." -f $Zwischenordner, ($frei / 1MB), (($bedarf + 500MB) / 1MB))
}

$lauf = Join-Path $Zwischenordner ("lauf_" + (Get-Date -Format "yyyyMMdd_HHmmss"))
$kopien = Join-Path $lauf "bilder"
New-Item -ItemType Directory -Force -Path $kopien | Out-Null

try {
    $nr = 0
    foreach ($b in $offen) {
        $nr++
        Write-Progress -Activity "Kopiere in den Zwischenordner" -Status $b.Name -PercentComplete (100 * $nr / $offen.Count)
        $rel = $b.DirectoryName.Substring($quellOrdner.Length).TrimStart('\')
        $zielDir = Join-Path $kopien $rel
        New-Item -ItemType Directory -Force -Path $zielDir | Out-Null
        Copy-Item -LiteralPath $b.FullName -Destination $zielDir
    }
    Write-Progress -Activity "Kopiere in den Zwischenordner" -Completed

    $rezeptKopie = Join-Path $lauf "rezept.json"
    [System.IO.File]::WriteAllText($rezeptKopie, $rezeptText, $utf8)
    New-Item -ItemType Directory -Force -Path $zielOrdner | Out-Null

    $ausgabe = Join-Path $lauf "ausgabe.txt"
    $fehler = Join-Path $lauf "fehler.txt"
    $argumente = @(
        "export", "`"$kopien`"",
        "--output", "`"$zielOrdner`"",
        "--format", "jpeg",
        "--quality", "$Qualitaet",
        "--keep-metadata",
        "--adjustments", "`"$rezeptKopie`"",
        "--on-conflict", "skip"
    )
    Write-Host "Rechne $($offen.Count) Bilder ..."
    $start = Get-Date
    $prozess = Start-Process -FilePath $Programm -ArgumentList $argumente -Wait -PassThru `
        -RedirectStandardOutput $ausgabe -RedirectStandardError $fehler
    $dauer = (Get-Date) - $start

    if (Test-Path -LiteralPath $ausgabe) { Get-Content -LiteralPath $ausgabe | ForEach-Object { Write-Host "  $_" } }
    if (Test-Path -LiteralPath $fehler) { Get-Content -LiteralPath $fehler | ForEach-Object { Write-Host "  $_" -ForegroundColor Yellow } }

    $fertig = @(Get-ChildItem -LiteralPath $zielOrdner -Recurse -File -Filter "*.jpg").Count
    Write-Host ("Fertig nach {0:N0} Sekunden. Im Zielordner liegen jetzt {1} JPEGs." -f $dauer.TotalSeconds, $fertig)
    if ($prozess.ExitCode -ne 0) {
        Abbruch "Das Programm meldet einen Fehler (Code $($prozess.ExitCode)). Meldungen stehen oben."
    }
}
finally {
    if (Test-Path -LiteralPath $lauf) { Remove-Item -LiteralPath $lauf -Recurse -Force }
}
