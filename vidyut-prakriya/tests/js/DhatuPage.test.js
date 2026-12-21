import { describe, expect, it } from "vitest";
import { DEFAULT_OPEN_LAKARAS, PADA_LABELS, TINANTA_CELL, TINANTA_TABLE, tinantaHeadClass, PREVIEW_KRTS, UNADI_PRATYAYAS, defaultOpenSections, deriveInBatches, krdantaPreview, orderUnadis, lakaraClass, tinantaTableClass, unadiLabel, withOpen } from "../../www/static/dhatu-page.js";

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

  it("gives the two tables of a lakara title bars of the same color", () => {
    expect(tinantaHeadClass("Parasmaipada", false)).toContain("bg-vt-card-head-bg");
    expect(tinantaHeadClass("Atmanepada", false)).toBe(tinantaHeadClass("Parasmaipada", false));
    expect(tinantaHeadClass("Parasmaipada", false)).toContain("text-vt-card-head-fg");
  });

  it("gives a card a light neutral body, with a border", () => {
    expect(tinantaTableClass("Parasmaipada", false)).toContain("bg-vt-cell-bg");
    expect(tinantaTableClass("Parasmaipada", false)).toContain("border-vt-line");
    expect(TINANTA_TABLE).toContain("table-fixed");
    expect(TINANTA_CELL).toContain("border-vt-line");
  });

  it("tells the two cards apart by a colored line on top, not by the title bar", () => {
    expect(tinantaTableClass("Parasmaipada", false)).toContain("border-t-vt-pada-para-accent");
    expect(tinantaTableClass("Atmanepada", false)).toContain("border-t-vt-pada-atma-accent");
    expect(tinantaTableClass("Atmanepada", false)).toContain("border-t-[3px]");
    expect(tinantaTableClass("Atmanepada", true)).toContain("border-t-vt-amber-line-strong");
  });

  it("tints a lakara of mA-yoga amber", () => {
    expect(tinantaTableClass("Parasmaipada", true)).toContain("border-vt-amber-line-strong");
    expect(tinantaHeadClass("Parasmaipada", true)).toContain("bg-vt-amber-line");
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

describe("orderUnadis", () => {
  it("puts the common pratyayas first and keeps the order of the rest", () => {
    expect(orderUnadis(["a", "tun", "b", "uR", "c"], ["uR", "asun", "tun"])).toEqual(["uR", "tun", "a", "b", "c"]);
  });

  it("leaves out a common pratyaya that is not in the list", () => {
    expect(orderUnadis(["a", "b"], ["zzz"])).toEqual(["a", "b"]);
  });

  it("lists every name once", () => {
    const all = ["uR", "a", "asun", "b"];
    const ordered = orderUnadis(all);
    expect([...ordered].sort()).toEqual([...all].sort());
  });
});

describe("deriveInBatches", () => {
  const names = ["a", "b", "c", "d", "e"];
  const noPause = () => Promise.resolve();

  it("reports the rows so far after each batch, and skips a name with no row", async () => {
    const seen = [];
    const done = await deriveInBatches({
      names,
      rowOf: (n) => (n === "c" ? null : { n }),
      onProgress: (rows, count, total) => seen.push([rows.map((r) => r.n).join(""), count, total]),
      batchSize: 2,
      pause: noPause,
    });
    expect(done).toBe(true);
    expect(seen).toEqual([["ab", 2, 5], ["abd", 4, 5], ["abde", 5, 5]]);
  });

  it("pauses before the first batch and after each one", async () => {
    const events = [];
    await deriveInBatches({
      names,
      rowOf: (n) => {
        events.push("row " + n);
        return { n };
      },
      onProgress: () => events.push("progress"),
      batchSize: 3,
      pause: () => {
        events.push("pause");
        return Promise.resolve();
      },
    });
    expect(events).toEqual([
      "pause",
      "row a", "row b", "row c", "progress", "pause",
      "row d", "row e", "progress", "pause",
    ]);
  });

  it("stops without more progress once the run is stale", async () => {
    let stale = false;
    const seen = [];
    const done = await deriveInBatches({
      names,
      rowOf: (n) => ({ n }),
      onProgress: (rows) => {
        seen.push(rows.length);
        stale = true;
      },
      isStale: () => stale,
      batchSize: 2,
      pause: noPause,
    });
    expect(done).toBe(false);
    expect(seen).toEqual([2]);
  });

  it("does nothing if the run is stale before it starts", async () => {
    let called = false;
    const done = await deriveInBatches({
      names,
      rowOf: () => {
        called = true;
        return {};
      },
      onProgress: () => {},
      isStale: () => true,
      pause: noPause,
    });
    expect(done).toBe(false);
    expect(called).toBe(false);
  });

  it("hands out a new list each time", async () => {
    const lists = [];
    await deriveInBatches({ names, rowOf: (n) => ({ n }), onProgress: (rows) => lists.push(rows), batchSize: 2, pause: noPause });
    expect(lists[0]).not.toBe(lists[1]);
    expect(lists[0].length).toBe(2);
  });
});
