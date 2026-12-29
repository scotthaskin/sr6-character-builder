// Shadowrun 6E Character Builder: the TypeScript front end, the part both programs share (core.ts): talking to Rust (the
// desktop window or the browser's WebAssembly engine), the widgets, menus and dialogs. main.ts (the page list) and
// classic/main.ts (Chummer-style tabs) draw their own window around it.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

// ---------------------------------------------------------------------------------------------- the view (Rust: App::view)
const K = { TEXT: 0, EDIT: 1, MULTI: 2, SPIN: 3, COMBO: 4, CHECK: 5, BUTTON: 6, SELECT: 7, SPACE: 8, SEP: 9, LIST: 10, RICH: 11, RADIO: 12, HTML: 13 } as const;
const FG = 0xff1a1a1a;

export interface Cell {
  kind: number; id: number; text: string; rich: string; value: string; num: number; lo: number; hi: number; on: boolean;
  enabled: boolean; tip: string; w: number; fg: number; bg: number; bold: boolean; italic: boolean; size: number;
  wrap: boolean; sym: boolean; date?: boolean; oi: number; cols: number[]; gcol: number; reveal: boolean;
}
export interface Item { stripe: boolean; cells: Cell[]; grid: number; table: boolean; bad: boolean; vert: boolean }
export interface Panel { title: string; framed: boolean; items: Item[]; popup?: boolean }
export interface Col { panels: Panel[]; stretch: boolean }
export interface Block { cols: Col[] }
export interface Row { mark: string; cols: string[]; level: number; selected: boolean; bold: boolean; italic: boolean; tip: string; bad?: boolean }
export interface Dialog { title: string; width: number; blocks: Block[]; list: Row[] }
export interface View {
  title: string; name: string; right: string[]; legal: boolean; status: string; msg: string;
  nav: { text: string; p: number; bad: boolean }[]; page: number; blocks: Block[]; side: Block[] | null; list: Row[]; dialog: Dialog | null;
  opts: string[][]; recent: string[]; canUndo: boolean; canRedo: boolean; sideShown?: boolean; experimental?: boolean; pending: boolean; commitMs: number; checkUpdates?: boolean;
  classic?: Classic | null;
}
/** the classic program's extras (Rust: classic::view_extra) */
export interface Classic { tabs: { text: string; i: number; bad: boolean }[]; tab: number; side: Block[] | null; status: string[]; char: string }
// (the JSON shape serde reads for Rust's ui::Ev: one-value variants take the value, the others an array)
type Ev = { t: "Edit"; a: [number, string] } | { t: "Click"; a: number } | { t: "Dbl"; a: number }
        | { t: "List"; a: [number, number, boolean] } | { t: "ListDbl"; a: [number, number] } | { t: "ListMenu"; a: [number, number] };

// ---------------------------------------------------------------------------------------------- talking to Rust
// Two hosts: the desktop window (Tauri: invoke) or a browser (the web app: the engine as WebAssembly, src/web.rs, with
// `call(cmd, arg)` answering {view, web}: what only the browser does, files, downloads, local storage, the clipboard)
const WEB = !("__TAURI_INTERNALS__" in window);
interface Wasm { call(cmd: string, arg: string): string; stage(path: string, data: Uint8Array): void; start(data: string): void;
                pdfs_clear(): void; pdf_add(path: string): string }
let wasm: Wasm | null = null;
interface WebOut { action: string; name: string; b64: string }
interface WebInfo { pick: { kind: string; ext: string } | null; out: WebOut[]; clipboard: string | null; dirty: boolean; need_pdf: string | null }
/** the rulebook PDFs the user chose this visit (by their /pdf/ path): read again whenever the engine asks for one */
const pdfFiles = new Map<string, File>();
let lastNeed: string | null = null;
let dirty = false;

let chain: Promise<void> = Promise.resolve();
let render: (v: View) => void = () => {};          // set by start()
/** commands run one after another, so the answers come back in order */
export function send(cmd: string, args: Record<string, unknown> = {}): void {
  if (WEB && cmd === "menu" && args.m === "rebooks") { choosePdfs(); return; }          // the browser picks the PDFs
  chain = chain.then(async () => {
    try {
      if (WEB) {
        const arg = cmd === "event" ? JSON.stringify(args.ev) : cmd === "menu" ? String(args.m) : cmd === "picked" ? String(args.p) : "";
        const r = JSON.parse(wasm!.call(cmd, arg)) as { view: View; web: WebInfo };
        render(r.view);
        webAfter(r.web);
      } else render(await invoke<View>(cmd, args));
    }
    catch (e) { console.error(cmd, e); document.getElementById("statusbar")!.textContent = `Error: ${e}`; }
  });
}

// ---------------------------------------------------------------------------------------------- the browser's part
const bytesOf = (b64: string) => Uint8Array.from(atob(b64), c => c.charCodeAt(0));
const MIME: Record<string, string> = { pdf: "application/pdf", html: "text/html", json: "application/json", sr6: "application/json", bav: "text/plain" };
function webAfter(w: WebInfo): void {
  dirty = w.dirty;
  for (const o of w.out) {
    const ext = o.name.split(".").pop()!.toLowerCase();
    if (o.action === "store") { try { localStorage.setItem("sr6:" + o.name, new TextDecoder().decode(bytesOf(o.b64))); } catch { /* private window */ } continue; }
    const url = URL.createObjectURL(new Blob([bytesOf(o.b64)], { type: MIME[ext] ?? "application/octet-stream" }));
    if (o.action === "open") window.open(url, "_blank");
    else { const a = document.createElement("a"); a.href = url; a.download = o.name; document.body.append(a); a.click(); a.remove(); }
    setTimeout(() => URL.revokeObjectURL(url), 60000);
  }
  if (w.clipboard !== null) navigator.clipboard?.writeText(w.clipboard).catch(() => { /* no permission: the file was saved */ });
  if (w.pick) pickFile(w.pick.kind, w.pick.ext);
  // the engine wants a rulebook PDF it was given earlier (one is held at a time): hand it over and draw again (once per
  // book in a row, so a file that can't be read doesn't loop)
  if (w.need_pdf && w.need_pdf !== lastNeed && pdfFiles.has(w.need_pdf)) {
    const path = w.need_pdf;
    lastNeed = path;
    chain = chain.then(async () => {
      document.getElementById("statusbar")!.textContent = `Reading ${pdfFiles.get(path)!.name}…`;
      wasm!.stage(path, new Uint8Array(await pdfFiles.get(path)!.arrayBuffer()));
    });
    send("view");
  } else if (!w.need_pdf) lastNeed = null;
}
/** File > Choose rulebook PDFs… in a browser: PDF files or a folder; each is recognised by what's inside */
function choosePdfs(): void {
  const box = document.createElement("div");
  box.id = "pickbox";
  box.innerHTML = `<div class="pick"><div class="pick-title">Choose your rulebook PDFs</div>
    <div>Pick the PDF files (or the folder they're in). They're read on your computer: nothing is uploaded or kept, so choose them again after reloading the page.</div>
    <label>PDF files: <input type="file" accept=".pdf" multiple></label>
    <label>Or a folder: <input type="file" webkitdirectory></label>
    <div><button>Cancel</button></div></div>`;
  const close = () => box.remove();
  for (const input of box.querySelectorAll("input")) {
    input.onchange = async () => {
      const files = [...(input.files ?? [])].filter(f => f.name.toLowerCase().endsWith(".pdf"));
      close();
      if (!files.length) return;
      const status = document.getElementById("statusbar")!;
      chain = chain.then(async () => {
        wasm!.pdfs_clear();
        pdfFiles.clear();
        lastNeed = null;
        for (const [k, f] of files.entries()) {
          status.textContent = `Reading ${f.name} (${k + 1} of ${files.length})…`;
          await new Promise(r => setTimeout(r, 0));          // let the status show
          const path = `/pdf/${f.name}`;
          wasm!.stage(path, new Uint8Array(await f.arrayBuffer()));
          if (wasm!.pdf_add(path)) pdfFiles.set(path, f);
        }
        status.textContent = "";
      });
      send("menu", { m: "books" });
    };
  }
  (box.querySelector("button") as HTMLButtonElement).onclick = close;
  document.body.append(box);
}
/** the app asked for a file: a small dialog with the browser's file picker (it needs a click of its own) */
function pickFile(kind: string, ext: string): void {
  const box = document.createElement("div");
  box.id = "pickbox";
  box.innerHTML = `<div class="pick"><div class="pick-title"></div><input type="file"><div><button>Cancel</button></div></div>`;
  (box.querySelector(".pick-title") as HTMLElement).textContent = `Open a ${kind.toLowerCase()} (.${ext})`;
  const input = box.querySelector("input") as HTMLInputElement;
  input.accept = ext === "sr6" ? ".sr6,.json" : `.${ext}`;
  const close = () => box.remove();
  input.onchange = async () => {
    const f = input.files?.[0];
    close();
    if (!f) { send("unpicked"); return; }
    wasm!.stage(`/upload/${f.name}`, new Uint8Array(await f.arrayBuffer()));
    send("picked", { p: `/upload/${f.name}` });
  };
  (box.querySelector("button") as HTMLButtonElement).onclick = () => { close(); send("unpicked"); };
  document.body.append(box);
}
export const ev = (e: Ev) => send("event", { ev: e });
const edit = (id: number, v: string) => ev({ t: "Edit", a: [id, v] });
const click = (id: number) => ev({ t: "Click", a: id });

// ---------------------------------------------------------------------------------------------- a tiny virtual DOM
export interface VNode {
  tag: string;
  key?: string;
  cls?: string;
  attrs?: Record<string, string>;
  style?: string;
  text?: string;
  html?: string;
  props?: Record<string, unknown>;
  kids?: VNode[];
  init?: (el: HTMLElement) => void;
  /** children made by init (a dropdown's options): left alone on updates */
  own?: boolean;
}
type El = HTMLElement & { __v?: VNode };

export function h(tag: string, o: Omit<VNode, "tag" | "kids"> = {}, kids?: VNode[]): VNode { return { tag, ...o, kids }; }
const keyOf = (v: VNode) => `${v.tag}|${v.key ?? ""}`;

function create(v: VNode): El {
  const el = document.createElement(v.tag) as El;
  update(el, v, true);
  v.init?.(el);
  return el;
}
function update(el: El, v: VNode, fresh = false): void {
  const old = fresh ? undefined : el.__v;
  if ((old?.cls ?? "") !== (v.cls ?? "")) el.className = v.cls ?? "";
  if ((old?.style ?? "") !== (v.style ?? "")) el.setAttribute("style", v.style ?? "");
  const oa = old?.attrs ?? {}, na = v.attrs ?? {};
  for (const k in oa) if (!(k in na)) el.removeAttribute(k);
  for (const k in na) if (oa[k] !== na[k]) el.setAttribute(k, na[k]);
  for (const k in v.props ?? {}) {
    const val = v.props![k];
    // a field being typed in keeps what's typed (Rust mirrors it anyway)
    if (k === "value" && el === document.activeElement && !fresh) continue;
    if ((el as unknown as Record<string, unknown>)[k] !== val) (el as unknown as Record<string, unknown>)[k] = val;
  }
  if (v.html !== undefined) { if (old?.html !== v.html) el.innerHTML = v.html; }
  else if (v.text !== undefined) { if (fresh || old?.text !== v.text) el.textContent = v.text; }
  else if (!v.own) patch(el, v.kids ?? []);
  el.__v = v;
}
export function patch(parent: HTMLElement, vs: VNode[]): void {
  for (let i = 0; i < vs.length; i++) {
    const cur = parent.children[i] as El | undefined;
    if (cur && cur.__v && keyOf(cur.__v) === keyOf(vs[i])) update(cur, vs[i]);
    else if (cur) parent.replaceChild(create(vs[i]), cur);
    else parent.appendChild(create(vs[i]));
  }
  while (parent.children.length > vs.length) parent.removeChild(parent.lastElementChild!);
}

// ---------------------------------------------------------------------------------------------- cells
const css = (argb: number) => `rgba(${(argb >>> 16) & 255},${(argb >>> 8) & 255},${argb & 255},${((argb >>> 24) & 255) / 255})`;
let opts: string[][] = [];

/** the little HTML the detail texts use: h3, p, b, i, br (anything else becomes text) */
function clean(html: string): string {
  const doc = new DOMParser().parseFromString(`<div>${html}</div>`, "text/html");
  const out = (n: Node): string => {
    if (n.nodeType === Node.TEXT_NODE) return esc(n.textContent ?? "");
    if (n.nodeType !== Node.ELEMENT_NODE) return "";
    const tag = (n as Element).tagName.toLowerCase();
    const inner = Array.from(n.childNodes).map(out).join("");
    return ["h3", "p", "b", "i", "br"].includes(tag) ? (tag === "br" ? "<br>" : `<${tag}>${inner}</${tag}>`) : inner;
  };
  return Array.from(doc.body.firstChild!.childNodes).map(out).join("");
}
const esc = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");

/** a datalist for typed-text dropdowns, shared by identical option lists */
const lists = new Map<string, string>();
function datalist(o: string[]): string {
  const sig = o.join("\u0001");
  let id = lists.get(sig);
  if (!id) {
    id = `dl${lists.size}`;
    lists.set(sig, id);
    const dl = document.createElement("datalist");
    dl.id = id;
    for (const x of o) if (x) { const op = document.createElement("option"); op.value = x.split("\u001f")[0]; dl.appendChild(op); }
    document.getElementById("datalists")!.appendChild(dl);
  }
  return id;
}

function textCell(c: Cell): VNode {
  const st: string[] = [];
  if (c.fg && c.fg !== FG) st.push(`color:${css(c.fg)}`);
  if (c.bg) st.push(`background:${css(c.bg)}`);
  if (c.size && c.size !== 13) st.push(`font-size:${c.size}px`);
  let cls = c.wrap ? "para" : "t";
  if (c.bold) cls += " bold";
  if (c.italic) cls += " ital";
  if (c.sym) cls += " sym";
  if (c.bg && c.w === 0) cls += " banner";
  else if (c.bg) cls += " status";
  if (c.fg === 0xff6e6e6e && c.wrap) cls += " hint";
  return h(c.wrap || (c.bg && c.w === 0) ? "div" : "span", { key: "t", cls, style: st.join(";"), text: c.text, attrs: c.tip ? { title: c.tip } : {} });
}

function cell(c: Cell, which: number): VNode {
  const tip: Record<string, string> = c.tip ? { title: c.tip } : {};
  const dis = !c.enabled;
  const w = c.w > 0 ? `width:${c.w}px` : "";
  switch (c.kind) {
    case K.TEXT: return textCell(c);
    case K.EDIT: {
      // a date: the browser's date control, unless an older file holds a free-text date (then text, so it isn't lost)
      const isDate = c.date && (c.value === "" || /^\d{4}-\d{2}-\d{2}$/.test(c.value));
      return h("input", { key: `${isDate ? "d" : "e"}${c.id}`, attrs: { type: isDate ? "date" : "text", placeholder: c.text, spellcheck: "false", "data-id": String(c.id), ...tip }, style: w,
        props: { value: c.value, disabled: dis }, init: el => { el.addEventListener("input", () => edit(+el.dataset.id!, (el as HTMLInputElement).value));
          if (c.on) setTimeout(() => el.focus(), 0); } });
    }
    case K.MULTI:
      return h("textarea", { key: `m${c.id}`, attrs: { rows: String(c.num), placeholder: c.text, "data-id": String(c.id) }, props: { value: c.value, disabled: dis },
        init: el => el.addEventListener("input", () => edit(+el.dataset.id!, (el as HTMLTextAreaElement).value)) });
    case K.SPIN:
      return h("span", { key: `n${c.id}`, cls: dis ? "num off" : "num", style: `width:${c.w || 84}px`, attrs: tip }, [
        h("input", { attrs: { type: "text", inputmode: "numeric", "data-id": String(c.id) }, props: { value: c.value, disabled: dis },
          init: el => el.addEventListener("input", () => edit(+el.dataset.id!, (el as HTMLInputElement).value)) }),
        h("span", { cls: "arr" }, [
          h("button", { text: "▲", attrs: { tabindex: "-1", "data-id": String(c.id) }, props: { disabled: dis || c.num >= c.hi },
            init: el => el.addEventListener("click", () => edit(+el.dataset.id!, "▴")) }),
          h("button", { text: "▼", attrs: { tabindex: "-1", "data-id": String(c.id) }, props: { disabled: dis || c.num <= c.lo },
            init: el => el.addEventListener("click", () => edit(+el.dataset.id!, "▾")) }),
        ]),
      ]);
    case K.COMBO: {
      const o = c.oi >= 0 ? opts[c.oi] : [];
      if (c.on) {          // typed text, with the options as suggestions
        return h("input", { key: `c${c.id}`, attrs: { type: "text", list: datalist(o), spellcheck: "false", "data-id": String(c.id), ...tip }, style: w,
          props: { value: c.value, disabled: dis }, init: el => el.addEventListener("input", () => edit(+el.dataset.id!, (el as HTMLInputElement).value)) });
      }
      return selectNode(c, o.some(x => x.split("\u001f")[0] === c.value) ? o : [c.value, ...o], w, dis, tip);          // options may carry a hover text
    }
    case K.CHECK:
      return h("label", { key: `k${c.id}`, cls: dis ? "chk off" : "chk", attrs: tip }, [
        h("input", { attrs: { type: "checkbox", "data-id": String(c.id) }, props: { checked: c.on, disabled: dis },
          init: el => el.addEventListener("change", () => edit(+el.dataset.id!, (el as HTMLInputElement).checked ? "1" : "0")) }),
        ...(c.text ? [h("span", { text: c.text })] : []),
      ]);
    case K.RADIO:
      return h("label", { key: `r${c.id}`, cls: dis ? "chk off" : "chk" }, [
        h("input", { attrs: { type: "radio", "data-id": String(c.id) }, props: { checked: c.on, disabled: dis },
          init: el => el.addEventListener("click", () => click(+el.dataset.id!)) }),
        h("span", { text: c.text }),
      ]);
    case K.BUTTON:
      return h("button", { key: `b${c.id}`, text: c.text, attrs: { "data-id": String(c.id), ...tip }, props: { disabled: dis },
        init: el => el.addEventListener("click", () => click(+el.dataset.id!)) });
    case K.SELECT:
      return h("div", { key: `l${c.id}`, cls: `sel${c.on ? " on" : ""}${c.bold ? " bold" : ""}${c.reveal ? " reveal" : ""}`, text: c.text, attrs: { "data-id": String(c.id), ...tip },
        init: el => { el.addEventListener("click", () => click(+el.dataset.id!)); el.addEventListener("dblclick", () => ev({ t: "Dbl", a: +el.dataset.id! })); } });
    case K.SPACE: return h("span", { key: "sp", style: `width:${c.w}px;flex:none` });
    case K.SEP: return h("hr", { key: "hr", cls: "sep" });
    case K.LIST: return listNode(c, which);
    case K.RICH: return h("div", { key: "rich", cls: "rich", html: clean(c.rich) });
    case K.HTML:
      return h("iframe", { key: "html", cls: "sheet", attrs: { sandbox: "allow-same-origin", srcdoc: c.rich },
        init: el => el.addEventListener("load", () => {          // as tall as the sheet
          const d = (el as HTMLIFrameElement).contentDocument;
          if (d) (el as HTMLIFrameElement).style.height = `${d.documentElement.scrollHeight + 20}px`;
        }) });
  }
  return h("span", { key: "?" });
}

/** a dropdown; rebuilt when its options change */
function selectNode(c: Cell, all: string[], w: string, dis: boolean, tip: Record<string, string>): VNode {
  // c.text: the blank entry's grey placeholder (e.g. "optional"), shown while nothing is chosen
  return h("select", { key: `s${c.id}|${hash(all.join("\u0001"))}`, own: true, cls: c.text && !c.value ? "ph" : "",
    attrs: { "data-id": String(c.id), ...tip }, style: w, props: { disabled: dis, value: c.value },
    init: el => {
      for (const x of all) {          // "value\u001ftip": an option with its own hover text
        const [v, t] = x.split("\u001f");
        const op = document.createElement("option"); op.value = v; op.textContent = v || c.text || " ";
        if (!v && c.text) op.className = "ph";
        if (t) op.title = t;
        el.appendChild(op);
      }
      (el as HTMLSelectElement).value = c.value;
      el.addEventListener("change", () => {
        const v = (el as HTMLSelectElement).value;
        if (c.text) el.classList.toggle("ph", !v);
        edit(+el.dataset.id!, v);
      });
    } });
}
function hash(s: string): number { let x = 5381; for (let i = 0; i < s.length; i++) x = ((x * 33) ^ s.charCodeAt(i)) >>> 0; return x; }

/** a scrolling list (the gear catalog on the page, the picker in a dialog) */
let pageList: Row[] = [];
let dialogList: Row[] = [];
function listNode(c: Cell, which: number): VNode {
  const rows = which === 0 ? pageList : dialogList;
  const widths = c.cols;
  const head = c.text ? [h("div", { cls: "lrow lhead" }, [h("span", { cls: "mark" }),
    ...c.text.split("\t").map((t, k) => h("span", { cls: "bold sorth", style: k < widths.length ? `width:${widths[k]}px` : "", text: t,
      attrs: { "data-col": String(k), title: "Sort by this column (click again to reverse)" },
      init: el => el.addEventListener("click", () => ev({ t: "List", a: [which, -1 - +el.dataset.col!, false] })) }))])] : [];
  return h("div", { key: `list${which}`, cls: "list", style: `height:${c.lo}px;width:${c.w}px` }, [...head, ...rows.map((r, i) =>
    h("div", { cls: `lrow${r.selected ? " on" : ""}${r.bad ? " bad" : ""}`, style: `padding-left:${r.level * 18 + 4}px`, attrs: { "data-row": String(i), ...(r.tip ? { title: r.tip } : {}) },
      init: el => {
        el.addEventListener("click", e => ev({ t: "List", a: [which, +el.dataset.row!, e.ctrlKey || e.metaKey || e.shiftKey] }));
        el.addEventListener("dblclick", () => ev({ t: "ListDbl", a: [which, +el.dataset.row!] }));
        el.addEventListener("contextmenu", e => { popAt = [e.clientX, e.clientY]; popHidden = false; ev({ t: "ListMenu", a: [which, +el.dataset.row!] }); });
      } }, [
      h("span", { cls: "mark", text: r.mark === "▸" ? "▶" : r.mark === "▾" ? "▼" : r.mark }),
      ...r.cols.map((t, k) => h("span", { cls: `${r.bold ? "bold" : ""}${r.italic ? " ital" : ""}`, style: k < widths.length ? `width:${widths[k]}px` : "", text: t })),
    ]))]);
}

// ---------------------------------------------------------------------------------------------- blocks > columns > panels > rows
function panelKids(p: Panel, which: number): VNode[] {
  const out: VNode[] = [];
  if (p.title) out.push(h("div", { key: "title", cls: "ptitle", text: p.title }));
  let i = 0;
  while (i < p.items.length) {
    const it = p.items[i];
    if (it.grid > 0) {          // a grid: consecutive rows of one grid become a table, cells drawn together share a column
      const rows: Item[] = [];
      while (i < p.items.length && p.items[i].grid === it.grid) rows.push(p.items[i++]);
      const ncol = Math.max(...rows.map(r => r.cells.reduce((m, c) => Math.max(m, c.gcol + 1), 0)), 1);
      const table = rows.some(r => r.table);
      // a data table's first row is its header when it's all bold text
      const head = table && rows[0].cells.length > 0 && rows[0].cells.every(c => c.kind === K.TEXT && (c.bold || c.text === ""));
      // a column that's empty text in every row (e.g. the Point Buy column when another method is used, or the ware columns
      // of the armor table) isn't drawn; the header doesn't count, except in a table with no rows yet
      const body = head && rows.length > 1 ? rows.slice(1) : rows;
      const used = Array.from({ length: ncol }, (_, k) => body.some(r => r.cells.some(c => c.gcol === k && !(c.kind === K.TEXT && c.text === ""))));
      if (it.vert && head) {          // on its side (the classic interface's detail pane): a row per column, header then value
        out.push(h("table", { key: "vert", cls: "grid form vert" }, [h("tbody", {}, Array.from({ length: ncol }, (_, k) => k).filter(k => used[k]).map(k =>
          h("tr", { cls: body.some(r => r.bad) && rows[0].cells.some(c => c.gcol === k && c.text === "Status") ? "bad" : "" }, [
            h("th", {}, rows[0].cells.filter(c => c.gcol === k).map(c => cell({ ...c, bold: false }, which))),
            ...body.map(r => { const cs = r.cells.filter(c => c.gcol === k).map(c => cell(c, which)); return h("td", {}, cs.length > 1 ? [h("div", { cls: "grp" }, cs)] : cs); }),
          ])))]));
        continue;
      }
      out.push(h("table", { key: table ? "table" : "form", cls: table ? "grid table" : "grid form" }, [h("tbody", {}, rows.map((r, ri) => {
        const tds: VNode[] = [];
        for (let k = 0; k < ncol; k++) {
          if (!used[k]) continue;
          const cs = r.cells.filter(c => c.gcol === k).map(c => cell(c, which));
          tds.push(h(head && ri === 0 ? "th" : "td", {}, cs.length > 1 ? [h("div", { cls: "grp" }, cs)] : cs));
        }
        const isBody = !(head && ri === 0);
        return h("tr", { cls: [r.stripe && isBody ? "stripe" : "", r.bad && isBody ? "bad" : ""].filter(x => x).join(" ") }, tds);
      }).concat(head && rows.length === 1          // no rows yet: an empty white area under the headers, as an empty Qt table
        ? [h("tr", { cls: "none" }, [h("td", { attrs: { colspan: String(used.filter(x => x).length) } })])] : []))]));
    } else {
      out.push(h("div", { key: "line", cls: it.stripe ? "line stripe" : "line" }, it.cells.map(c => cell(c, which))));
      i++;
    }
  }
  return out;
}
export function blocksNode(blocks: Block[], which: number): VNode[] {
  return blocks.map(b => h("div", { cls: "block" }, b.cols.map(c =>
    h("div", { cls: c.stretch ? "col stretch" : "col" }, c.panels.map(p => h("div", { cls: p.popup ? "panel popup" : p.framed ? "panel framed" : "panel" }, panelKids(p, which)))))));
}
/** context menus (a popup panel): shown where the mouse was right-clicked, hidden by a click elsewhere until the next one */
let popAt: [number, number] = [0, 0];
let popHidden = false;
export function placePopups(): void {
  document.querySelectorAll<HTMLElement>(".panel.popup").forEach(p => {
    p.style.display = popHidden ? "none" : "";
    const r = p.getBoundingClientRect();
    p.style.left = `${Math.max(0, Math.min(popAt[0], innerWidth - r.width - 4))}px`;
    p.style.top = `${Math.max(0, Math.min(popAt[1], innerHeight - r.height - 4))}px`;
  });
}
document.addEventListener("mousedown", e => {
  if (!(e.target as HTMLElement).closest?.(".panel.popup")) { popHidden = true; placePopups(); }
}, true);
document.addEventListener("keydown", e => { if (e.key === "Escape") { popHidden = true; placePopups(); } });

// ---------------------------------------------------------------------------------------------- menus
export interface MItem { label: string; cmd?: string; key?: string; off?: boolean; sub?: MItem[]; sep?: boolean }
export const PAGE_KEYS = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];
function menus(v: View): { title: string; items: MItem[] }[] {
  const all = menusAll(v);
  if (!WEB) return all;
  const skip = new Set(["recent", "quit", "update_check", "update_toggle"]);          // the browser's version is always current
  for (const m of all) {
    m.items = m.items.filter(i => !(i.cmd && skip.has(i.cmd)) && !(i.label === "Open recent"));
    for (const i of m.items) if (i.cmd === "rebooks") i.label = "Choose rulebook PDFs…";
    m.items = m.items.filter((i, k, a) => !(i.sep && (k === 0 || a[k - 1].sep || k === a.length - 1)));
  }
  return all;
}
let extraMenus: (v: View) => { title: string; items: MItem[] }[] = () => [];
function menusAll(v: View): { title: string; items: MItem[] }[] {
  return [
    { title: "File", items: [
      { label: "New character", cmd: "new", key: "Ctrl+N" }, { label: "Open…", cmd: "open", key: "Ctrl+O" },
      { label: "Open recent", sub: v.recent.length ? v.recent.map(p => ({ label: p, cmd: `recent:${p}` })) : [{ label: "(none)", off: true }] },
      { label: "Save", cmd: "save", key: "Ctrl+S" }, { label: "Save as…", cmd: "saveas" }, { label: "", sep: true },
      { label: "Load example character (Razor)", cmd: "example" }, { label: "", sep: true },
      { label: "Export character sheet as PDF…", cmd: "pdf" }, { label: "Export character sheet as HTML…", cmd: "html" },
      { label: "Export for Roll20…", cmd: "roll20" }, { label: "Export for Foundry (untested)…", cmd: "foundry" }, { label: "Print character sheet…", cmd: "print" }, { label: "", sep: true },
      { label: "Rulebook PDFs…", cmd: "books" }, { label: "Reacquire PDFs", cmd: "rebooks" }, { label: "", sep: true },
      { label: "Quit", cmd: "quit" },
    ] },
    { title: "Edit", items: [
      { label: "Undo", cmd: "undo", key: "Ctrl+Z", off: !v.canUndo }, { label: "Redo", cmd: "redo", key: "Ctrl+Y", off: !v.canRedo },
    ] },
    ...extraMenus(v),
    { title: "Help", items: [{ label: "Rules built in", cmd: "rules" }, { label: "", sep: true },
      { label: "Check for updates now", cmd: "update_check" },
      { label: `Check for updates at start: ${v.checkUpdates ? "on" : "off"}`, cmd: "update_toggle" }, { label: "", sep: true },
      { label: "About", cmd: "about" }] },
  ];
}
let openMenu = -1;
function menuItems(items: MItem[]): VNode[] {
  return items.map(m => m.sep ? h("div", { cls: "msep" }) : h("div", {
    cls: `mi${m.off ? " off" : ""}${m.sub ? " sub" : ""}`, attrs: { "data-cmd": m.cmd ?? "" },
    init: el => el.addEventListener("click", e => {
      const cmd = el.dataset.cmd;
      if (!cmd || el.classList.contains("off")) return;
      e.stopPropagation();
      openMenu = -1;
      renderMenus();
      send("menu", { m: cmd });
    }) }, [h("span", { text: m.label }), ...(m.key ? [h("span", { cls: "key", text: m.key })] : []),
           ...(m.sub ? [h("span", { cls: "key", text: "▶" }), h("div", { cls: "items" }, menuItems(m.sub))] : [])]));
}
export let lastView: View | null = null;
function renderMenus(): void {
  if (!lastView) return;
  patch(document.getElementById("menubar")!, menus(lastView).map((m, i) => h("div", { cls: `menu${openMenu === i ? " open" : ""}`, attrs: { "data-i": String(i) } }, [
    h("div", { cls: "title", text: m.title, init: el => {
      el.addEventListener("click", e => { e.stopPropagation(); const k = +(el.parentElement as HTMLElement).dataset.i!; openMenu = openMenu === k ? -1 : k; renderMenus(); });
      el.addEventListener("mouseenter", () => { const k = +(el.parentElement as HTMLElement).dataset.i!; if (openMenu >= 0 && openMenu !== k) { openMenu = k; renderMenus(); } });
    } }),
    h("div", { cls: "items" }, menuItems(m.items)),
  ])));
}
document.addEventListener("click", () => { if (openMenu >= 0) { openMenu = -1; renderMenus(); } });

// ---------------------------------------------------------------------------------------------- shared by both windows
let commitTimer = 0;
let msgTimer = 0;
export interface Window_ {
  /** the program's own part of the window (strip and page list, or tabs and summary panel) */
  draw: (v: View) => void;
  /** show a status message (blank: clear it) */
  statusMsg: (msg: string) => void;
  /** menus between Edit and Help (the page list's Go menu, the classic's tabs) */
  menus: (v: View) => { title: string; items: MItem[] }[];
  /** the menu command for Ctrl+1..9 */
  goKey: (k: number) => string;
}
function renderAll(o: Window_, v: View): void {
  lastView = v;
  opts = v.opts;
  pageList = v.list;
  dialogList = v.dialog?.list ?? [];
  document.title = v.title;
  renderMenus();
  o.draw(v);
  placePopups();
  o.statusMsg(v.msg);
  clearTimeout(msgTimer);
  if (v.msg) msgTimer = window.setTimeout(() => o.statusMsg(""), 5000);
  const ov = document.getElementById("overlay")!;
  if (v.dialog) {
    ov.hidden = false;
    document.getElementById("dialog")!.style.width = `${v.dialog.width}px`;
    document.getElementById("dialog-title")!.textContent = v.dialog.title;
    patch(document.getElementById("dialog-body")!, [h("div", { cls: "blocks", key: `d${v.dialog.title}` }, blocksNode(v.dialog.blocks, 1))]);
  } else {
    ov.hidden = true;
    patch(document.getElementById("dialog-body")!, []);
  }
  // career mode: the spending check runs once typing pauses (Rust keeps "pending" until it ran)
  clearTimeout(commitTimer);
  if (v.pending) commitTimer = window.setTimeout(() => send("commit"), v.commitMs);
}

/** start the window (the desktop program, or the web app in a browser) */
export function start(o: Window_): void {
  extraMenus = o.menus;
  render = v => renderAll(o, v);
  // keyboard shortcuts (as in the other apps); Ctrl+Z / Ctrl+Y in a text field undo the typing instead
  document.addEventListener("keydown", e => {
    if (!(e.ctrlKey || e.metaKey) || e.altKey) return;
    const inText = (e.target as HTMLElement).matches?.("input[type=text], textarea");
    const k = e.key.toLowerCase();
    const map: Record<string, string> = { n: "new", o: "open", s: "save", z: e.shiftKey ? "redo" : "undo", y: "redo" };
    if (PAGE_KEYS.includes(k) && !e.shiftKey) { e.preventDefault(); send("menu", { m: o.goKey(+k - 1) }); return; }
    if (map[k] && !(inText && (k === "z" || k === "y"))) { e.preventDefault(); send("menu", { m: map[k] }); }
    if (!WEB && (k === "r" || k === "p")) e.preventDefault();          // no web view reload / print (a browser keeps them)
  });
  document.addEventListener("contextmenu", e => { if (!(e.target as HTMLElement).matches?.("input[type=text], textarea")) e.preventDefault(); });
  boot().catch(e => { console.error(e); o.statusMsg(`Couldn't start: ${e}`); });
}

// ---------------------------------------------------------------------------------------------- start
async function boot(): Promise<void> {
  if (!WEB) {
    listen("refresh", () => send("view"));          // e.g. closing the window asked about saving first
    send("view");
    return;
  }
  const status = document.getElementById("statusbar")!;
  status.textContent = "Loading…";
  // the engine (wasm-bindgen's module, next to this page in pkg/) and the rules data
  const pkg = "./pkg/sr6.js";          // made by wasm-bindgen when the site is built (web/build_web.sh), not bundled
  const mod = await import(pkg) as unknown as Wasm & { default: () => Promise<unknown> };
  await mod.default();
  wasm = mod;
  for (let k = 0; k < localStorage.length; k++) {          // settings kept from earlier visits
    const key = localStorage.key(k)!;
    if (key.startsWith("sr6:")) wasm.stage(key.slice(4), new TextEncoder().encode(localStorage.getItem(key) ?? ""));
  }
  wasm.start(await (await fetch("sr6data.json")).text());
  status.textContent = "";
  window.addEventListener("beforeunload", e => { if (dirty) { e.preventDefault(); e.returnValue = ""; } });
  send("view");
}
