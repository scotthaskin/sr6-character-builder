"""Check that the repository ships no rulebook text.

Every rulebook PDF in the top folder (if you have them; they are never part of the repository) is turned into text, and
every run of N words in a row is indexed. Then each string in the data files and each line of the source files is
checked: text sharing a run of RUN_MAX or more words with a book is reported, and the script exits with status 1.
Fields that hold stat lines and lists of names (facts, not prose: gear stats, table cells, racial trait lists, pack
contents) are skipped, and so is text where at least 30% of the words hold a number (stat lines, table rows).

Usage (from builder/):  python3 check_book_text.py [run=15]
Needs pdftotext (poppler-utils). Prints file, place and match length only, never the matching text.
"""
import glob, json, os, re, subprocess, sys, tempfile

TOP = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
N = 8                                                   # words per indexed run
RUN_MAX = int(sys.argv[1]) if len(sys.argv) > 1 else 15  # report a run of this many words or more
FACT_KEYS = {"stats", "cells", "hdr", "racial", "raw", "title", "cost", "name"}
SKIP_DIRS = {".git", "venv", ".venv", ".venv-build", "target", "node_modules", ".toolchain", "dist"}
EXTS = (".json", ".jsonl", ".py", ".rs", ".ts", ".md", ".txt", ".toml", ".sh")


def words(t):
    return re.findall(r"[a-z0-9']+", t.lower().replace("’", "'"))


def book_runs():
    pdfs = sorted(glob.glob(os.path.join(TOP, "*.pdf")))
    if not pdfs:
        sys.exit("No rulebook PDFs in the top folder: nothing to compare with.")
    runs = set()
    with tempfile.TemporaryDirectory() as tmp:
        for k, p in enumerate(pdfs):
            out = os.path.join(tmp, f"{k}.txt")
            subprocess.run(["pdftotext", p, out], stderr=subprocess.DEVNULL, check=False)
            if os.path.exists(out):
                w = words(open(out, errors="ignore").read())
                runs.update(hash(tuple(w[i:i + N])) for i in range(len(w) - N + 1))
    return runs, len(pdfs)


def stat_line(w):
    """mostly numbers (a stat line or a row of a table), which is fact, not prose"""
    return len(w) > 0 and sum(any(c.isdigit() for c in x) for x in w) >= 0.3 * len(w)


def longest(text, runs):
    w = words(text)
    if stat_line(w):
        return 0
    best = cur = 0
    for i in range(len(w) - N + 1):
        cur = cur + 1 if hash(tuple(w[i:i + N])) in runs else 0
        best = max(best, cur)
    return best + N - 1 if best else 0


def strings(x, key=""):
    if isinstance(x, dict):
        for k, v in x.items():
            yield from strings(v, str(k))
    elif isinstance(x, list):
        for v in x:
            yield from strings(v, key)
    elif isinstance(x, str) and key not in FACT_KEYS:
        yield key, x


def main():
    runs, n = book_runs()
    found = []
    for root, dirs, files in os.walk(TOP):
        dirs[:] = [d for d in dirs if d not in SKIP_DIRS]
        for fn in files:
            if not fn.endswith(EXTS) or fn == "check_book_text.py":
                continue
            p = os.path.join(root, fn)
            rel = os.path.relpath(p, TOP)
            text = open(p, errors="ignore").read()
            if fn.endswith((".json", ".jsonl")):
                try:
                    docs = [json.loads(text)] if fn.endswith(".json") else [json.loads(l) for l in text.splitlines() if l.strip()]
                except ValueError:
                    docs = None
                if docs is not None:
                    for key, s in strings(docs):
                        b = longest(s, runs)
                        if b >= RUN_MAX:
                            found.append((b, rel, f"field '{key}'"))
                    continue
            for ln, line in enumerate(text.splitlines(), 1):
                b = longest(line, runs)
                if b >= RUN_MAX:
                    found.append((b, rel, f"line {ln}"))
    print(f"Compared with {n} rulebook PDFs (runs of {RUN_MAX}+ words).")
    for b, rel, where in sorted(found, reverse=True):
        print(f"  {rel}: {where}: {b} words in a row from a book")
    print("No rulebook text found." if not found else f"{len(found)} places to rewrite in your own words.")
    sys.exit(1 if found else 0)


if __name__ == "__main__":
    main()
