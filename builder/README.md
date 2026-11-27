# Shadowrun 6E Character Builder: generator scripts

These scripts generate the two workbooks (in the repository's `target/spreadsheet/`) from the PDFs, and `shared/sr6data.json` (`export_data.py`), the data every app in `apps/` uses.

## Rebuild the workbooks (uses the already-extracted data here)
    python3 -m venv venv && ./venv/bin/pip install openpyxl
    PYTHON=./venv/bin/python ./make.sh

This writes `Shadowrun 6E - Character Builder.ods` and `... (Example).ods` to `../target/spreadsheet/`.
make.sh runs build.py (which writes .xlsx to a temp folder) and converts it to OpenDocument with
LibreOffice (`soffice`), which also calculates every formula. To get .xlsx instead, run build.py directly:
    ./venv/bin/python build.py "../Shadowrun 6E - Character Builder.xlsx" [example]

## Files
- make.sh: builds both .ods workbooks (build.py + LibreOffice conversion)
- build.py: builds the workbook (sheets, formulas, dropdowns, checks, example character)
- data.py: Core Rulebook data, checked by hand
- data_supp.py: supplement data, merged from the JSON files below, plus manual name fixes, metavariants, martial arts and lifestyles
- Deus ex Arcana, Smooth Operations and Shoot Straight: qualities come from the parsers (qall.json, with fixes in data_supp.py); their spells (data_supp.HAND_SPELLS), adept powers (load_powers_supp) and gear (build.py _HAND_GEAR, with page numbers) were entered by hand from the books, so the table parsers' rows for these books are dropped (data_supp.HAND_GEAR_BOOKS). Null Value (factions, NPCs) and Wild Life (critters; its qualities are critter qualities) add nothing to the builder.
- pextra.py: extra gear formats (Gun Rack cards, Street Wyrd alchemical preparations, Companion PACKs, Double Clutch mods)
- pmulti.py: tables whose rows wrap over several lines, e.g. Body Shop rated ware (multi.json)
- pveh.py parse_table(): table-style vehicle lists (Core p.300-303 -> veh_core.json)
- prowscan.py: line-by-line scan for priced table rows the other parsers missed (rowscan.json)
- bodyshop_extra.json / bodyshop_rename.json / bodyshop_pages.json: Body Shop ware rows the parsers missed or named only by variant ("Basic", "Small"), checked by hand against the tables
- melee_types.py: sorts melee weapons into Blades / Clubs / Exotic / Unarmed / Shields sections (and fixes or moves misfiled rows)
- Core p.250 Bow, Arrow, Injection arrow, Bolt and Injection bolt are added by hand in build.py (the table parser missed them). Firing Squad's brand ammo is renamed Arrow (Iron Hawk) / Bolt (Steel Falcon). Rated availability is rounded up on the Gear tab (Bow/Arrow avail = Rating/3).
- weapon_stats.py: pulls DV and AR out of each weapon's stats text into GearList columns X/Y (Gear tab X/Y, Character Sheet weapons). FIX holds book values for rows with no usable text (implant blades, Iron Hawk bow, Black Knight). Rated text like "(Rating/2)P" is filled in on the Gear tab from the chosen rating, rounded up.
- incompat.py: augmentations the books say can't be combined (rules with page refs). build.py writes every pair to the Incompatible tab; the Gear tab Status shows "Incompatible with X" when both are taken. Add a rule there to flag a new combination.
- audit_fix.py: hand fixes from an audit of the gear list against the PDFs: drops Body Shop critter augmentations (p.134-164) and garbled duplicates, corrects Firing Squad / Deadly Arts / Core armor from the armor tables, prices Double Clutch propulsion mods as Body x cost, splits Deadly Arts missiles into named rows, adds pre-built nanite prices and items the parsers missed. PAGES there feeds the Book / page column.
- career.py: the Career tab (finish creation, Karma/nuyen totals, current ratings) and the Career - Karma Log and Career - Nuyen Log tabs (1000 rows each; advancement costs from Core p.68-69). Once "Creation finished?" is Yes the Character Sheet shows career values, and Gear rows marked "Bought in play?" (column Z) are paid from the career nuyen balance instead of the creation budget.
- ranged_types.py: sorts ranged weapons into their Gear-tab sub-type sections (and drops duplicate / garbled rows)
- pqualmeta.py: printed page and Game Effect text for every quality (qual_meta.json)
- pages.py: finds the printed page number of every gear item (gear_pages.json)
- *.json / spells.jsonl: data already extracted from the PDFs

Creation methods supported: Priority, Sum-to-Ten and Point Buy (Build ▸ Creation method).

## Re-extract from the PDFs (only needed if you change the parsers); needs poppler-utils (pdftotext)
Run from this folder (P = the folder holding the PDFs):
    P=..; for f in "$P"/*.pdf; do python3 flow.py "$f" "flow/$(basename "$f" .pdf | sed 's/Shadowrun 6E - //').txt"; done   # mkdir flow first
    python3 pquals.py qall.json flow/*.txt                       # qualities
    python3 pspells.py spall.json "flow/Core Rulebook (City Edition - Hong Kong).txt" "flow/Street Wyrd.txt" "flow/Deadly Arts.txt"
    python3 ppowers.py .                                         # adept powers + complex forms -> pc.json
    python3 spells.py "$P/Shadowrun 6E - Core Rulebook (City Edition - Hong Kong).pdf" > spells.jsonl
    python3 ptables.py tall.json "$P"/*.pdf && python3 normalize.py tall.json sgear.json   # gear tables
    python3 pveh.py veh.json "$P"/*.pdf                          # vehicles & drones
    python3 pextra.py extra.json "$P" flow                         # Gun Rack cards, Street Wyrd preparations, Companion PACKs, Double Clutch mods
    python3 pmulti.py multi.json "$P" "Body Shop"                   # multi-line rated ware rows
    python3 prowscan.py rowscan.json "$P"                          # remaining single-line priced rows
    python3 pqualmeta.py flow                                      # quality pages + Game Effect text
    python3 pages.py "$P"                                         # book page numbers for every gear item -> gear_pages.json
