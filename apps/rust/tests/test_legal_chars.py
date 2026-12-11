"""Legal random characters: builds characters that follow every creation rule (Priority, Sum-to-Ten or Point Buy; points,
Karma, nuyen, contacts, knowledge picks, qualities, magic, gear all spent within the rules), lets the Rust engine
(sr6compute) confirm each one is legal (every completion check OK), then checks each one:
  - the spreadsheet: written into the real workbook, calculated by LibreOffice, every value compared (test_vs_spreadsheet.py),
    so the sheet must agree it's legal;
  - finishing creation: no blockers and nothing lost (finish_check);
  - the printed sheet and the Roll20 export are produced.
Run from apps/rust:  ../../builder/venv/bin/python tests/test_legal_chars.py [cases=100] [seed=1]
The generator starts each character from random choices, then repairs it round by round from the engine's results
(points left over or overspent, rows the engine flags) until it's legal; characters still not legal after the last
round are dropped and more are made."""
import sys, os, json, subprocess, copy, math
HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
N_WANT = int(sys.argv[1]) if len(sys.argv) > 1 else 100
SEED_ = int(sys.argv[2]) if len(sys.argv) > 2 else 1
# the comparison test's helpers (write / compare / rust_compute, data, build.py layout), without its random run
TV = os.path.join(HERE, "tests", "test_vs_spreadsheet.py")
src = open(TV).read()
sys.argv = [TV, "1", str(SEED_)]
exec(compile(src[:src.index("# Parallel:")], TV, "exec"))

DATA_PATH = os.path.join(os.path.dirname(BUILDER), "shared", "sr6data.json")
RD = json.load(open(DATA_PATH))                       # the data the Rust engine reads
META = {m["name"]: m for m in RD["metatypes"]}
PRIO = {p["letter"]: p for p in RD["priority"]}
ATTRS = ["Body", "Agility", "Reaction", "Strength", "Willpower", "Logic", "Intuition", "Charisma"]
QINFO = {q["name"]: q for q in RD["qualities"]}
GINFO = {x["name"]: x for x in RD["gear"]}
QNEEDS = RD["qual_needs"]
GM_QUALS = set(SIN_Q) | {GM_Q}
KNOW_PICKS = {"Knowledge": 1, "Language": 1, "Language (Specialist)": 2, "Language (Expert)": 3}

def run(chs, mode=None):
    p = os.path.join(S, "legal_in.json")
    json.dump(chs, open(p, "w"))
    cmd = [EXE, "--data", DATA_PATH, p] + ([mode] if mode else [])
    return json.loads(subprocess.run(cmd, capture_output=True, text=True, check=True).stdout)

# ---- simple gear: plain items with no fitting, side, host or contents (those have their own random tests)
SKIP_AREAS = {"Designed Vehicles & Drones"}
def simple_gear(x):
    n = x["name"]
    if x["area"] in SKIP_AREAS or n in LIMB_SIDED or rules.acc_kind(n) or is_cap_item(x) or n in COMM_MODS: return False
    if n in ("Skill hardwires", "Reflex recorder (Skill)", "Fake SIN", "Fake license", "Custom fitted cyberlimb", "Agent", "Core"): return False
    if n in rules.INJ_DOSES or n in (rules.GO_ATTR, rules.GO_SKILL): return False
    if n in ("Autosoft", "Cyberprogram, basic", "Cyberprogram, hacking") or n.startswith("Cyberprogram: "): return False
    if n in ("Activesoft", "Knowsoft", "Linguasoft") or "Wrist shield" in n: return False
    if x["avail"] > 6 or x["cost"] + x["cost_r"] * max(1, x["rmin"]) <= 0: return False
    return True
GEAR_OK = [x["name"] for x in RD["gear"] if simple_gear(x)]
WARE_CATS = set(rules.WARE_CATS)

def pick_quals(kind, mtype, n):
    out, names = [], [q["name"] for q in RD["qualities"] if q["type"] == kind]
    for _ in range(n):
        nm = rnd.choice(names)
        q = QINFO[nm]
        if nm in GM_QUALS or "(Attribute)" in nm or "(Skill)" in nm or "Attribute" in nm or nm in (x["name"] for x in out): continue
        need = QNEEDS.get(nm)
        if need == "magician" and mtype not in ("Full Magician", "Aspected Magician", "Mystic Adept"): continue
        if need == "awakened" and mtype in ("Mundane", "Technomancer"): continue
        if need == "emerged" and mtype != "Technomancer": continue
        if need == "either" and mtype == "Mundane": continue
        lvl = rnd.randint(1, min(3, q["max"])) if q["max"] and q["max"] > 1 else ""
        out.append({"name": nm, "detail": "", "level": lvl, "override": ""})
    return out

def start_char():
    ch = rules.new_character()
    ch["name"] = f"Legal {rnd.randint(1, 10**6)}"
    m = rnd.random()
    ch["method"] = "Priority" if m < 0.6 else "Sum-to-Ten" if m < 0.85 else "Point Buy"
    mtype = rnd.choice(RD["magic_types"])
    if ch["method"] == "Point Buy":
        meta = rnd.choice(list(META))
    else:
        if ch["method"] == "Priority":
            L = list("ABCDE"); rnd.shuffle(L)
        else:          # Sum-to-Ten: letters costing 4, 3, 2, 1, 0 points, totalling 10 (Companion p.27)
            cost = {"A": 4, "B": 3, "C": 2, "D": 1, "E": 0}
            while True:
                L = [rnd.choice("ABCDE") for _ in range(5)]
                if sum(cost[l] for l in L) == 10: break
        pr = dict(zip([k for k, _ in rules.PRIO_CATS], L))
        if pr["magic"] == "E": mtype = "Mundane"
        elif mtype == "Mundane": mtype = rnd.choice([t for t in RD["magic_types"] if t != "Mundane"])
        if PRIO[pr["magic"]].get(mtype) is None: mtype = "Mundane" if pr["magic"] == "E" else "Full Magician"
        metas = [k for k, v in META.items() if v.get(pr["metatype"]) is not None and not (mtype == "Technomancer" and "Cannot have Resonance" in v["racial"])]
        if not metas: return None
        meta = rnd.choice(metas)
        ch["priorities"] = pr
    if META[meta]["name"] and mtype == "Technomancer" and "Cannot have Resonance" in META[meta]["racial"]: mtype = "Adept"
    ch["metatype"], ch["magic_type"] = meta, mtype
    if ch["method"] == "Point Buy":          # 100 CP: metatype x4, attributes x2, skills x2, resources x1, magic 10, PP x4 (x8 mystic), picks x2
        while True:
            pb = {"metatype": rnd.randint(0, 6), "attributes": rnd.randint(4, 20), "skills": rnd.randint(4, 20)}
            left = 100 - pb["metatype"] * 4 - pb["attributes"] * 2 - pb["skills"] * 2 - (10 if mtype != "Mundane" else 0)
            mg = ch["magic"]
            mg["pb_pp"] = mg["pb_picks"] = 0
            if mtype in ("Adept", "Mystic Adept"): mg["pb_pp"] = rnd.randint(0, 2)
            if mtype in ("Full Magician", "Aspected Magician", "Mystic Adept", "Technomancer"): mg["pb_picks"] = rnd.randint(0, 4)
            left -= mg["pb_pp"] * (8 if mtype == "Mystic Adept" else 4) + mg["pb_picks"] * 2
            if 0 <= left <= 22: pb["resources"] = left; break
        ch["pointbuy"] = pb
    ch["prime"] = rnd.random() < 0.15
    ch["missions"] = rnd.random() < 0.3
    ch["magic"]["tradition"] = rnd.choice(rules.TRADITIONS) if mtype in ("Full Magician", "Aspected Magician", "Mystic Adept") else ""
    ch["positive"] = pick_quals("Positive", mtype, rnd.randint(0, 3))
    ch["negative"] = pick_quals("Negative", mtype, rnd.randint(0, 3))
    ch["knowledge"] = [{"name": rnd.choice(D["language_suggestions"]), "type": "Native Language", "notes": ""}]
    ch["lifestyle"] = rnd.choice([l["name"] for l in RD["lifestyles"] if 0 < l["cost"] <= 10000] or [RD["lifestyles"][0]["name"]])
    ch["months"] = rnd.choice([1, 1, 2, 3])
    if rnd.random() < 0.2: ch["martial_arts"] = [{"style": rnd.choice(list(rules.MARTIAL)), "extra": 0, "names": ""}]
    if rnd.random() < 0.3:          # some optional rules that leave the build legal
        ch["gm_rules"] = {k: True for k in rnd.sample(["bleeding", "lifestyle_healing", "armor_p_to_s", "str_close_combat", "str_recoil",
                                                         "str_damage", "twitchy_wires", "social_monitor", "soak_armor", "alt_monitors",
                                                         "suprathyroid_stack", "banned_options"], rnd.randint(1, 4))}
    return ch

def avail_skills(ch):
    t = ch["magic_type"]
    out = []
    for s in RD["skills"]:
        r = s["req"]
        if r == "": out.append(s["name"])
        elif r == "MAG" and t in ("Full Magician", "Mystic Adept"): out.append(s["name"])
        elif r == "AST" and t in ("Full Magician", "Mystic Adept", "Aspected Magician"): out.append(s["name"])
        elif r == "RES" and t == "Technomancer": out.append(s["name"])
    if t == "Aspected Magician": out += [rnd.choice(["Sorcery", "Conjuring", "Enchanting"])]
    return out

def repair(ch, R):
    """one round: move the character toward legal using the engine's results; returns True if anything changed"""
    ch0 = json.dumps(ch, sort_keys=True)
    A, aa = ch["attributes"], R["attrs"]
    mtype = ch["magic_type"]
    awake = mtype not in ("Mundane", "")
    rating = {a: aa[a]["rating"] for a in aa}
    room = {a: aa[a]["eff_max"] - aa[a]["rating"] for a in aa}
    at_max = [a for a in ATTRS if room[a] <= 0]
    # over max / too many at max: take away Karma, then points
    for a in ATTRS + ["Edge", "Magic/Resonance"]:
        over = -room[a] if room[a] < 0 else (1 if (a in ATTRS and room[a] == 0 and len(at_max) > 1 and a != at_max[0]) else 0)
        for k in ("karma", "pts", "adj"):
            while over > 0 and A[a][k] > 0: A[a][k] -= 1; over -= 1; room[a] += 1
    if not awake:
        A["Magic/Resonance"].update(adj=0, karma=0)
    def can_raise(a):
        return room[a] > 1 or (room[a] == 1 and not [b for b in ATTRS if room[b] <= 0] and rnd.random() < 0.3)
    # adjustment points: Edge, Magic / Resonance, attributes whose metatype max is above 6
    d = R["adj_avail"] - R["adj_used"]
    adj_ok = ["Edge"] + (["Magic/Resonance"] if awake else []) + [a for a in ATTRS if aa[a]["meta_max"] > 6]
    for a in ATTRS:
        if aa[a]["meta_max"] <= 6: A[a]["adj"] = 0
    while d > 0:
        c = [a for a in adj_ok if can_raise(a) or (a in ("Edge", "Magic/Resonance") and room[a] > 0)]
        if not c: break
        a = rnd.choice(c); A[a]["adj"] += 1; room[a] -= 1; d -= 1
    while d < 0:
        c = [a for a in A if A[a]["adj"] > 0]
        if not c: break
        a = rnd.choice(c); A[a]["adj"] -= 1; room[a] += 1; d += 1
    # attribute points
    d = R["attr_pts_avail"] - R["attr_pts_used"]
    while d > 0:
        c = [a for a in ATTRS if can_raise(a)]
        if not c:
            c = [a for a in ATTRS if A[a]["karma"] > 0]          # swap Karma for points
            if not c: break
            a = rnd.choice(c); A[a]["karma"] -= 1; A[a]["pts"] += 1; d -= 1; continue
        a = rnd.choice(c); A[a]["pts"] += 1; room[a] -= 1; d -= 1
    while d < 0:
        c = [a for a in ATTRS if A[a]["pts"] > 0]
        a = rnd.choice(c); A[a]["pts"] -= 1; room[a] += 1; d += 1
    # skills
    sk, rs = ch["skills"], R["skills"]
    names = avail_skills(ch)
    for nm, x in sk.items():
        if nm not in names and nm not in ("Sorcery", "Conjuring", "Enchanting") or rs[nm]["status"] != "OK":
            if x["pts"] or x["karma"] or x["spec"]:
                if rs[nm]["status"] != "OK" or nm not in names: x.update(pts=0, karma=0, spec="", spec_paid="")
    rank = {nm: sk[nm]["pts"] + sk[nm]["karma"] for nm in sk}
    d = R["skill_pts_avail"] - sum(x["pts"] + (1 if x["spec"] and x["spec_paid"] == "Points" else 0) for x in sk.values())
    used = [nm for nm in names if rank[nm] > 0]
    while d > 0:
        six = [nm for nm in sk if rank[nm] >= 6]
        c = [nm for nm in names if rank[nm] < 5 or (rank[nm] == 5 and not six)]
        if used and rnd.random() < 0.75: c = [nm for nm in c if nm in used] or c
        if not c: break
        nm = rnd.choice(c); sk[nm]["pts"] += 1; rank[nm] += 1; d -= 1
        if nm not in used: used.append(nm)
    while d < 0:
        c = [nm for nm in sk if sk[nm]["pts"] > 0]
        nm = rnd.choice(c); sk[nm]["pts"] -= 1; rank[nm] -= 1; d += 1
    six = [nm for nm in sk if rank[nm] >= 6]
    for nm in six[1:]:
        while rank[nm] > 5:
            if sk[nm]["karma"]: sk[nm]["karma"] -= 1
            else: sk[nm]["pts"] -= 1
            rank[nm] -= 1
    for nm in sk:          # a specialization needs a rank
        if sk[nm]["spec"] and rank[nm] == 0: sk[nm].update(spec="", spec_paid="")
    # knowledge: Logic free picks plus a native language
    free = R["know_free"]
    kn = ch["knowledge"][:1]
    k_used = 0
    while k_used < free:
        t = rnd.choice(["Knowledge", "Knowledge", "Language", "Language (Specialist)", "Language (Expert)"])
        if len(kn) >= 7: t = "Language (Expert)" if free - k_used >= 3 else "Language (Specialist)" if free - k_used >= 2 else t     # 10 rows
        if KNOW_PICKS[t] > free - k_used: t = "Knowledge"
        nm = rnd.choice(D["knowledge_suggestions"] if t == "Knowledge" else D["language_suggestions"])
        if any(k["name"] == nm for k in kn): nm = f"{nm} {len(kn)}"
        kn.append({"name": nm, "type": t, "notes": ""}); k_used += KNOW_PICKS[t]
    if len(ch["knowledge"]) - 1 >= 0 and sum(KNOW_PICKS.get(k["type"], 0) for k in ch["knowledge"][1:]) != free or \
       len(ch["knowledge"]) > len(kn) and sum(KNOW_PICKS.get(k["type"], 0) for k in ch["knowledge"][1:]) < free:
        ch["knowledge"] = kn + [k for k in ch["knowledge"][len(kn):] if k.get("extra")]
    # qualities: drop rows the engine flags; keep at most 6 and a net bonus of 20
    for k in ("positive", "negative"):
        ch[k] = [q for q, rq in zip(ch[k], R[k]) if rq["status"] == "OK"]
    while len(ch["positive"]) + len(ch["negative"]) > 6:
        ch[rnd.choice([k for k in ("positive", "negative") if ch[k]])].pop()
    if R["qual_bonus"] - R["qual_cost"] > 20 and ch["negative"]: ch["negative"].pop()
    # contacts: Charisma x 6 points, Connection / Loyalty 1 to Charisma, every point spent
    cha = R["contact_avail"] // 6 if R["contact_avail"] else 1
    if R["contact_avail"] != sum(c["connection"] + c["loyalty"] for c in ch["contacts"]) or any(c["status"] != "OK" for c in R["contacts"]):
        pts, cons = R["contact_avail"], []
        top = max(1, min(cha, 6))
        while pts >= 2:
            c_, l_ = rnd.randint(1, top), rnd.randint(1, top)
            if pts > (7 - len(cons)) * 2 * top: c_ = l_ = top          # the sheet has 8 contact rows
            while c_ + l_ > pts:
                if c_ > 1: c_ -= 1
                else: l_ -= 1
            cons.append({"name": f"Contact {len(cons) + 1}", "role": rnd.choice(["Fixer", "Street doc", "Bartender", "Talismonger", "Decker", "Cop"]),
                         "connection": c_, "loyalty": l_}); pts -= c_ + l_
        if pts == 1 and cons:
            c = cons[-1]
            if c["loyalty"] < top: c["loyalty"] += 1
            elif c["connection"] < top: c["connection"] += 1
        ch["contacts"] = cons
    # magic: as many spells / complex forms as allowed; powers up to the Power Points
    mg = ch["magic"]
    if mtype in ("Full Magician", "Aspected Magician", "Mystic Adept"):
        if not mg["tradition"]: mg["tradition"] = rnd.choice(rules.TRADITIONS)
        want = R["spells_allowed"]
        mg["spells"] = (mg["spells"] + [s for s in rnd.sample(list(rules.SPELL), min(len(rules.SPELL), want + 5)) if s not in mg["spells"]])[:want]
    else: mg["spells"] = []; mg["tradition"] = ""
    if mtype == "Technomancer":
        want = R["forms_allowed"]
        mg["forms"] = (mg["forms"] + [f for f in rnd.sample(list(rules.FORM), min(len(rules.FORM), want + 5)) if f not in mg["forms"]])[:want]
    else: mg["forms"] = []
    if mtype == "Mystic Adept" and ch["method"] != "Point Buy":
        mg["mystic_pp"] = min(mg.get("mystic_pp") or rnd.randint(0, 2), rating["Magic/Resonance"])
    if mtype in ("Adept", "Mystic Adept"):
        allowed = R["pp_allowed"] or 0
        pw = [p for p, rp in zip(mg["powers"], R["powers"]) if rp["status"] == "OK"]
        usedpp = sum(RP[p["name"]]["pp"] * max(1, p["level"] or 1) for p in pw)
        if usedpp > allowed + 1e-4: pw, usedpp = [], 0
        for _ in range(12):
            p = rnd.choice(list(RP.values()))
            if p["battr"] == "DETAIL" or p["name"] in (x["name"] for x in pw) or p["pp"] <= 0: continue
            if usedpp + p["pp"] <= allowed + 1e-4:
                pw.append({"name": p["name"], "detail": "", "level": 1 if (p["max"] or 1) > 1 else ""}); usedpp += p["pp"]
        mg["powers"] = pw
    else: mg["powers"] = []
    # gear: drop rows the engine flags
    ch["gear"] = [g_ for g_, rg in zip(ch["gear"], R["gear"]) if rg["status"] in ("OK", "")]
    if R["essence"] < 0.5 or R["essence_status"] != "OK":
        ware = [i for i, g_ in enumerate(ch["gear"]) if GINFO[g_["name"]]["cat"] in WARE_CATS]
        if ware: ch["gear"].pop(rnd.choice(ware))
    # nuyen: 0 to 5,000¥ left
    left = R["nuyen"]["remaining"]
    if left < 0:
        if ch["gear"]: ch["gear"].pop(max(range(len(ch["gear"])), key=lambda i: R["gear"][i]["total"] if i < len(R["gear"]) else 0))
        elif ch["months"] > 1: ch["months"] -= 1
        else: ch["lifestyle"] = RD["lifestyles"][0]["name"]
    elif left > 5000:
        for _ in range(40):
            nm = rnd.choice(GEAR_OK)
            x = GINFO[nm]
            if x["cat"] in WARE_CATS and (R["essence"] < 2 or any(GINFO[g_["name"]]["cat"] in WARE_CATS and g_["name"] == nm for g_ in ch["gear"])): continue
            r = rnd.randint(x["rmin"], x["rmax"]) if x["rmax"] else ""
            rr = r or 0
            if x["avail"] + x["avail_r"] * rr > 6: continue
            price = x["cost"] + x["cost_r"] * rr
            area = x["area"]
            if area not in SHEET_OF or sum(1 for g_ in ch["gear"] if GINFO[g_["name"]]["area"] == area) >= SHEET_OF[area][2] - SHEET_OF[area][1] + 1: continue
            if 0 < price <= left - (0 if left < 60000 else 20000):
                row = {"name": nm, "rating": r, "qty": "", "grade": "", "capacity": False, "contents": "", "in_play": False}
                if x["cat"] in WARE_CATS and rnd.random() < 0.3: row["grade"] = rnd.choice(["Alphaware", "Used"])
                ch["gear"].append(row); break
        else:
            if ch["months"] < 12: ch["months"] += 1
    # Karma: 0 to 5 left
    k = R["karma"]["remaining"]
    if k < 0:
        c = [a for a in A if A[a]["karma"] > 0]
        cs = [nm for nm in sk if sk[nm]["karma"] > 0]
        if c and rnd.random() < 0.5: A[rnd.choice(c)]["karma"] -= 1
        elif cs: sk[rnd.choice(cs)]["karma"] -= 1
        elif [x for x in ch["knowledge"] if x.get("extra")]: ch["knowledge"].pop()
        elif ch["martial_arts"]: ch["martial_arts"].pop()
        elif ch["positive"]: ch["positive"].pop()
        elif ch.get("karma_to_nuyen"): ch["karma_to_nuyen"] -= 1
    elif k > 5:
        opts = []
        for nm in sk:
            nxt = rank[nm] + 1
            if (nm in used) and nxt <= 5 and 5 * nxt <= k: opts.append(("skill", nm))
        for a in ATTRS:
            nxt = rating[a] + 1
            if room[a] > 1 and 5 * nxt <= k: opts.append(("attr", a))
        if k >= 3 and len(ch["knowledge"]) < 10: opts.append(("know", None))          # the sheet has 10 knowledge rows
        if k >= 5 and not [nm for nm in sk if sk[nm]["spec"]] and used: opts.append(("spec", None))
        if k - 5 >= 1 and (ch.get("karma_to_nuyen") or 0) < 10 and R["nuyen"]["remaining"] < 2000: opts.append(("k2n", None))
        if opts:
            what, nm = rnd.choice(opts)
            if what == "skill": sk[nm]["karma"] += 1
            elif what == "attr": A[nm]["karma"] += 1
            elif what == "know": ch["knowledge"].append({"name": f"{rnd.choice(D['knowledge_suggestions'])} {len(ch['knowledge'])}", "type": "Knowledge", "notes": "", "extra": True})
            elif what == "spec":
                nm = rnd.choice(used); sp = [s["specs"] for s in RD["skills"] if s["name"] == nm][0]
                if sp: sk[nm].update(spec=rnd.choice(sp), spec_paid="Karma")
            else: ch["karma_to_nuyen"] = (ch.get("karma_to_nuyen") or 0) + 1
    # Missions limits: off if they complain
    if any(m.get("status", "").startswith("Over") for m in R.get("missions", []) or []): ch["missions"] = False
    if R["init_status"] != "OK": ch["initiation"] = 0
    if R["th_status"] != "OK" and not str(R["th_status"]).startswith("Hole"): ch["transhuman"] = 0
    return json.dumps(ch, sort_keys=True) != ch0

RP = {p["name"]: p for p in RD["powers"]}

def strip(ch):
    for k in ch["knowledge"]: k.pop("extra", None)
    return ch

# ---- make legal characters
legal, tries, rounds_used = [], 0, []
pool = []
while len(legal) < N_WANT:
    while len(pool) < int(os.environ.get("SR6_POOL", 200)):
        c = start_char()
        if c: pool.append([c, 0]); tries += 1
    R = run([strip(copy.deepcopy(c)) for c, _ in pool])
    nxt = []
    for (c, n), r in zip(pool, R):
        if r["legal"]:
            if len(legal) < N_WANT: legal.append(strip(c)); rounds_used.append(n)
        elif n < 80:
            repair(c, r); nxt.append([c, n + 1])
    pool = nxt
if os.environ.get("SR6_DIAG"):          # what keeps the rest from being legal
    from collections import Counter
    RR = run([strip(copy.deepcopy(c)) for c, _ in pool]) if pool else []
    print("not yet legal:", len(pool), Counter((c["method"], x[0], x[1][:40]) for (c, _), r in zip(pool, RR) for x in r["checks"] if x[1] != "OK").most_common(25))
print(f"{len(legal)} legal characters (from {tries} started; repair rounds: median {sorted(rounds_used)[len(rounds_used) // 2]}, most {max(rounds_used)})")
from collections import Counter
print("methods:", dict(Counter(c["method"] for c in legal)), " magic:", dict(Counter(c["magic_type"] for c in legal)))
print("metatypes:", len(set(c["metatype"] for c in legal)), " gear rows:", sum(len(c["gear"]) for c in legal),
      " qualities:", sum(len(c["positive"]) + len(c["negative"]) for c in legal), " prime:", sum(1 for c in legal if c["prime"]),
      " missions:", sum(1 for c in legal if c["missions"]), " optional rules on:", sum(1 for c in legal if c.get("gm_rules")))
json.dump(legal, open(os.path.join(S, "legal.json"), "w"))

# ---- app checks: legal, finishing creation has no blockers, sheet and Roll20 export produced
problems = []
R = run(legal)
H = run(legal, "--helpers")
SH = run(legal, "--sheet")
for i, (c, r, h, sh) in enumerate(zip(legal, R, H, SH)):
    if not r["legal"]: problems.append((i, "not legal: " + str([x for x in r["checks"] if x[1] != "OK"])))
    fin = h.get("finish")
    if fin and (fin[0] or fin[1]): problems.append((i, f"finish_check: blockers {fin[0]}, lost {fin[1]}"))
    if c["name"] not in sh["html"] or "<table" not in sh["html"]: problems.append((i, "character sheet"))
    if not sh["roll20"].get("attributes"): problems.append((i, "Roll20 export"))
print(f"app checks: {len(problems)} problems")
for p in problems[:20]: print("  case", *p)

# ---- the spreadsheet: same values, and legal there too
import multiprocessing as mp
JOBS = max(1, int(os.environ.get("SR6_JOBS") or os.cpu_count() or 1))
out = S + "/lg"; shutil.rmtree(out, ignore_errors=True); os.makedirs(out + "/in"); os.makedirs(out + "/calc")
def _w(i): p = f"{out}/in/c{i}.xlsx"; return write(legal[i], p), p
def _c(i): return compare(legal[i], f"{out}/calc/c{i}.xlsx", cases[i][0], R[i])
ctx = mp.get_context("fork")
with ctx.Pool(JOBS) as pool_:
    cases = pool_.map(_w, range(len(legal)))
batches = [list(range(len(legal)))[k::JOBS] for k in range(min(JOBS, len(legal)))]
procs = [subprocess.Popen(["soffice", f"-env:UserInstallation=file://{S}/lo{k}", "--headless", "--calc", "--convert-to",
                           "xlsx:Calc MS Excel 2007 XML", "--outdir", out + "/calc"] + [cases[i][1] for i in b],
                          stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL) for k, b in enumerate(batches)]
for pr in procs: pr.wait(timeout=20000)
with ctx.Pool(JOBS) as pool_:
    diffs = pool_.map(_c, range(len(legal)))
tot = sum(len(d) for d in diffs)
for i, d in enumerate(diffs):
    for x in d[:8]: print(f"case {i}:", x)
    if d: json.dump(legal[i], open(f"{out}/c{i}.json", "w"), indent=1)
print(len(legal), "legal characters vs the spreadsheet:", tot, "differences")
if tot or problems:
    keep = os.path.expanduser("~/.cache/sr6-tmp/legal-fail"); shutil.rmtree(keep, ignore_errors=True); shutil.copytree(out, keep, ignore=shutil.ignore_patterns("*.xlsx"))
    json.dump(legal, open(keep + "/legal.json", "w")); print("failing characters saved in", keep)
sys.exit(1 if tot or problems else 0)
