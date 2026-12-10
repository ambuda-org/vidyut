import { describe, expect, it } from "vitest";
import { filterShabdas, lingaOf, parseShabdas } from "../../www/static/shabdapatha.js";

const sup = (stem, linga) => `(sup (:prAtipadika ${stem}) ${linga})`;
const RAMA = sup("rAma", "puM");
const LATA = "(sup (:nyAp latA) strI)";
const PALA = sup("Pala", "napuMsaka");

const TSV = [
  "shabda\tarTa\tlisp",
  `rAma\tपरशुरामः\t${RAMA}`,
  `latA\t\t${LATA}`,
  "",
  `Pala\tवृक्षफलम्\t${PALA}`,
].join("\n");

describe("lingaOf", () => {
  it("is the linga of the expression", () => {
    expect(lingaOf(RAMA)).toBe("puM");
    expect(lingaOf(LATA)).toBe("strI");
    expect(lingaOf(PALA)).toBe("napuMsaka");
  });

  it("reads past a nested stem", () => {
    expect(lingaOf("(sup (:kfdanta (:DAtu (dakza~\\ BvAdi)) inan) napuMsaka)")).toBe("napuMsaka");
    expect(lingaOf("(sup (:kfdanta (:DAtu (RI\\Y BvAdi) (upasarga senA)) kvip) puM)")).toBe("puM");
  });

  it("ignores a vibhakti and a vacana that follow", () => {
    expect(lingaOf("(sup (:prAtipadika rAma) puM praTamA eka)")).toBe("puM");
  });

  it("is null for anything else", () => {
    expect(lingaOf("(sup (:prAtipadika rAma) sarva)")).toBeNull();
    expect(lingaOf("(sup (:prAtipadika rAma))")).toBeNull();
    expect(lingaOf("(kft (:DAtu (BU BvAdi)) tavya)")).toBeNull();
    expect(lingaOf("rAma")).toBeNull();
    expect(lingaOf("(sup (:prAtipadika rAma) puM")).toBeNull();
    expect(lingaOf("")).toBeNull();
  });
});

describe("parseShabdas", () => {
  it("reads the three columns, and skips the header and blank lines", () => {
    const { entries, warnings } = parseShabdas(TSV);
    expect(warnings).toEqual([]);
    expect(entries.map((e) => [e.shabda, e.linga, e.artha, e.lisp])).toEqual([
      ["rAma", "puM", "परशुरामः", RAMA],
      ["latA", "strI", "", LATA],
      ["Pala", "napuMsaka", "वृक्षफलम्", PALA],
    ]);
    expect(entries.map((e) => e.key)).toEqual(["rAma", "latA", "Pala"]);
  });

  it("takes the linga from the expression and from nowhere else", () => {
    const { entries } = parseShabdas(`dakziRa\t\t${sup("dakziRa", "puM")}\ndakziRa\t\t${sup("dakziRa", "napuMsaka")}`);
    expect(entries.map((e) => [e.key, e.linga])).toEqual([
      ["dakziRa:puM", "puM"],
      ["dakziRa:napuMsaka", "napuMsaka"],
    ]);
  });

  it("reads a file without a header and one with CRLF line ends", () => {
    const { entries } = parseShabdas(TSV.split("\n").slice(1).join("\r\n"));
    expect(entries.map((e) => e.shabda)).toEqual(["rAma", "latA", "Pala"]);
  });

  it("skips a line without an expression and says which", () => {
    const { entries, warnings } = parseShabdas(`shabda\tarTa\tlisp\nrAma\tx\nhari\t\t${sup("hari", "puM")}`);
    expect(entries.map((e) => e.shabda)).toEqual(["hari"]);
    expect(entries[0].artha).toBe("");
    expect(warnings).toEqual(["shabdapatha.tsv line 2: expected 3 columns (word, arTa, expression)."]);
  });

  it("skips an expression that has no linga and says which", () => {
    const { entries, warnings } = parseShabdas("rAma\t\t(kft (:DAtu (BU BvAdi)) tavya)");
    expect(entries).toEqual([]);
    expect(warnings[0]).toContain("rAma has no linga");
  });

  it("does not take a line of the old layout, which had a linga column", () => {
    const four = parseShabdas(`shabda\tlinga\tarTa\tlisp\nrAma\tpuM\tx\t${RAMA}`);
    expect(four.entries).toEqual([]);
    expect(four.warnings[0]).toContain("The linga is the one in the expression");
    const three = parseShabdas(`rAma\tpuM\t${RAMA}`);
    expect(three.entries).toEqual([]);
    expect(three.warnings[0]).toContain("The linga is the one in the expression");
  });

  it("names a word that has several lingas by word:linga", () => {
    const { entries } = parseShabdas(`guru\t\t${sup("guru", "puM")}\nguru\t\t${sup("guru", "strI")}\nrAma\t\t${RAMA}`);
    expect(entries.map((e) => e.key)).toEqual(["guru:puM", "guru:strI", "rAma"]);
  });

  it("skips a repeated word and linga", () => {
    const { entries, warnings } = parseShabdas(`rAma\t\t${RAMA}\nrAma\tx\t${RAMA}`);
    expect(entries.length).toBe(1);
    expect(entries[0].artha).toBe("");
    expect(warnings[0]).toContain("already listed");
  });

  it("gives an empty list for an empty file", () => {
    expect(parseShabdas("")).toEqual({ entries: [], warnings: [] });
  });
});

describe("filterShabdas", () => {
  const { entries } = parseShabdas(TSV);
  const names = (query, forms) => filterShabdas(entries, query, forms).map((e) => e.shabda);

  it("matches everything for no query", () => {
    expect(names(null)).toEqual(["rAma", "latA", "Pala"]);
    expect(names("")).toEqual(["rAma", "latA", "Pala"]);
    expect(names("  ")).toEqual(["rAma", "latA", "Pala"]);
  });

  it("matches part of a word", () => {
    expect(names("Am")).toEqual(["rAma"]);
    expect(names("a")).toEqual(["rAma", "latA", "Pala"]);
    expect(names("xyz")).toEqual([]);
  });

  it("matches the linga of the expression, without regard to case", () => {
    expect(names("strI")).toEqual(["latA"]);
    expect(names("STRI")).toEqual(["latA"]);
    expect(names("napuM")).toEqual(["Pala"]);
  });

  it("tries the other spellings of the query", () => {
    // Devanagari `राम` is `rAma`.
    expect(names("राम", (q) => (q === "राम" ? ["rAma"] : []))).toEqual(["rAma"]);
  });

  it("also searches the arTa, as typed or in the spellings that devaForms gives", () => {
    const withArtha = parseShabdas(`rAma\tश्रीरामचन्द्रः, बलभद्रः\t${RAMA}\nlatA\t\t${LATA}\nPala\tवृक्षफलम्\t${PALA}`).entries;
    const names = (q, d) => filterShabdas(withArtha, q, (x) => [x], d).map((e) => e.shabda);
    expect(names("बलभद्र")).toEqual(["rAma"]);
    expect(names("फलम्")).toEqual(["Pala"]);
    expect(names("balaBadra", (q) => (q === "balaBadra" ? ["बलभद्र"] : []))).toEqual(["rAma"]);
    expect(names("xyz")).toEqual([]);
  });

  it("searches the arTa only for a query of three characters or more", () => {
    const withArtha = parseShabdas(`rAma\tबलभद्रः\t${RAMA}`).entries;
    const names = (q) => filterShabdas(withArtha, q).map((e) => e.shabda);
    expect(names("ब")).toEqual([]);
    expect(names("बल")).toEqual([]);
    expect(names("बलभ")).toEqual(["rAma"]);
    expect(names("rAma")).toEqual(["rAma"]);
    expect(names("rA")).toEqual(["rAma"]); // the word is still found by one or two characters
  });
});
