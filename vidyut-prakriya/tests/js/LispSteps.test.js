import { describe, expect, it } from "vitest";
import { ALWAYS_SHOWN_SUTRAS, elidedHtml, firstStepWith, isAlwaysShownStep, samjnaHtml, stepRows, termsToShow, toggleSamjnas, withArthaHighlight } from "../../www/static/lisp-steps.js";

// A step with the given terms. `extra` can set `fragmentStart` or `finishedBase`.
const step = (code, terms, extra = {}) => ({
  rule: { code, source: "ashtadhyayi" },
  result: terms.map(text => ({ text, wasChanged: false })),
  anyChanged: true,
  ...extra,
});

const dhatu = { upadesha: "Ci\\di~^r", artha: "dvEDIkaraRe" };
const never = () => false;
const label = text => text;

describe("firstStepWith", () => {
  it("finds the first step that has the term", () => {
    const history = [step("1.2.45", ["na"]), step("1.3.1", ["Ci\\di~^r"]), step("1.3.9", ["Ci\\di~^r"])];
    expect(firstStepWith(history, "Ci\\di~^r")).toBe(1);
    expect(firstStepWith(history, "BU")).toBe(-1);
  });
});

describe("isAlwaysShownStep", () => {
  it("shows a step that applied an accepted optional rule", () => {
    const quiet = step("6.4.30", ["go", "anc"], { anyChanged: false });
    expect(isAlwaysShownStep(quiet, new Set())).toBe(false);
    expect(isAlwaysShownStep({ ...quiet, isChoice: true }, new Set())).toBe(true);
  });

  it("shows the sic-vrddhi sutras that may change nothing", () => {
    for (const code of ["7.2.4", "7.2.5", "7.2.6"]) {
      const quiet = step(code, ["a", "bad", "i", "s", "I", "t"], { anyChanged: false });
      expect(isAlwaysShownStep(quiet, ALWAYS_SHOWN_SUTRAS)).toBe(true);
    }
  });
});

describe("stepRows", () => {
  it("shows a dhatu before the first row when nothing comes before it", () => {
    const history = [step("1.3.1", ["Ci\\di~^r"]), step("1.3.9", ["Cid"])];
    const rows = stepRows(history, [dhatu], never, label);
    expect(rows.map(r => r.dhatus.length)).toEqual([1, 0]);
    expect(rows[0].breakBefore).toBe(false);
  });

  it("shows a dhatu once, at its first step", () => {
    const history = [step("1.3.1", ["Ci\\di~^r"]), step("1.3.9", ["Ci\\di~^r"])];
    const rows = stepRows(history, [dhatu], never, label);
    expect(rows.map(r => r.dhatus.length)).toEqual([1, 0]);
  });

  it("puts the blank row before the dhatu", () => {
    const history = [
      step("1.2.45", ["na"]),
      step("", ["== Begin: Prepare Dhatu =="], { fragmentStart: true }),
      step("1.3.1", ["Ci\\di~^r"]),
    ];
    const hideDebug = s => s.rule.code.trim() === "";
    const rows = stepRows(history, [dhatu], hideDebug, label);
    expect(rows[2].breakBefore).toBe(true);
    expect(rows[2].dhatus).toEqual([dhatu]);
  });

  it("shows a dhatu even when its step is hidden, after the blank row", () => {
    const history = [
      step("1.2.45", ["na"]),
      step("", ["== Begin: Prepare Dhatu =="], { fragmentStart: true }),
      step("1.3.1", ["Ci\\di~^r"]),
      step("1.3.3.1", ["Ci\\di~^r"]),
      step("1.3.9", ["Cid"]),
    ];
    const hidden = s => ["", "1.3.1", "1.3.3.1"].includes(s.rule.code.trim());
    const rows = stepRows(history, [dhatu], hidden, label);
    // The hidden 1.3.1 step carries the blank row and the dhatu.
    expect(rows[2].breakBefore).toBe(true);
    expect(rows[2].dhatus).toEqual([dhatu]);
    // The next visible step has no blank row of its own.
    expect(rows[4].breakBefore).toBe(false);
    expect(rows[4].dhatus).toEqual([]);
  });

  it("shows each of two dhatus at its own first step", () => {
    const bu = { upadesha: "BU", artha: "sattAyAm" };
    const history = [step("1.3.1", ["BU"]), step("1.3.1", ["BU", "Ci\\di~^r"])];
    const rows = stepRows(history, [dhatu, bu], never, label);
    expect(rows[0].dhatus).toEqual([bu]);
    expect(rows[1].dhatus).toEqual([dhatu]);
  });

  it("shows a dhatu that no step has before the first step", () => {
    const rows = stepRows([step("1.2.45", ["na"])], [dhatu], never, label);
    expect(rows[0].dhatus).toEqual([dhatu]);
  });

  it("keeps the label of a finished base on the blank row", () => {
    const history = [
      step("1.2.45", ["na"]),
      step("4.1.2", ["na", "su~"], { finishedBase: "anucCitti" }),
    ];
    const rows = stepRows(history, [], never, label);
    expect(rows[1].breakBefore).toBe(true);
    expect(rows[1].breakLabel).toBe("Base: anucCitti");
  });
});

describe("isAlwaysShownStep", () => {
  const sutras = new Set(["1.3.72"]);

  it("is true for a listed sutra", () => {
    expect(isAlwaysShownStep(step("1.3.72", ["BU"]), sutras)).toBe(true);
  });

  it("is true for a step of an anyatra rule, whatever its code", () => {
    const anyatra = step("name,text,https://example.com/x", ["BU"], {
      rule: { code: "name,text,https://example.com/x", source: "anyatra" },
    });
    expect(isAlwaysShownStep(anyatra, sutras)).toBe(true);
  });

  it("is false for any other step", () => {
    expect(isAlwaysShownStep(step("8.4.68", ["BU"]), sutras)).toBe(false);
  });
});

describe("withArthaHighlight", () => {
  it("highlights and shows a step that added a taddhita in a sense", () => {
    const marked = step("4.1.92", ["upagu", "aR"], { taddhitaArtha: "tasya-apatyam" });
    expect(withArthaHighlight(marked, ["hidden"])).toEqual(["bg-vt-artha-row"]);
    expect(withArthaHighlight(marked, ["bg-lime-200", "opacity-40"])).toEqual(["opacity-40", "bg-vt-artha-row"]);
  });

  it("keeps the classes of other steps", () => {
    expect(withArthaHighlight(step("1.3.9", ["a"], { taddhitaArtha: null }), ["hidden"])).toEqual(["hidden"]);
    expect(withArthaHighlight(step("1.3.9", ["a"]), [])).toEqual([]);
  });
});

describe("termsToShow", () => {
  const texts = step => termsToShow(step).map(t => t.text);

  it("shows an elided term of the result only if it gains a samjna", () => {
    const result = [
      { text: "su" },
      { text: "", samjnas: ["pratyaya"] },
      { text: "", samjnas: ["nadI"], addedSamjnas: ["nadI"] },
      { text: "s" },
    ];
    expect(texts({ result })).toEqual(["su", "", "s"]);
    expect(termsToShow({ result })[1].addedSamjnas).toEqual(["nadI"]);
  });

  it("puts the terms of `elided` at their places", () => {
    const step = {
      result: [{ text: "su" }, { text: "s" }],
      elided: [
        { position: 2, samjnas: ["c"], addedSamjnas: ["c"] },
        { position: 0, samjnas: ["a"], addedSamjnas: ["a"] },
        { position: 1, samjnas: ["b"], addedSamjnas: ["b"] },
      ],
    };
    expect(texts(step)).toEqual(["", "su", "", "s", ""]);
    expect(termsToShow(step).flatMap(t => t.addedSamjnas || [])).toEqual(["a", "b", "c"]);
  });
});

describe("elidedHtml", () => {
  it("strikes through the text of a term that the step elided", () => {
    expect(elidedHtml({ elidedText: "v" }, t => t.toUpperCase()))
      .toBe('<span class="text-vt-changed line-through" title="Elided term">V</span>');
    expect(termsToShow({ result: [{ text: "", elidedText: "v" }] })).toHaveLength(1);
  });

  it("is a mark otherwise", () => {
    expect(elidedHtml({}, label)).toContain("∅");
  });
});

describe("samjnaHtml", () => {
  it("is empty for a term with nothing to list", () => {
    expect(samjnaHtml({ text: "a" }, label)).toBe("");
  });

  it("counts the current names and keeps the list hidden", () => {
    const html = samjnaHtml(
      { samjnas: ["pratyaya", "tiN"], addedSamjnas: ["tiN"], removedSamjnas: ["Ba"] },
      name => name.toUpperCase(),
    );
    expect(html).toContain('aria-expanded="false">2</button>');
    expect(html).toContain('class="samjna-list text-sm" hidden>');
    expect(html).toContain('<span class="text-vt-muted">PRATYAYA</span>');
    expect(html).toContain('<span class="text-vt-changed">TIN</span>');
    expect(html).toContain('<span class="text-vt-changed line-through">BA</span>');
  });

  it("opens and closes the list", () => {
    const attributes = {};
    const button = {
      nextElementSibling: { hidden: true },
      setAttribute: (name, value) => { attributes[name] = value; },
    };
    toggleSamjnas(button);
    expect(button.nextElementSibling.hidden).toBe(false);
    expect(attributes["aria-expanded"]).toBe("true");
    toggleSamjnas(button);
    expect(button.nextElementSibling.hidden).toBe(true);
    expect(attributes["aria-expanded"]).toBe("false");
  });
});
