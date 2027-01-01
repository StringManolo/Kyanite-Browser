#!/usr/bin/env python3
"""report.py <results folder> <output folder> [previous results.json]"""
import collections
import json
import pathlib
import re
import sys

OTHERS = ("chromium", "firefox")


def load(folder):
    data = {}
    for path in sorted(pathlib.Path(folder).rglob("*.json")):
        result = json.loads(path.read_text())
        data[f"{result['platform']}/{result['engine']}"] = result["sites"]
    return data


def ms(value):
    return "n/a" if value is None else f"{value:,.0f} ms"


def compare(ours, theirs, name):
    if not ours or not theirs:
        return "n/a"
    if ours >= theirs:
        return f"{(ours / theirs - 1) * 100:.0f}% slower than {name}"
    return f"{(theirs / ours - 1) * 100:.0f}% faster than {name}"


def table(head, rows):
    out = ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    out += ["| " + " | ".join(str(c).replace("|", "\\|").replace("\n", " ") for c in row) + " |" for row in rows]
    return "\n".join(out) + "\n"


def normal(error):
    """The same error on another run: numbers and query strings differ."""
    return re.sub(r"\d+", "N", re.sub(r"\?\S*", "", error))


def errors_of(data):
    return {(key, site, normal(e)) for key, sites in data.items() if key.endswith("/kyanite")
            for site, r in sites.items() for e in r.get("errors", [])}


def report(data, previous):
    out = ["# Kyanite Browser: performance and errors", "",
           "A load is complete at the last network or script activity before 4 s of quiet. "
           "Times are the median of the runs. Public sites change and CI machines vary, "
           "so compare trends and large gaps, not small differences.",
           "", "Chromium and Firefox run on the Linux runner of the same architecture; for Windows and "
           "Android they are a reference from another machine, not a like for like comparison.", ""]
    platforms = sorted({k.split("/")[0] for k in data if k.endswith("/kyanite")})
    for platform in platforms:
        mine = data[f"{platform}/kyanite"]
        host = platform if f"{platform}/chromium" in data else "linux"
        out += [f"## {platform}", "", "### Load times", ""]
        rows = []
        for site, r in mine.items():
            if site.startswith(("css-", "layout-", "js-", "dom-")):
                continue
            theirs = {b: data.get(f"{host}/{b}", {}).get(site, {}) for b in OTHERS}
            rows.append([site, ms(r.get("first_content_ms")), ms(r.get("complete_ms")),
                         *[ms(theirs[b].get("complete_ms")) for b in OTHERS],
                         # A page still busy at the limit has no load time to compare with.
                         *[compare(r.get("complete_ms"), theirs[b].get("complete_ms"), b.title())
                           if r.get("settled") and theirs[b].get("settled") else "not comparable" for b in OTHERS],
                         "CRASH" if r.get("crashes") or r.get("crashed") or r.get("failed") else
                         "ok" if r.get("settled") else "still busy at the limit"])
        out.append(table(["site", "Kyanite first content", "Kyanite complete", "Chromium", "Firefox",
                          "vs Chromium", "vs Firefox", "state"], rows))

        out += ["### CSS, layout, JavaScript and DOM tests", "",
                "Script tests use the time the page itself measured; the rest use load time.", ""]
        rows = []
        for site, r in mine.items():
            if not site.startswith(("css-", "layout-", "js-", "dom-")):
                continue

            def value(result):
                for line in result.get("console", []):
                    found = re.search(r"BENCH \S+ ([\d.]+)", line)
                    if found:
                        return float(found[1])
                return None if site.startswith(("js-", "dom-")) else result.get("complete_ms")

            ours = value(r)
            theirs = [value(data.get(f"{host}/{b}", {}).get(site, {})) for b in OTHERS]
            ratio = ours / theirs[0] if ours and theirs[0] else 0
            rows.append((ratio, [site, ms(ours), *map(ms, theirs), compare(ours, theirs[0], "Chromium"),
                                 compare(ours, theirs[1], "Firefox")]))
        out.append(table(["test (worst first)", "Kyanite", "Chromium", "Firefox", "vs Chromium", "vs Firefox"],
                         [row for _, row in sorted(rows, key=lambda x: -x[0])]))

        out += ["### Where Kyanite's time goes", "",
                "`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download "
                "including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so "
                "sums can exceed the load time.", ""]
        totals = collections.Counter()
        for r in mine.values():
            totals.update(r.get("totals_ms", {}))
        out.append(table(["step, all sites", "total"], [[k, ms(v)] for k, v in totals.most_common()]))
        for site, r in mine.items():
            if site.startswith(("css-", "layout-", "js-", "dom-")) or "totals_ms" not in r:
                continue
            net = r["network"]
            out += [f"<details><summary>{site}: {ms(r.get('complete_ms'))}</summary>", "",
                    f"{net['requests']} requests, {net['bytes'] / 1024:,.0f} KiB decoded, up to {net['peak_parallel']} "
                    f"at once; network busy {ms(net['busy_ms'])}, summed {ms(net['summed_ms'])}; "
                    f"protocols {net['versions']}.", "",
                    table(["step", "total", "times"], [[k, ms(v), r["counts"][k]] for k, v in r["totals_ms"].items()]),
                    table(["slowest", "took", "started at", "what"],
                          [[s["kind"], ms(s["ms"]), ms(s["at"]), s["name"][:110]] for s in r["slowest"]]),
                    table(["DOM call (separate, slower run)", "times", "took"],
                          [[c["call"], c["count"], ms(c["ms"])] for c in r.get("dom_calls", [])]),
                    "missing APIs the scripts mention: " + (", ".join(r.get("missing_apis", [])) or "none"), "",
                    "</details>", ""]

        media = []
        for key, sites in data.items():
            if key.startswith(platform + "/"):
                for site, r in sites.items():
                    for label, m in (("with debug", r.get("media")), ("without debug", r.get("without_debug"))):
                        if m:
                            media.append([site, key.split("/")[1], label,
                                          m.get("video_ok", m.get("screen_changes")), m.get("audio_ok"),
                                          m.get("fps", "n/a"), m.get("found", m.get("alive"))])
        if media:
            out += ["### Video and sound", "", "Without debug, video is judged by whether the screen changes, "
                    "which an advert or animation also does. `None` means not measurable there.", "",
                    table(["site", "browser", "run", "video", "audio", "fps", "found or alive"], media)]

        out += ["### Errors", ""]
        counts = []
        for site, r in mine.items():
            found = collections.Counter(normal(e) for e in r.get("errors", []))
            if found:
                counts.append((site, found))
        out.append(table(["site", "errors", "distinct", "in Chromium", "in Firefox"],
                         [[s, sum(c.values()), len(c), *[len(data.get(f"{host}/{b}", {}).get(s, {}).get("errors", []))
                                                          for b in OTHERS]] for s, c in counts]))
        for site, found in counts:
            lines = "\n".join(f"{n} x {e}" for e, n in found.most_common(30))
            out += [f"<details><summary>{site}</summary>", "", "```", lines.replace("```", "'''"), "```", "</details>", ""]

    codecs = sorted(pathlib.Path(sys.argv[1]).rglob("codecs*.txt"))
    for path in codecs:
        out += [f"## Compression speed ({path.stem})", "", "The same decoder libraries the browser uses, "
                "on 4 MiB of HTML-like text. Requests are not compressed by any browser tested.", "",
                "```", path.read_text().strip(), "```", ""]

    if previous:
        now, before = errors_of(data), errors_of(previous)
        # Only what ran both times can be new or fixed.
        ran = {(k, s) for k, sites in data.items() for s in sites} & {(k, s) for k, sites in previous.items() for s in sites}
        new = sorted(e for e in now - before if e[:2] in ran)
        fixed = sorted(e for e in before - now if e[:2] in ran)
        change = ["## Since the previous report", "", f"{len(new)} new errors, {len(fixed)} gone.", ""]
        rows = []
        for key, sites in data.items():
            for site, r in sites.items():
                old = previous.get(key, {}).get(site, {}).get("complete_ms")
                if key.endswith("/kyanite") and old and r.get("complete_ms") and abs(r["complete_ms"] / old - 1) > 0.1:
                    rows.append([key.split("/")[0], site, ms(old), ms(r["complete_ms"]),
                                 f"{(r['complete_ms'] / old - 1) * 100:+.0f}%"])
        if rows:
            change.append(table(["platform", "site", "before", "now", "change over 10%"], rows))
        for label, items in (("New errors", new), ("Gone", fixed)):
            if items:
                change += [f"### {label}", "", "```", *[f"{k} {s}: {e}" for k, s, e in items[:100]], "```", ""]
        out[5:5] = change
    return "\n".join(out) + "\n"


def main():
    folder, target = sys.argv[1], pathlib.Path(sys.argv[2])
    data = load(folder)
    previous = None
    if len(sys.argv) > 3 and pathlib.Path(sys.argv[3]).exists():
        previous = json.loads(pathlib.Path(sys.argv[3]).read_text())
    target.mkdir(parents=True, exist_ok=True)
    (target / "REPORT.md").write_text(report(data, previous), encoding="utf-8")
    (target / "results.json").write_text(json.dumps(data, indent=1))


if __name__ == "__main__":
    main()
