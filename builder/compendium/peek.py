#!/usr/bin/env python3
"""Research helper (output to a scratch file, never into the compendium): for each item of the given areas, the start
of the book text after its name on its page, so a write-up can be checked against the rules.

    python3 peek.py OUTFILE AREA [AREA ...]
"""
import json, os, re, subprocess, sys
from functools import lru_cache
HERE = os.path.dirname(os.path.abspath(__file__))
TOP = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
from books import BOOKS

@lru_cache(maxsize=None)
def page_text(pdf, n):
    r = subprocess.run(["pdftotext", "-f", str(n), "-l", str(n), os.path.join(TOP, pdf), "-"], capture_output=True, text=True)
    return re.sub(r"\s+", " ", r.stdout)

def snippet(g, n=int(os.environ.get("PEEK_N", "420"))):
    b = BOOKS.get(g["src"])
    if not b or not g.get("page"): return "(no page)"
    p = int(g["page"]) + b[1]
    text = page_text(b[0], p) + " " + page_text(b[0], p + 1)
    name = re.escape(g["name"].split(" (")[0].split(",")[0])
    hits = [m.start() for m in re.finditer(name, text, re.I)]
    if not hits: return "(name not found on page)"
    # prefer a hit followed by prose (not a table row of numbers)
    best = max(hits, key=lambda i: sum(c.isalpha() for c in text[i:i + 200]))
    return text[best:best + n]

out, areas = sys.argv[1], sys.argv[2:]
d = json.load(open(os.path.join(TOP, "shared", "sr6data.json")))
with open(out, "w") as f:
    for g in d["gear"]:
        if g["area"] in areas:
            f.write(f"## {g['name']} | {g['area']} | {g['cat']}/{g['sub']} | {g['src']} p.{g['page']} | R{g['rmin']}-{g['rmax']} ess {g['ess']}+{g['ess_r']}R cap {g['cap']} | {g['stats'][:160]}\n{snippet(g)}\n\n")
