#!/usr/bin/env python3
"""Gear compendium: one chapter per kind of gear, with original write-ups (rules summaries in our own words, never the
books' text), a link to the book page for each item, and the chapter's tables at the end. HTML, printed to PDF by
headless Chrome into ../../target/compendium/.

    python3 build_compendium.py            # all chapters
"""
import html, json, os, re, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
TOP = os.path.abspath(os.path.join(HERE, "..", ".."))
OUT = os.path.join(TOP, "target", "compendium")
sys.path.insert(0, HERE)
from books import BOOKS
from fmt import *
import ch_matrix, ch_cyberware, ch_bioware, ch_rest, ch_drugs, ch_hand, ch_hand2

CHAPTERS = [ch_matrix, ch_cyberware, ch_bioware] + ch_rest.CHAPTERS

DATA = json.load(open(os.path.join(TOP, "shared", "sr6data.json")))
GEAR = DATA["gear"]








def source(g, link=True):
    book = BOOKS.get(g["src"])
    if not book or not g.get("page"): return html.escape(g["src"])
    name = f"{book[2]} p.{g['page']}"
    if not link: return name
    # relative to target/compendium/: the books sit in the top folder
    href = "../../" + book[0].replace(" ", "%20").replace("&", "%26") + f"#page={int(g['page']) + book[1]}"
    return f'<a href="{href}">{html.escape(name)}</a>'














# columns per kind of section: (header, function)
COLS = {
    "Commlinks": [("Device Rating", lambda g: stat(g, r"Device Rating (\d+)")), ("D/F", lambda g: stat(g, r"D/F (\d+/\d+)")),
                  ("Program slots", lambda g: stat(g, r"Programs (\d+)", r"(\d+) active program slot"))],
    "Cyberdecks": [("Device Rating", lambda g: stat(g, r"Device Rating (\d+)")), ("A/S", lambda g: stat(g, r"A/S (\d+/\d+)", r"Attributes (\d+/\d+)")),
                   ("D/F", lambda g: stat(g, r"Attributes \d+/\d+, Attributes (\d+/\d+)")),
                   ("Program slots", lambda g: stat(g, r"Programs (\d+)", r"Active Program (\d+)"))],
    "Components": [("Core slots", lambda g: stat(g, r"Core Slots ([^,]+)"))],
}
SECTION_COLS = {"Commlinks": "Commlinks", "Dataterms": "Commlinks", "Cyberdecks": "Cyberdecks", "Custom Cyberdeck Components": "Components"}


THIN = {}          # chapter -> items whose composed entry had only the basics


def chapter_html(ch, num):
    out = [f'<section class="chapter"><div class="chapnum">Chapter {num}</div><h1>{html.escape(ch.TITLE)}</h1>',
           f'<div class="intro"><p>{ch.INTRO}</p></div><div class="body">']
    tables = []
    missing = []
    for title, pick in ch.SECTIONS:
        items = sorted([g for g in GEAR if pick(g)], key=getattr(ch, "SORT", natural))
        if not items: continue
        out.append(f"<h2>{html.escape(title)}</h2>")
        if title in ch.SECTION_INTRO: out.append(f'<p class="sintro">{ch.SECTION_INTRO[title]}</p>')
        for g in items:
            text = ch.ENTRIES.get(g["name"])
            if text is None and hasattr(ch, "COMPOSE"):
                text, thin = ch.COMPOSE(g)
                if thin: THIN.setdefault(ch.TITLE, []).append(g["name"])
            if text is None: missing.append(g["name"]); text = "<i>(no write-up yet)</i>"
            out.append(f'<div class="entry"><h3>{html.escape(g["name"])}</h3><p>{text}</p>'
                       f'<div class="src">{source(g)}</div></div>')
        cols = ch.COLS[title] if hasattr(ch, "COLS") and title in ch.COLS else getattr(ch, "DEFAULT_COLS", COLS.get(SECTION_COLS.get(title, ""), []))
        head = "".join(f"<th>{h}</th>" for h in ["Item"] + [c[0] for c in cols] + ["Avail", "Cost", "Source"])
        rows = "".join("<tr>" + f"<td class='n'>{html.escape(g['name'])}</td>" + "".join(f"<td>{html.escape(str(f(g)))}</td>" for _, f in cols)
                       + f"<td>{avail_text(g)}</td><td class='r'>{cost_text(g)}</td><td class='s'>{source(g)}</td></tr>" for g in items)
        tables.append(f'<div class="tbl"><div class="tcap">{html.escape(title)}</div><table><thead><tr>{head}</tr></thead><tbody>{rows}</tbody></table></div>')
    out.append("</div>")
    out.append(f'<div class="tables"><h2 class="th">{html.escape(ch.TITLE)} Tables</h2>{"".join(tables)}</div></section>')
    return "".join(out), missing


CSS = """
@page { size: A4; margin: 16mm 14mm 18mm 14mm;
        @bottom-center { content: counter(page); font: 9pt 'DejaVu Sans', sans-serif; color: #666; } }
body { font: 9.6pt/1.38 'DejaVu Serif', Georgia, serif; color: #1a1a1a; margin: 0; }
.cover { height: 250mm; display: flex; flex-direction: column; justify-content: center; text-align: center; page-break-after: always; }
.cover h1 { font: 700 34pt 'DejaVu Sans', sans-serif; letter-spacing: .04em; margin: 0; color: #12303d; }
.cover p { font: 11pt 'DejaVu Sans', sans-serif; color: #555; }
.toc { page-break-after: always; } .toc h2 { font: 700 18pt 'DejaVu Sans', sans-serif; color: #12303d; }
.toc a { color: #1a1a1a; text-decoration: none; } .toc li { margin: 4pt 0; font: 11pt 'DejaVu Sans', sans-serif; }
.chapter { page-break-before: always; }
.chapnum { font: 600 9pt 'DejaVu Sans', sans-serif; letter-spacing: .25em; text-transform: uppercase; color: #b5462d; }
h1 { font: 700 26pt 'DejaVu Sans', sans-serif; color: #12303d; margin: 2pt 0 8pt; border-bottom: 3pt solid #b5462d; padding-bottom: 4pt; }
.intro { font-size: 10pt; column-count: 2; column-gap: 7mm; margin-bottom: 6pt; }
.intro p:first-child { margin-top: 0; }
.body { column-count: 2; column-gap: 7mm; column-fill: auto; }
h2 { font: 700 13pt 'DejaVu Sans', sans-serif; color: #fff; background: #12303d; padding: 3pt 6pt; margin: 10pt 0 5pt;
     text-transform: uppercase; letter-spacing: .05em; break-after: avoid; column-span: none; }
.sintro { font-style: italic; margin: 0 0 6pt; }
.entry { break-inside: avoid; margin-bottom: 7pt; }
h3 { font: 700 10pt 'DejaVu Sans', sans-serif; text-transform: uppercase; color: #b5462d; margin: 0 0 1pt; letter-spacing: .03em; }
.entry p { margin: 0; text-align: justify; hyphens: auto; }
.src { font: 7.5pt 'DejaVu Sans', sans-serif; color: #666; text-align: right; }
a { color: #1d5f7a; text-decoration: none; }
.tables { page-break-before: always; }
.th { background: #b5462d; }
.tbl { break-inside: avoid; margin: 0 0 10pt; }
.tcap { font: 700 9.5pt 'DejaVu Sans', sans-serif; text-transform: uppercase; color: #12303d; letter-spacing: .05em; margin: 6pt 0 2pt; }
table { width: 100%; border-collapse: collapse; font: 8pt 'DejaVu Sans', sans-serif; }
th { background: #12303d; color: #fff; text-align: left; padding: 3pt 4pt; font-weight: 600; text-transform: uppercase; font-size: 7pt; letter-spacing: .04em; }
td { padding: 2.2pt 4pt; border-bottom: .5pt solid #d6dde0; }
tbody tr:nth-child(even) td { background: #eef3f5; }
td.n { font-weight: 600; } td.r { text-align: right; white-space: nowrap; } td.s { font-size: 7pt; white-space: nowrap; }
"""


def main():
    os.makedirs(OUT, exist_ok=True)
    parts, toc, missing = [], [], []
    for i, ch in enumerate(CHAPTERS, 1):
        h, miss = chapter_html(ch, i)
        parts.append(h)
        toc.append(f"<li>Chapter {i}: {html.escape(ch.TITLE)}</li>")
        missing += miss
    doc = (f"<!doctype html><html><head><meta charset='utf-8'><title>Shadowrun 6E Gear Compendium</title><style>{CSS}</style></head><body>"
           "<div class='cover'><h1>SHADOWRUN 6E<br>GEAR COMPENDIUM</h1><p>Every piece of gear from the books, chapter by chapter.<br>"
           "Write-ups are summaries; the full text is in the book linked under each item.</p><p>For personal use with your own books.</p></div>"
           f"<div class='toc'><h2>Contents</h2><ul>{''.join(toc)}</ul></div>{''.join(parts)}</body></html>")
    hp = os.path.join(OUT, "gear_compendium.html")
    open(hp, "w").write(doc)
    pdf = os.path.join(OUT, "Shadowrun 6E - Gear Compendium.pdf")
    subprocess.run(["google-chrome", "--headless=new", "--disable-gpu", "--no-pdf-header-footer", f"--print-to-pdf={pdf}", "file://" + hp],
                   check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    print(pdf)
    if missing: print(f"{len(missing)} items without a write-up:", ", ".join(missing))
    for t, l in THIN.items(): print(f"  {t}: {len(l)} entries built from basic stats only")


if __name__ == "__main__":
    main()
