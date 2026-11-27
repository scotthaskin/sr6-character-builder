# Pull DV (damage value) and AR (attack ratings) out of a weapon's free-text stats, for the Gear tab's DV / AR columns.
# Rated values stay as text like "(Rating/2)P"; the Gear tab fills in the chosen rating (rounded up).
import re

_DMG = r'(?:\([^)]*\)|\d+(?:-\d+)?)(?:\s?/\s?\d+)?[PSF](?:\([a-z]+\))?[*†]?'
DV_TAG = re.compile(r'\b(?:DV|Dv)\s*:?\s*(' + _DMG + r'(?:/\d*[PS])*)')
DV_WORD = re.compile(r'\b(?:DV|Dv)\s+(Special|as toxin|Missile|By Shell|By Bomb|As grenade|All stats as weapon)\b')
DV_CELL = re.compile(r'^(?:[A-Z][a-z]+\s)?(' + _DMG + r')$')
ZONES = re.compile(r'Dv Gz ([^,]+), Dv Close ([^,]+), Dv Near ([^,]+)')
_ARP = r'(?:\([^)]*\)(?:\s?\+\s?\d+)?|\d+|—|–|-)[*†]?'
AR_RE = re.compile(r'(?<![\w(])(' + _ARP + r'(?:\s?/\s?' + _ARP + r'){3,5})(?![\w(])')
RANGES = re.compile(r'(?<!Dv )\b(Close|Near|Medium|Far|Extreme) (\d+|—)(?![\dPS])')

_IMPL = ("by firearm", "by firearm")      # Core p.291: the implant only makes room; the firearm is bought separately
FIX = {   # rows whose stats text has no usable DV/AR; values from the book tables
    "Iron Hawk Composite Bow": ("(Rating +1)/2P", "(Rating/2)+1/(Rating+2)/(Rating/3)/(Rating/4)/—"),   # Firing Squad p.40
    "Ingram Black Knight": ("6P", "1/10/11/8/8"),                                                  # Firing Squad p.40 table
    "Handblade": ("3P", "6/—/—/—/—"), "Handblade, retractable": ("3P", "6/—/—/—/—"),              # Core p.290 implant weapons stats
    "Hand razors": ("2P", "6/—/—/—/—"), "Hand razors, retractable": ("2P", "6/—/—/—/—"),
    "Spurs": ("3P", "7/—/—/—/—"), "Spurs, retractable": ("3P", "7/—/—/—/—"), "Shock limb": ("4S(e)", "5/—/—/—/—"),
    "Implant hold-out pistol": _IMPL, "Implant light pistol": _IMPL, "Implant machine pistol": _IMPL,
    "Implant heavy pistol": _IMPL, "Implant SMG": _IMPL, "Implant shotgun": _IMPL, "Implant grenade launcher": _IMPL,
    "Torch": ("3S", "11/—/—/—/—"),
    "Steel Claw Combat Broadsword": ("4P", "10/—/—/—/—"),      # Firing Squad p.40 (the parse had the Iron Fang's 3P 9/1*)
    "Pitchfork": ("3P", "10/4/—/—/—"),                         # No Future p.157 table: Close 10, Near 4
    "Arrow": ("as bow", "as bow"), "Injection arrow": ("as bow", "as bow"), "Arrow (Iron Hawk)": ("as bow", "as bow"),
    "Bolt": ("as crossbow", "as crossbow"), "Injection bolt": ("as crossbow", "as crossbow"), "Bolt (Steel Falcon)": ("as crossbow", "as crossbow"),
}

def parse(name, stats):
    if name in FIX: return FIX[name]
    s = stats or ''
    dv = ''
    m = ZONES.search(s)
    if m and all(re.match(r'^(\d+[PS]|—)$', x.strip()) for x in m.groups()):
        dv = '/'.join(x.strip() for x in m.groups())
    if not dv:
        m = DV_TAG.search(s) or DV_WORD.search(s)
        if m: dv = m.group(1)
    first = re.split(r',\s*', s)[0].strip()
    if not dv and first in ('By Shell', 'By Bomb', 'Missile'): dv = first
    if not dv and first == 'Grenade': dv = 'as grenade'
    if dv == 'As grenade': dv = 'as grenade'
    if not dv:
        cells = [c.strip() for c in re.split(r',\s*', s)]
        for k, cell in enumerate(cells):
            mm = DV_CELL.match(cell)
            if mm:
                dv = mm.group(1)
                z = [dv]                                            # grenade-style "6P, 4P, 2P, 15m" = GZ/Close/Near
                for c2 in cells[k + 1:k + 3]:
                    if re.match(r'^\d+[PS](\([a-z]+\))?$', c2): z.append(c2)
                    else: break
                if len(z) == 3: dv = '/'.join(z)
                break
    ar = ''
    t = re.sub(r'\s?\(\d+\s?km\)', '', s.replace(' †', '†'))
    m = AR_RE.search(t)
    if m: ar = re.sub(r'\s', '', m.group(1)).replace('–', '—')
    else:
        rg = dict(RANGES.findall(s))
        if rg: ar = '/'.join(rg.get(k, '—') for k in ('Close', 'Near', 'Medium', 'Far', 'Extreme'))
    ar = re.sub(r'(?<=/)-(?=/|$)|^-(?=/)', '—', ar)
    if ar and ar.count('/') < 4 and not ar.startswith('('): ar += '/—' * (4 - ar.count('/'))
    return dv, ar
