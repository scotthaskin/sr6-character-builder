# Career tab: finish character creation and track play (Core p.68-69 character advancement).
# build(ctx) writes the tab and rewires the Character Sheet to show career values once creation is finished.
# ctx is build.py's globals (helpers, sheets and row constants).

ADV_TYPES = ["Attribute", "Active skill", "Knowledge skill", "Language (Polyglot)", "Specialization", "Expertise", "Positive quality",
             "Remove negative quality", "Spell", "Complex form", "Initiation", "Submersion", "Transhumanism", "Burn Edge", "Other"]
# Burn Edge (Core p.48; user's request, Dec 2026): costs nothing and lowers Edge by 1, even to 0; Edge follows the log in order:
# hidden column N = Edge after each row (the last accepted Edge row's To, column M), the next Edge row's From
LOG_N = 1000         # Karma log rows (Career - Karma Log tab)
NUY_N = 1000         # nuyen log rows (Career - Nuyen Log tab)
KQ, NQ = "'Career - Karma Log'", "'Career - Nuyen Log'"


def build(c):
    CR, KL, NL, B, CS = c["CR"], c["KAR"], c["NUY"], c["B"], c["CS"]
    title, section, header, label, inp, fx, link, dv_list, status_fmt, widths = (
        c[k] for k in ("title", "section", "header", "label", "inp", "fx", "link", "dv_list", "status_fmt", "widths"))
    F, Comment, Alignment, BOX = c["F"], c["Comment"], c["Alignment"], c["BOX"]
    ATT_ROWS, names, SKILLS, SK_FIRST, SK_LAST = c["ATT_ROWS"], c["names"], c["SKILLS"], c["SK_FIRST"], c["SK_LAST"]
    IN_R, QN, LEGAL_CELL, LR = c["IN_R"], c["QN"], c["LEGAL_CELL"], c["LR"]
    MS_R, TH_R = c["MS_R"], c["TH_R"]
    ASTRAL_SE = c["ASTRAL_SE"]
    GM_ON, GM_LEVEL, ACCLIM_CYBORG, GROUP_MEMBERSHIP, SIN_BUYOFF = c["GM_ON"], c["GM_LEVEL"], c["ACCLIM_CYBORG"], c["GROUP_MEMBERSHIP"], c["SIN_BUYOFF"]

    title(CR, "Career", "Finish character creation, then log play on the Career - Karma Log and Career - Nuyen Log tabs. Costs follow Core p.68-69 (Advancement Costs table).")
    widths(CR, {"A": 26, "B": 30, "C": 14, "D": 26, "E": 30, "F": 10, "G": 10, "H": 12, "I": 12, "J": 12, "K": 30, "L": 8})
    CR.column_dimensions["L"].hidden = True
    FIN = '$B$4="Yes"'

    # ---- status
    section(CR, 3, 1, "STATUS", 2)
    label(CR["A4"], "Creation finished?", True)
    inp(CR["B4"], "No"); dv_list(CR, "B4", "=" + LR["Yes/No"])
    CR["B4"].comment = Comment("Set to Yes once the Build tab says the character is legal. From then on the Character Sheet shows "
                               "the career values from this tab (current ratings, Karma and nuyen), and contacts are no longer checked "
                               "against the creation limits. This is one-way: don't set it back to No once play has started.", "Builder")
    label(CR["A5"], "Date play started", True); inp(CR["B5"])
    label(CR["A6"], "Status", True)
    fx(CR["B6"], f'=IF(NOT({FIN}),"Still in character creation",IF({LEGAL_CELL}<>"OK","Build isn\'t legal yet: fix the Build tab","In play"))', bold=True)
    status_fmt(CR, "B6")
    label(CR["A7"], "Missions play", True); link(CR["B7"], f"=Build!$B${MS_R}")

    # ---- Karma / nuyen totals
    section(CR, 3, 4, "KARMA", 2)
    LF, LL = 5, 5 + LOG_N - 1           # log rows on the Career - Karma Log tab
    NF_, NL_ = 5, 5 + NUY_N - 1         # log rows on the Career - Nuyen Log tab
    krows = [("Carried over from creation (max 5)", f"=IF({FIN},MAX(0,MIN(Build!$Q$13,5)),0)"),
             ("Earned in play", f"=SUM({KQ}!C{LF}:C{LL})"),
             ("Spent in play (rows marked OK)", f'=SUMIF({KQ}!K{LF}:K{LL},"OK",{KQ}!J{LF}:J{LL})'),
             ("Karma available", "=E4+E5-E6"),
             ("Total Karma Earned (TKE)", "=E4+E5")]
    for i, (t, f_) in enumerate(krows):
        label(CR[f"D{4+i}"], t, bold=(i == 3)); fx(CR[f"E{4+i}"], f_, bold=(i == 3))
    fx(CR["F7"], '=IF(E7<0,"Overspent","OK")'); status_fmt(CR, "F7")
    section(CR, 3, 7, "NUYEN", 3)
    nrows = [("Carried over (max 5,000¥)", f"=IF({FIN},MAX(0,MIN(Build!$Q$20,5000)),0)"),
             ("Income", f"=SUM({NQ}!C{NF_}:C{NL_})"), ("Expenses", f"=SUM({NQ}!D{NF_}:D{NL_})"),
             ("Gear bought in play (Gear tabs)", "=" + "+".join(f"{c['q'](n)}!$Z${t}" for n, f, l, t in c["ITEM_TABS"])),
             ("Balance", "=J4+J5-J6-J7")]
    for i, (t, f_) in enumerate(nrows):
        CR.merge_cells(start_row=4 + i, start_column=7, end_row=4 + i, end_column=9)
        label(CR[f"G{4+i}"], t, bold=(i == 4)); fx(CR[f"J{4+i}"], f_, '#,##0"¥"', bold=(i == 4))
    fx(CR["K8"], '=IF(J8<0,"Overspent","OK")'); status_fmt(CR, "K8")

    # ---- current ratings: creation value + raises logged below
    C0 = 10
    section(CR, C0, 1, "CURRENT RATINGS (creation value + Karma log)", 4)
    header(CR, C0 + 1, 1, ["Attribute / skill", "Creation", "Current", "Augmented / dice pool"])
    LOG = lambda col: f"{KQ}!${col}${LF}:${col}${LL}"
    def raised(kind, name_cell):
        return f'IFERROR(_xlfn.MAXIFS({LOG("G")},{LOG("D")},"{kind}",{LOG("E")},{name_cell},{LOG("K")},"OK"),0)'
    AT0 = C0 + 2
    for i, a in enumerate(names):
        r, br = AT0 + i, ATT_ROWS[a]
        label(CR[f"A{r}"], a, True)
        fx(CR[f"B{r}"], f"=N(Build!$I${br})")
        if a == "Edge":          # the Edge after the last log row (burning Edge lowers it)
            fx(CR[f"C{r}"], f"={KQ}!$N${LL}", bold=True)
        else:
            fx(CR[f"C{r}"], f"=MAX(B{r},{raised('Attribute', f'$A{r}')})", bold=True)
        fx(CR[f"D{r}"], f"=N(Build!$L${br})+C{r}-B{r}")
    AT1 = AT0 + len(names) - 1
    SK0 = AT1 + 1
    CR.cell(row=SK0, column=5, value="#").font = F(size=8, color="999999")
    for i, s in enumerate(SKILLS):
        r, sr = SK0 + 1 + i, SK_FIRST + i
        label(CR[f"A{r}"], s[0], True)
        fx(CR[f"B{r}"], f"=N(Build!$F${sr})")
        fx(CR[f"C{r}"], f"=MAX(B{r},{raised('Active skill', f'$A{r}')})", bold=True)
        att = f'IF(OR(Build!$B${sr}="Magic",Build!$B${sr}="Resonance"),"Magic/Resonance",Build!$B${sr})'
        gain = f"IFERROR(INDEX($C${AT0}:$C${AT1},MATCH({att},$A${AT0}:$A${AT1},0))-INDEX($B${AT0}:$B${AT1},MATCH({att},$A${AT0}:$A${AT1},0)),0)"
        fx(CR[f"D{r}"], f'=IF(C{r}>0,MAX(N(Build!$U${sr}),C{r}+MIN(N(Build!$W${sr}),ROUNDUP(1.5*C{r},0)-C{r})+N(Build!$T${sr}))+N(Build!$I${sr})+{gain},Build!$J${sr}+{gain})')
        # running number for the Character Sheet's skill list (rank > 0 at creation or raised in play)
        fx(CR[f"E{r}"], f'=IF(OR(N(Build!$U${sr})>0,C{r}>0),MAX($E${SK0}:E{r-1})+1,"")')
        CR[f"E{r}"].font = F(size=8, color="999999")
    CR[f"E{SK0}"] = 0
    SK1 = SK0 + len(SKILLS)
    IR = SK1 + 1
    label(CR[f"A{IR}"], "Initiation / submersion grade", True)
    fx(CR[f"B{IR}"], f"=N(Build!$A${IN_R})")
    grade = lambda kind: f'IFERROR(_xlfn.MAXIFS({LOG("G")},{LOG("D")},"{kind}",{LOG("K")},"OK"),0)'
    fx(CR[f"C{IR}"], f"=MAX(B{IR},{grade('Initiation')},{grade('Submersion')})", bold=True)
    TR = IR + 1
    label(CR[f"A{TR}"], "Transhumanism grade", True)
    fx(CR[f"B{TR}"], f"=N(Build!$A${TH_R})")
    fx(CR[f"C{TR}"], f"=MAX(B{TR},{grade('Transhumanism')})", bold=True)
    fx(CR[f"D{TR}"], f'="Essence hole "&TEXT(C{TR},"0.0")')
    for r in range(AT0, TR + 1):
        for col in "ABCD":
            CR[f"{col}{r}"].border = BOX

    # ---- Karma log
    K0 = LF - 2          # section bar row 3, column headings row 4, entries from row 5
    title(KL, "Career - Karma Log", "Karma earned on runs and spent on advancement (Core p.68-69). Totals and current ratings are on the Career tab.")
    widths(KL, {"A": 14, "B": 30, "C": 12, "D": 24, "E": 32, "F": 9, "G": 9, "H": 12, "I": 12, "J": 12, "K": 34, "L": 8})
    KL.column_dimensions["L"].hidden = True
    section(KL, K0, 1, "KARMA LOG (earned on runs, spent on advancement; Core p.68-69)", 11)
    header(KL, K0 + 1, 1, ["Date", "Run / reason", "Karma earned", "Spend on", "What (attribute, skill, quality, spell…)",
                           "From", "To", "Cost (auto)", "Cost override", "Cost used", "Status"])
    KL.row_dimensions[K0 + 1].height = 48
    KL[f"F{K0+1}"].comment = Comment("Leave From blank: it uses the current rating (creation value or an earlier log row).", "Builder")
    KL[f"G{K0+1}"].comment = Comment("New rating for attributes, skills, initiation/submersion. For qualities: number of levels (blank = 1).", "Builder")
    KL[f"H{K0+1}"].comment = Comment("Core p.68-69: attributes and active skills 5 x each new rank; knowledge skill 3; specialization / expertise 5; "
                                     "positive quality 2 x cost; removing a negative quality 2 x its bonus; spell / complex form 5; "
                                     "initiation / submersion / transhumanism 10 + each new grade. Burn Edge (Core p.48): no cost, Edge 1 lower (even 0; buying it back is an Attribute row for Edge). Other: put the cost in Cost override.", "Builder")
    AN = f"Build!$A${ATT_ROWS[names[0]]}:$A${ATT_ROWS[names[-1]]}"
    AI = f"Build!$I${ATT_ROWS[names[0]]}:$I${ATT_ROWS[names[-1]]}"
    AE = f"Build!$E${ATT_ROWS[names[0]]}:$E${ATT_ROWS[names[-1]]}"     # attribute max (metatype + qualities)
    SN, SF = f"Build!$A${SK_FIRST}:$A${SK_LAST}", f"Build!$F${SK_FIRST}:$F${SK_LAST}"
    QA, QC = f"Qualities!$A$4:$A${QN}", f"Qualities!$C$4:$C${QN}"
    SV = f"Build!$V${SK_FIRST}:$V${SK_LAST}"
    for r in range(LF, LL + 1):
        for col in "ABCDEFGI":
            inp(KL[f"{col}{r}"], center=col not in "BE")
        typ, nm = f"D{r}", f"E{r}"
        req = f'IFERROR(INDEX(Skills!$E$4:$E$22,MATCH({nm},Skills!$A$4:$A$22,0)),"")'
        created = (f'IF({typ}="Attribute",IFERROR(INDEX({AI},MATCH({nm},{AN},0)),0),IF({typ}="Active skill",IFERROR(INDEX({SF},MATCH({nm},{SN},0)),0),'
                   f'IF(OR({typ}="Initiation",{typ}="Submersion"),N(Build!$A${IN_R}),IF({typ}="Transhumanism",N(Build!$A${TH_R}),0))))')
        if r == LF:
            prior = "0"
        else:           # highest earlier "To" for the same thing (initiation / submersion have no name: match on type only)
            prior = (f'IF(OR({typ}="Initiation",{typ}="Submersion",{typ}="Transhumanism"),IFERROR(_xlfn.MAXIFS($G${LF}:G{r-1},$D${LF}:D{r-1},{typ}),0),'
                     f'IFERROR(_xlfn.MAXIFS($G${LF}:G{r-1},$D${LF}:D{r-1},{typ},$E${LF}:E{r-1},{nm}),0))')
        edge_row = f'OR({typ}="Burn Edge",AND({typ}="Attribute",{nm}="Edge"))'
        edge_prev = f"N(Build!$I${ATT_ROWS['Edge']})" if r == LF else f"N{r-1}"
        fx(KL[f"L{r}"], f'=IF(F{r}<>"",N(F{r}),IF({edge_row},{edge_prev},MAX({created},{prior})))')
        KL[f"L{r}"].font = F(size=8, color="999999")
        fx(KL[f"M{r}"], f'=IF({typ}="Burn Edge",L{r}-1,N(G{r}))')          # the row's To (a burn: one below From)
        fx(KL[f"N{r}"], f'=IF(AND({edge_row},K{r}="OK"),M{r},{edge_prev})')          # Edge after this row
        for col in "MN": KL[f"{col}{r}"].font = F(size=8, color="999999")
        Lr, Gr = f"L{r}", f"N(G{r})"
        tri = lambda x: f"{x}*({x}+1)/2"
        qk = f"IFERROR(INDEX({QC},MATCH({nm},{QA},0)),0)*MAX(1,{Gr})"
        # game master's optional rules (gm_rules.py): Augmentation Acclimation / Cyborg and Group Membership not doubled in play;
        # buying off a SINner quality 3 x (Criminal 4 x) with the alternate SIN qualities
        _acc = ",".join(f'{nm}="{x_}"' for x_ in ACCLIM_CYBORG)
        pmul = f'IF(OR(AND({GM_ON("acclim_cyborg")},OR({_acc})),AND({GM_ON("group_membership")},{nm}="{GROUP_MEMBERSHIP}")),1,2)'
        nmul = f'IF({GM_ON("alt_sin")},' + "".join(f'IF({nm}="{x_}",{m_},' for x_, m_ in SIN_BUYOFF.items()) + "2" + ")" * len(SIN_BUYOFF) + ",2)"
        auto = (f'=IF({typ}="","",IF(OR({typ}="Attribute",{typ}="Active skill"),IF({Gr}>{Lr},5*({tri(Gr)}-{tri(Lr)}),0),'
                f'IF(OR({typ}="Initiation",{typ}="Submersion",{typ}="Transhumanism"),IF({Gr}>{Lr},10*({Gr}-{Lr})+{tri(Gr)}-{tri(Lr)}'
                f'-IF({typ}="Transhumanism",0,2*({Gr}-{Lr})*{GM_LEVEL}),0),'
                # Polyglot (Companion p.135): a new language 2 Karma per rank, raising one 1 per rank, up to rank 4 (native)
                f'IF({typ}="Language (Polyglot)",IF({Gr}>{Lr},IF({Lr}=0,2*{Gr},{Gr}-{Lr}),0),'
                f'IF({typ}="Knowledge skill",3,IF(OR({typ}="Specialization",{typ}="Expertise",{typ}="Spell",{typ}="Complex form"),5,'
                f'IF({typ}="Positive quality",{pmul}*{qk},IF({typ}="Remove negative quality",{nmul}*{qk},0))))))))')
        fx(KL[f"H{r}"], auto)
        fx(KL[f"J{r}"], f'=IF(I{r}<>"",N(I{r}),N(H{r}))', bold=True)
        st = (f'=IF(AND(C{r}="",{typ}=""),"",IF(NOT(Career!{FIN}),"Finish creation first",IF({typ}="","OK",'
              f'IF({typ}="Burn Edge",IF({Lr}<1,"No Edge left to burn","OK"),'
              f'IF(AND({typ}="Attribute",ISNA(MATCH({nm},{AN},0))),"Pick an attribute",'
              f'IF(AND({typ}="Active skill",ISNA(MATCH({nm},{SN},0))),"Pick an active skill",'
              f'IF(AND(OR({typ}="Positive quality",{typ}="Remove negative quality"),ISNA(MATCH({nm},{QA},0)),I{r}=""),"Quality not found: use Cost override",'
              f'IF(AND(OR({typ}="Attribute",{typ}="Active skill",{typ}="Initiation",{typ}="Submersion",{typ}="Transhumanism"),{Gr}<={Lr}),"To must be above "&{Lr},'
              f'IF(AND({typ}="Transhumanism",Build!$B$9<>"",Build!$B$9<>"Mundane"),"Transhumanism: mundanes only",'
              f'IF(AND({typ}="Attribute",{nm}<>"Magic/Resonance",{Gr}>IFERROR(INDEX({AE},MATCH({nm},{AN},0)),99)),"Above attribute max ("&INDEX({AE},MATCH({nm},{AN},0))&")",'
              f'IF(AND({typ}="Active skill",NOT({GM_ON("unrestricted_skills")}),{Gr}>IFERROR(INDEX({SV},MATCH({nm},{SN},0)),6)+3),"Above skill max ("&(IFERROR(INDEX({SV},MATCH({nm},{SN},0)),6)+3)&")",'
              f'IF(AND({typ}="Active skill",OR(AND({req}="MAG",ISNA(MATCH(Build!$B$9,{{"Full Magician","Aspected Magician","Mystic Adept"}},0))),'
              f'AND({req}="AST",ISNA(MATCH(Build!$B$9,{{"Full Magician","Aspected Magician","Mystic Adept","Adept"}},0)),NOT({ASTRAL_SE})),AND({req}="RES",Build!$B$9<>"Technomancer"))),"Needs magic / Resonance",'
              f'IF(AND({typ}="Active skill",OR({nm}="Conjuring",{nm}="Enchanting"),Build!$B$9="Mystic Adept",{GM_ON("alt_mystic_adept")}),"{c["ALT_MA_MSG"]}",'
              f'IF(AND({typ}="Language (Polyglot)",COUNTIF(Build!$A${c["PF"]}:$A${c["PL"]},"Polyglot")=0),"Needs the Polyglot quality",'
              f'IF(AND({typ}="Language (Polyglot)",{Gr}<={Lr}),"To must be above "&{Lr},'
              f'IF(AND({typ}="Language (Polyglot)",{Gr}>4),"At most rank 4 (native)",'
              f'IF(AND({typ}="Other",I{r}=""),"Enter the cost in Cost override","OK")))))))))))))))))')
        fx(KL[f"K{r}"], st)
    dv_list(KL, f"D{LF}:D{LL}", '"' + ",".join(ADV_TYPES) + '"')     # Core p.69 advancement table order
    status_fmt(KL, f"K{LF}:K{LL}")

    # ---- nuyen log
    N0 = NF_ - 2
    title(NL, "Career - Nuyen Log", "Run pay, purchases, lifestyle and other nuyen in and out. Starts from the nuyen carried over on the Career tab. Gear marked 'Bought in play?' on the Gear tabs is subtracted on the Career tab, not here.")
    widths(NL, {"A": 14, "B": 44, "C": 14, "D": 14, "E": 16})
    section(NL, N0, 1, "NUYEN LOG", 5)
    header(NL, N0 + 1, 1, ["Date", "Description", "Income", "Expense", "Balance"])
    for r in range(NF_, NL_ + 1):
        for col in "ABCD":
            inp(NL[f"{col}{r}"], center=col != "B")
        prev = "Career!$J$4" if r == NF_ else f"E{r-1}"
        fx(NL[f"E{r}"], f"={prev}+N(C{r})-N(D{r})", '#,##0"¥"')
        NL[f"C{r}"].number_format = NL[f"D{r}"].number_format = '#,##0"¥"'
    NL.freeze_panes = f"A{NF_}"
    KL.freeze_panes = f"A{LF}"
    CR.freeze_panes = "A4"

    # ---- Character Sheet: show career values once creation is finished
    CF = f"Career!{FIN}"
    link(CS["F6"], f"=IF({CF},Career!$E$7,Build!$Q$13)", center=False)
    link(CS["F7"], f'=IF({CF},Career!$J$8,Build!$Q$20)', '#,##0"¥"', center=False)
    link(CS["F5"], f"=IF({CF},ROUND(6-MAX(0,ROUND(N(Build!$D${TH_R})-Career!$C${TR},5)),5),Build!$Q$24)", "0.00###", center=False)
    link(CS["F8"], f'=IF({CF},IF(Career!$C${TR}=0,"—",Career!$C${TR}&" (Essence hole "&TEXT(Career!$C${TR},"0.0")&")"),IF(N(Build!$A${TH_R})=0,"—",Build!$A${TH_R}&" (Essence hole "&TEXT(Build!$C${TH_R},"0.0")&")"))', center=False)
    link(CS["J4"], f'=IF({CF},Career!$B$6&" (TKE "&Career!$E$8&")",IF({LEGAL_CELL}="OK","Legal build","Build has open issues (see Build!P40)"))', center=False)
    for i, a in enumerate(names):
        r, cr_ = 11 + i, AT0 + i
        link(CS[f"B{r}"], f"=IF({CF},Career!$C${cr_},Build!$I${ATT_ROWS[a]})")
        link(CS[f"C{r}"], f"=IF({CF},Career!$D${cr_},Build!$L${ATT_ROWS[a]})")
    CE = f"Career!$E${SK0+1}:$E${SK1}"
    for i in range(len(SKILLS)):
        r = 25 + i
        m = f"MATCH({i+1},{CE},0)"
        old_m = f"MATCH({i+1},Build!$O${SK_FIRST}:$O${SK_LAST},0)"
        link(CS[f"A{r}"], f'=IFERROR(INDEX(Build!$A${SK_FIRST}:$A${SK_LAST},{m}),"")', center=False)
        old_b = CS[f"B{r}"].value[1:]
        link(CS[f"B{r}"], f'=IF({CF},IFERROR(INDEX(Career!$C${SK0+1}:$C${SK1},{m}),""),{old_b.replace(old_m, m)})')
        link(CS[f"C{r}"], f'=IFERROR(INDEX(IF({CF},Career!$D${SK0+1}:$D${SK1},Build!$J${SK_FIRST}:$J${SK_LAST}),{m}),"")')
        old_e = CS[f"E{r}"].value[1:]
        link(CS[f"E{r}"], "=" + old_e.replace(old_m, m), center=False)
    return dict(AT0=AT0, SK0=SK0, LF=LF, LL=LL, NF=NF_, NL=NL_)
