import { describe, expect, it } from "vitest";
import {
  Vidyut,
  Gana,
  Lakara,
  Prayoga,
  Purusha,
  Vacana,
  DhatuPada,
  Krt,
  Sanadi,
  Unadi,
  createWasmKrdanta,
} from "/static/vidyut-prakriya.js";

describe("real WASM in Node", () => {
  it("derives Bavati", () => {
    const vidyut = new Vidyut;

    const results = vidyut.deriveTinantas({
      dhatu: {
        aupadeshika: "BU",
        gana: Gana.Bhvadi,
        antargana: null,
        sanadi: [],
        prefixes: [],
      },
      lakara: Lakara.Lat,
      prayoga: Prayoga.Kartari,
      purusha: Purusha.Prathama,
      vacana: Vacana.Eka,
      pada: DhatuPada.Parasmaipada,
      skip_at_agama: false,
    });

    // console.log(vidyut.logPrakriya(results));
    expect(results.map((x) => x.text)).toContain("Bavati");


  });

  it("derives dhatu kanduya", () => {
    const vidyut = new Vidyut;

    const results = vidyut.deriveDhatus({
      aupadeshika: "kaRqUY",
      gana: Gana.Kandvadi,
      antargana: null,
      sanadi: [],
      prefixes: [],
    });

    // console.log(vidyut.logPrakriya(results));
    expect(results.map((x) => x.text).sort()).toEqual(["kaRqUya"].sort());

  });


  it("derives dhatu aSanAyati from aSa~ + lyuw", () => {
    const vidyut = new Vidyut;
    const results = vidyut.deriveTinantas({
      dhatu: {
        // nAma dhAtu
        pratipadika: {
          // basic: "aSana",
          krdanta: createWasmKrdanta({
            dhatu: {
              aupadeshika: "aSa~",
              gana: Gana.Kryadi,
              antargana: null,
              sanadi: [],
              prefixes: [],
            },
            krt: Krt.lyuw,
          })
        },
        // Without an explicit sanadi, the rules in 3.1 would choose one (and find none here).
        namaSanadi: Sanadi.kyac,
        sanadi: [],
        prefixes: [],
      },
      lakara: Lakara.Lat,
      prayoga: Prayoga.Kartari,
      purusha: Purusha.Prathama,
      vacana: Vacana.Eka,
      pada: DhatuPada.Parasmaipada,
      skip_at_agama: false,
    });

    console.log(vidyut.logPrakriya(results));
    expect(results.map((x) => x.text).sort()).toEqual(["aSanAyati", "aSanIyati"].sort());

  });
});

describe("nama-dhatus in Node", () => {
  const vidyut = new Vidyut;

  // Derives the Lat prathama eka forms of a nama-dhatu.
  function lat(dhatu) {
    const results = vidyut.deriveTinantas({
      dhatu: { sanadi: [], prefixes: [], ...dhatu },
      lakara: Lakara.Lat,
      prayoga: Prayoga.Kartari,
      purusha: Purusha.Prathama,
      vacana: Vacana.Eka,
      pada: null,
      skip_at_agama: false,
    });
    return results.map((x) => x.text).sort();
  }

  it("derives a nama-dhatu with an explicit sanadi", () => {
    expect(lat({ pratipadika: { basic: "putra" }, namaSanadi: Sanadi.kyac })).toEqual(["putrIyati"]);
    expect(lat({ pratipadika: { basic: "putra" }, namaSanadi: Sanadi.kAmyac })).toEqual(["putrakAmyati"]);
  });

  it("lets the rules in 3.1 choose the sanadi if none is given", () => {
    // 3.1.13 (kyaN, which is atmanepada) -- the library also allows parasmaipada here.
    expect(lat({ pratipadika: { basic: "lohita" } })).toEqual(["lohitAyate", "lohitAyati"]);
    // 3.1.21 (Ric)
    expect(lat({ pratipadika: { basic: "muRqa" } })).toEqual(["muRqayate", "muRqayati"]);
  });

  it("supports Ric and prefixes on a nama-dhatu", () => {
    expect(
      lat({ pratipadika: { basic: "bahu" }, namaSanadi: Sanadi.Ric, prefixes: ["pra"] })
    ).toContain("prabahayati");
  });

  it("derives the nama-dhatu itself", () => {
    const results = vidyut.deriveDhatus({
      pratipadika: { basic: "putra" },
      namaSanadi: Sanadi.kAmyac,
    });
    expect(results.map((x) => x.text)).toEqual(["putrakAmya"]);
  });
});

describe("Lisp expressions", () => {
  const vidyut = new Vidyut();

  // The first section of the first block.
  function section(result) {
    return result.blocks[0].sections[0];
  }

  it("returns a table when the vibhakti is omitted", () => {
    const r = vidyut.evaluateLisp("(sup (:prAtipadika rAma) puM)");
    expect(r.error).toBeFalsy();
    const s = section(r);
    expect(s.kind).toBe("table");
    expect(s.table.rowLabels).toHaveLength(8);
    expect(s.table.colLabels).toEqual(["eka", "dvi", "bahu"]);
    expect(s.table.cells[2][0]).toEqual(["rAmeRa"]);
  });

  it("lists the dhatu of a derivation with its artha", () => {
    // The artha comes from the loaded dhatupatha, so use an evaluator of its own.
    const own = new Vidyut();
    own.loadDhatupatha("code\tdhatu\tartha\n07.0001\tCi\\di~^r\tdvEDIkaraRe\n");
    const r = own.evaluateLisp(
      "(sup (:kfdanta (:DAtu (Ci\\di~^r ruDAdi) (upasarga ud)) ktin) strI praTamA eka)"
    );
    expect(r.error).toBeFalsy();
    const d = section(r).derivations[0];
    expect(d.dhatus).toEqual([{ upadesha: "Ci\\di~^r", artha: "dvEDIkaraRe" }]);
  });

  it("returns the vigraha-vakya of a samasa, one step for each compound", () => {
    const r = vidyut.evaluateLisp(
      "(sup (:samAsa bahuvrIhi" +
        " (:sup (:samAsa kevala (:avyaya na) (:sup (:prAtipadika eka) puM praTamA eka)) puM praTamA eka)" +
        " (:sup (:prAtipadika mAya) puM praTamA eka)) puM caturTI eka)"
    );
    expect(r.error).toBeFalsy();
    expect(r.vigraha).toHaveLength(2);
    expect(r.vigraha[0].vigrahas).toEqual(["nEkaH mAyaH yasya saH"]);
    expect(r.vigraha[1]).toEqual({ samasa: ["nEka"], vigrahas: ["na ekaH"], linga: "puM" });
    expect(r.vigraha[0].linga).toBe("puM");
  });

  it("gives the linga of a samasa that its sutras decide", () => {
    const r = vidyut.evaluateLisp(
      "(sup (:samAsa dvigu (:sup (:prAtipadika navan) napuMsaka praTamA bahu)" +
        " (:sup (:prAtipadika rAtra) napuMsaka praTamA bahu)) puM praTamA eka)"
    );
    expect(r.error).toBeFalsy();
    expect(r.vigraha[0].linga).toBe("napuMsaka");
  });

  it("leaves the linga empty for a bare samasa that no sutra decides", () => {
    const r = vidyut.evaluateLisp(
      "(samAsa kevala (:avyaya na) (:sup (:prAtipadika eka) puM praTamA eka))"
    );
    expect(r.vigraha[0].linga).toBe("");
  });

  it("suggests uRAdi: and accepts its alias unAdi:", () => {
    const krts = vidyut.lispCompletions().krts;
    expect(krts).toContain("uRAdi:Ru");
    expect(krts.some((k) => k.startsWith("unAdi:"))).toBe(false);
    const canonical = vidyut.evaluateLisp("(kft (:DAtu (zWA\\ BvAdi)) uRAdi:Ru)");
    const alias = vidyut.evaluateLisp("(kft (:DAtu (zWA\\ BvAdi)) unAdi:Ru)");
    expect(canonical.error).toBeFalsy();
    expect(alias).toEqual(canonical);
    // A link made with the alias opens with the canonical prefix.
    const link = vidyut.encodeLisp("(kft (:DAtu (zWA\\ BvAdi)) unAdi:Ru)").value;
    expect(vidyut.decodeLisp(link).value).toBe("(kft (:DAtu (zWA\\ BvAdi)) uRAdi:Ru)");
  });

  it("uses the form of yad of (vigraha-pada ...) in the vigraha", () => {
    const r = vidyut.evaluateLisp(
      "(samAsa bahuvrIhi (:sup (:prAtipadika prApta) napuMsaka praTamA eka)" +
        " (:sup (:prAtipadika udaka) napuMsaka praTamA eka) (vigraha-pada yam))"
    );
    expect(r.error).toBeFalsy();
    expect(r.vigraha[0].vigrahas).toEqual(["prAptam udakam yam saH"]);
    expect(vidyut.lispCompletions().samasaArthas).toContain("saMjYAyAm");
  });

  it("accepts (vigraha-pada ...) before the padas of a samasa", () => {
    const r = vidyut.evaluateLisp(
      "(samAsa bahuvrIhi (vigraha-pada yam)" +
        " (:sup (:prAtipadika prApta) napuMsaka praTamA eka)" +
        " (:sup (:prAtipadika udaka) napuMsaka praTamA eka))"
    );
    expect(r.error).toBeFalsy();
    expect(r.vigraha[0].vigrahas).toEqual(["prAptam udakam yam saH"]);
  });

  it("has no vigraha for an expression that is not a samasa", () => {
    const r = vidyut.evaluateLisp("(sup (:prAtipadika rAma) puM tftIyA eka)");
    expect(r.vigraha).toEqual([]);
    // A samasa type with no vigraha yet also has none.
    const e = vidyut.evaluateLisp(
      "(samAsa ekadeSin (:sup (:prAtipadika pUrva) puM praTamA eka) (:sup (:prAtipadika kAya) puM zazWI eka))"
    );
    expect(e.vigraha).toEqual([]);
  });

  it("drops the samboDanam row for a sarvanama", () => {
    const r = vidyut.evaluateLisp("(sup (:prAtipadika tad) puM)");
    expect(section(r).table.rowLabels).toHaveLength(7);
  });

  it("returns a derivation with its history when every slot is given", () => {
    const r = vidyut.evaluateLisp("(sup (:prAtipadika rAma) puM tftIyA eka)");
    const s = section(r);
    expect(s.kind).toBe("derivations");
    const d = s.derivations[0];
    expect(d.text).toBe("rAmeRa");
    const step = d.history.find((x) => x.rule.code === "6.1.87");
    expect(step.rule.source).toBe("ashtadhyayi");
    expect(step.result.some((t) => t.wasChanged)).toBe(true);
    expect(d.bases).toEqual([]);
  });

  it("attaches the derivation of a base", () => {
    const r = vidyut.evaluateLisp(
      "(tadDita (:prAtipadika (kft (:DAtu (dfha~ BvAdi)) kta)) izWan)"
    );
    const d = section(r).derivations.find((x) => x.text === "dfhitizWa");
    expect(d.bases[0].text).toBe("dfhita");
    expect(d.bases[0].history.some((x) => x.rule.code === "3.2.102")).toBe(true);
  });

  it("derives a strI with the vayasi-praTame artha", () => {
    const forms = (t) => section(vidyut.evaluateLisp(t)).derivations.map((d) => d.text).sort();
    expect(forms("(strI (:prAtipadika kumAra) (arTa vayasi-praTame))")).toEqual(["kumArI"]);
    expect(forms("(strI (:prAtipadika kumAra))")).toEqual(["kumArA", "kumArI"]);
    expect(vidyut.lispCompletions().striArthas).toContain("vayasi-praTame");
    expect(vidyut.lispCompletions().dhatuArthas).toContain("hetuBaye");
  });

  it("splits a tinanta by pada", () => {
    const r = vidyut.evaluateLisp("(tiN (:DAtu (ci\\Y svAdi)) (la~w kartari))");
    const sections = r.blocks[0].sections;
    expect(sections.map((s) => s.heading)).toEqual(["parasmEpadam", "Atmanepadam"]);
    expect(sections[0].table.cells[0][0]).toEqual(["cinoti"]);
    expect(sections[1].table.cells[0][0]).toEqual(["cinute"]);
  });

  it("reports errors in the result instead of throwing", () => {
    const r = vidyut.evaluateLisp("(bogus)");
    expect(r.error).toContain("unsupported expression type");
    expect(r.blocks).toHaveLength(0);
  });

  it("uses a loaded dhatupatha to resolve missing svaras", () => {
    const patha = "code\tdhatu\tartha\n09.0043\tjYA\\\tavaboDane\n";
    expect(vidyut.loadDhatupatha(patha)).toBe(true);
    const r = vidyut.evaluateLisp("(tiN (:DAtu (jYA kryAdi)) (la~w kartari praTama eka))");
    expect(r.error).toBeFalsy();
  });

  it("lists the antargana that the dhatupatha gives each dhatu", () => {
    const own = new Vidyut();
    expect(own.dhatuAntarganas()).toEqual([]);
    own.loadDhatupatha(
      "code\tdhatu\tartha\n01.0001\tBU\tsattAyAm\n01.0867\tGawa~\\\tceSwAyAm\n06.0136\tku\\N\tSabde\n",
    );
    const list = own.dhatuAntarganas();
    expect(list.find((x) => x.code === "06.0136")).toEqual({ code: "06.0136", name: "Kutadi", label: "kuwAdi" });
    expect(list.find((x) => x.code === "01.0867")).toEqual({ code: "01.0867", name: "Ghatadi", label: "GawAdi" });
    expect(list.find((x) => x.code === "01.0001")).toBeUndefined();
  });

  it("encodes a Lisp expression and decodes it back, and refuses a changed string", () => {
    const text = "(krt (:dhatu (BU BvAdi)) tavya (artha Bhava))";
    const enc = vidyut.encodeLisp(text);
    expect(enc.error).toBeNull();
    expect(enc.value).toMatch(/^[A-Za-z0-9_-]+$/);
    const dec = vidyut.decodeLisp(enc.value);
    expect(dec.error).toBeNull();
    expect(dec.value).toBe("(kft (:DAtu (BU BvAdi)) tavya (arTa Bhava))");
    // The canonical text derives the same forms as the original.
    const forms = (t) => section(vidyut.evaluateLisp(t)).derivations.map((d) => d.text);
    expect(forms(dec.value)).toEqual(forms(text));
    // Any change is an error, and there is no value.
    const changed = enc.value.slice(0, 5) + (enc.value[5] === "A" ? "B" : "A") + enc.value.slice(6);
    expect(vidyut.decodeLisp(changed).value).toBeNull();
    expect(vidyut.decodeLisp(changed).error).toMatch(/changed|base64/);
    expect(vidyut.decodeLisp("").value).toBeNull();
    expect(vidyut.encodeLisp("(a").value).toBeNull();
  });

  it("gives the samjnas of each term and the changes to them", () => {
    const r = vidyut.evaluateLisp("(sup (:prAtipadika rAma) puM praTamA eka)");
    const history = r.blocks[0].sections[0].derivations[0].history;
    const terms = history.flatMap(step => step.result);
    expect(terms.some(t => t.samjnas?.includes("prAtipadika"))).toBe(true);
    expect(terms.some(t => t.addedSamjnas?.includes("sup"))).toBe(true);
    // Internal flags are not listed.
    expect(terms.flatMap(t => t.samjnas || []).some(n => n.startsWith("Flag"))).toBe(false);
  });

  it("derives the uRAdis of the Dhatu tab, and each again from its arguments", () => {
    const vidyut = new Vidyut;
    const dhatu = { aupadeshika: "qukf\\Y", gana: Gana.Tanadi, antargana: null, sanadi: [], prefixes: [] };
    const texts = (unadi) => vidyut.deriveKrdantas({ dhatu, unadi }).map((p) => p.text);
    expect(texts(Unadi.uR)).toContain("kAru");
    expect(texts(Unadi.asun)).toContain("karas");
    expect(texts(Unadi.manin)).toContain("karman");
    expect(texts(Unadi.in_)).toContain("kari");
    expect(texts(Unadi.zwran)).toContain("kartra");
    // A pada of the page keeps its arguments, and they derive its prakriya again.
    const args = { dhatu, unadi: Unadi.manin };
    const prakriya = vidyut.deriveKrdantas(args).find((p) => p.text === "karman");
    expect(prakriya.history.some((step) => step.rule.source === "unadi")).toBe(true);
  })

  it("counts a rule that decides the pada as a change, so that the Advanced tab shows it", () => {
    const vidyut = new Vidyut;
    const stepsOf = (expr, code) => {
      const res = vidyut.evaluateLisp(expr);
      expect(res.error).toBeUndefined();
      const found = [];
      for (const block of res.blocks) {
        for (const section of block.sections) {
          for (const d of section.derivations ?? []) {
            for (const step of d.history ?? []) {
              if (step.rule.code === code) {
                found.push([d.text, step.anyChanged, step.isChoice]);
              }
            }
          }
        }
      }
      return found;
    };
    // The sense is given, so 1.3.68 applies without a choice, and it changes no term.
    const given = stepsOf("(tiN (:DAtu (zmi\\N BvAdi) (sanAdi Ric) (arTa hetuBaye)) (la~w kartari praTama eka))", "1.3.68");
    expect(given.map((x) => x[0]).sort()).toEqual(["smApayate", "smAyayate"]);
    expect(given.every(([, anyChanged, isChoice]) => anyChanged && !isChoice)).toBe(true);
    // 1.3.78 decides the pada of smAyayati.
    const residual = stepsOf("(tiN (:DAtu (zmi\\N BvAdi) (sanAdi Ric)) (la~w kartari praTama eka))", "1.3.78");
    expect(residual).toEqual([["smAyayati", true, false]]);
  });

  it("tries every uRAdi for a dhatu, and tells the linga of the words that have one", () => {
    const vidyut = new Vidyut;
    const dhatu = { aupadeshika: "tF", gana: Gana.Bhvadi, antargana: null, sanadi: [], prefixes: [] };
    const ids = Object.values(Unadi).filter(Number.isInteger);
    expect(ids.length).toBeGreaterThan(300);
    const start = performance.now();
    const words = {};
    for (const unadi of ids) {
      for (const p of vidyut.deriveKrdantas({ dhatu, unadi })) {
        words[p.text] = p.lingas;
      }
    }
    expect(performance.now() - start).toBeLessThan(10000);
    expect(Object.keys(words).length).toBeGreaterThan(5);
    // linganushasanam sets the linga of these, and no other rule has set one for `taras`.
    expect(words.tarI).toEqual(["strI"]);
    expect(words.tartra).toEqual(["puM"]);
    expect(words.taras).toBeUndefined();
  });
});
