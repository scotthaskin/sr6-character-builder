"""Find the printed page of each spell, adept power, complex form and martial arts style in the rulebooks, for the data
kinds that have none (gear and qualities have their pages already). Writes builder/item_pages.json: {kind: {name: page}}
(page numbers only: facts, no book text); export_data.py adds them to shared/sr6data.json as "page".

Usage (from builder/, with your own rulebook PDFs in the top folder):  python3 find_pages.py
Needs pdftotext and pdfinfo (poppler-utils). A book is recognised by the title stored in its PDF, like the app does.
"""
import glob, json, os, re, subprocess

TOP = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
HERE = os.path.dirname(os.path.abspath(__file__))
# our book name -> words in the PDF's stored title (all must appear), and the PDF page of printed page 1 minus 1
BOOKS = {"Core (HK)": (["core rulebook", "hong kong"], 1), "Companion": (["sixth world companion"], 1),
         "Street Wyrd": (["street wyrd"], 1), "Hack & Slash": (["hack", "slash"], 1), "Deadly Arts": (["deadly arts"], 1),
         "Firing Squad": (["firing squad"], 1), "Deus ex Arcana": (["deus ex arcana"], 1),
         "Smooth Operations": (["smooth operations"], 1), "Shoot Straight": (["shoot straight"], 1),
         "Power Plays": (["power plays"], 1), "No Future": (["no future"], 1), "Body Shop": (["body shop"], 1),
         "Double Clutch": (["double clutch"], 1)}
KINDS = ["spells", "powers", "forms", "martial_arts"]


def norm(s):
    return re.sub(r"[^a-z0-9]", "", s.lower().replace("’", "'"))


def title(pdf):
    out = subprocess.run(["pdfinfo", pdf], capture_output=True, text=True, errors="ignore").stdout
    m = re.search(r"^Title:\s*(.*)$", out, re.M)
    return (m.group(1) if m else "").lower()


def pages_of(pdf):
    """the text of every page (pdftotext puts a form feed between pages)"""
    out = subprocess.run(["pdftotext", pdf, "-"], capture_output=True, text=True, errors="ignore").stdout
    return [[l.strip() for l in p.split("\n")] for p in out.split("\f")]


def forms(name):
    v = [norm(name)]
    if "(" in name:
        v.append(norm(name[:name.index("(")]))
    return [x for x in v if x]


def main():
    data = json.load(open(os.path.join(TOP, "shared", "sr6data.json")))
    pdfs = {}
    for pdf in sorted(glob.glob(os.path.join(TOP, "*.pdf"))):
        t = title(pdf)
        for src, (words, off) in BOOKS.items():
            if src not in pdfs and all(w in t for w in words):
                pdfs[src] = (pdf, off)
    out = {k: {} for k in KINDS}
    text = {}
    for kind in KINDS:
        items = data[kind]
        names_by_src = {}
        for x in items:
            names_by_src.setdefault(x["src"], set()).update(forms(x["name"]))
        for x in items:
            src = x["src"]
            if src not in pdfs:
                continue
            if src not in text:
                text[src] = pages_of(pdfs[src][0])
            pages, off = text[src], pdfs[src][1]
            want = forms(x["name"])
            others = names_by_src[src] - set(want)
            found = None
            # the heading: a line that is the name (or the name without a bracketed part), not in a list of names
            # (a summary table lists them one after another) and past the contents pages
            for pi, lines in enumerate(pages[5:], 5):
                for li, l in enumerate(lines):
                    n = norm(l)
                    if n not in want and not ("(" in l and norm(l[:l.index("(")]) in want):
                        continue
                    nxt = next((norm(m) for m in lines[li + 1:li + 3] if m), "")
                    if nxt in others or nxt in names_by_src[src]:
                        continue
                    found = pi + 1 - off          # pdftotext page index 0 = PDF page 1
                    break
                if found:
                    break
            if found:
                out[kind][x["name"]] = found
        print(f"{kind}: {len(out[kind])} of {len(items)} pages found")
    json.dump(out, open(os.path.join(HERE, "item_pages.json"), "w"), ensure_ascii=False, indent=1, sort_keys=True)
    print("wrote", os.path.join(HERE, "item_pages.json"))


if __name__ == "__main__":
    main()
