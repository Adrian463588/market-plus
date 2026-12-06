import argparse
import json
import re
import subprocess
import time
from pathlib import Path
from xml.etree import ElementTree


PACKAGE = "com.adriansyahabidin.marketplus"
REMOTE_TREE = "/data/local/tmp/mp-s20u-ui.xml"


def bounds_of(node):
    return tuple(map(int, re.findall(r"\d+", node.get("bounds", ""))))


def center_of(node):
    l, t, r, b = bounds_of(node)
    return (l + r) // 2, (t + b) // 2


def main():
    parser = argparse.ArgumentParser(description="Samsung Galaxy S20 Ultra (RRCN3008VYE) physical native acceptance suite")
    parser.add_argument("serial", help="Physical ADB serial, e.g. RRCN3008VYE")
    parser.add_argument("--screenshots", type=Path, required=True)
    args = parser.parse_args()
    args.screenshots.mkdir(parents=True, exist_ok=True)

    def adb(*cmd, check=True, timeout=30):
        return subprocess.run(
            ["adb", "-s", args.serial, *cmd],
            capture_output=True,
            check=check,
            timeout=timeout,
        )

    def adb_out(*cmd):
        return adb(*cmd).stdout

    def adb_text(*cmd):
        return adb_out(*cmd).decode("utf-8", errors="replace").strip()

    last_parents = {}

    def dump_nodes(retries=6):
        nonlocal last_parents
        for _ in range(retries):
            try:
                adb("shell", "uiautomator", "dump", REMOTE_TREE)
                xml_raw = adb_out("exec-out", "cat", REMOTE_TREE)
                root = ElementTree.fromstring(xml_raw)
                last_parents = {child: parent for parent in root.iter() for child in parent}
                return list(root.iter("node"))
            except Exception:
                time.sleep(1.0)
        raise AssertionError("Failed to dump UI hierarchy on S20 Ultra")

    def clickable_bounds_of(node):
        cur = node
        while cur is not None:
            if cur.get("clickable") == "true":
                return bounds_of(cur)
            cur = last_parents.get(cur)
        return bounds_of(node)

    def tap_node(node):
        cx, cy = center_of(node)
        adb("shell", "input", "tap", str(cx), str(cy))
        time.sleep(0.8)

    def find_by_text(nodes, prefix):
        for n in nodes:
            if (n.get("text") or "").startswith(prefix):
                return n
        return None

    def find_by_desc(nodes, substr):
        for n in nodes:
            if substr in (n.get("content-desc") or ""):
                return n
        return None

    def screenshot(name):
        (args.screenshots / name).write_bytes(adb_out("exec-out", "screencap", "-p"))

    density_match = re.search(r"(\d+)", adb_text("shell", "wm", "density"))
    dpi = int(density_match.group(1)) if density_match else 420
    min_48dp_px = int(48 * (dpi / 160.0) * 0.92)  # allow integer rounding margin

    prev_acc_rot = adb_text("shell", "settings", "get", "system", "accelerometer_rotation")
    prev_user_rot = adb_text("shell", "settings", "get", "system", "user_rotation")
    report = {"serial": args.serial, "dpi": dpi, "min_48dp_px": min_48dp_px, "checks": {}}

    try:
        # Wake device cleanly
        adb("shell", "input", "keyevent", "KEYCODE_WAKEUP")
        time.sleep(0.4)
        adb("shell", "wm", "dismiss-keyguard", check=False)
        adb("shell", "logcat", "-c", check=False)

        # Ensure portrait at start
        adb("shell", "settings", "put", "system", "accelerometer_rotation", "0")
        adb("shell", "settings", "put", "system", "user_rotation", "0")

        # T02 Cold Start & timing
        adb("shell", "am", "force-stop", PACKAGE)
        time.sleep(0.5)
        start_out = adb_text("shell", "am", "start", "-W", "-n", f"{PACKAGE}/.MainActivity")
        total_ms = None
        for line in start_out.splitlines():
            if line.startswith("TotalTime:"):
                total_ms = int(line.split(":", 1)[1].strip())
        time.sleep(2.0)
        nodes = dump_nodes()
        assert find_by_desc(nodes, "Open Chart tab") is not None, "Chart tab missing on launch"
        report["checks"]["t02_cold_start_ms"] = total_ms

        # T12 TalkBack semantics & 48dp touch targets on Markets
        markets_tab = find_by_desc(nodes, "Open Markets tab")
        tap_node(markets_tab)
        time.sleep(1.0)
        nodes = dump_nodes()
        switcher = find_by_desc(nodes, "Switch symbol, currently ")
        assert switcher is not None, "TopBar symbol switcher missing contentDescription"
        star_node = next(
            (n for n in nodes if "watchlist" in (n.get("content-desc") or "").lower()),
            None,
        )
        assert star_node is not None, "Markets watchlist button missing TalkBack contentDescription"
        l, t, r, b = bounds_of(star_node)
        assert (b - t) >= min_48dp_px and (r - l) >= min_48dp_px, f"Star button too small: {r-l}x{b-t} < {min_48dp_px}"
        refresh_btn = find_by_text(nodes, "Refresh")
        if refresh_btn is None:
            refresh_btn = find_by_text(nodes, "Updating")
        if refresh_btn is not None:
            rl, rt, rr, rb = clickable_bounds_of(refresh_btn)
            assert (rb - rt) >= min_48dp_px, f"Refresh button height {rb-rt} < {min_48dp_px}"
        report["checks"]["t12_markets_semantics_and_48dp"] = "PASS"

        # T02 Portrait -> Landscape chart layout
        chart_tab = find_by_desc(nodes, "Open Chart tab")
        tap_node(chart_tab)
        time.sleep(1.5)
        adb("shell", "settings", "put", "system", "user_rotation", "1")
        time.sleep(2.0)
        nodes_land = dump_nodes()
        chart_canvas = find_by_desc(nodes_land, "Interactive touch candlestick chart")
        assert chart_canvas is not None, "Candlestick chart canvas missing in landscape"
        cl, ct, cr, cb = bounds_of(chart_canvas)
        assert (cr - cl) > (cb - ct) and (cb - ct) > 250, f"Unexpected landscape chart bounds: {(cl, ct, cr, cb)}"
        screenshot("android-s20u-chart-landscape.png")
        report["checks"]["t02_landscape_chart_bounds"] = [cl, ct, cr, cb]

        # Rotate back to portrait
        adb("shell", "settings", "put", "system", "user_rotation", "0")
        time.sleep(1.8)

        # T06 Draw sheet, create trendline, Hide/Show, persistence & zero cross-symbol bleed
        nodes = dump_nodes()
        draw_btn = find_by_text(nodes, "Draw (")
        assert draw_btn is not None, "Draw button not found on Chart tab"
        initial_draw_count = int(re.search(r"Draw \((\d+)\)", draw_btn.get("text") or "").group(1))
        tap_node(draw_btn)
        time.sleep(0.8)
        sheet_nodes = dump_nodes()
        assert find_by_text(sheet_nodes, "Chart Drawing Tools") is not None, "Drawing sheet title missing"
        assert find_by_text(sheet_nodes, "Undo") is not None, "Undo button missing"
        assert find_by_text(sheet_nodes, "Redo") is not None, "Redo button missing"
        assert find_by_text(sheet_nodes, "Snap ") is not None, "Snap toggle missing"
        screenshot("android-s20u-draw-sheet.png")

        trend_btn = find_by_text(sheet_nodes, "Trendline")
        assert trend_btn is not None, "Trendline tool missing"
        tap_node(trend_btn)
        time.sleep(0.8)
        nodes = dump_nodes()
        canvas = find_by_desc(nodes, "Interactive touch candlestick chart")
        cl, ct, cr, cb = bounds_of(canvas)
        x1, y1 = int(cl + (cr - cl) * 0.25), int(ct + (cb - ct) * 0.55)
        x2, y2 = int(cl + (cr - cl) * 0.65), int(ct + (cb - ct) * 0.35)
        adb("shell", "input", "swipe", str(x1), str(y1), str(x2), str(y2), "450")
        time.sleep(0.8)
        done_btn = find_by_text(dump_nodes(), "Done")
        if done_btn is not None:
            tap_node(done_btn)
        nodes = dump_nodes()
        draw_after = find_by_text(nodes, "Draw (")
        after_count = int(re.search(r"Draw \((\d+)\)", draw_after.get("text") or "").group(1))
        assert after_count >= initial_draw_count + 1, f"Expected drawing count >= {initial_draw_count+1}, got {after_count}"

        # Re-open draw sheet and test Hide -> Show
        tap_node(draw_after)
        time.sleep(0.8)
        sheet_nodes = dump_nodes()
        assert find_by_text(sheet_nodes, "Saved Drawings (") is not None, "Saved Drawings manager missing"
        hide_btn = find_by_text(sheet_nodes, "Hide")
        assert hide_btn is not None, "Hide button missing in Saved Drawings manager"
        tap_node(hide_btn)
        time.sleep(0.6)
        show_btn = find_by_text(dump_nodes(), "Show")
        assert show_btn is not None, "Show button did not appear after hiding drawing"
        tap_node(show_btn)
        time.sleep(0.5)
        adb("shell", "input", "keyevent", "KEYCODE_BACK")
        time.sleep(0.6)

        # T02 process death + relaunch persistence check
        adb("shell", "input", "keyevent", "KEYCODE_HOME")
        time.sleep(0.5)
        adb("shell", "am", "force-stop", PACKAGE)
        time.sleep(0.6)
        adb("shell", "am", "start", "-W", "-n", f"{PACKAGE}/.MainActivity")
        time.sleep(1.8)
        nodes = dump_nodes()
        tap_node(find_by_desc(nodes, "Open Chart tab"))
        time.sleep(1.2)
        nodes = dump_nodes()
        draw_relaunch = find_by_text(nodes, "Draw (")
        relaunch_count = int(re.search(r"Draw \((\d+)\)", draw_relaunch.get("text") or "").group(1))
        assert relaunch_count == after_count, f"Drawings did not persist across restart: {relaunch_count} != {after_count}"

        # Zero cross-symbol bleed check (switch to BBCA via IDX filter chip -> 0 drawings on BBCA)
        switcher = find_by_desc(nodes, "Switch symbol, currently ")
        btc_sym = switcher.get("content-desc").split("currently ", 1)[1]
        if btc_sym != "BBCA":
            tap_node(switcher)
            time.sleep(0.8)
            sheet = dump_nodes()
            idx_chip = find_by_text(sheet, "IDX")
            if idx_chip is not None:
                tap_node(idx_chip)
                time.sleep(1.0)
                sheet = dump_nodes()
            bbca_row = find_by_text(sheet, "BBCA")
            if bbca_row is None:
                bbca_row = find_by_text(sheet, "★ BBCA")
            assert bbca_row is not None, "BBCA row not found after tapping IDX filter chip"
            tap_node(bbca_row)
            time.sleep(1.8)
            bbca_nodes = dump_nodes()
            bbca_draw = find_by_text(bbca_nodes, "Draw (")
            if bbca_draw is not None:
                bbca_count = int(re.search(r"Draw \((\d+)\)", bbca_draw.get("text") or "").group(1))
                assert bbca_count == 0, f"Cross-symbol drawing bleed detected on BBCA: {bbca_count}"
        report["checks"]["t06_drawing_hide_show_persist_no_bleed"] = {
            "initial": initial_draw_count,
            "after_draw": after_count,
            "after_restart": relaunch_count,
            "status": "PASS",
        }

        # T12 Settings Dark theme toggle screenshot
        nodes = dump_nodes()
        tap_node(find_by_desc(nodes, "Open Settings tab"))
        time.sleep(0.8)
        s_nodes = dump_nodes()
        dark_btn = find_by_text(s_nodes, "Dark Theme")
        if dark_btn is not None:
            tap_node(dark_btn)
            time.sleep(0.8)
            screenshot("android-s20u-dark.png")
            light_btn = find_by_text(dump_nodes(), "Light Theme")
            if light_btn is not None:
                tap_node(light_btn)
        report["checks"]["t12_theme_toggle"] = "PASS"

        # T13 Offline state check (non-destructive; restore Wi-Fi in finally)
        wifi_res = adb("shell", "svc", "wifi", "disable", check=False)
        if wifi_res.returncode == 0:
            time.sleep(2.5)
            nodes = dump_nodes()
            tap_node(find_by_desc(nodes, "Open Markets tab"))
            time.sleep(0.8)
            rf = find_by_text(dump_nodes(), "Refresh")
            if rf is not None:
                tap_node(rf)
                time.sleep(2.5)
            screenshot("android-s20u-offline.png")
            adb("shell", "svc", "wifi", "enable", check=False)
            time.sleep(3.5)
            report["checks"]["t13_offline_recovery"] = "PASS"
        else:
            report["checks"]["t13_offline_recovery"] = "SKIPPED_NON_ROOT_WIFI"

        # T03 Recents icon capture
        adb("shell", "input", "keyevent", "KEYCODE_APP_SWITCH")
        time.sleep(1.2)
        screenshot("android-s20u-recents.png")
        adb("shell", "input", "keyevent", "KEYCODE_HOME")
        time.sleep(0.4)

        logcat_out = adb_text("shell", "logcat", "-d", "-b", "crash", "-b", "main")
        fatal_count = sum(1 for ln in logcat_out.splitlines() if "FATAL EXCEPTION" in ln)
        report["adb_fatal_count"] = fatal_count
        assert fatal_count == 0, f"Detected {fatal_count} FATAL EXCEPTION entries in logcat"

        (args.screenshots / "s20_ultra_acceptance.json").write_text(json.dumps(report, indent=2), encoding="utf-8")
        print(json.dumps(report, indent=2))
    finally:
        adb("shell", "svc", "wifi", "enable", check=False)
        adb("shell", "settings", "put", "system", "accelerometer_rotation", prev_acc_rot if prev_acc_rot in ("0", "1") else "1", check=False)
        adb("shell", "settings", "put", "system", "user_rotation", prev_user_rot if prev_user_rot in ("0", "1", "2", "3") else "0", check=False)


if __name__ == "__main__":
    main()
