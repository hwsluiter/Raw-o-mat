<#
.SYNOPSIS
  Rezeptbuch: wendet ein Rezept auf alle Bilder eines Ordners an und legt die Ergebnisse
  als JPEG im Unterordner GRADED ab. Die Originale werden nur gelesen.

.DESCRIPTION
  Ablauf:
    1. Bilder des Ordners suchen (der Unterordner GRADED wird ausgelassen).
    2. Die Bilder in einen Zwischenordner kopieren. Gerechnet wird nur auf den Kopien.
    3. RapidRAW / Raw-o-mat ohne Fenster starten (eingebauter Export "export").
    4. Ergebnis: <Ordner>\GRADED\<Rezept>\<Bildname>_edited.jpeg, Metadaten bleiben erhalten.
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
    [ValidateRange(-3, 3)]
    [double]$Belichtung = 0,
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

# --- Belichtung: RAW und fertige JPEGs bekommen verschiedene Werte ----------------------
$kultur = [System.Globalization.CultureInfo]::InvariantCulture
$stelle = [regex]::Match($rezeptText, '"exposure":\s*(-?[0-9.]+)')
$stelleJpeg = [regex]::Match($rezeptText, '"rezeptbuchJpegBelichtung":\s*(-?[0-9.]+)')
if (-not ($stelle.Success -and $stelleJpeg.Success)) { Abbruch "Im Rezept fehlt ein Belichtungs-Eintrag. Bitte rezepte\ neu erzeugen (bauen.py)." }
$wertRaw = [double]::Parse($stelle.Groups[1].Value, $kultur) + $Belichtung
$wertJpeg = [double]::Parse($stelleJpeg.Groups[1].Value, $kultur) + $Belichtung
$vorher = $rezeptText.Substring(0, $stelle.Index)
$nachher = $rezeptText.Substring($stelle.Index + $stelle.Length)
$rezeptText = $vorher + '"exposure": ' + $wertRaw.ToString($kultur) + $nachher
# Fertige JPEGs sind kein RAW: einfache Tonwert-Abbildung der App, kein RAW-Aufschlag
$rezeptTextJpeg = ($vorher + '"exposure": ' + $wertJpeg.ToString($kultur) + $nachher).Replace('"toneMapper": "agx"', '"toneMapper": "basic"')
# Fertige JPEGs bekommen eine eigene Farbtabelle (Ordner luts-jpeg): Sie nimmt zuerst die
# Kontrastkurve der Kamera zurueck. Ohne sie wirkt die Film-LUT zu kraeftig, mit blaeulichen Schatten.
$stelleJpegLut = [regex]::Match($rezeptText, '"rezeptbuchJpegLut":\s*"([^"]+)"')
if ($stelleJpegLut.Success -and $treffer.Success) {
    $jpegLutPfad = Join-Path (Join-Path $hier "luts-jpeg") $stelleJpegLut.Groups[1].Value
    if (-not (Test-Path -LiteralPath $jpegLutPfad -PathType Leaf)) {
        Abbruch "Farbtabelle fuer Kamera-JPEGs nicht gefunden: $jpegLutPfad"
    }
    $rezeptTextJpeg = $rezeptTextJpeg.Replace('"' + $lutJson + '"', '"' + $jpegLutPfad.Replace('\', '\\') + '"')
}

# --- Bilder suchen --------------------------------------------------------------------
$quellOrdner = (Resolve-Path -LiteralPath $Ordner).Path.TrimEnd('\')
$zielOrdner = Join-Path (Join-Path $quellOrdner "GRADED") $rezeptName
# Ergebnisse aus fertigen Kamera-JPEGs bekommen einen eigenen Ordner, damit RAW- und
# JPEG-Fassung desselben Bildes nebeneinander liegen koennen.
$zielOrdnerJpeg = $zielOrdner + "_aus-jpeg"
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
    $ziel = $zielOrdner
    if ($jpegEndungen -contains $b.Extension.ToLower()) { $ziel = $zielOrdnerJpeg }
    $fertig = Join-Path (Join-Path $ziel $rel) ($b.BaseName + "_edited")
    if (-not ((Test-Path -LiteralPath ($fertig + ".jpeg")) -or (Test-Path -LiteralPath ($fertig + ".jpg")))) { $offen += $b }
}

Write-Host "Rezept:   $rezeptName"
Write-Host "Ordner:   $quellOrdner"
Write-Host "Ziel:     $zielOrdner"
Write-Host "          $zielOrdnerJpeg (aus Kamera-JPEG)"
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
$fehlerCode = 0

# RAW und JPEG laufen getrennt, weil sie verschiedene Rezept-Fassungen brauchen
$gruppen = @(
    @{ Name = "raw"; Ziel = $zielOrdner; Text = $rezeptText; Bilder = @($offen | Where-Object { $rawEndungen -contains $_.Extension.ToLower() }) },
    @{ Name = "jpeg"; Ziel = $zielOrdnerJpeg; Text = $rezeptTextJpeg; Bilder = @($offen | Where-Object { $jpegEndungen -contains $_.Extension.ToLower() }) }
)

try {
    $start = Get-Date
    foreach ($g in $gruppen) {
        if ($g.Bilder.Count -eq 0) { continue }
        New-Item -ItemType Directory -Force -Path $g.Ziel | Out-Null
        $arbeit = Join-Path $lauf $g.Name
        $kopien = Join-Path $arbeit "bilder"
        New-Item -ItemType Directory -Force -Path $kopien | Out-Null

        $nr = 0
        foreach ($b in $g.Bilder) {
            $nr++
            Write-Progress -Activity "Kopiere in den Zwischenordner" -Status $b.Name -PercentComplete (100 * $nr / $g.Bilder.Count)
            $rel = $b.DirectoryName.Substring($quellOrdner.Length).TrimStart('\')
            $zielDir = Join-Path $kopien $rel
            New-Item -ItemType Directory -Force -Path $zielDir | Out-Null
            Copy-Item -LiteralPath $b.FullName -Destination $zielDir
        }
        Write-Progress -Activity "Kopiere in den Zwischenordner" -Completed

        $rezeptKopie = Join-Path $arbeit "rezept.json"
        [System.IO.File]::WriteAllText($rezeptKopie, $g.Text, $utf8)
        $ausgabe = Join-Path $arbeit "ausgabe.txt"
        $fehler = Join-Path $arbeit "fehler.txt"
        $argumente = @(
            "export", "`"$kopien`"",
            "--output", "`"$($g.Ziel)`"",
            "--format", "jpeg",
            "--quality", "$Qualitaet",
            "--keep-metadata",
            "--adjustments", "`"$rezeptKopie`"",
            "--on-conflict", "skip"
        )
        Write-Host ("Rechne {0} Bilder ({1}) ..." -f $g.Bilder.Count, $g.Name.ToUpper())
        $prozess = Start-Process -FilePath $Programm -ArgumentList $argumente -Wait -PassThru `
            -RedirectStandardOutput $ausgabe -RedirectStandardError $fehler

        if (Test-Path -LiteralPath $ausgabe) { Get-Content -LiteralPath $ausgabe | ForEach-Object { Write-Host "  $_" } }
        if (Test-Path -LiteralPath $fehler) { Get-Content -LiteralPath $fehler | ForEach-Object { Write-Host "  $_" -ForegroundColor Yellow } }
        if ($prozess.ExitCode -ne 0) { $fehlerCode = $prozess.ExitCode }
    }
    $dauer = (Get-Date) - $start
    $fertig = 0
    foreach ($z in @($zielOrdner, $zielOrdnerJpeg)) {
        if (Test-Path -LiteralPath $z) {
            $fertig += @(Get-ChildItem -LiteralPath $z -Recurse -File | Where-Object { $jpegEndungen -contains $_.Extension.ToLower() }).Count
        }
    }
    Write-Host ("Fertig nach {0:N0} Sekunden. In den Zielordnern liegen jetzt {1} JPEGs." -f $dauer.TotalSeconds, $fertig)
}
finally {
    if (Test-Path -LiteralPath $lauf) { Remove-Item -LiteralPath $lauf -Recurse -Force }
}
if ($fehlerCode -ne 0) {
    Abbruch "Das Programm meldet einen Fehler (Code $fehlerCode). Meldungen stehen oben."
}
