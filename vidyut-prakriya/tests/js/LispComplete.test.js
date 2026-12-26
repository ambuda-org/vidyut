import { describe, expect, it } from "vitest";
import {
  contextAt,
  slotAt,
  suggest,
  MAX_ITEMS,
  applySuggestion,
  searchDhatus,
  ganaAndAntargana,
  matchingParen,
  parenSegments,
  depthAt,
  newlineWithIndent,
  closeParenIndent,
  formatLisp,
} from "../../www/static/lisp-complete.js";

const dhatus = [
  { code: "01.0001", aupadeshika: "BU", aupadeshikaNoSvaras: "BU", normalDhatu: "BU", artha: "sattAyAm" },
  { code: "02.0035", aupadeshika: "zwu\\Y", aupadeshikaNoSvaras: "zwuY", normalDhatu: "stu", artha: "stutO" },
  { code: "01.0867", aupadeshika: "Gawa~\\", aupadeshikaNoSvaras: "Gawa~", normalDhatu: "Gaw", artha: "ceSwAyAm", antarganaLabel: "GawAdi" },
  { code: "09.0053", aupadeshika: "aSa~", aupadeshikaNoSvaras: "aSa~", normalDhatu: "aS", artha: "Bojane" },
  { code: "06.0136", aupadeshika: "ku\\N", aupadeshikaNoSvaras: "kuN", normalDhatu: "ku", artha: "Sabde", antarganaLabel: "kuwAdi" },
];
const completions = {
  krts: ["kta", "ktavatu", "ktvA", "lyuw", "Satf"],
  taddhitas: ["aR", "izWan", "tva"],
  lakaras: ["la~w", "li~w"],
  prayogas: ["kartari", "karmaRi", "BAve"],
  purushas: ["praTama", "maDyama", "uttama"],
  vacanas: ["eka", "dvi", "bahu"],
  vibhaktis: ["praTamA", "dvitIyA"],
  lingas: ["puM", "strI", "napuMsaka"],
  ganas: ["BvAdi", "adAdi"],
  antarganas: ["GawAdi", "kuwAdi"],
  sanadis: ["kAmyac", "kyaN", "kyac", "Ric", "yaN", "san"],
  namaSanadis: ["kAmyac", "kyaN", "kyac", "Ric"],
  samasaTypes: ["tatpuruza", "dvigu"],
  krtArthas: ["kartA", "BAva"],
  taddhitaArthas: ["tasya-apatyam", "gotram"],
  dhatuArthas: ["viDUnane", "hetuBaye"],
  gatiPadas: [
    { word: "antar", sutra: "1.4.65" },
    { word: "UrI", sutra: "1.4.61" },
    { word: "urarI", sutra: "1.4.61" },
  ],
  qacKrWords: [
    { word: "dvitIya", sutra: "5.4.58" },
    { word: "suKa", sutra: "5.4.63" },
    { word: "duHKa", sutra: "5.4.64" },
  ],
  striArthas: ["vayasi-praTame"],
  samasaArthas: ["saMjYAyAm"],
};
const data = { dhatus, completions };

// Suggestions at the end of `text`.
const at = (text) => suggest(text, text.length, data);
const labels = (r) => r.items.map((i) => i.label);

describe("contextAt", () => {
  it("tracks open lists and the word under the cursor", () => {
    const c = contextAt("(tiN (:DAtu (zw", 16);
    expect(c.stack.length).toBe(3);
    expect(c.stack[0].items.map((x) => x.text)).toEqual(["tiN"]);
    expect(c.stack[1].items.map((x) => x.text)).toEqual([":DAtu"]);
    expect(c.token.text).toBe("zw");
  });

  it("records closed lists as list items", () => {
    const c = contextAt("(kft (:DAtu (BU BvAdi)) ", 25);
    expect(c.stack.length).toBe(1);
    expect(c.stack[0].items.map((x) => x.list ? "list" : x.text)).toEqual(["kft", "list"]);
    expect(c.token.text).toBe("");
  });

  it("extends the token over the rest of the word", () => {
    const c = contextAt("(sup abc def)", 7);
    expect(c.token.text).toBe("ab");
    expect(c.token.start).toBe(5);
    expect(c.token.end).toBe(8);
  });

  it("copes with extra closing parentheses", () => {
    expect(contextAt("))) (sup ", 8).stack.length).toBe(1);
  });
});

describe("dhatu pickers", () => {
  it("matches a dhatu without its svaras after (:DAtu (", () => {
    const r = at("(kft (:DAtu (zwu");
    expect(r.slot.kind).toBe("dhatu-entry");
    expect(labels(r)).toEqual(["zwu\\Y"]);
    expect(r.items[0].insert).toBe("zwu\\Y BvAdi".replace("BvAdi", "adAdi"));
  });

  it("matches on the dhatu form and on the artha", () => {
    expect(labels(at("(:DAtu (stu"))).toEqual(["zwu\\Y"]);
    expect(labels(at("(:DAtu (Bojan"))).toEqual(["aSa~"]);
  });

  it("matches Devanagari through toSlp1", () => {
    const r = suggest("(:DAtu (स्तु", 13, {
      ...data,
      toSlp1: (s) => s.replace("स्तु", "stu"),
    });
    expect(labels(r)).toEqual(["zwu\\Y"]);
  });

  it("shows only a hint before anything is typed", () => {
    const r = at("(:DAtu (");
    expect(r.items).toEqual([]);
    expect(r.hint).not.toBe("");
  });

  it("offers a dhatu typed straight after (:DAtu, as a whole pair", () => {
    const r = at("(kft (:DAtu aSa");
    expect(r.slot).toEqual({ kind: "dhatu-entry", atHead: false });
    expect(r.items[0].insert).toBe("aSa~ kryAdi");
  });

  it("inserts a whole (:DAtu ...) for a word typed where a DHATU goes", () => {
    const r = at("(tiN aSa");
    expect(r.slot.kind).toBe("dhatu-expr");
    expect(r.items[0].insert).toBe("(:DAtu (aSa~ kryAdi))");
  });

  it("adds the antargana for a ghatadi dhatu", () => {
    expect(ganaAndAntargana(dhatus[2])).toEqual({ gana: "BvAdi", antargana: "GawAdi" });
    const r = at("(tiN Gaw");
    expect(r.items[0].insert).toBe("(:DAtu (Gawa~\\ BvAdi) (antargana GawAdi))");
  });

  it("adds the antargana for a kutadi dhatu", () => {
    expect(ganaAndAntargana(dhatus[4])).toEqual({ gana: "tudAdi", antargana: "kuwAdi" });
    const r = at("(tiN ku");
    expect(r.items[0].insert).toBe("(:DAtu (ku\\N tudAdi) (antargana kuwAdi))");
  });

  it("closes the entry and applies the antargana after the parenthesis", () => {
    let text = "(:DAtu (Gaw";
    let r = at(text);
    let out = applySuggestion(text, r, r.items[0]);
    expect(out.text).toBe("(:DAtu (Gawa~\\ BvAdi) (antargana GawAdi)");
    // With the parenthesis already there, the option goes after it.
    text = "(:DAtu (Gaw) ";
    r = suggest(text, 11, data);
    out = applySuggestion(text, r, r.items[0]);
    expect(out.text).toBe("(:DAtu (Gawa~\\ BvAdi) (antargana GawAdi) ");
    expect(out.cursor).toBe("(:DAtu (Gawa~\\ BvAdi) (antargana GawAdi)".length);
  });

  it("completes the members of a :samasa base like those of samasa", () => {
    expect(labels(at("(sup (:samAsa "))).toContain("tatpuruza");
    expect(labels(at("(sup (:samAsa tatpuruza ("))).toEqual([
      ":sup", ":avyaya", "strI", "anuSatikAdi", "arTa", "vigraha-pada",
    ]);
  });

  it("completes the mANyoge option of a tiN and its values", () => {
    const head = "(tiN (:DAtu (BU BvAdi)) (lu~N kartari praTama eka) ";
    expect(labels(at(head + "(mA"))).toEqual(["mANyoge"]);
    expect(labels(at(head + "(mANyoge "))).toEqual(["true", "false"]);
    // Also for a tiN inside a vAkya.
    expect(labels(at("(vAkya (:tiN (:DAtu (BU BvAdi)) (lu~N kartari praTama eka) (mA"))).toEqual(["mANyoge"]);
  });

  it("completes the options of a samAsa and their values", () => {
    const pada = "(:sup (:prAtipadika a) puM praTamA eka)";
    const head = `(samAsa bahuvrIhi ${pada} ${pada} (`;
    expect(labels(at(head + "vi"))).toEqual(["vigraha-pada"]);
    expect(labels(at(head + "ar"))).toEqual(["arTa"]);
    // `anuSatikAdi` (7.3.20) takes `true` or `false`.
    expect(labels(at(head + "anu"))).toEqual(["anuSatikAdi"]);
    expect(labels(at(head + "anuSatikAdi "))).toEqual(["true", "false"]);
    // `arTa` takes an artha of a samasa.
    expect(labels(at(head + "arTa "))).toEqual(["saMjYAyAm"]);
    // `vigraha-pada` takes a form of yad or a vibhakti.
    const forms = labels(at(head + "vigraha-pada ya"));
    expect(forms).toContain("yasmin");
    expect(forms).toContain("yam");
    expect(labels(at(head + "vigraha-pada pra"))).toEqual(["praTamA"]);
  });

  it("completes the padas of a vAkya", () => {
    expect(labels(at("(vAkya ("))).toEqual([":sup", ":tiN"]);
    expect(labels(at("(vAkya (:sup (:prAtipadika rAma) puM praTamA eka) ("))).toEqual([":sup", ":tiN"]);
    expect(labels(at("(vAkya (:tiN ("))).toEqual([":DAtu", ":nAmaDAtu"]);
    expect(labels(at("(v"))).toEqual(["vAkya"]);
  });

  it("ranks exact, then prefix, then substring", () => {
    const list = [
      { code: "1", aupadeshikaNoSvaras: "aBU", normalDhatu: "", artha: "" },
      { code: "2", aupadeshikaNoSvaras: "BUz", normalDhatu: "", artha: "" },
      { code: "3", aupadeshikaNoSvaras: "BU", normalDhatu: "", artha: "" },
    ];
    expect(searchDhatus(list, "BU").map((d) => d.code)).toEqual(["3", "2", "1"]);
  });
});

describe("grammar slots", () => {
  it("offers only pratipadika heads after (:nAmaDAtu", () => {
    const r = at("(tiN (:nAmaDAtu ");
    expect(r.slot.kind).toBe("prati-expr");
    expect(labels(r)).toEqual([":prAtipadika", ":avyaya", ":nyAp", ":kft", ":tadDita", ":samAsa", ":strI"]);
    expect(r.items.every((i) => !i.label.includes("dhatu"))).toBe(true);
  });

  it("leaves a stem typed after :nAmaDAtu open-ended", () => {
    const r = at("(tiN (:nAmaDAtu putr");
    expect(r.items).toEqual([]);
  });

  it("offers :sup and :avyaya for the upapada of a kft", () => {
    const head = "(kft (:DAtu (BU BvAdi)) aR (upapada ";
    expect(labels(at(head))).toEqual([":sup", ":avyaya"]);
    expect(labels(at(head + "(:s"))).toEqual([":sup"]);
    expect(labels(at(head + "(:a"))).toEqual([":avyaya"]);
    // Plain text is also allowed.
    expect(at(head + "kumB").items).toEqual([]);
    // Inside (:sup, the pratipadika heads.
    expect(labels(at(head + "(:sup "))).toContain(":prAtipadika");
  });

  it("leaves (:prAtipadika TEXT) open-ended", () => {
    expect(at("(sup (:prAtipadika ra").items).toEqual([]);
  });

  it("offers the nama-sanadis after the stem", () => {
    const r = at("(tiN (:nAmaDAtu putra ");
    expect(labels(r).slice(0, 4)).toEqual(["kAmyac", "kyaN", "kyac", "Ric"]);
  });

  it("offers krts, taddhitas and arthas", () => {
    expect(labels(at("(kft (:DAtu (BU BvAdi)) kt"))).toEqual(["kta", "ktavatu", "ktvA"]);
    expect(labels(at("(tadDita (:prAtipadika upagu) "))).toEqual(["*", "aR", "izWan", "tva"]);
    expect(labels(at("(kft (:DAtu (BU BvAdi)) kta (arTa "))).toEqual(["kartA", "BAva"]);
    expect(labels(at("(tadDita (:prAtipadika upagu) aR (arTa ta"))).toEqual(["tasya-apatyam"]);
    expect(labels(at("(strI (:prAtipadika kumAra) (arTa "))).toEqual(["vayasi-praTame"]);
    expect(labels(at("(sup (:strI (:prAtipadika kumAra) (arTa va"))).toEqual(["vayasi-praTame"]);
    expect(labels(at("(strI (:prAtipadika kumAra) ("))).toEqual(["arTa"]);
  });

  it("walks through the slots of (sup ...)", () => {
    expect(labels(at("(sup (:prAtipadika rAma) "))).toEqual(["puM", "strI", "napuMsaka"]);
    // The flag `BAzitapuMska` (7.1.74) is offered last, after the linga.
    expect(labels(at("(sup (:prAtipadika rAma) puM "))).toEqual(["praTamA", "dvitIyA", "BAzitapuMska"]);
    expect(labels(at("(sup (:prAtipadika rAma) puM 3 "))).toEqual(["eka", "dvi", "bahu", "BAzitapuMska"]);
    expect(labels(at("(sup (:prAtipadika rAma) puM praTamA "))).toEqual(["eka", "dvi", "bahu", "BAzitapuMska"]);
    expect(labels(at("(sup (:prAtipadika rAma) puM praTamA eka "))).toEqual(["BAzitapuMska"]);
  });

  it("completes the BAzitapuMska flag of a sup", () => {
    expect(labels(at("(sup (:prAtipadika BUri) napuMsaka BA"))).toEqual(["BAzitapuMska"]);
    expect(labels(at("(sup (:prAtipadika BUri) napuMsaka caturTI eka BA"))).toEqual(["BAzitapuMska"]);
    expect(labels(at("(:sup (:prAtipadika BUri) napuMsaka caturTI eka "))).toEqual(["BAzitapuMska"]);
    // The linga slot does not offer it.
    expect(labels(at("(sup (:prAtipadika rAma) "))).not.toContain("BAzitapuMska");
  });

  it("walks through the slots of (tiN DHATU (LAKARA PRAYOGA ...))", () => {
    expect(labels(at("(tiN (:DAtu (BU BvAdi)) ("))).toEqual(["la~w", "li~w"]);
    expect(labels(at("(tiN (:DAtu (BU BvAdi)) (la~w "))).toEqual(["kartari", "karmaRi", "BAve"]);
    expect(labels(at("(tiN (:DAtu (BU BvAdi)) (la~w kartari "))).toEqual(["praTama", "maDyama", "uttama"]);
    expect(labels(at("(tiN (:DAtu (BU BvAdi)) (la~w kartari praTama "))).toEqual(["eka", "dvi", "bahu"]);
  });

  it("offers the commands at the top and inside an open parenthesis", () => {
    expect(labels(at("(")).includes("tiN")).toBe(true);
    expect(labels(at("(s"))).toEqual(["sup", "samAsa", "strI"]);
  });

  it("offers option heads in the option positions", () => {
    expect(labels(at("(:DAtu (BU BvAdi) ("))).toEqual(["sanAdi", "upasarga", "gati", "antargana", "arTa", "vyatyAsa"]);
    expect(labels(at("(:DAtu (qukf\\Y tanAdi) (gati "))).toEqual(["cvi", "qAc", "antar", "UrI", "urarI"]);
    expect(labels(at("(:DAtu (BU BvAdi) (sanAdi "))).toEqual(
      ["kAmyac", "kyaN", "kyac", "Ric", "yaN", "san"]);
    expect(labels(at("(:DAtu (BU BvAdi) (antargana "))).toEqual(["GawAdi", "kuwAdi"]);
    expect(labels(at("(:DAtu (BU BvAdi) (upasarga p"))).toEqual(["pra", "parA", "prati", "pari", "apa", "api", "upa"]);
  });

  it("matches SLP1 letters by case", () => {
    expect(labels(at("(tadDita (:prAtipadika upagu) aR (arTa t")).includes("tasya-apatyam")).toBe(true);
    expect(labels(at("(kft (:DAtu (BU BvAdi)) kta (arTa B"))).toEqual(["BAva"]);
    expect(labels(at("(tiN (:DAtu (BU BvAdi)) (la"))).toEqual(["la~w"]);
    expect(labels(at("(:DAtu (b"))).toEqual([]);
  });

  it("offers arTa and lakAra, and accepts artha and lakara as aliases", () => {
    expect(labels(at("(kft (:DAtu (BU BvAdi)) Satf (")).slice(0, 2)).toEqual(["arTa", "lakAra"]);
    expect(labels(at("(kft (:DAtu (BU BvAdi)) kta (artha "))).toEqual(["kartA", "BAva"]);
    expect(labels(at("(kft (:DAtu (BU BvAdi)) Satf (lakara l"))).toEqual(["la~w", "li~w"]);
  });

  it("accepts the head aliases", () => {
    expect(labels(at("(krt (:dhatu (BU BvAdi)) kt"))).toEqual(["kta", "ktavatu", "ktvA"]);
    expect(labels(at("(taddhita (:prAtipadika upagu) "))).toEqual(["*", "aR", "izWan", "tva"]);
    // The nested heads are `:kft` and `:tadDita`, with the older spellings as aliases.
    for (const head of [":kft", ":krt", ":kfdanta", ":krdanta"]) {
      expect(labels(at(`(tadDita (${head} (:dhatu (BU BvAdi)) kt`))).toEqual(["kta", "ktavatu", "ktvA"]);
    }
    for (const head of [":tadDita", ":taddhita", ":tadDitAnta"]) {
      expect(labels(at(`(tadDita (${head} (:prAtipadika upagu) `))).toEqual(["aR", "izWan", "tva"]);
    }
  });

  it("offers nothing outside parentheses or in free text", () => {
    expect(at("").items).toEqual([]);
    expect(at("(sup (:avyaya ca").items).toEqual([]);
    expect(slotAt(contextAt("hello", 5)).kind).toBe("none");
  });
});

describe("applySuggestion", () => {
  it("replaces the word and adds a space", () => {
    const text = "(kft (:DAtu (BU BvAdi)) kt";
    const r = at(text);
    const out = applySuggestion(text, r, r.items[0]);
    expect(out.text).toBe("(kft (:DAtu (BU BvAdi)) kta ");
    expect(out.cursor).toBe(out.text.length);
  });

  it("replaces the whole word under the cursor", () => {
    const text = "(sup (:prAtipadika rAma) pu praTamA)";
    const r = suggest(text, 27, data);
    const out = applySuggestion(text, r, r.items[0]);
    expect(out.text).toBe("(sup (:prAtipadika rAma) puM praTamA)");
  });

  it("puts a space after a whole (:DAtu ...) so that the next word is separate", () => {
    const text = "(kft aSa";
    const r = at(text);
    const out = applySuggestion(text, r, r.items[0]);
    expect(out.text).toBe("(kft (:DAtu (aSa~ kryAdi)) ");
  });

  it("does not add a space before a closing parenthesis", () => {
    const text = "(kft (:DAtu (BU BvAdi)) kt)";
    const r = suggest(text, 26, data);
    const out = applySuggestion(text, r, r.items[0]);
    expect(out.text).toBe("(kft (:DAtu (BU BvAdi)) kta)");
  });

  it("inserts a head without a second parenthesis at a head position", () => {
    const text = "(tiN (";
    const r = at(text);
    const out = applySuggestion(text, r, r.items.find((i) => i.label === ":DAtu"));
    expect(out.text).toBe("(tiN (:DAtu ");
  });

  it("inserts a head with its parenthesis at an argument position", () => {
    const text = "(tiN ";
    const r = at(text);
    const out = applySuggestion(text, r, r.items.find((i) => i.label === ":nAmaDAtu"));
    expect(out.text).toBe("(tiN (:nAmaDAtu ");
  });
});

describe("matchingParen", () => {
  const t = "(a (b c) d)";
  it("matches an open parenthesis just after the caret", () => {
    expect(matchingParen(t, 0)).toEqual({ at: 0, match: 10 });
    expect(matchingParen(t, 3)).toEqual({ at: 3, match: 7 });
  });
  it("matches a closing parenthesis just before the caret", () => {
    expect(matchingParen(t, 11)).toEqual({ at: 10, match: 0 });
    expect(matchingParen(t, 8)).toEqual({ at: 7, match: 3 });
  });
  it("prefers the parenthesis before the caret", () => {
    expect(matchingParen("(a)(b)", 3)).toEqual({ at: 2, match: 0 });
  });
  it("is null away from parentheses", () => {
    expect(matchingParen(t, 2)).toBeNull();
    expect(matchingParen("", 0)).toBeNull();
  });
  it("reports a parenthesis with no partner", () => {
    expect(matchingParen("(a (b)", 0)).toEqual({ at: 0, match: -1 });
    expect(matchingParen("a b)", 4)).toEqual({ at: 3, match: -1 });
  });
});

describe("parenSegments", () => {
  it("marks both parentheses of a pair", () => {
    expect(parenSegments("(a)", 0)).toEqual([
      { text: "(", mark: "match", kind: "" },
      { text: "a", mark: "", kind: "" },
      { text: ")", mark: "match", kind: "" },
      { text: "\n", mark: "", kind: "" },
    ]);
  });
  it("marks a lone parenthesis as unmatched", () => {
    const segs = parenSegments("(a", 1);
    expect(segs[0]).toEqual({ text: "(", mark: "unmatched", kind: "" });
  });
  it("keeps the whole text", () => {
    const segs = parenSegments("(x (y) z)", 4);
    expect(segs.map((s) => s.text).join("")).toBe("(x (y) z)\n");
  });
});

describe("colouring of heads", () => {
  const coloured = (text, toSlp1) =>
    parenSegments(text, 0, toSlp1).filter((s) => s.kind).map((s) => [s.text, s.kind]);
  it("colours vigraha-pada as an option", () => {
    expect(coloured("(samAsa tatpuruza (vigraha-pada yam))")).toEqual([
      ["samAsa", "command"],
      ["vigraha-pada", "option"],
    ]);
  });

  it("tells commands, bases and options apart", () => {
    expect(coloured("(kft (:DAtu (BU BvAdi) (upasarga pra)) kvip (arTa Karta))")).toEqual([
      ["kft", "command"],
      [":DAtu", "base"],
      ["upasarga", "option"],
      ["arTa", "option"],
    ]);
  });
  it("colours aliases and a samAsa option", () => {
    expect(coloured("(krt (:dhatu (BU BvAdi) (sanadi san)))")).toEqual([
      ["krt", "command"],
      [":dhatu", "base"],
      ["sanadi", "option"],
    ]);
    expect(coloured("(samAsa tatpuruza (strI true))")).toEqual([
      ["samAsa", "command"],
      ["strI", "option"],
    ]);
    expect(coloured("(samAsa tatpuruza (anuSatikAdi true))")).toEqual([
      ["samAsa", "command"],
      ["anuSatikAdi", "option"],
    ]);
    // The command `strI` is still a command, also inside another expression.
    expect(coloured("(strI (:prAtipadika nara))")).toEqual([
      ["strI", "command"],
      [":prAtipadika", "base"],
    ]);
    expect(coloured("(samAsa tatpuruza (:sup (strI (:prAtipadika nara))) (strI false))")).toEqual([
      ["samAsa", "command"],
      [":sup", "base"],
      ["strI", "command"],
      [":prAtipadika", "base"],
      ["strI", "option"],
    ]);
  });
  it("leaves values and a bare head alone", () => {
    expect(coloured("(tiN (:DAtu (BU BvAdi)) (la~w kartari))").map((x) => x[0])).toEqual(["tiN", ":DAtu"]);
    expect(coloured("(")).toEqual([]);
  });
  it("reads Devanagari through toSlp1", () => {
    const toSlp1 = (w) => ({ "सुप्": "sup" }[w] || w);
    expect(coloured("(सुप् (:prAtipadika rAma))", toSlp1)).toEqual([["सुप्", "command"], [":prAtipadika", "base"]]);
  });
  it("keeps the whole text", () => {
    const t = "(kft (:DAtu (BU BvAdi)) kta\n  (arTa Karta))";
    expect(parenSegments(t, 3).map((s) => s.text).join("")).toBe(t + "\n");
  });
});

describe("suggestion kinds", () => {
  const data = { dhatus, completions };
  it("marks keywords, values and dhatus", () => {
    expect(suggest("(", 1, data).items.every((i) => i.kind === "head")).toBe(true);
    const text = "(kft (:DAtu (BU BvAdi)) kt";
    const krts = suggest(text, text.length, data);
    expect(krts.items.map((i) => [i.kind, i.label])).toContainEqual(["word", "kta"]);
    const d = suggest("(tiN aSa", 8, data);
    expect(d.items[0].kind).toBe("dhatu");
    expect(d.items[0].label).toBe("aSa~");
  });
});

describe("indenting", () => {
  it("counts the open lists", () => {
    expect(depthAt("", 0)).toBe(0);
    expect(depthAt("(sup (:prAtipadika rAma", 23)).toBe(2);
    expect(depthAt("(a (b) c", 8)).toBe(1);
    expect(depthAt("(a))", 4)).toBe(0);
  });

  it("indents a new line by two spaces per open list", () => {
    const text = "(sup (:samAsa tatpuruza";
    const out = newlineWithIndent(text, text.length);
    expect(out.text).toBe(text + "\n    ");
    expect(out.cursor).toBe(out.text.length);
    expect(newlineWithIndent("abc", 3).text).toBe("abc\n");
  });

  it("splits a line in the middle and replaces a selection", () => {
    expect(newlineWithIndent("(a (b c))", 6)).toEqual({ text: "(a (b \n    c))", cursor: 11 });
    expect(newlineWithIndent("(a XX b)", 3, 5)).toEqual({ text: "(a \n   b)", cursor: 6 });
  });

  it("lines up a ) at the start of a line with its (", () => {
    const text = "(sup\n  (a\n    ";
    const fix = closeParenIndent(text, text.length);
    expect(fix).toEqual({ start: text.length - 4, end: text.length, replacement: "  )" });
    expect(closeParenIndent("(a b", 4)).toBeNull();
    expect(closeParenIndent(")", 0)).toBeNull();
  });
});

describe("formatLisp", () => {
  it("keeps a short expression on one line and normalises spaces", () => {
    expect(formatLisp("(sup  (:prAtipadika rAma)\n puM  tftIyA eka)")).toBe(
      "(sup (:prAtipadika rAma) puM tftIyA eka)",
    );
  });

  it("breaks a long expression by nesting", () => {
    const text =
      "(sup (:samAsa tatpuruza (:sup (:prAtipadika yogin) puM zazWI eka) (:sup (:prAtipadika ISvara) puM praTamA eka)) puM praTamA eka)";
    expect(formatLisp(text)).toBe(
      [
        "(sup",
        "  (:samAsa tatpuruza",
        "    (:sup (:prAtipadika yogin) puM zazWI eka)",
        "    (:sup (:prAtipadika ISvara) puM praTamA eka))",
        "  puM praTamA eka)",
      ].join("\n"),
    );
  });

  it("formats each top-level expression on its own line and is idempotent", () => {
    const out = formatLisp("(a b)   (c d)");
    expect(out).toBe("(a b)\n(c d)");
    const long = "(sup (:samAsa tatpuruza (:sup (:prAtipadika yogin) puM zazWI eka) (:sup (:prAtipadika ISvara) puM praTamA eka)) puM praTamA eka)";
    expect(formatLisp(formatLisp(long))).toBe(formatLisp(long));
  });

  it("returns null for unbalanced parentheses and empty text for empty input", () => {
    expect(formatLisp("(a (b)")).toBeNull();
    expect(formatLisp("a b)")).toBeNull();
    expect(formatLisp("")).toBe("");
  });
});

describe("taddhita artha suggestions", () => {
  const taddhitaArthas = [
    ...Array.from({ length: 40 }, (_, n) => `artha${n}`),
    "tena-tulyam",
    "svArTe",
  ];
  const comp = {
    ...completions,
    taddhitaArthas,
    taddhitaArthaSutras: [
      { word: "artha0", sutra: "4.1.92" },
      { word: "tena-tulyam", sutra: "5.1.115" },
    ],
  };
  const at = (text, c = comp) => suggest(text, text.length, { dhatus, completions: c });
  const prefix = "(tadDita (:prAtipadika rAjan) vati (arTa ";

  it("shows every meaning", () => {
    expect(taddhitaArthas.length).toBeGreaterThan(MAX_ITEMS);
    expect(at(prefix).items.map((x) => x.label)).toEqual(taddhitaArthas);
    expect(at(prefix + "artha").items.length).toBe(40);
  });

  it("shows the sutra of each meaning that has one", () => {
    const details = new Map(at(prefix).items.map((x) => [x.label, x.detail]));
    expect(details.get("artha0")).toBe("4.1.92");
    expect(details.get("tena-tulyam")).toBe("5.1.115");
    expect(details.get("svArTe")).toBe("");
    expect(at(prefix + "tulya").items.map((x) => [x.label, x.detail])).toEqual([
      ["tena-tulyam", "5.1.115"],
    ]);
  });

  it("still limits the other long lists", () => {
    const taddhitas = Array.from({ length: 45 }, (_, n) => `tad${n}`);
    const krtArthas = Array.from({ length: 45 }, (_, n) => `artha${n}`);
    const other = { ...comp, taddhitas, krtArthas };
    expect(at("(tadDita (:prAtipadika rAjan) ", other).items.length).toBe(MAX_ITEMS);
    expect(at("(kft (:DAtu (BU BvAdi)) kta (arTa ", other).items.length).toBe(MAX_ITEMS);
  });
});

describe("the * of a taddhita", () => {
  const comp = { ...completions, taddhitas: ["a", "aR", "vati~"] };
  const labels = (text) =>
    suggest(text, text.length, { dhatus, completions: comp }).items.map((x) => x.label);

  it("is offered first for the pratyaya of the command", () => {
    expect(labels("(tadDita (:prAtipadika BUta) ")).toEqual(["*", "a", "aR", "vati~"]);
    expect(labels("(taddhita (:prAtipadika BUta) ")[0]).toBe("*");
  });

  it("is not offered for a nested taddhita", () => {
    expect(labels("(tadDita (:tadDita (:prAtipadika BUta) ")).not.toContain("*");
    expect(labels("(sup (:tadDita (:prAtipadika BUta) ")).not.toContain("*");
    expect(labels("(tadDita (:prAtipadika (tadDita (:prAtipadika BUta) ")).not.toContain("*");
  });

  it("is followed by the arTa option", () => {
    expect(labels("(tadDita (:prAtipadika BUta) * ")).toContain("arTa");
  });
});

describe("gati suggestions", () => {
  const prefix = "(kft (:DAtu (qukf\\Y tanAdi) (gati ";
  const gati = (rest, comp = completions) =>
    suggest(prefix + rest, (prefix + rest).length, { dhatus, completions: comp });

  it("groups pratyayas, then padas, with their sutras", () => {
    expect(gati("").items.map((x) => [x.group, x.label, x.detail])).toEqual([
      ["pratyaya", "cvi", "5.4.50 · kf, BU, as"],
      ["pratyaya", "qAc", "5.4.57 · kf, BU, as · 5.4.58-5.4.67 · kf"],
      ["pada", "antar", "1.4.65"],
      ["pada", "UrI", "1.4.61"],
      ["pada", "urarI", "1.4.61"],
    ]);
  });

  it("filters both groups", () => {
    expect(gati("ant").items.map((x) => [x.group, x.label])).toEqual([["pada", "antar"]]);
    expect(gati("cv").items.map((x) => [x.group, x.label])).toEqual([["pratyaya", "cvi"]]);
  });

  it("does not cut off a long list of padas", () => {
    const gatiPadas = Array.from({ length: 45 }, (_, n) => ({ word: `pada${n}`, sutra: "1.4.61" }));
    expect(gati("", { ...completions, gatiPadas }).items.length).toBe(47);
  });

  it("asks for the word that takes a pratyaya", () => {
    expect(gati("cvi ").hint).toBe("Type the word that takes cvi, e.g. Sukla.");
    expect(gati("cvi Suk").hint).toBe("");
    expect(gati("cvi ").items).toEqual([]);
  });

  const qacHint = "Type a word of two or more vowels ending in t, e.g. pawat.";
  const at = (text) => suggest(text, text.length, { dhatus, completions });

  it("also lists the words of 5.4.58-5.4.67 for qAc with kf", () => {
    const r = gati("qAc ");
    expect(r.hint).toBe(`${qacHint} With kf, you can also pick a word below.`);
    expect(r.items.map((x) => [x.label, x.detail])).toEqual([
      ["dvitIya", "5.4.58"],
      ["suKa", "5.4.63"],
      ["duHKa", "5.4.64"],
    ]);
    expect(gati("qAc du").items.map((x) => x.label)).toEqual(["duHKa"]);
    expect(gati("qAc pawat").items).toEqual([]);
    // An earlier option does not hide the dhatu.
    const later = at("(:DAtu (qukf\\Y tanAdi) (upasarga pra) (gati qAc ");
    expect(later.items.length).toBe(3);
  });

  it("asks only for a word ending in t for qAc with another dhatu", () => {
    for (const dhatu of ["BU BvAdi", "asa~ adAdi", "ga\\mx~ BvAdi"]) {
      const r = at(`(:DAtu (${dhatu}) (gati qAc `);
      expect(r.items).toEqual([]);
      expect(r.hint).toBe(qacHint);
    }
  });

  it("suggests nothing after a pada", () => {
    const r = gati("antar ");
    expect(r.items).toEqual([]);
    expect(r.hint).toBe("");
  });
});
