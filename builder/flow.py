# Convert a 2/3-column PDF (pdftotext -layout) into reading-order text per page.
import subprocess, sys, re
def pages(pdf):
    t = subprocess.run(['pdftotext', '-layout', pdf, '-'], capture_output=True, text=True).stdout
    return t.split('\f')
def gutters(lines, width):
    nonempty = [l for l in lines if l.strip()]
    if len(nonempty) < 8: return []
    score = []
    for c in range(width):
        s = sum(1 for l in nonempty if len(l) <= c or l[c:c+1] == ' ')
        score.append(s / len(nonempty))
    cuts = []
    c = 25
    while c < width - 20:
        if score[c] > 0.86:
            # extend run and take middle
            e = c
            while e < width and score[e] > 0.86: e += 1
            if e - c >= 1:
                cuts.append((c + e) // 2)
            c = e + 20
        else:
            c += 1
    return cuts
def flow_page(p):
    lines = p.split('\n')
    width = max((len(l) for l in lines), default=0)
    cuts = gutters(lines, width)
    if not cuts: return '\n'.join(l.strip() for l in lines if l.strip())
    bounds = [0] + cuts + [width + 1]
    out = []
    for a, b in zip(bounds, bounds[1:]):
        for l in lines:
            s = l[a:b].strip()
            if s: out.append(s)
        out.append('')
    return '\n'.join(out)
if __name__ == '__main__':
    pdf, outp = sys.argv[1], sys.argv[2]
    with open(outp, 'w') as f:
        for i, p in enumerate(pages(pdf), 1):
            f.write(f'\n=====PAGE {i}=====\n' + flow_page(p) + '\n')
