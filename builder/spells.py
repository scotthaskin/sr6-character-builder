import re,subprocess,sys,json
F=sys.argv[1]
txt=subprocess.run(['pdftotext','-layout','-f','128','-l','158',F,'-'],capture_output=True,text=True).stdout
L=[l for l in txt.split('\n') if l.strip()]
sec=None;out=[]
secre=re.compile(r'\b(Combat|Detection|Health|Illusion|Manipulation) Spells\b')
events=[]
for i,l in enumerate(L):
    for m in secre.finditer(l):
        if l[m.start():].strip().startswith(m.group(0)) and len(l[m.end():m.end()+3].strip())==0:
            events.append((i,m.start(),'sec',m.group(1)))
    for m in re.finditer(r'RANGE\s+TYPE\s+DURATION\s+DV',l):
        events.append((i,m.start(),'hdr',None))
events.sort()
for i,x,k,v in events:
    if k=='sec': sec=v; continue
    vals=None
    for j in range(i+1,min(i+4,len(L))):
        s=L[j][max(0,x-2):x+75].strip()
        t=re.split(r'\s{2,}',s)
        if t and re.match(r'^(LOS|Touch|Self|Special|T\b)',t[0]): vals=t; break
    cat=name=None
    for j in range(i-1,max(i-7,-1),-1):
        s=L[j][max(0,x-12):x+40]
        s2=s.strip()
        if not s2: continue
        mc=re.search(r'\(([A-Z][^()]{3,40})\)\s*$',s2)
        if cat is None and mc and s2.startswith('('): cat=mc.group(1); continue
        mn=re.match(r'^([A-Z][A-Za-z’\'\-/ ]{2,30}?)\s*$',s2)
        if mn and not re.search(r'\b(the|and|of a|to)\b',s2): name=mn.group(1); break
    out.append(dict(name=name,sec=sec,cat=cat,vals=vals[:5] if vals else None,line=i))
for o in out: print(json.dumps(o))
