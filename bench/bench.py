#!/usr/bin/env python3
"""Loads every site in one browser on one platform and writes what took how long.

  bench.py --engine kyanite --platform linux --binary ./kyanite-browser --out r.json
  bench.py --engine chromium --platform linux --out r.json

A page counts as loaded at its last network or script activity before QUIET
seconds without any; the same rule for every browser.
"""
import argparse
import ctypes
import functools
import http.server
import json
import os
import pathlib
import re
import shutil
import signal
import socketserver
import statistics
import subprocess
import sys
import tempfile
import threading
import time

import micro

QUIET, LIMIT, PLAY = 4.0, 45.0, 10.0
# The same identity as Kyanite's, so that sites send everyone the same page.
USER_AGENT = "Mozilla/5.0 (X11; Linux x86_64; rv:162.0) Gecko/20100101 Firefox/162.0"
CONSENT = re.compile("^(reject all|rechazar todo)$", re.I)
PORT = 8765
ACTIVITY = ("nav", "net.headers", "net.body", "parse", "shown", "js.script")
ERROR = re.compile(r"\[js error\]|PANIC|panicked|crash:|overflowed|stopped:|media: |could not|BLOCKED|HTTP [45]\d\d", re.I)
PACKAGE = "dev.kyanite.browser"


def serve(folder):
    class Quiet(http.server.SimpleHTTPRequestHandler):
        def log_message(self, *args):
            pass

    socketserver.ThreadingTCPServer.allow_reuse_address = True
    server = socketserver.ThreadingTCPServer(("127.0.0.1", PORT), functools.partial(Quiet, directory=folder))
    threading.Thread(target=server.serve_forever, daemon=True).start()


def run(*command, **kw):
    return subprocess.run(command, capture_output=True, **kw).stdout


def click(platform, x, y):
    if platform == "linux":
        run("xdotool", "mousemove", str(x), str(y), "click", "1")
    elif platform == "android":
        run("adb", "shell", "input", "tap", str(x), str(y))
    elif platform == "windows":
        user = ctypes.windll.user32
        # The position is inside the window; add where the window is.
        window = user.GetForegroundWindow()
        point = (ctypes.c_long * 2)(x, y)
        user.ClientToScreen(window, point)
        user.SetCursorPos(point[0], point[1])
        user.mouse_event(2, 0, 0, 0, 0)
        user.mouse_event(4, 0, 0, 0, 0)


def audio_peak(seconds=3):
    """The loudest sample the default PulseAudio output played; None if unknown."""
    if not shutil.which("parec"):
        return None
    process = subprocess.Popen(["parec", "-d", "@DEFAULT_MONITOR@", "--format=s16le", "--raw"],
                               stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    time.sleep(seconds)
    process.kill()
    data = process.communicate()[0]
    return max((abs(int.from_bytes(data[i:i + 2], "little", signed=True)) for i in range(0, len(data) - 1, 2)), default=0)


class Kyanite:
    """Starts the browser on an address and reads its timing and log files."""

    def __init__(self, platform, binary):
        self.platform, self.binary = platform, binary
        self.dir = pathlib.Path(tempfile.mkdtemp())
        self.process = None

    def start(self, url, perf=True, dom=False):
        self.stop()
        if self.platform == "android":
            run("adb", "shell", "run-as", PACKAGE, "rm", "-f", "files/perf.jsonl")
            extras = ["--ez", "perf", "true"] if perf else []
            extras += ["--ez", "perfdom", "true"] if dom else []
            run("adb", "shell", "am", "start", "-n", f"{PACKAGE}/.MainActivity", "--es", "url", f"'{url}'", *extras)
            return
        env = dict(os.environ, HOME=str(self.dir), USERPROFILE=str(self.dir), KYANITE_LOG=str(self.dir / "log.txt"))
        (self.dir / "perf.jsonl").unlink(missing_ok=True)
        if perf:
            env["KYANITE_PERF"] = str(self.dir / "perf.jsonl")
        if dom:
            env["KYANITE_PERF_DOM"] = "1"
        self.process = subprocess.Popen([self.binary, url], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                                        start_new_session=True)

    def read(self, name):
        if self.platform == "android":
            return run("adb", "exec-out", "run-as", PACKAGE, "cat", f"files/{name}").decode("utf-8", "replace")
        path = self.dir / name
        return path.read_text("utf-8", "replace") if path.exists() else ""

    def events(self):
        out = []
        for line in self.read("perf.jsonl").splitlines():
            try:
                out.append(json.loads(line))
            except json.JSONDecodeError:
                pass  # half written, or not a timing line
        return out

    def log(self):
        return self.read(".kyanite-browser.log" if self.platform == "android" else "log.txt")

    def alive(self):
        if self.platform == "android":
            return bool(run("adb", "shell", "pidof", PACKAGE).strip())
        return self.process.poll() is None

    def stop(self):
        if self.platform == "android":
            run("adb", "shell", "am", "force-stop", PACKAGE)
        elif self.process:
            # Windows: the parent that writes the log has a child with the window.
            if self.platform == "windows":
                run("taskkill", "/F", "/T", "/PID", str(self.process.pid))
            else:
                # The group: the log-writing parent and the child with the window.
                try:
                    os.killpg(self.process.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
            self.process.wait(timeout=10)
            self.process = None

    def load(self, site):
        self.start(site["url"])
        began = time.time()
        events, crashed = [], False
        while time.time() - began < LIMIT:
            time.sleep(1)
            events = self.events()
            if not self.alive():
                crashed = True
                break
            busy = [e for e in events if e["k"] in ACTIVITY]
            shown = any(e["k"] == "shown" for e in events)
            kinds = [e["k"] for e in events]
            if shown and busy and kinds.count("js.done") >= kinds.count("js.begin"):
                last = max(e["t"] + e["ms"] for e in busy)
                now = max(e["t"] + e["ms"] for e in events)
                # Frames stop on a still page, so the clock also runs on outside.
                if now - last > QUIET * 1000 or time.time() - began > last / 1000 + QUIET + 2:
                    break
        result = self.measure(events)
        result["crashed"] = crashed
        result["missing_apis"] = sorted({e["n"] for e in events if e["k"] == "api.missing"})
        result["settled"] = time.time() - began < LIMIT and not crashed
        if site.get("video") and not crashed:
            result["media"] = self.play()
        log = self.log()
        result["errors"] = [line.strip()[:250] for line in log.splitlines() if ERROR.search(line)]
        result["console"] = [line for line in log.splitlines() if "BENCH " in line]
        self.stop()
        return result

    def dom_calls(self, site):
        """One more load that times every DOM call. Kept apart: timing slows it."""
        self.start(site["url"], dom=True)
        time.sleep(20)
        totals = {}
        for e in self.events():
            for name, (count, ms) in e.get("calls", {}).items():
                total = totals.setdefault(name, [0, 0.0])
                total[0] += count
                total[1] += ms
        self.stop()
        top = sorted(totals.items(), key=lambda kv: -kv[1][1])[:20]
        return [{"call": name, "count": count, "ms": round(ms, 1)} for name, (count, ms) in top]

    def play(self):
        walls = [e for e in self.events() if e["k"] == "consent.at"]
        if walls:
            click(self.platform, int(walls[-1]["x"]), int(walls[-1]["y"]))
            time.sleep(4)
        # The latest position of the first video: the page may have shifted.
        videos = [e for e in self.events() if e["k"] == "video.at"]
        videos = [e for e in videos if e["n"] == videos[0]["n"]][::-1]
        if not videos:
            return {"found": False}
        before = len(self.events())
        click(self.platform, int(videos[0]["x"]), int(videos[0]["y"]))
        time.sleep(PLAY - 3)
        heard = audio_peak() if self.platform == "linux" else (time.sleep(3), None)[1]
        after = self.events()[before:]
        frames = sum(e["k"] == "media.frame" for e in after)
        decoded = [e for e in self.events() if e["k"] == "media.decode"]
        return {"found": True, "frames": frames, "fps": round(frames / PLAY, 1),
                "decoded_sound_peak": max((e.get("peak", 0) for e in decoded), default=0),
                "heard_peak": heard,
                "video_ok": frames > 10, "audio_ok": heard > 100 if heard is not None else
                            frames > 10 and max((e.get("peak", 0) for e in decoded), default=0) > 100}

    def measure(self, events):
        start = next((e["t"] for e in events if e["k"] == "nav"), 0)
        shown = next((e["t"] for e in events if e["k"] == "shown"), None)
        frame = next((e["t"] + e["ms"] for e in events if e["k"] == "frame" and shown is not None and e["t"] >= shown), None)
        busy = [e["t"] + e["ms"] for e in events if e["k"] in ACTIVITY]
        busy += [frame] if frame else []
        totals, counts, spans = {}, {}, []
        for e in events:
            if e["ms"] > 0:
                kind = e["k"] + (f".{e['type']}" if e["k"] == "media.decode" and "type" in e else "")
                totals[kind] = totals.get(kind, 0) + e["ms"]
                counts[kind] = counts.get(kind, 0) + 1
                spans.append({"kind": kind, "name": e["n"], "ms": round(e["ms"], 1), "at": round(e["t"] - start, 1),
                              "bytes": e.get("bytes")})
        net = [e for e in events if e["k"] in ("net.headers", "net.body")]
        edges = sorted([(e["t"], 1) for e in net] + [(e["t"] + e["ms"], -1) for e in net])
        open_now = peak = 0
        covered, since = 0.0, None
        for t, step in edges:
            if open_now == 0:
                since = t
            open_now += step
            peak = max(peak, open_now)
            if open_now == 0:
                covered += t - since
        versions = {}
        for e in net:
            if "version" in e:
                versions[e["version"]] = versions.get(e["version"], 0) + 1
        return {
            "first_content_ms": round(frame - start, 1) if frame else None,
            "complete_ms": round(max(busy) - start, 1) if shown is not None else None,
            "totals_ms": {k: round(v, 1) for k, v in sorted(totals.items(), key=lambda kv: -kv[1])},
            "counts": counts,
            "slowest": sorted(spans, key=lambda s: -s["ms"])[:15],
            "network": {"requests": sum(e["k"] == "net.headers" for e in net), "busy_ms": round(covered, 1),
                        "summed_ms": round(sum(e["ms"] for e in net), 1), "peak_parallel": peak,
                        "bytes": sum(e.get("bytes", 0) for e in net), "versions": versions},
        }


class Playwright:
    """Chromium and Firefox, to compare with."""

    def __init__(self, engine):
        from playwright.sync_api import sync_playwright
        self.engine = engine
        self.playwright = sync_playwright().start()
        options = {"headless": False}
        if engine == "firefox":
            options["firefox_user_prefs"] = {"media.autoplay.default": 0}
        self.browser = getattr(self.playwright, engine).launch(**options)

    def load(self, site):
        context = self.browser.new_context(viewport={"width": 1000, "height": 700}, user_agent=USER_AGENT)
        page = context.new_page()
        errors, console, last, requests = [], [], [time.time()], []
        page.on("pageerror", lambda e: errors.append(f"[js error] {e}"[:250]))
        page.on("console", lambda m: (console if "BENCH " in m.text else errors if m.type == "error" else []).append(m.text[:250]))
        page.on("request", lambda r: last.__setitem__(0, time.time()))

        def done(request):
            last[0] = time.time()
            requests.append(request)

        page.on("requestfinished", done)
        page.on("requestfailed", lambda r: errors.append(f"request failed: {r.url} {r.failure}"[:250]))
        cdp = None
        if self.engine == "chromium":
            cdp = context.new_cdp_session(page)
            cdp.send("Performance.enable")
        began = time.time()
        try:
            page.goto(site["url"], wait_until="load", timeout=LIMIT * 1000)
        except Exception as error:  # a slow or refused page is a result, not a stop
            errors.append(f"load: {error}"[:250])
        loaded = time.time()
        while time.time() - last[0] < QUIET and time.time() - began < LIMIT:
            page.wait_for_timeout(250)
        timing = page.evaluate("""() => { const n = performance.getEntriesByType('navigation')[0] || {};
            const p = performance.getEntriesByName('first-contentful-paint')[0];
            return {fcp: p && p.startTime, dns: n.domainLookupEnd - n.domainLookupStart,
              connect: n.connectEnd - n.connectStart, wait: n.responseStart - n.requestStart,
              download: n.responseEnd - n.responseStart, dom: n.domContentLoadedEventEnd, load: n.loadEventEnd} }""")
        result = {
            "first_content_ms": round(timing["fcp"], 1) if timing["fcp"] else None,
            "complete_ms": round((max(loaded, last[0]) - began) * 1000, 1),
            "navigation_ms": {k: round(v, 1) for k, v in timing.items() if v is not None},
            "network": {"requests": len(requests)}, "errors": errors, "console": console,
            "crashed": False, "settled": time.time() - began < LIMIT,
        }
        if cdp:
            metrics = {m["name"]: m["value"] for m in cdp.send("Performance.getMetrics")["metrics"]}
            result["totals_ms"] = {k: round(metrics.get(k, 0) * 1000, 1) for k in
                                   ("ScriptDuration", "LayoutDuration", "RecalcStyleDuration", "TaskDuration")}
        if site.get("video"):
            result["media"] = self.play(page)
        context.close()
        return result

    def play(self, page):
        video = page.locator("video").first
        try:
            page.get_by_role("button", name=CONSENT).first.click(timeout=3000)
            page.wait_for_timeout(3000)
        except Exception:
            pass  # no cookie wall here
        try:
            video.scroll_into_view_if_needed(timeout=5000)
            if video.evaluate("v => v.paused"):
                video.click(timeout=5000, force=True)
            page.wait_for_timeout((PLAY - 3) * 1000)
            heard = audio_peak()
            state = video.evaluate("""v => ({time: v.currentTime,
                frames: v.getVideoPlaybackQuality().totalVideoFrames,
                dropped: v.getVideoPlaybackQuality().droppedVideoFrames})""")
        except Exception as error:
            return {"found": False, "error": str(error)[:200]}
        return {"found": True, **state, "fps": round(state["frames"] / PLAY, 1), "heard_peak": heard,
                "video_ok": state["time"] > 1, "audio_ok": None if heard is None else heard > 100}


def plain_check(browser, site, platform):
    """Video and sound with no timing log at all, as a person would see it."""
    browser.start(site["url"], perf=False)
    time.sleep(25)
    if platform == "linux":
        run("import", "-window", "root", "/tmp/a.png")
        heard = audio_peak()
        run("import", "-window", "root", "/tmp/b.png")
        differs = subprocess.run(["cmp", "-s", "/tmp/a.png", "/tmp/b.png"]).returncode != 0
        result = {"screen_changes": differs, "heard_peak": heard, "audio_ok": None if heard is None else heard > 100}
    else:
        result = {"screen_changes": None, "audio_ok": None}
    result["alive"] = browser.alive()
    browser.stop()
    return result


def median(runs):
    """One run stands for the site: the one with the median load time."""
    times = [r["complete_ms"] for r in runs if r.get("complete_ms") is not None]
    if not times:
        return runs[-1]
    middle = statistics.median_low(times)
    chosen = next(r for r in runs if r.get("complete_ms") == middle)
    chosen["runs_ms"] = times
    firsts = [r["first_content_ms"] for r in runs if r.get("first_content_ms") is not None]
    if firsts:
        chosen["first_content_ms"] = statistics.median_low(firsts)
    chosen["crashes"] = sum(r["crashed"] for r in runs)
    return chosen


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--engine", choices=["kyanite", "chromium", "firefox"], required=True)
    parser.add_argument("--platform", required=True, help="linux, linux-arm64, windows or android")
    parser.add_argument("--binary")
    parser.add_argument("--out", required=True)
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument("--only", help="comma separated ids")
    args = parser.parse_args()
    platform = args.platform.split("-")[0]

    pages = tempfile.mkdtemp()
    for name, html in micro.pages():
        pathlib.Path(pages, f"{name}.html").write_text(html, encoding="utf-8")
    serve(pages)
    if platform == "android":
        run("adb", "reverse", f"tcp:{PORT}", f"tcp:{PORT}")

    sites = json.loads(pathlib.Path(__file__).with_name("sites.json").read_text())
    sites += [{"id": name, "url": f"http://127.0.0.1:{PORT}/{name}.html", "micro": True} for name, _ in micro.pages()]
    if args.only:
        sites = [s for s in sites if s["id"] in args.only.split(",")]
    browser = Kyanite(platform, args.binary) if args.engine == "kyanite" else Playwright(args.engine)

    results = {}
    for site in sites:
        print(f"{args.engine} {args.platform} {site['id']}", flush=True)
        try:
            results[site["id"]] = median([browser.load(site) for _ in range(args.runs)])
            if args.engine == "kyanite" and not site.get("micro"):
                results[site["id"]]["dom_calls"] = browser.dom_calls(site)
            if site.get("plain") and args.engine == "kyanite":
                results[site["id"]]["without_debug"] = plain_check(browser, site, platform)
        except Exception as error:  # keep the other sites
            results[site["id"]] = {"failed": str(error)[:300], "errors": [f"benchmark: {error}"[:250]]}
        # Written after each site, so a job that times out still has results.
        pathlib.Path(args.out).write_text(json.dumps(
            {"engine": args.engine, "platform": args.platform, "sites": results}, indent=1))


if __name__ == "__main__":
    sys.path.insert(0, str(pathlib.Path(__file__).parent))
    main()
