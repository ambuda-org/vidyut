import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { Vidyut } from "/static/vidyut-prakriya.js";
import {
  VidyutWidget,
  chainOf,
  colIndex,
  evaluate,
  firstTable,
  parseOptions,
  pickDerivation,
  resolveScheme,
  ruleCells,
  isMinorRule,
  stepClass,
  ruleUrl,
  rowIndex,
  transliterate,
  widgetStepRows,
} from "../../www/static/vidyut-widget.js";

const texts = {
  sutras: { "4.1.2": "svOjasamOw..." },
  kaumudi: { 12: "kOmudI text" },
};
const vidyut = new Vidyut();
vidyut.loadDhatupatha(readFileSync(resolve(process.cwd(), "../../www/static/data/dhatupatha.tsv"), "utf8"));
const engine = { vidyut, texts, sanscript: null };

const RAMA = "(sup (:prAtipadika rAma) puM)";
const DVI = "(sup (:prAtipadika dvi) strI)";
// A derivation that has a dhatu with an artha, and a krdanta base.
const VATAPRAMI = "(sup (:kfdanta (:DAtu (mA\\N juhotyAdi) (upasarga pra)) I (upapada vAta)) puM)";

const evaluated = (lisp) => evaluate(engine, parseOptions({ lisp }));
const mount = () => document.body.appendChild(document.createElement("div"));
const rendered = async (options) => {
  const container = mount();
  const handle = VidyutWidget.render(container, options, { engine });
  await handle.ready;
  return { container, handle };
};

describe("parseOptions", () => {
  it("needs an expression", () => {
    expect(parseOptions({}).error).toContain("lispz");
    expect(parseOptions({ lisp: RAMA }).view).toBe("table");
  });

  it("fills in the defaults", () => {
    const o = parseOptions({ lisp: RAMA });
    expect(o).toMatchObject({ rules: "both", ruleLinks: true, linkTarget: "_blank", script: "deva", dhatu: true });
  });

  it("rejects an unknown value and says what is allowed", () => {
    expect(parseOptions({ lisp: RAMA, view: "pie" }).error).toBe("Unknown view 'pie'; use table, row, cell, derivation.");
    expect(parseOptions({ lisp: RAMA, rules: "all" }).error).toContain("number, text, both");
    expect(parseOptions({ lisp: RAMA, script: "tamil" }).error).toContain("deva, slp1, iast");
    for (const script of ["deva", "slp1", "iast", "itrans", "telugu", "kannada"]) {
      expect(parseOptions({ lisp: RAMA, script }).script).toBe(script);
    }
  });

  it("names the selector that a view is missing", () => {
    expect(parseOptions({ lisp: RAMA, view: "row" }).error).toContain("`row`");
    expect(parseOptions({ lisp: RAMA, view: "cell", row: "1" }).error).toContain("`col`");
  });

  it("reads URL parameters and flags", () => {
    const o = parseOptions(new URLSearchParams("lisp=x&view=row&row=7&ruleLinks=false&dhatu=0"));
    expect(o).toMatchObject({ view: "row", row: "7", ruleLinks: false, dhatu: false });
  });
});

describe("tables", () => {
  const table = firstTable(evaluated(RAMA));

  it("finds rows and columns by label or number", () => {
    expect(rowIndex(table, "saptamI")).toBe(6);
    expect(rowIndex(table, "SAPTAMI")).toBe(6);
    expect(rowIndex(table, "7")).toBe(6);
    expect(rowIndex(table, "9")).toBe(-1);
    expect(colIndex(table, "bahu")).toBe(2);
    expect(colIndex(table, "3")).toBe(2);
    expect(colIndex(table, "x")).toBe(-1);
  });

  it("picks the first form when nothing is given", () => {
    const p = pickDerivation(table, parseOptions({ lisp: RAMA }));
    expect(p.derivation.text).toBe("rAmaH");
  });

  it("picks the form of a row and column, and a word before them", () => {
    expect(pickDerivation(table, { row: "saptamI", col: "eka", word: null }).derivation.text).toBe("rAme");
    expect(pickDerivation(table, { row: "saptamI", col: null, word: null }).derivation.text).toBe("rAme");
    expect(pickDerivation(table, { row: "saptamI", col: "eka", word: "rAmAn" }).derivation.text).toBe("rAmAn");
  });

  it("reports what is wrong", () => {
    expect(pickDerivation(table, { word: "gOH", row: null, col: null }).error).toContain("does not derive 'gOH'");
    expect(pickDerivation(table, { row: "x", col: null, word: null }).error).toContain("Unknown row 'x'");
    expect(pickDerivation(table, { row: "1", col: "x", word: null }).error).toContain("Unknown column 'x'");
  });

  it("skips an empty cell when only the row is given", () => {
    const dvi = firstTable(evaluated(DVI));
    // `dvi` has forms in the dual only.
    expect(pickDerivation(dvi, { row: "praTamA", col: null, word: null }).derivation.text).toBe("dve");
    expect(pickDerivation(dvi, { row: "praTamA", col: "eka", word: null }).error).toBe("That cell is empty.");
    expect(pickDerivation(dvi, parseOptions({ lisp: DVI })).derivation.text).toBe("dve");
  });
});

describe("rules", () => {
  const sutra = { source: "ashtadhyayi", code: "4.1.2" };

  it("links each source to ashtadhyayi.com", () => {
    expect(ruleUrl(sutra)).toBe("https://ashtadhyayi.com/sutraani/4.1.2");
    expect(ruleUrl({ source: "varttika", code: "7.1.26.1" })).toBe("https://ashtadhyayi.com/sutraani/7.1.26.1");
    expect(ruleUrl({ source: "kaumudi", code: "12" })).toBe("https://ashtadhyayi.com/sutraani/sk12");
    expect(ruleUrl({ source: "unadi", code: "1.235:2" })).toBe("https://ashtadhyayi.com/unaadi/?scroll=unaadi-1235");
    expect(ruleUrl({ source: "dhatupatha", code: "01.0001" })).toBe("https://ashtadhyayi.com/dhatu/01.0001");
    expect(ruleUrl({ source: "anyatra", code: "name,text,https://example.com/x" })).toBe("https://example.com/x");
    expect(ruleUrl({ source: "phit", code: "1" })).toBe("https://ashtadhyayi.com/");
  });

  it("names a rule by number, text or both", () => {
    expect(ruleCells(sutra, "number", texts)).toEqual({ text: null, number: { text: "4.1.2", link: true } });
    expect(ruleCells(sutra, "text", texts)).toEqual({ text: { text: "svOjasamOw...", link: true }, number: null });
    expect(ruleCells(sutra, "both", texts)).toEqual({
      text: { text: "svOjasamOw...", link: false },
      number: { text: "4.1.2", link: true },
    });
  });

  it("falls back to the number when a rule has no text", () => {
    const rule = { source: "ashtadhyayi", code: "1.2.3" };
    const number = { text: null, number: { text: "1.2.3", link: true } };
    expect(ruleCells(rule, "text", texts)).toEqual(number);
    expect(ruleCells(rule, "both", texts)).toEqual(number);
  });

  it("prefixes a rule that is not of the Ashtadhyayi", () => {
    expect(ruleCells({ source: "kaumudi", code: "12" }, "number", texts).number.text).toBe("kOmudI 12");
  });
});

describe("script", () => {
  it("drops accent marks, and keeps SLP1 when asked or when there is no Sanscript", () => {
    expect(transliterate("Ci\\di~^r", "slp1", null)).toBe("Cidi~r");
    expect(transliterate("rAma", "deva", null)).toBe("rAma");
    const fake = { t: (s, from, to) => `${to}:${s}` };
    expect(transliterate("rAma", "deva", fake)).toBe("devanagari:rAma");
    expect(transliterate("rAma", "iast", fake)).toBe("iast:rAma");
    expect(transliterate("rAma", "telugu", fake)).toBe("telugu:rAma");
  });
});

describe("derivation rows", () => {
  const derivation = () => {
    const table = firstTable(evaluated(VATAPRAMI));
    return pickDerivation(table, parseOptions({ lisp: VATAPRAMI })).derivation;
  };

  it("leaves out the steps that have no sutra", () => {
    const d = derivation();
    expect(d.history.some((s) => s.rule.code.trim() === "")).toBe(true);
    for (const part of chainOf(d)) {
      const rows = widgetStepRows(part, (t) => t);
      expect(rows.length).toBe(part.history.length);
      expect(rows.some((r) => r.step.rule.code.trim() === "")).toBe(true);
    }
  });

  it("starts from the dhatu and its artha", () => {
    const d = derivation();
    expect(d.dhatus.map((x) => x.upadesha)).toEqual(["mA\\N"]);
    const rows = widgetStepRows(chainOf(d).at(-1), (t) => t);
    expect(rows.filter((r) => r.dhatus.length > 0).length).toBe(1);
  });
});

describe("the Aadesha in a prakriya", () => {
  it("boxes an Aadesha with its term, and joins other terms with a plus", async () => {
    const { container } = await rendered({
      lisp: "(sup (:prAtipadika BrU) puM tftIyA eka)",
      view: "derivation",
      script: "slp1",
    });
    const boxes = [...container.querySelectorAll(".vw-box")];
    expect(boxes.length).toBeGreaterThan(0);
    // The box holds the term and the Aadesha, with no plus between them.
    expect(boxes[0].textContent).toContain("BrU");
    expect(boxes[0].textContent).toContain("uva~N");
    expect(boxes[0].textContent).not.toContain("+");
    // The sup stays outside the box, after a plus.
    expect(boxes[0].parentElement.textContent).toContain("+A");
    expect(boxes[0].nextElementSibling.className).toBe("vw-plus");
  });

  it("puts a faint dot between an Agama and its host in a box", async () => {
    const { container } = await rendered({
      lisp: "(tiN (:DAtu (BU BvAdi)) (la~N kartari prathama eka))",
      view: "derivation",
      script: "slp1",
    });
    const box = [...container.querySelectorAll(".vw-box")].find((b) => b.textContent.includes("aw"));
    expect(box).toBeTruthy();
    expect(box.querySelectorAll(".vw-dot").length).toBe(1);
    // The Aadesha box has a gap and no dot.
    const aadesha = await rendered({ lisp: "(sup (:prAtipadika BrU) puM tftIyA eka)", view: "derivation", script: "slp1" });
    expect(aadesha.container.querySelectorAll(".vw-box .vw-dot").length).toBe(0);
    expect(aadesha.container.querySelectorAll(".vw-box .vw-gap").length).toBeGreaterThan(0);
  });

  it("has no box where there is no Aadesha", async () => {
    const { container } = await rendered({
      lisp: "(sup (:prAtipadika rAma) puM tftIyA eka)",
      view: "derivation",
      script: "slp1",
    });
    expect(container.querySelectorAll(".vw-box").length).toBe(0);
  });
});

describe("render", () => {
  it("shows the whole table by default", async () => {
    const { container } = await rendered({ lisp: RAMA, script: "slp1" });
    expect(container.querySelectorAll("tbody tr").length).toBe(8);
    expect(container.textContent).toContain("rAmeRa");
    expect(container.querySelectorAll("th").length).toBe(4);
  });

  it("shows the samboDanam forms after he", async () => {
    const { container } = await rendered({ lisp: RAMA, script: "slp1" });
    const rows = [...container.querySelectorAll("tbody tr")];
    expect(rows[7].textContent).toBe("samboDanamhe rAmahe rAmOhe rAmAH");
    expect(rows[0].textContent).not.toContain("he ");
    const cell = await rendered({ lisp: RAMA, view: "cell", row: "samboDanam", col: "eka", script: "slp1" });
    expect(cell.container.textContent).toBe("he rAma");
    // The prakriya is still of the form itself.
    rows[7].querySelector("a.vw-form").click();
    expect(container.querySelector("button.vw-back").textContent).toBe("\u00d7 rAma");
  });

  it("titles the table as the Subantani tab does", async () => {
    const { container } = await rendered({ lisp: RAMA, script: "slp1" });
    expect(container.querySelector("table").className).toContain("vw-paradigm");
    expect([...container.querySelectorAll("th")].map((e) => e.textContent.trim())).toEqual(["", "ekavacanam", "dvivacanam", "bahuvacanam"]);
    expect(container.querySelector("tbody td").textContent).toBe("praTamA");
  });

  it("shows the vigraha-vakya of a samasa before its table, and none for a plain word", async () => {
    const NAEKA = "(sup (:samAsa kevala (:avyaya na) (:sup (:prAtipadika eka) puM praTamA eka)) puM)";
    const { container } = await rendered({ lisp: NAEKA, script: "slp1" });
    const vigraha = container.querySelector(".vw-vigraha");
    expect(vigraha.querySelector(".vw-vigraha-title").textContent).toBe("vigrahavAkyam");
    expect(vigraha.querySelector("td.vw-rowlabel").textContent).toContain("nEka");
    expect(vigraha.textContent).toContain("na ekaH");
    // The table of forms follows it.
    expect(container.querySelector("table.vw-paradigm")).not.toBeNull();
    expect(vigraha.compareDocumentPosition(container.querySelector("table.vw-paradigm")) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    // A plain word, or a single row, has no vigraha.
    expect((await rendered({ lisp: RAMA, script: "slp1" })).container.querySelector(".vw-vigraha")).toBeNull();
    expect((await rendered({ lisp: NAEKA, view: "row", row: "saptamI", script: "slp1" })).container.querySelector(".vw-vigraha")).toBeNull();
  });

  it("shows one row", async () => {
    const { container } = await rendered({ lisp: RAMA, view: "row", row: "saptamI", script: "slp1" });
    const cells = [...container.querySelectorAll("tbody tr td")].map((td) => td.textContent);
    expect(cells).toEqual(["saptamI", "rAme", "rAmayoH", "rAmezu"]);
  });

  it("shows one form inline", async () => {
    const { container } = await rendered({ lisp: RAMA, view: "cell", row: "tftIyA", col: "eka", script: "slp1" });
    expect(container.textContent).toBe("rAmeRa");
    expect(container.querySelector("table")).toBeNull();
    expect(container.firstElementChild.tagName).toBe("SPAN");
  });

  it("shows `-` for an empty cell", async () => {
    const { container } = await rendered({ lisp: DVI, view: "cell", row: "praTamA", col: "eka" });
    expect(container.textContent).toBe("-");
  });

  it("shows a derivation with links, and no developer rows", async () => {
    const { container } = await rendered({ lisp: RAMA, view: "derivation", row: "saptamI", col: "eka", script: "slp1" });
    const links = [...container.querySelectorAll("a")];
    expect(links.length).toBeGreaterThan(3);
    expect(links[0].href).toMatch(/^https:\/\/ashtadhyayi\.com\/sutraani\//);
    expect(links[0].target).toBe("_blank");
    expect(container.textContent).not.toContain("====");
    expect(container.textContent).not.toContain("angasya");
    expect(container.querySelector("tr.vw-final").textContent).toBe("rAme");
  });

  it("shows the samjnas of each term behind a button, as the Advanced tab does", async () => {
    const { container } = await rendered({ lisp: RAMA, view: "derivation", script: "slp1" });
    const row = [...container.querySelectorAll("tr.vw-step")].find((tr) => tr.querySelector("td.vw-number").textContent === "1.4.13");
    const buttons = [...row.querySelectorAll("button.vw-samjna-toggle")];
    expect(buttons.length).toBeGreaterThan(0);
    const button = buttons[0];
    const list = button.nextElementSibling;
    expect(list.hidden).toBe(true);
    expect(button.textContent).toBe(String(list.querySelectorAll("span").length));
    // The step added aNga, so it is red.
    expect(list.querySelector(".vw-samjna-new").textContent).toBe("aNga");
    button.click();
    expect(list.hidden).toBe(false);
    expect(button.getAttribute("aria-expanded")).toBe("true");
    button.click();
    expect(list.hidden).toBe(true);
  });

  it("shows an elided term that a step elides", async () => {
    const SAMASA = "(sup (:samAsa tatpuruza (:sup (:prAtipadika rAjan) puM zazWI eka) (:sup (:prAtipadika puruza) puM praTamA eka)) puM)";
    const { container } = await rendered({ lisp: SAMASA, view: "derivation", script: "slp1" });
    const elided = container.querySelector(".vw-elided.vw-changed");
    expect(elided).not.toBeNull();
    expect(elided.title).toBe("Elided term");
  });

  it("leaves out the samjnas and elided terms with samjnas=false", async () => {
    const { container } = await rendered({ lisp: RAMA, view: "derivation", script: "slp1", samjnas: false });
    expect(container.querySelector("button.vw-samjna-toggle")).toBeNull();
    expect(container.querySelector(".vw-elided")).toBeNull();
    expect(parseOptions({ lisp: RAMA }).samjnas).toBe(true);
    expect(parseOptions(new URLSearchParams("lisp=x&samjnas=0")).samjnas).toBe(false);
  });

  it("shows the rule text and its number by default", async () => {
    const { container } = await rendered({ lisp: RAMA, view: "derivation", script: "slp1" });
    const row = [...container.querySelectorAll("tr.vw-step")].find((tr) => tr.textContent.includes("4.1.2"));
    // The text is in one column and the number, which links, in the next.
    expect(row.querySelector("td.vw-rule").textContent).toBe("svOjasamOw...");
    expect(row.querySelector("td.vw-number a").textContent).toBe("4.1.2");
    expect(row.querySelectorAll("a").length).toBe(1);
    // A rule without text shows only its number.
    const bare = [...container.querySelectorAll("tr.vw-step")].find((tr) => tr.textContent.includes("1.4.13"));
    expect(bare.querySelector("td.vw-rule").textContent).toBe("");
    expect(bare.querySelector("td.vw-number").textContent).toBe("1.4.13");
  });

  it("leaves out the minor rules by default, and dims them with mainRules=false", async () => {
    const shown = (container) => [...container.querySelectorAll("tr.vw-step td.vw-number")].map((td) => td.textContent);
    const main = await rendered({ lisp: RAMA, view: "derivation", script: "slp1" });
    expect(shown(main.container)).not.toContain("1.2.45");
    expect(shown(main.container)).toContain("4.1.2");
    const all = await rendered({ lisp: RAMA, view: "derivation", script: "slp1", mainRules: false });
    expect(shown(all.container)).toContain("1.2.45");
    expect(all.container.querySelector("tr.vw-minor")).not.toBeNull();
    expect(stepClass({ code: "1.2.46" })).toBe("vw-samjna");
    expect(stepClass({ code: "7.2.67" })).toBe("vw-reversible");
    expect(stepClass({ code: "6.1.101" })).toBe("");
    expect(isMinorRule({ code: "1.3.9" })).toBe(true);
  });

  it("lays the prakriya out like the Subantani tab", async () => {
    const { container } = await rendered({ lisp: RAMA, view: "derivation", script: "slp1" });
    const table = container.querySelector("table.vw-prakriya");
    expect(table.querySelector("caption").textContent).toBe("rAmaH");
    expect([...table.querySelectorAll("thead th")].map((th) => th.textContent)).toEqual(["Result", "sUtram"]);
    expect(table.querySelector("thead th[colspan='2']")).not.toBeNull();
    expect(table.querySelector("tr.vw-step").children.length).toBe(3);
    expect(table.querySelector("tr.vw-final td").textContent).toBe("rAmaH");
    expect(container.querySelector("style, .vw") !== null).toBe(true);
  });

  it("leaves out the links with ruleLinks=false and uses the link target", async () => {
    const off = await rendered({ lisp: RAMA, view: "derivation", ruleLinks: false });
    expect(off.container.querySelectorAll("a").length).toBe(0);
    const self = await rendered({ lisp: RAMA, view: "derivation", linkTarget: "_self" });
    expect(self.container.querySelector("a").target).toBe("_self");
  });

  it("shows the sutra text with rules=text", async () => {
    const withText = { ...engine, texts: { sutras: { "4.1.2": "SUTRA-TEXT" } } };
    const container = mount();
    const h = VidyutWidget.render(container, { lisp: RAMA, view: "derivation", rules: "text", script: "slp1" }, { engine: withText });
    await h.ready;
    expect([...container.querySelectorAll("a")].some((a) => a.textContent === "SUTRA-TEXT")).toBe(true);
  });

  it("shows the dhatu and artha before its first step", async () => {
    const { container } = await rendered({ lisp: VATAPRAMI, view: "derivation", script: "slp1" });
    const dhatu = container.querySelectorAll("tr.vw-dhatu");
    expect(dhatu.length).toBe(1);
    expect(dhatu[0].textContent).toContain("mAN");
    expect(dhatu[0].querySelector(".vw-artha").textContent.length).toBeGreaterThan(0);
    // The first row of the base comes before it, the step that has the dhatu after it.
    const off = await rendered({ lisp: VATAPRAMI, view: "derivation", dhatu: false });
    expect(off.container.querySelectorAll("tr.vw-dhatu").length).toBe(0);
  });

  it("names a missing or wrong selector in the widget", async () => {
    const bad = await rendered({ lisp: RAMA, view: "row", row: "x" });
    expect(bad.container.querySelector(".vw-error").textContent).toContain("Unknown row 'x'");
    const missing = await rendered({ lisp: RAMA, view: "row" });
    expect(missing.container.querySelector(".vw-error").textContent).toContain("needs `row`");
    const word = await rendered({ lisp: RAMA, view: "derivation", word: "gOH" });
    expect(word.container.querySelector(".vw-error").textContent).toContain("does not derive 'gOH'");
  });

  it("shows the error of a bad expression and of a bad link", async () => {
    const bad = await rendered({ lisp: "(sup (:prAtipadika" });
    expect(bad.container.querySelector(".vw-error")).not.toBeNull();
    expect(bad.handle.result).toBeNull();
    const link = await rendered({ lispz: "not-a-link" });
    expect(link.container.querySelector(".vw-error").textContent).toContain("Cannot open this link");
  });

  it("opens a lispz link", async () => {
    const z = engine.vidyut.encodeLisp(RAMA).value;
    const { container } = await rendered({ lispz: z, view: "cell", row: "1", col: "1", script: "slp1" });
    expect(container.textContent).toBe("rAmaH");
  });

  it("shows the derivation of an expression that has one form and no table", async () => {
    const lisp = "(sup (:prAtipadika rAma) puM caturTI eka)";
    const { container } = await rendered({ lisp, script: "slp1" });
    expect(container.querySelector("tr.vw-final").textContent).toBe("rAmAya");
    expect(container.querySelector("button.vw-back")).toBeNull();
    const derived = await rendered({ lisp, view: "derivation", word: "rAmAya", script: "slp1" });
    expect(derived.container.querySelector("tr.vw-final").textContent).toBe("rAmAya");
    const missing = await rendered({ lisp, view: "derivation", word: "gave" });
    expect(missing.container.querySelector(".vw-error").textContent).toContain("does not derive 'gave'");
    const row = await rendered({ lisp, view: "row", row: "1" });
    expect(row.container.querySelector(".vw-error").textContent).toContain("no table of forms");
  });

  it("lists the forms of an expression that has several and no table", async () => {
    const picked = [];
    const { container, handle } = await rendered({
      lisp: "(sup (:prAtipadika rAma) puM paYcamI eka)",
      script: "slp1",
      onSelect: (x) => picked.push(x),
    });
    const links = [...container.querySelectorAll(".vw-forms a.vw-form")];
    expect(links.map((a) => a.textContent)).toEqual(["rAmAt", "rAmAd"]);
    links[1].click();
    await handle.ready;
    expect(picked).toEqual([{ word: "rAmAd" }]);
    expect(container.querySelector("tr.vw-final").textContent).toBe("rAmAd");
    container.querySelector("button.vw-back").click();
    await handle.ready;
    expect(container.querySelectorAll(".vw-forms a.vw-form").length).toBe(2);
  });

  it("shows the vigraha and the form of a samasa before its derivation", async () => {
    const lisp = "(sup (:samAsa tatpuruza (:sup (:prAtipadika rAjan) puM zazWI eka) (:sup (:prAtipadika puruza) puM praTamA eka)) puM caturTI eka)";
    const { container, handle } = await rendered({ lisp, script: "slp1" });
    expect(container.querySelector(".vw-vigraha").textContent).toContain("rAjYaH puruzaH");
    expect(container.querySelector("table.vw-prakriya")).toBeNull();
    const links = [...container.querySelectorAll(".vw-forms a.vw-form")];
    expect(links.map((a) => a.textContent)).toEqual(["rAjapuruzAya"]);
    links[0].click();
    await handle.ready;
    expect(container.querySelector("table.vw-prakriya")).not.toBeNull();
    container.querySelector("button.vw-back").click();
    await handle.ready;
    expect(container.querySelector(".vw-vigraha")).not.toBeNull();
    expect(container.querySelector("table.vw-prakriya")).toBeNull();
  });

  it("ignores the options that a view does not use", async () => {
    const { container } = await rendered({ lisp: RAMA, view: "table", row: "x", col: "y", word: "z", script: "slp1" });
    expect(container.querySelectorAll("tbody tr").length).toBe(8);
  });

  it("makes the forms of a table links that open their derivation, and goes back", async () => {
    const { container, handle } = await rendered({ lisp: RAMA, script: "slp1" });
    const links = [...container.querySelectorAll("a.vw-form")];
    expect(links.length).toBe(25); // 8 x 3 cells and the second form of the pancami ekavacana
    links.find((a) => a.textContent === "rAmeRa").click();
    await handle.ready;
    expect(container.querySelector("tr.vw-final").textContent).toBe("rAmeRa");
    expect(container.querySelector("button.vw-back").textContent).toBe("\u00d7 rAmeRa");
    container.querySelector("button.vw-back").click();
    await handle.ready;
    expect(container.querySelectorAll("tbody tr").length).toBe(8);
    expect(container.querySelector("button.vw-back")).toBeNull();
  });

  it("puts the button back in `backTarget` when there is one, and takes it away again", async () => {
    const backTarget = document.createElement("span");
    const { container, handle } = await rendered({ lisp: RAMA, script: "slp1", backTarget });
    [...container.querySelectorAll("a.vw-form")].find((a) => a.textContent === "rAmeRa").click();
    await handle.ready;
    expect(container.querySelector("button.vw-back")).toBeNull();
    expect(backTarget.querySelector("button.vw-back").textContent).toBe("\u00d7 rAmeRa");
    expect(backTarget.querySelector(".vw button.vw-back")).not.toBeNull();
    backTarget.querySelector("button.vw-back").click();
    await handle.ready;
    expect(backTarget.children.length).toBe(0);
    expect(container.querySelectorAll("tbody tr").length).toBe(8);
  });

  it("opens the cell that was clicked, not the first cell that has the same form", async () => {
    const { container, handle } = await rendered({ lisp: RAMA, script: "slp1", mainRules: false });
    // `rAmO` is in praTamA, dvitIyA and samboDanam; the last one is a different prakriya.
    const sambodhana = [...container.querySelectorAll("tbody tr")][7];
    sambodhana.querySelectorAll("a.vw-form")[1].click();
    await handle.ready;
    const rules = [...container.querySelectorAll("tbody a")].map((a) => a.textContent);
    expect(rules).toContain("2.3.48"); // sambodhana, not in the prakriya of praTamA
    expect(container.querySelector("tr.vw-final").textContent).toBe("rAmO");
  });

  it("tells onSelect which form was chosen", async () => {
    const chosen = [];
    const container = mount();
    const h = VidyutWidget.render(container, { lisp: RAMA, script: "slp1", onSelect: (x) => chosen.push(x) }, { engine });
    await h.ready;
    [...container.querySelectorAll("tbody tr")][6].querySelectorAll("a.vw-form")[0].click();
    await h.ready;
    expect(chosen).toEqual([{ word: "rAme", row: 7, col: 1 }]);
  });

  it("has no links with interactive=false, and in a row view they open the form", async () => {
    const off = await rendered({ lisp: RAMA, interactive: false });
    expect(off.container.querySelectorAll("a").length).toBe(0);
    const { container, handle } = await rendered({ lisp: RAMA, view: "row", row: "saptamI", script: "slp1" });
    container.querySelectorAll("a.vw-form")[2].click();
    await handle.ready;
    expect(container.querySelector("tr.vw-final").textContent).toBe("rAmezu");
    container.querySelector("button.vw-back").click();
    await handle.ready;
    expect(container.querySelectorAll("tbody tr").length).toBe(1);
  });

  it("keeps the open form when only the script changes, and drops it for a new expression", async () => {
    const { container, handle } = await rendered({ lisp: RAMA, script: "slp1" });
    container.querySelector("a.vw-form").click();
    await handle.ready;
    await handle.update({ script: "iast" });
    expect(container.querySelector("button.vw-back")).not.toBeNull();
    await handle.update({ lisp: "(sup (:prAtipadika hari) puM)" });
    expect(container.querySelector("button.vw-back")).toBeNull();
    expect(container.querySelectorAll("tbody tr").length).toBe(8);
  });

  it("updates in place and destroys", async () => {
    const { container, handle } = await rendered({ lisp: RAMA, view: "cell", row: "1", col: "1", script: "slp1" });
    expect(container.textContent).toBe("rAmaH");
    await handle.update({ row: "2" });
    expect(container.textContent).toBe("rAmam");
    expect(handle.result).not.toBeNull();
    handle.destroy();
    expect(container.childElementCount).toBe(0);
  });
});

describe("the light and dark look", () => {
  const flush = () => new Promise((done) => setTimeout(done, 0));
  const look = (container) => container.querySelector(".vw").getAttribute("data-theme");
  const cleanUp = () => document.documentElement.removeAttribute("data-theme");

  it("accepts auto, light and dark, and defaults to auto", () => {
    expect(parseOptions({ lisp: RAMA }).scheme).toBe("auto");
    expect(parseOptions({ lisp: RAMA, scheme: "dark" }).scheme).toBe("dark");
    expect(parseOptions({ lisp: RAMA, scheme: "sepia" }).error).toContain("scheme");
  });

  it("is light when the page and the browser say nothing", async () => {
    const { container } = await rendered({ lisp: RAMA });
    expect(look(container)).toBe("light");
  });

  it("follows the data-theme of the page, and keeps up when it changes", async () => {
    document.documentElement.setAttribute("data-theme", "dark");
    try {
      const { container } = await rendered({ lisp: RAMA });
      expect(look(container)).toBe("dark");
      document.documentElement.setAttribute("data-theme", "light");
      await flush();
      expect(look(container)).toBe("light");
      document.documentElement.removeAttribute("data-theme");
      await flush();
      expect(look(container)).toBe("light");
    } finally {
      cleanUp();
    }
  });

  it("follows the closest data-theme around the widget, not only the one of <html>", async () => {
    document.documentElement.setAttribute("data-theme", "light");
    const host = document.createElement("div");
    host.setAttribute("data-theme", "dark");
    document.body.appendChild(host);
    try {
      const container = document.createElement("div");
      host.appendChild(container);
      const handle = VidyutWidget.render(container, { lisp: RAMA }, { engine });
      await handle.ready;
      expect(look(container)).toBe("dark");
    } finally {
      host.remove();
      cleanUp();
    }
  });

  it("does not follow the page when asked for light or dark", async () => {
    document.documentElement.setAttribute("data-theme", "dark");
    try {
      const forcedLight = await rendered({ lisp: RAMA, scheme: "light" });
      expect(look(forcedLight.container)).toBe("light");
      document.documentElement.removeAttribute("data-theme");
      const forcedDark = await rendered({ lisp: RAMA, scheme: "dark" });
      expect(look(forcedDark.container)).toBe("dark");
    } finally {
      cleanUp();
    }
  });

  it("gives the button back to the table the same look", async () => {
    document.documentElement.setAttribute("data-theme", "dark");
    try {
      const backTarget = document.body.appendChild(document.createElement("span"));
      const { container, handle } = await rendered({ lisp: RAMA, script: "slp1", backTarget });
      [...container.querySelectorAll("a.vw-form")].find((a) => a.textContent === "rAmeRa").click();
      await handle.ready;
      expect(backTarget.querySelector(".vw").getAttribute("data-theme")).toBe("dark");
      backTarget.remove();
    } finally {
      cleanUp();
    }
  });

  it("resolves from the closest data-theme above an element, then the browser's setting", () => {
    const outer = document.createElement("div");
    const el = document.createElement("div");
    outer.appendChild(el);
    document.body.appendChild(outer);
    try {
      expect(resolveScheme(el, "auto")).toBe("light");
      outer.setAttribute("data-theme", "dark");
      expect(resolveScheme(el, "auto")).toBe("dark");
      expect(resolveScheme(el, "light")).toBe("light");
      el.setAttribute("data-theme", "light");
      expect(resolveScheme(el, "auto")).toBe("dark"); // its own attribute is not read
    } finally {
      outer.remove();
    }
  });
});

describe("the abhyasta terms in a prakriya", () => {
  const lastResult = async (lisp) => {
    const { container } = await rendered({ lisp, view: "derivation", script: "slp1" });
    const cells = [...container.querySelectorAll(".vw-result")];
    return cells[cells.length - 1];
  };

  it("are enclosed in square brackets", async () => {
    const cell = await lastResult("(tiN (:DAtu (BU BvAdi)) (li~w kartari prathama eka))");
    const brackets = [...cell.querySelectorAll(".vw-bracket")];
    expect(brackets.map((b) => b.textContent)).toEqual(["[", "]"]);
    // The abhyasa and the dhatu are inside; the pratyaya is after the closing bracket.
    expect(brackets[0].nextElementSibling.textContent).toBe("ba");
    const follows = (a, b) => Boolean(a.compareDocumentPosition(b) & 4);
    const dhatu = [...cell.querySelectorAll("span")].find((e) => e.textContent === "BUv");
    const lastPlus = [...cell.querySelectorAll(".vw-plus")].at(-1);
    expect(follows(dhatu, brackets[1])).toBe(true);
    expect(follows(brackets[1], lastPlus)).toBe(true);
  });

  it("are bracketed apart where a term is between two dvitvas", async () => {
    const cell = await lastResult("(tiN (:DAtu (i\\R adAdi) (upasarga prati) (sanAdi san)) (li~w kartari prathama eka))");
    const brackets = [...cell.querySelectorAll(".vw-bracket")];
    expect(brackets.map((b) => b.textContent)).toEqual(["[", "]", "[", "]"]);
    const follows = (a, b) => Boolean(a.compareDocumentPosition(b) & 4);
    const am = [...cell.querySelectorAll("span")].find((e) => e.textContent === "Am");
    expect(follows(brackets[1], am)).toBe(true);
    expect(follows(am, brackets[2])).toBe(true);
  });

  it("include the Agama of an abhyasa", async () => {
    const cell = await lastResult("(tiN (:DAtu (qukf\\Y tanAdi) (sanAdi yaNluk)) (la~w kartari prathama eka))");
    expect([...cell.querySelectorAll(".vw-bracket")].map((b) => b.textContent)).toEqual(["[", "]"]);
  });

  it("put a bracket outside the box of an Agama, not within it", async () => {
    const { container } = await rendered({
      lisp: "(tiN (:DAtu (BU BvAdi) (sanAdi yaNluk)) (lu~N kartari prathama eka))",
      view: "derivation",
      script: "slp1",
    });
    expect(container.querySelectorAll(".vw-box .vw-bracket").length).toBe(0);
    const box = [...container.querySelectorAll(".vw-box")].find((b) => b.textContent.includes("vu~k"));
    expect(box.nextElementSibling.textContent).toBe("]");
    expect(box.nextElementSibling.nextElementSibling.className).toBe("vw-plus");
  });

  it("have no brackets where no term is abhyasta", async () => {
    const cell = await lastResult("(sup (:prAtipadika rAma) puM tftIyA eka)");
    expect(cell.querySelectorAll(".vw-bracket").length).toBe(0);
  });
});

describe("the yaN of a yaN-luk", () => {
  it("is shown as a mark until the dvitva that it causes", async () => {
    for (const samjnas of [true, false]) {
      const { container } = await rendered({
        lisp: "(kft (:DAtu (BU BvAdi) (sanAdi yaNluk)) ac)",
        view: "derivation",
        script: "slp1",
        samjnas,
      });
      // Whether each of the rows of `code` shows the mark of an elided term.
      const marked = (code) => [...container.querySelectorAll("tr.vw-step")]
        .filter((row) => row.textContent.endsWith(code))
        .map((row) => row.querySelector(".vw-elided:not(.vw-changed)") !== null);
      expect(marked("6.1.9")).toEqual([true]);
      expect(marked("7.4.59")).toEqual([false]);
    }
  });
});
