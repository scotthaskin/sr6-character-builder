// Shadowrun 6E Character Builder: the window's own layout, in either interface (the shared parts are in core.ts):
// - the page list: a summary strip, the pages on the left;
// - the classic interface (user's request, Dec 2026; View > Classic interface, kept in the settings), laid out like
//   Chummer5a: a toolbar, the character as a document tab, a row of tabs, the tab's contents with a summary panel on
//   the right and status bar segments (classic.css; our own code and drawings).
import { start, patch, h, blocksNode, send, PAGE_KEYS, type View, type VNode, type MItem } from "./core";

// ---------------------------------------------------------------------------------------------- the page list
let shownPage = -1;
function drawList(v: View): void {
  document.getElementById("strip-name")!.textContent = v.name;
  patch(document.getElementById("strip-right")!, v.right.map(t => h("span", { text: t })));
  const st = document.getElementById("strip-status")!;
  st.textContent = v.status;
  st.className = `pill ${v.legal ? "ok" : "bad"}`;
  patch(document.getElementById("nav")!, v.nav.map(n => h("div", { cls: `${n.p === v.page ? "cur" : ""}${n.bad ? " badp" : ""}`, text: n.text, attrs: { "data-i": String(n.p) },
    init: el => el.addEventListener("click", () => send("menu", { m: `page:${el.dataset.i}` })) })));
  const page = document.getElementById("page")!;
  patch(page, [h("div", { cls: "blocks", key: `p${v.page}` }, blocksNode(v.blocks, 0))]);
  if (shownPage !== v.page) { shownPage = v.page; document.getElementById("page-scroll")!.scrollTo(0, 0); }
  // career mode: the right-hand panel beside every page (Karma, nuyen, condition, combat, attributes)
  const side = document.getElementById("std-side")!;
  side.hidden = !v.side;
  patch(side, v.side ? [h("div", { cls: "blocks", key: "side" }, blocksNode(v.side, 2))] : []);
  // a cell to bring into view once (e.g. gear just bought)
  page.querySelector(".reveal")?.scrollIntoView({ block: "center", inline: "nearest" });
}

// ---------------------------------------------------------------------------------------------- the classic interface
// toolbar: our own small line drawings (24 x 24, stroke only)
const ICONS: Record<string, string> = {
  new: "M6 3h8l4 4v14H6z M14 3v4h4",
  open: "M3 7h6l2 2h10v10H3z",
  save: "M5 4h12l3 3v13H5z M8 4v5h8V4 M8 20v-6h8v6",
  print: "M7 9V4h10v5 M5 9h14v7H5z M7 14h10v6H7z",
  pdf: "M6 3h8l4 4v14H6z M9 12h6 M9 15h6 M9 18h4",
  undo: "M9 7L4 12l5 5 M4 12h10a5 5 0 0 1 0 10h-2",
  redo: "M15 7l5 5-5 5 M20 12H10a5 5 0 0 0 0 10h2",
  example: "M12 3l2.5 5.5L20 9l-4 4 1 6-5-3-5 3 1-6-4-4 5.5-.5z",
};
function tool(cmd: string, tip: string, off = false): VNode {
  return h("button", { key: `tb${cmd}`, cls: "tool", attrs: { title: tip, "data-cmd": cmd }, props: { disabled: off },
    html: `<svg viewBox="0 0 24 24" width="18" height="18"><path d="${ICONS[cmd]}" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round" stroke-linecap="round"/></svg>`,
    init: el => el.addEventListener("click", () => send("menu", { m: el.dataset.cmd! })) });
}
let shownTab = -1;
function drawClassic(v: View): void {
  const c = v.classic!;
  patch(document.getElementById("toolbar")!, [
    tool("new", "New character (Ctrl+N)"), tool("open", "Open… (Ctrl+O)"), tool("save", "Save (Ctrl+S)"), h("span", { key: "s1", cls: "tsep" }),
    tool("print", "Print character sheet"), tool("pdf", "Export character sheet as PDF"), h("span", { key: "s2", cls: "tsep" }),
    tool("undo", "Undo (Ctrl+Z)", !v.canUndo), tool("redo", "Redo (Ctrl+Y)", !v.canRedo), h("span", { key: "s3", cls: "tsep" }),
    tool("example", "Load the example character"),
  ]);
  const unsaved = v.title.split(" — ")[0].endsWith(" *");
  patch(document.getElementById("mdi")!, [h("div", { key: "doc", cls: `doc${v.legal ? "" : " bad"}`, attrs: { title: v.status } }, [
    h("span", { cls: "dot" }), h("span", { text: `${c.char}${unsaved ? " *" : ""}` })])]);
  patch(document.getElementById("tabs")!, c.tabs.map(t => h("div", { key: `t${t.i}`, cls: `tab${t.i === c.tab ? " on" : ""}${t.bad ? " badp" : ""}`, text: t.text,
    attrs: { "data-i": String(t.i), title: t.bad ? "Something on this tab needs attention" : "" },
    init: el => el.addEventListener("click", () => send("menu", { m: `ctab:${el.dataset.i}` })) })));
  const page = document.getElementById("c-page")!;
  patch(page, [h("div", { cls: "blocks", key: `p${c.tab}` }, blocksNode(v.blocks, 0))]);
  if (shownTab !== c.tab) { shownTab = c.tab; document.getElementById("c-page-scroll")!.scrollTo(0, 0); }
  page.querySelector(".reveal")?.scrollIntoView({ block: "center", inline: "nearest" });
  patch(document.getElementById("side")!, [h("div", { cls: "blocks", key: "side" }, blocksNode(c.side ?? [], 0))]);
}

// ---------------------------------------------------------------------------------------------- either
let classicOn = false;
let tabOrder: number[] = [];          // Ctrl+number: the n-th tab shown (Magic is hidden for a Mundane)
function draw(v: View): void {
  const on = !!v.classic;
  if (on !== classicOn) {          // switched: the other interface's page is cleared (its widget ids are reused)
    classicOn = on;
    document.body.classList.toggle("classic", on);
    patch(document.getElementById(on ? "page" : "c-page")!, []);
    patch(document.getElementById(on ? "nav" : "side")!, []);
    shownPage = shownTab = -1;
  }
  if (on) drawClassic(v); else drawList(v);
  tabOrder = v.classic?.tabs.map(t => t.i) ?? [];
  patch(document.getElementById("sb-right")!, (v.classic?.status ?? []).map((t, k) => h("span", { key: `s${k}`, cls: "seg", text: t })));
}
function viewMenu(v: View): { title: string; items: MItem[] }[] {
  // Interface menu (user's request, Dec 2026): the two interfaces, the one in use ticked; "Original" = the page list
  const iface = { title: "Interface", items: [{ label: `${v.classic ? "" : "✓ "}Original`, cmd: "interface:original" },
                                              { label: `${v.classic ? "✓ " : ""}Classic (Chummer-style)`, cmd: "interface:classic" },
                                              // the original interface's side panel in play (user's request, Dec 2026); the Classic one is never hidden
                                              ...(v.classic ? [] : [{ label: "", sep: true }, { label: `${v.sideShown ? "✓ " : ""}Side panel`, cmd: "side_panel" }]),
                                              // experimental features, both interfaces (user's request, Dec 2026: off by default)
                                              { label: "", sep: true }, { label: `${v.experimental ? "✓ " : ""}Experimental features`, cmd: "experimental" }] as MItem[] };
  if (v.classic) {
    return [{ title: "View", items: v.classic.tabs.map((t, k) => ({ label: t.text, cmd: `ctab:${t.i}`, key: k < 9 ? `Ctrl+${PAGE_KEYS[k]}` : undefined })) }, iface];
  }
  return [{ title: "Go", items: v.nav.map(n => ({ label: n.text, cmd: `page:${n.p}`, key: n.p < 9 ? `Ctrl+${PAGE_KEYS[n.p]}` : undefined })) }, iface];
}

start({
  draw,
  statusMsg: m => { document.getElementById("statusbar")!.textContent = m || (classicOn ? "Ready" : ""); },
  menus: viewMenu,
  goKey: k => classicOn ? (k < tabOrder.length ? `ctab:${tabOrder[k]}` : "") : `page:${k}`,
});
