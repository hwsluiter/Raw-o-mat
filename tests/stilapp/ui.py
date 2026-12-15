"""Finds a text on the Android screen and taps it (for the emulator test).

    python3 ui.py tap "Text" [x-fraction y-fraction]
    python3 ui.py has "Text"

`tap` looks the text up in the accessibility tree. If it is not found and
fractions are given, it taps that position of the screen instead. Exit code 0
means the text was found, 2 means the fallback position was used, 1 nothing.
"""

import re
import subprocess
import sys
import xml.etree.ElementTree as ET


def adb(*args, **kw):
    return subprocess.run(["adb", *args], capture_output=True, text=True, timeout=60, **kw)


def dump():
    adb("shell", "uiautomator", "dump", "/sdcard/ui.xml")
    xml = adb("shell", "cat", "/sdcard/ui.xml").stdout
    try:
        return ET.fromstring(xml)
    except ET.ParseError:
        return None


def find(root, text):
    if root is None:
        return None
    wanted = text.lower()
    best = None
    for node in root.iter("node"):
        label = (node.get("text") or "") + "\n" + (node.get("content-desc") or "")
        if wanted in label.lower():
            m = re.match(r"\[(\d+),(\d+)\]\[(\d+),(\d+)\]", node.get("bounds", ""))
            if not m:
                continue
            x1, y1, x2, y2 = map(int, m.groups())
            if x2 <= x1 or y2 <= y1:
                continue
            area = (x2 - x1) * (y2 - y1)
            if best is None or area < best[0]:
                best = (area, (x1 + x2) // 2, (y1 + y2) // 2)
    return best


def screen_size():
    out = adb("shell", "wm", "size").stdout
    sizes = re.findall(r"(\d+)x(\d+)", out)
    w, h = sizes[-1] if sizes else ("1080", "2340")
    return int(w), int(h)


def main():
    mode, text = sys.argv[1], sys.argv[2]
    hit = find(dump(), text)
    if mode == "has":
        print("found" if hit else "missing", text)
        return 0 if hit else 1
    if hit:
        adb("shell", "input", "tap", str(hit[1]), str(hit[2]))
        print("tapped", text, "at", hit[1], hit[2])
        return 0
    if len(sys.argv) >= 5:
        w, h = screen_size()
        x, y = int(w * float(sys.argv[3])), int(h * float(sys.argv[4]))
        adb("shell", "input", "tap", str(x), str(y))
        print("text not found, tapped fallback", text, "at", x, y)
        return 2
    print("text not found", text)
    return 1


if __name__ == "__main__":
    sys.exit(main())
