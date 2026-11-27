"""Formatting helpers shared by the compendium generator and the chapters."""
import re


def money(x):
    x = float(x or 0)
    return f"{x:,.0f}¥" if x == int(x) else f"{x:,.2f}¥"


def cost_text(g):
    base, per = float(g["cost"] or 0), float(g["cost_r"] or 0)
    if per and base: return f"{money(base)} + {money(per)} × R"
    if per: return f"{money(per)} × Rating"
    return money(base) if base else "—"


def avail_text(g):
    a, ar = g["avail"], g["avail_r"]
    s = f"Rating{'+' + str(a) if a else ''}" if ar else str(a)
    return s + (f" ({g['legal']})" if g["legal"] else "")


def natural(g):
    """A-Z with numbers in order (Cybereyes 2 before Cybereyes 10)"""
    return [int(t) if t.isdigit() else t for t in re.split(r"(\d+)", g["name"].lower())]


def device_rating_order(g):
    d = stat(g, r"Device Rating (\d+)")
    return (int(d) if d != "—" else 99, g["name"].lower())


def num(x):
    x = float(x or 0)
    return str(int(x)) if x == int(x) else f"{x:g}"


def essence_text(g):
    e, er = float(g["ess"] or 0), float(g["ess_r"] or 0)
    if er and e: return f"{num(e)} + {num(er)} × R"
    if er: return f"Rating × {num(er)}"
    return num(e) if e else "—"


def capacity_text(g):
    c = g["cap"]
    return "—" if c in (None, "", "—") else str(c)


def stat(g, *pats):
    """the first number / pair matching one of the patterns in the stats text"""
    for p in pats:
        m = re.search(p, g["stats"])
        if m: return m.group(1)
    return "—"
