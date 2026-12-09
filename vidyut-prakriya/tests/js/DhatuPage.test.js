import { describe, expect, it } from "vitest";
import { DEFAULT_OPEN_LAKARAS, PADA_LABELS, PREVIEW_KRTS, UNADI_PRATYAYAS, defaultOpenSections, krdantaPreview, lakaraClass, tinantaTableClass, unadiLabel, withOpen } from "../../www/static/dhatu-page.js";

describe("DEFAULT_OPEN_LAKARAS", () => {
  it("opens only laT", () => {
    expect(DEFAULT_OPEN_LAKARAS).toEqual(["Lat"]);
  });
});

describe("defaultOpenSections", () => {
  it("opens the tinantas with only laT, and closes the krdantas and uRAdis", () => {
    expect(defaultOpenSections()).toEqual({
      tinantasOpen: true,
      openLakaras: ["Lat"],
      krdantasOpen: false,
      unadisOpen: false,
    });
  });

  it("keeps the open lakaras apart from the tinanta section", () => {
    // Closing and reopening the tinantas changes only `tinantasOpen`.
    let state = defaultOpenSections();
    state = { ...state, openLakaras: withOpen(withOpen(state.openLakaras, "Lit", true), "Lun", true) };
    state = { ...state, tinantasOpen: false };
    state = { ...state, tinantasOpen: true };
    expect(state.openLakaras).toEqual(["Lat", "Lit", "Lun"]);
  });

  it("returns a new list each time", () => {
    const a = defaultOpenSections();
    a.openLakaras.push("Lit");
    expect(defaultOpenSections().openLakaras).toEqual(["Lat"]);
  });
});

describe("krdantaPreview", () => {
  const forms = {
    a: ["Bava"],
    tavyat: ["Bavitavya"],
    anIyar: ["BavanIya"],
    kta: ["BUta"],
    ktavatu: ["BUtavat"],
    Satf: ["Bavat", "BUyamAna"],
    SAnac: [],
  };
  const formsOf = (calls) => (name) => {
    calls.push(name);
    return (forms[name] || []).map((text) => ({ text, type: "krdanta" }));
  };
  const all = ["a", "anIyar", "kta", "ktavatu", "SAnac", "Satf", "tavyat"];

  it("takes the first form of each common krt, in order", () => {
    const preview = krdantaPreview(formsOf([]), PREVIEW_KRTS, all);
    expect(preview.map((p) => p.text)).toEqual(["Bavitavya", "BavanIya", "BUta", "BUtavat", "Bavat"]);
  });

  it("derives only the krts that it needs", () => {
    const calls = [];
    krdantaPreview(formsOf(calls), PREVIEW_KRTS, all);
    expect(calls).toEqual(["tavyat", "anIyar", "kta", "ktavatu", "Satf"]);
  });

  it("falls back to the other krts when a common krt has no form", () => {
    const preview = krdantaPreview(formsOf([]), ["SAnac", "kta"], all, 3);
    expect(preview.map((p) => p.text)).toEqual(["BUta", "Bava", "BavanIya"]);
  });

  it("does not repeat a text", () => {
    const same = () => [{ text: "x" }];
    expect(krdantaPreview(same, ["p", "q"], ["r"]).map((p) => p.text)).toEqual(["x"]);
  });
});

describe("withOpen", () => {
  it("adds a key once and removes it", () => {
    expect(withOpen(["Lat"], "Lit", true)).toEqual(["Lat", "Lit"]);
    expect(withOpen(["Lat", "Lit"], "Lit", true)).toEqual(["Lat", "Lit"]);
    expect(withOpen(["Lat", "Lit"], "Lat", false)).toEqual(["Lit"]);
  });
});

describe("styles", () => {
  it("labels each pada", () => {
    expect(PADA_LABELS).toEqual({ Parasmaipada: "parasmEpadam", Atmanepada: "Atmanepadam" });
  });

  it("tints the two tables of a lakara differently", () => {
    expect(tinantaTableClass("Parasmaipada", false)).toContain("bg-vt-para-bg");
    expect(tinantaTableClass("Atmanepada", false)).toContain("bg-vt-atma-bg");
  });

  it("tints a lakara of mA-yoga amber", () => {
    expect(tinantaTableClass("Parasmaipada", true)).toContain("bg-vt-amber-bg");
    expect(lakaraClass(true)).toContain("bg-vt-amber-bg");
    expect(lakaraClass(false)).toContain("bg-vt-pill-bg");
  });

  it("makes an open lakara a full row", () => {
    expect(lakaraClass(false)).toContain("open:basis-full");
  });
});

describe("uRAdi", () => {
  it("lists the common uRAdi pratyayas, at most ten", () => {
    expect(UNADI_PRATYAYAS).toEqual(["uR", "asun", "manin", "in_", "zwran", "u", "kvin", "qa", "tun"]);
    expect(UNADI_PRATYAYAS.length).toBeLessThanOrEqual(10);
  });

  it("labels a pratyaya without the trailing underscore of its name", () => {
    expect(unadiLabel("in_")).toBe("in");
    expect(unadiLabel("asun")).toBe("asun");
  });
});
