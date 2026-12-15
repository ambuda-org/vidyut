// Runs inside a temporary project that has the package installed.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";

import * as api from "@ambuda/vidyut-prakriya";

const {
    Gana, Krt, Lakara, Linga, Prayoga, Purusha, Sanadi, Taddhita, Unadi, Vacana, Vibhakti, Vidyut,
} = api;
const require = createRequire(import.meta.url);
const vidyut = new Vidyut();
const texts = (prakriyas) => [...new Set(prakriyas.map((p) => p.text))];
const bhu = { aupadeshika: "BU", gana: Gana.Bhvadi };
const lat = { dhatu: bhu, lakara: Lakara.Lat, prayoga: Prayoga.Kartari, purusha: Purusha.Prathama, vacana: Vacana.Eka };

await api.initWasm();
assert.equal(typeof require("@ambuda/vidyut-prakriya").Vidyut, "function");

// Every derivation method.
assert.deepEqual(texts(vidyut.deriveTinantas(lat)), ["Bavati"]);
assert.deepEqual(texts(vidyut.deriveSubantas({
    pratipadika: { basic: "rAma" }, linga: Linga.Pum, vibhakti: Vibhakti.Trtiya, vacana: Vacana.Eka,
})), ["rAmeRa"]);
for (const pratipadika of [
    { nyap: "ramA" },
    { krdanta: { dhatu: bhu, krt: Krt.lyuw } },
    { taddhitanta: { stem: "upagu", taddhita: Taddhita.aR } },
]) {
    const forms = vidyut.deriveSubantas({ pratipadika, linga: Linga.Pum, vibhakti: Vibhakti.Prathama, vacana: Vacana.Eka });
    assert.ok(forms.length > 0, JSON.stringify(pratipadika));
}
assert.ok(texts(vidyut.deriveKrdantas({ dhatu: bhu, krt: Krt.tavya })).includes("Bavitavya"));
assert.ok(texts(vidyut.deriveKrdantas({ dhatu: { aupadeshika: "qukf\\Y", gana: Gana.Tanadi }, unadi: Unadi.uR })).includes("kAru"));
assert.ok(texts(vidyut.deriveTaddhitantas({ pratipadika: { basic: "upagu" }, taddhita: Taddhita.aR })).includes("Opagava"));
// All taddhitas of one stem and all krts of one root, as in the Python recipes.
const members = (enumeration) => Object.values(enumeration).filter((v) => typeof v === "number");
const everyTaddhita = members(Taddhita).map((taddhita) =>
    texts(vidyut.deriveTaddhitantas({ pratipadika: { basic: "guru" }, taddhita })));
assert.equal(everyTaddhita.length, 181);
assert.equal(everyTaddhita.filter((forms) => forms.length === 0).length, 137);
assert.ok(everyTaddhita.flat().includes("gOrava"));
const everyKrt = members(Krt).map((krt) => texts(vidyut.deriveKrdantas({ dhatu: bhu, krt })));
assert.equal(everyKrt.length, 123);
assert.equal(everyKrt.filter((forms) => forms.length === 0).length, 93);
assert.ok(everyKrt.flat().includes("Bava"));

// An Unadi suffix: the gana of tija~ decides the stem.
const tij = { aupadeshika: "tija~", gana: Gana.Curadi };
const tejas = vidyut.deriveKrdantas({ dhatu: tij, unadi: Unadi.asun });
assert.deepEqual(texts(tejas), ["tejas"]);
assert.ok(tejas[0].history.some((step) => step.rule.code === "4.188"));
assert.deepEqual(texts(vidyut.deriveKrdantas({
    dhatu: { aupadeshika: "tija~\\", gana: Gana.Bhvadi }, unadi: Unadi.asun,
})), ["titikzas"]);
for (const [vibhakti, expected] of [
    [Vibhakti.Prathama, "tejaH"], [Vibhakti.Trtiya, "tejasA"], [Vibhakti.Saptami, "tejasi"],
]) {
    assert.deepEqual(texts(vidyut.deriveSubantas({
        pratipadika: { krdanta: { dhatu: tij, unadi: Unadi.asun } },
        linga: Linga.Napumsaka, vibhakti, vacana: Vacana.Eka,
    })), [expected]);
}
assert.ok(texts(vidyut.deriveStryantas({ basic: "aja" })).includes("ajA"));
assert.ok(texts(vidyut.deriveDhatus({ ...bhu, sanadi: [Sanadi.san] })).includes("buBUza"));
assert.deepEqual(texts(vidyut.deriveTinantas({
    ...lat,
    dhatu: { pratipadika: { basic: "putra" }, namaSanadi: Sanadi.kyac },
})), ["putrIyati"]);
assert.deepEqual(vidyut.krdantaLingas({ dhatu: bhu, krt: Krt.ktvA }), []);
const lisp = vidyut.krdantaSubantaLisp({ dhatu: bhu, krt: Krt.lyuw }, "napuMsaka");
assert.match(lisp, /^\(sup /);

// Expressions.
assert.equal(api.loadBundledData(vidyut), true);
assert.equal(vidyut.loadDhatupatha("header\nnot a row"), false);
assert.equal(vidyut.evaluateLisp(lisp).error ?? null, null);
assert.ok(vidyut.evaluateLisp("(nonsense").error);
assert.ok(vidyut.lispCompletions().krts.includes("ktvA"));
const encoded = vidyut.encodeLisp("(sup (:prAtipadika rAma) puM)");
assert.equal(vidyut.decodeLisp(encoded.value).error, null);
assert.ok(vidyut.decodeLisp("junk").error);

// Data.
assert.equal(api.ruleText({ source: "ashtadhyayi", code: "1.1.1" }), "vfdDirAdEc");
assert.equal(api.ruleText({ source: "ashtadhyayi", code: "9.9.9" }), null);
assert.ok(api.ruleText({ source: "dhatupatha", code: "02.0076" }));
assert.ok(readFileSync(require.resolve("@ambuda/vidyut-prakriya/data/sutrapatha.tsv"), "utf8").startsWith("code"));
assert.match(vidyut.logPrakriya(vidyut.deriveTinantas(lat)), /3\.1\.68/);

// Invalid arguments throw a TypeError, and the object stays usable.
for (const call of [
    () => vidyut.deriveTinantas(),
    () => vidyut.deriveTinantas({ ...lat, lakara: 99 }),
    () => vidyut.deriveTinantas({ ...lat, dhatu: { aupadeshika: "BU" } }),
    () => vidyut.deriveSubantas({ pratipadika: { basic: "राम" }, linga: Linga.Pum, vibhakti: 0, vacana: 0 }),
    () => vidyut.deriveKrdantas({ dhatu: bhu }),
    () => vidyut.deriveStryantas({ nyap: "ramA" }),
    () => vidyut.deriveStryantas({ basic: "a1" }),
    () => vidyut.deriveStryantas({ basic: "k~" }),
    () => vidyut.deriveTaddhitantas({ pratipadika: {}, taddhita: Taddhita.aR }),
    () => vidyut.deriveDhatus({}),
    () => vidyut.evaluateLisp(null),
    () => vidyut.deriveKrdantas({ dhatu: bhu, krt: Krt.tavya, artha: "kartA" }),
    () => vidyut.deriveKrdantas({ dhatu: bhu, krt: Krt.tavya, upapada: { linga: Linga.Pum } }),
    () => vidyut.deriveKrdantas({ dhatu: bhu, krt: Krt.tavya, upapada: { stem: "kumBa", lnga: 0 } }),
    () => vidyut.deriveTinantas({ ...lat, skipAtagama: true }),
    () => vidyut.deriveDhatus({ ...bhu, gati: "cvi" }),
    () => vidyut.deriveDhatus({ ...bhu, namaSanadi: Sanadi.kyac }),
    () => vidyut.deriveDhatus({ ...bhu, prefixes: "pra" }),
    () => vidyut.deriveDhatus({ pratipadika: { nyap: "a1" } }),
    () => vidyut.deriveDhatus({ pratipadika: { krdanta: { dhatu: bhu, krt: Krt.lyuw } } }),
    () => vidyut.deriveSubantas({ pratipadika: { basic: "rAma" }, linga: 0, vibhakti: 0, vacana: 0, artha: 1 }),
    () => vidyut.deriveTaddhitantas({ pratipadika: { basic: "upagu" }, taddhita: Taddhita.aR, artha: 1 }),
    () => vidyut.deriveSubantas({ pratipadika: { taddhitanta: { stem: "upagu", taddhita: Taddhita.aR, artha: 1 } }, linga: 0, vibhakti: 0, vacana: 0 }),
]) {
    assert.throws(call, TypeError, String(call));
}
assert.deepEqual(texts(vidyut.deriveTinantas(lat)), ["Bavati"]);

// null and undefined fields are not unknown fields.
assert.deepEqual(texts(vidyut.deriveTinantas({ ...lat, artha: undefined, pada: null })), ["Bavati"]);

// The expressions of API.md give the results that it states.
const guide = readFileSync(
    new URL("./node_modules/@ambuda/vidyut-prakriya/API.md", import.meta.url), "utf8");
const compound = "(:sup (:prAtipadika rAjan) puM zazWI eka) (:sup (:prAtipadika puruza) puM praTamA eka)";
const examples = [...guide.split("## Compounds, sentences and chaining")[1].split("###")[0]
    .matchAll(/^\| [^|`]+ \| `(\(.*\))` \| `([^`]+)` \|$/gm)];
assert.equal(examples.length, 7);
for (const [, expression, expected] of examples) {
    const { blocks } = vidyut.evaluateLisp(expression.replace("...", compound).replace("\\\\", "\\"));
    const found = blocks.flatMap((b) => b.sections).flatMap((s) =>
        s.kind === "table" ? s.table.cells.flat(2) : s.derivations.map((d) => d.text));
    assert.deepEqual([...new Set(found)], [expected], expression);
}

// Devanagari.
const { toDevanagari, toSlp1 } = api;
assert.equal(toDevanagari("Bavati"), "भवति");
assert.equal(toSlp1("भवति"), "Bavati");
assert.equal(toDevanagari("qukf\\Y"), "डुकृ\u0952ञ्");
assert.equal(toSlp1("(sup (:prAtipadika राम) puM तृतीया ३)"), "(sup (:prAtipadika rAma) puM tftIyA 3)");
assert.throws(() => toSlp1(null), TypeError);
assert.throws(() => toDevanagari(1), TypeError);
let trips = 0;
for (const name of ["dhatupatha", "sutrapatha", "varttikas", "unadipatha"]) {
    for (const row of readFileSync(api.dataPath(name), "utf8").split("\n").slice(1).filter(Boolean)) {
        const text = row.split("\t")[1];
        if (!text || text === "-") continue;
        assert.equal(toSlp1(toDevanagari(text)), text, `${name}: ${text}`);
        trips += 1;
    }
}
console.log(`SLP1 to Devanagari and back: ${trips}`);
if (process.env.VIDYUT_CLI) {
    const expression = "(tiN (:DAtu (BU BvAdi)) (la~w kartari praTama eka))";
    const rust = execFileSync(process.env.VIDYUT_CLI, [expression], {
        encoding: "utf8", env: { ...process.env, VIDYUT_OUTPUT: "devanagari" },
    });
    assert.equal(rust.split("\n")[0], toDevanagari("Bavati"));
}

// The type declarations name every method.
const declarations = readFileSync(
    new URL("./node_modules/@ambuda/vidyut-prakriya/lib/index.d.ts", import.meta.url), "utf8");
const methods = new Set([Vidyut.prototype, Object.getPrototypeOf(Vidyut.prototype)]
    .flatMap((p) => Object.getOwnPropertyNames(p)).filter((name) => name !== "constructor"));
for (const name of methods) assert.match(declarations, new RegExp(`\\b${name}\\(`), name);
for (const name of Object.keys(api)) assert.match(declarations, new RegExp(`\\b${name}\\b`), name);

// Forms agree with the Rust command line, if it was built.
const cli = process.env.VIDYUT_CLI;
if (cli) {
    let compared = 0;
    for (const dhatu of ["(BU BvAdi)", "(qukf\\Y tanAdi)", "(qudA\\Y juhotyAdi)", "(i\\R adAdi) (sanAdi san)"]) {
        for (const lakara of ["la~w", "li~w", "lu~N"]) {
            const expression = `(tiN (:DAtu ${dhatu}) (${lakara} kartari praTama eka))`;
            const rust = execFileSync(cli, [expression], { encoding: "utf8" })
                .split("\n").filter((line) => /^[A-Za-z]+$/.test(line));
            const { blocks } = vidyut.evaluateLisp(expression);
            const node = blocks.flatMap((b) => b.sections).flatMap((s) => s.derivations).map((d) => d.text);
            assert.deepEqual([...new Set(node)].sort(), [...new Set(rust)].sort(), expression);
            compared += node.length;
        }
    }
    console.log(`forms compared with the Rust command line: ${compared}`);
}

// Every root of the bundled dhatupatha passes the argument checks.
const rows = readFileSync(api.dataPath("dhatupatha"), "utf8").split("\n").slice(1);
let roots = 0;
for (const [, aupadeshika] of rows.filter(Boolean).map((row) => row.split("\t"))) {
    if (aupadeshika === "-" || aupadeshika.includes("L")) continue;
    assert.doesNotThrow(
        () => api.createWasmKrdanta({ dhatu: { aupadeshika, gana: Gana.Bhvadi }, krt: Krt.tavya }),
        aupadeshika);
    roots += 1;
}
console.log(`roots accepted: ${roots}; declared methods: ${methods.size}`);
