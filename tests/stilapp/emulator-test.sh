#!/usr/bin/env bash
# Runs the Stil-App in the Android emulator like a person would: open a RAW
# file, tap a look, save. Collects screenshots, the list of saved files and
# the system log in the folder given as second argument.
#   emulator-test.sh APP.apk OUT_DIR
set -u
APK="$1"
OUT="$2"
HERE="$(cd "$(dirname "$0")" && pwd)"
PKG="io.github.CyberTimon.RapidRAW"
mkdir -p "$OUT"
exec > >(tee "$OUT/ablauf.txt") 2>&1

shot() { adb exec-out screencap -p > "$OUT/$1.png"; adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1; adb shell cat /sdcard/ui.xml > "$OUT/$1.xml" 2>/dev/null; echo "screenshot $1"; }
ui() { python3 "$HERE/ui.py" "$@"; }

echo "== device"
adb shell getprop ro.build.version.release
adb shell getprop ro.product.cpu.abi
adb shell wm size 1080x2340
adb shell wm density 420
adb shell settings put global window_animation_scale 0
adb shell settings put global transition_animation_scale 0
adb shell settings put global animator_duration_scale 0

echo "== virtual SD card"
adb shell sm set-virtual-disk true
sleep 8
DISK="$(adb shell sm list-disks | tr -d '\r' | head -n 1)"
echo "disk: $DISK"
if [ -n "$DISK" ]; then
  adb shell sm partition "$DISK" public
  sleep 25
fi
adb shell sm list-volumes all

echo "== test pictures"
python3 "$HERE/testbild_als_dng.py" "$OUT/TEST0001.DNG"
adb push "$OUT/TEST0001.DNG" /sdcard/Download/TEST0001.DNG
rm -f "$OUT/TEST0001.DNG"
adb shell am broadcast -a android.intent.action.MEDIA_SCANNER_SCAN_FILE -d file:///sdcard/Download/TEST0001.DNG >/dev/null
adb shell content call --uri content://media --method scan_volume --arg external_primary >/dev/null 2>&1
sleep 5

echo "== install and start"
adb install -r "$APK" || { echo "INSTALL FAILED"; exit 1; }
adb logcat -c
adb shell monkey -p "$PKG" -c android.intent.category.LAUNCHER 1 >/dev/null
sleep 40
shot 01-start
if ! ui has "RAW-Bild"; then sleep 40; shot 01b-start-spaeter; fi

echo "== open the picture"
ui tap "RAW-Bild öffnen" 0.5 0.55
sleep 8
shot 02-dateiauswahl
if ! ui tap "TEST0001.DNG"; then
  ui tap "Show roots" || ui tap "Navigationsleiste"
  sleep 3
  ui tap "Downloads"
  sleep 4
  shot 02b-downloads
  ui tap "TEST0001.DNG"
fi
sleep 90
shot 03-bild-geladen

echo "== pick a look"
ui tap "Pentax Vivid" 0.42 0.78
sleep 45
shot 04-stil

echo "== strength slider: tap the middle of the track"
ui tap "Stärke" 0.5 0.895
adb shell input tap 560 2095
sleep 30
shot 05-staerke

echo "== another group"
ui tap "Effekte" 0.9 0.67
sleep 60
shot 06-effekte

echo "== save"
ui tap "Als JPG speichern" 0.5 0.955
sleep 90
shot 07-gespeichert

echo "== back button leaves the app"
adb shell input keyevent KEYCODE_BACK
sleep 2
adb shell input keyevent KEYCODE_BACK
sleep 4
shot 08-nach-zurueck

echo "== saved files"
adb shell 'ls -la /sdcard/DCIM/Camera/ 2>&1; for d in /storage/*/DCIM/Camera; do echo "$d"; ls -la "$d" 2>&1; done' | tee "$OUT/dateien.txt"
adb shell 'content query --uri content://media/external/images/media --projection _display_name:relative_path:volume_name:_size' | tee -a "$OUT/dateien.txt"
SAVED="$(adb shell 'ls /sdcard/DCIM/Camera/*.jpg /storage/*/DCIM/Camera/*.jpg 2>/dev/null' | tr -d '\r' | grep -v '/storage/emulated\|/storage/self' | head -n 1)"
[ -z "$SAVED" ] && SAVED="$(adb shell 'ls /sdcard/DCIM/Camera/*.jpg 2>/dev/null' | tr -d '\r' | head -n 1)"
echo "saved: $SAVED"
if [ -n "$SAVED" ]; then adb pull "$SAVED" "$OUT/ergebnis.jpg"; fi

adb logcat -d > "$OUT/logcat-alles.txt"
grep -i "rapidraw\|RustStdoutStderr\|AndroidRuntime\|chromium\|wgpu\|vulkan\|FATAL\|Tauri" "$OUT/logcat-alles.txt" > "$OUT/logcat.txt"
gzip -f "$OUT/logcat-alles.txt"
echo "== done"
[ -n "$SAVED" ]
