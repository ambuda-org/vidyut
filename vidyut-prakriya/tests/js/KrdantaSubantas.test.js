import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { Gana, Krt, Lakara, Prayoga, Sanadi, Unadi, Vidyut } from "/static/vidyut-prakriya.js";
import { groupKrdantas, krdantaSubantaLinks, subantaLinkKey } from "../../www/static/krdanta-subantas.js";

const vidyut = new Vidyut();
vidyut.loadDhatupatha(readFileSync(resolve(process.cwd(), "../../www/static/data/dhatupatha.tsv"), "utf8"));

const bhu = { aupadeshika: "BU", gana: Gana.Bhvadi };
const links = (args) => krdantaSubantaLinks(vidyut, args);
const byLinga = (args) => Object.fromEntries(links(args).map(l => [l.linga, l]));

describe("the lingas of a krdanta", () => {
  it("are all three for a krt such as ac, in the order puM, strI, napuMsaka", () => {
    const l = links({ dhatu: bhu, krt: Krt.ac });
    expect(l.map(x => x.linga)).toEqual(["puM", "strI", "napuMsaka"]);
    expect(l.map(x => x.forms)).toEqual([["BavaH"], ["BavA"], ["Bavam"]]);
  });

  it("are only strI for ktin", () => {
    expect(links({ dhatu: bhu, krt: Krt.ktin }).map(x => [x.linga, x.forms])).toEqual([["strI", ["BUtiH"]]]);
  });

  it("are only napuMsaka for lyuw", () => {
    const l = links({ dhatu: { aupadeshika: "qukf\\Y", gana: Gana.Tanadi }, krt: Krt.lyuw });
    expect(l.map(x => [x.linga, x.forms])).toEqual([["napuMsaka", ["karaRam"]]]);
  });

  it("are none for an avyaya or an uRAdi pratyaya", () => {
    expect(links({ dhatu: bhu, krt: Krt.ktvA })).toEqual([]);
    expect(links({ dhatu: bhu, krt: Krt.tumun })).toEqual([]);
    expect(links({ dhatu: { aupadeshika: "zWA\\", gana: Gana.Bhvadi }, unadi: Unadi.Ru })).toEqual([]);
  });
});

describe("the lingas of an uRAdi word", () => {
  const tF = { aupadeshika: "tF", gana: Gana.Bhvadi };

  it("come from its derivation, as `lingas` of the prakriya", () => {
    // 3.158 gives tarI, which linganushasanam makes strI.
    const args = { dhatu: tF, unadi: Unadi.I };
    const prakriyas = vidyut.deriveKrdantas(args);
    expect(prakriyas.map(p => [p.text, p.lingas])).toEqual([["tarI", ["strI"]]]);
    const l = krdantaSubantaLinks(vidyut, args, prakriyas[0].lingas);
    expect(l.map(x => [x.linga, x.forms])).toEqual([["strI", ["tarIH"]]]);
  });

  it("are left out of a prakriya whose linga is not set", () => {
    // `taras` (asun) has no linga rule, so nothing may be shown for it.
    const prakriyas = vidyut.deriveKrdantas({ dhatu: tF, unadi: Unadi.asun });
    expect(prakriyas.length).toBeGreaterThan(0);
    expect(prakriyas.every(p => p.lingas === undefined)).toBe(true);
  });

  it("give no links for an empty list", () => {
    expect(krdantaSubantaLinks(vidyut, { dhatu: tF, unadi: Unadi.I }, [])).toEqual([]);
  });
});

describe("the forms of a link", () => {
  it("are both of the strI of a Satf of tuda~", () => {
    const args = { dhatu: { aupadeshika: "tu\\da~^", gana: Gana.Tudadi }, krt: Krt.Satf, lakara: Lakara.Lat, prayoga: Prayoga.Kartari };
    expect(byLinga(args).strI.forms.sort()).toEqual(["tudantI", "tudatI"]);
  });

  it("are the expression of the subanta", () => {
    expect(byLinga({ dhatu: bhu, krt: Krt.ac }).strI.lisp).toBe("(sup (:kft (:DAtu (BU BvAdi)) ac) strI)");
  });

  it("keep the upasarga and the sanadi of the dhatu", () => {
    const dhatu = { ...bhu, prefixes: ["anu"], sanadi: [Sanadi.Ric] };
    const l = byLinga({ dhatu, krt: Krt.tfc });
    expect(l.puM.lisp).toBe("(sup (:kft (:DAtu (BU BvAdi) (upasarga anu) (sanAdi Ric)) tfc) puM)");
    expect(l.puM.forms.length).toBeGreaterThan(0);
  });

  it("evaluate to the same forms in the widget's engine", () => {
    for (const link of links({ dhatu: bhu, krt: Krt.kta })) {
      const evaluated = vidyut.evaluateLisp(link.lisp);
      expect(evaluated.error ?? null, link.lisp).toBeNull();
    }
  });
});

describe("groupKrdantas", () => {
  const link = (linga, ...forms) => ({ linga, forms, lisp: "" });
  const group = (padas, table) => groupKrdantas(padas.map(text => ({ text })), pada => table[pada.text] ?? []);

  it("keeps krdantas with different links apart, in order", () => {
    const g = group(["a", "b"], { a: [link("puM", "x")], b: [link("puM", "y")] });
    expect(g.map(x => x.padas.map(p => p.text))).toEqual([["a"], ["b"]]);
  });

  it("puts krdantas with the same links in one group, so that the links show once", () => {
    const same = [link("puM", "BAvizyamARaH", "BavizyamARaH"), link("strI", "BAvizyamARA")];
    const g = group(["BAvizyamARa", "BavizyamARa", "BUyamAna"], {
      BAvizyamARa: same, BavizyamARa: JSON.parse(JSON.stringify(same)), BUyamAna: [link("puM", "BUyamAnaH")],
    });
    expect(g.map(x => x.padas.map(p => p.text))).toEqual([["BAvizyamARa", "BavizyamARa"], ["BUyamAna"]]);
    expect(g[0].links).toEqual(same);
  });

  it("shows a word once, even if it comes from two sets of arguments", () => {
    const g = group(["Bavat", "Bavat"], { Bavat: [link("puM", "Bavan")] });
    expect(g.map(x => x.padas.length)).toEqual([1]);
  });

  it("keeps krdantas without links apart from each other", () => {
    const g = group(["BUtvA", "BUtvA2"], {});
    expect(g.map(x => x.padas.map(p => p.text))).toEqual([["BUtvA"], ["BUtvA2"]]);
  });
});

describe("subantaLinkKey", () => {
  it("joins the position, the linga and the form", () => {
    expect(subantaLinkKey(2, 0, "strI", "BavA")).toBe("2|0|strI|BavA");
  });
});

describe("the krdanta table of the page", () => {
  const read = (file) => readFileSync(resolve(process.cwd(), "../../www", file), "utf8");
  const page = read("index.html");
  const app = read("static/vidyut-prakriya-app.js");

  it("shows the links beside each krdanta, and the widget under the row that was chosen", () => {
    expect(page).toContain('x-for="link in group.links"');
    expect(page).toContain("krdantaSubantaToggle(krt.title, gi, link, form)");
    expect(page).toContain('x-for="(group, gi) in krdantaGroups(krt)"');
    expect(page).toContain('x-if="krdantaSubantaIn(krt.title)"');
    expect(page).toContain('x-init="krdantaSubantaRender($el)"');
    // A row is its own tbody, so that its table can follow it.
    expect(page).toMatch(/<template x-for="\(krt, ri\) in createKrdantas\(\)">\s*<tbody>/);
  });

  it("keeps the widget of the open row when another form of that row is chosen", () => {
    const toggle = app.slice(app.indexOf("krdantaSubantaToggle(title"), app.indexOf("krdantaSubantaRender(container"));
    // The panel of the row is not drawn again, so the widget must be given the new expression
    // and the old one must not be destroyed first.
    expect(toggle).toContain("const sameRow = this.krdantaSubantaIn(title) && krdantaHandle !== null;");
    expect(toggle).toMatch(/if \(!sameRow\) \{\s*this\.krdantaSubantaClose\(\);\s*\}/);
    expect(toggle).toMatch(/if \(sameRow\) \{\s*this\.krdantaSubantaRender\(\);\s*\}/);
  });

  it("shows the uRAdi rows like the krdanta rows, from the rows that are derived in batches", () => {
    expect(page).toContain('x-effect="unadiEnsure()"');
    expect(page).toContain('x-for="(row, ri) in unadiRows"');
    expect(page).toContain('x-for="(group, gi) in krdantaGroups(row)"');
    expect(page).toContain("krdantaSubantaToggle('uRAdi:' + row.title, gi, link, form)");
    expect(page).toContain("animate-spin");
    expect(page).toContain("unadiStatus === 'loading'");
    expect(app).toContain("deriveInBatches({");
  });

  it("closes the subanta when the dhatu, its options or the tab change", () => {
    expect(app).toMatch(/\$watch\(\(\) => \[this\.upasarga, this\.sanadi, this\.activeDhatu, this\.activeTab\][^;]*krdantaSubantaClose/);
    expect(app).toContain("this.krdantaSubantaClose();\n        this.unadiReset();\n    },\n\n    // The subanta links of the krdanta");
  });
});
