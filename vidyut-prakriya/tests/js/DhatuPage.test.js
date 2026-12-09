import { describe, expect, it } from "vitest";
import { DEFAULT_OPEN_LAKARAS, PREVIEW_KRTS, defaultOpenSections, krdantaPreview, withOpen } from "../../www/static/dhatu-page.js";

describe("DEFAULT_OPEN_LAKARAS", () => {
  it("opens only laT", () => {
    expect(DEFAULT_OPEN_LAKARAS).toEqual(["Lat"]);
  });
});

describe("defaultOpenSections", () => {
  it("opens the tinantas with only laT, and closes the krdantas", () => {
    expect(defaultOpenSections()).toEqual({ tinantasOpen: true, openLakaras: ["Lat"], krdantasOpen: false });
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
