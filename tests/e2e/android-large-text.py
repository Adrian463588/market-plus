import argparse
import re
import subprocess
import time
from pathlib import Path
from xml.etree import ElementTree


PACKAGE = "com.adriansyahabidin.marketplus"
TAB_LABELS = ("Markets", "Chart", "Research", "Journal", "Settings")
REMOTE_TREE = "/data/local/tmp/marketplus-accessibility.xml"


def bounds(node):
    return tuple(map(int, re.findall(r"\d+", node.get("bounds", ""))))


def main():
    parser = argparse.ArgumentParser(description="Check the Market Plus shell on an isolated Android emulator")
    parser.add_argument("serial", help="ADB device serial, for example RRCN3008VYE")
    parser.add_argument("--allow-physical-device", action="store_true", help="Allow running font scale check on a physical phone while restoring font_scale in finally")
    parser.add_argument("--screenshots", type=Path)
    parser.add_argument("--scale", choices=("1.0", "1.3", "2.0"))
    args = parser.parse_args()
    if not args.serial.startswith("emulator-") and not args.allow_physical_device:
        parser.error("This test temporarily changes system font scale. Pass --allow-physical-device to target a physical handset (e.g. RRCN3008VYE).")

    def adb(*command):
        return subprocess.check_output(["adb", "-s", args.serial, *command], timeout=30)

    def read_shell():
        for _ in range(5):
            try:
                adb("shell", "uiautomator", "dump", REMOTE_TREE)
                root = ElementTree.fromstring(adb("exec-out", "cat", REMOTE_TREE))
                nodes = list(root.iter("node"))
                tabs = [
                    next(node for node in nodes if node.get("content-desc") == f"Open {label} tab")
                    for label in TAB_LABELS
                ]
                badge = next(node for node in nodes if node.get("text") == "Analysis Only")
                return nodes, tabs, badge
            except (StopIteration, subprocess.CalledProcessError, ElementTree.ParseError):
                time.sleep(1)
        raise AssertionError("Expected the English Market Plus shell with all five tabs")

    previous = adb("shell", "settings", "get", "system", "font_scale").decode().strip()
    try:
        for scale in (args.scale,) if args.scale else ("1.0", "1.3", "2.0"):
            adb("shell", "settings", "put", "system", "font_scale", scale)
            adb("shell", "am", "force-stop", PACKAGE)
            adb("shell", "am", "start", "-W", "-n", f"{PACKAGE}/.MainActivity")
            nodes, tabs, badge = read_shell()
            left, top, right, bottom = bounds(tabs[0])
            adb("shell", "input", "tap", str((left + right) // 2), str((top + bottom) // 2))
            nodes, tabs, badge = read_shell()
            if args.screenshots:
                args.screenshots.mkdir(parents=True, exist_ok=True)
                (args.screenshots / f"android-markets-{scale}.png").write_bytes(adb("exec-out", "screencap", "-p"))
            labels = {node.get("text") for node in nodes}
            assert {"Refresh", "+ Symbol"} <= labels, "Markets actions are outside the visible viewport"
            if scale == "2.0":
                tab_rows = {bounds(node)[1] for node in tabs}
                assert len(tab_rows) > 1, "Compact navigation must reflow when the full-size labels cannot fit"
                left, top, right, bottom = bounds(badge)
                assert right - left > bottom - top, "The analysis badge wraps into a tall column"
                search = next(node for node in nodes if node.get("class") == "android.widget.EditText")
                search_left, search_top, search_right, _ = bounds(search)
                x = (search_left + search_right) // 2
                nav_top = min(tab_rows)
                adb("shell", "input", "swipe", str(x), str(nav_top - 40), str(x), str(search_top), "450")
                nodes, _, _ = read_shell()
                assert not any(
                    node.get("class") == "android.widget.EditText" and bounds(node)[1] >= search_top
                    for node in nodes
                ), "The Markets controls must scroll to leave room for catalog results at 200%"
            print(f"PASS: {scale} font scale, all navigation targets and Markets actions visible", flush=True)
    finally:
        if previous == "null":
            adb("shell", "settings", "delete", "system", "font_scale")
        else:
            adb("shell", "settings", "put", "system", "font_scale", previous)


if __name__ == "__main__":
    main()
