// The Node.js API of vidyut-prakriya.
//
// It is the wrapper of the web demo (vidyut-prakriya.js) with four additions:
// - arguments are checked first, since the WebAssembly module panics on many invalid ones,
// - `deriveTaddhitantas` and `deriveStryantas`,
// - access to the bundled data files,
// - transliteration between SLP1 and Devanagari, by vidyut-lipi.
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";

import { Vidyut as WebVidyut, createWasmKrdanta as createKrdanta } from "./vidyut-prakriya.js";
import {
    Antargana, BaseKrt as Krt, DhatuPada, Gana, Lakara, Linga, Prayoga, Purusha, Sanadi, Taddhita,
    Unadi, Vacana, Vibhakti,
} from "./wasm/vidyut_prakriya.js";

export { initWasm, CircularBufferLogger } from "./vidyut-prakriya.js";
export {
    Antargana, Krt, DhatuPada, Gana, Lakara, Linga, Prayoga, Purusha, Sanadi, Taddhita, Unadi,
    Vacana, Vibhakti,
};

// Argument checks
// ---------------

const fail = (message) => {
    throw new TypeError(`vidyut-prakriya: ${message}`);
};
const isMissing = (x) => x === null || x === undefined;

function object(value, name) {
    if (typeof value !== "object" || value === null || Array.isArray(value)) {
        fail(`\`${name}\` must be an object`);
    }
    return value;
}

// Like `object`, but also rejects fields that would be silently ignored. A field whose value is
// null or undefined is allowed.
function fields(value, allowed, name) {
    object(value, name);
    for (const key of Object.keys(value)) {
        if (!isMissing(value[key]) && !allowed.includes(key)) {
            fail(`\`${name}\` has an unknown field \`${key}\`. Its fields are: ${allowed.join(", ")}`);
        }
    }
    return value;
}

function list(value, name) {
    if (isMissing(value)) return [];
    if (!Array.isArray(value)) fail(`\`${name}\` must be an array`);
    return value;
}

// The SLP1 that the engine accepts: an accent or nasal mark follows a vowel. Some methods panic on
// other text. See src/args/slp1_string.rs.
const SLP1 = /^(?:[aAiIuUfFxXeEoO]~?[\\^]*|[kKgGNcCjJYwWqQRtTdDnpPbBmyrlvSzshMH])+$/;

function slp1(value, name) {
    if (typeof value !== "string" || !SLP1.test(value)) {
        fail(`\`${name}\` must be a non-empty SLP1 string`);
    }
    return value;
}

// A value of one of the enums, such as `Gana.Bhvadi`. Returns its name, which the module expects.
function member(value, enumeration, enumName, name) {
    if (!Number.isInteger(value) || enumeration[value] === undefined) {
        fail(`\`${name}\` must be a member of \`${enumName}\``);
    }
    return enumeration[value];
}

function optionalMember(value, enumeration, enumName, name) {
    return isMissing(value) ? null : member(value, enumeration, enumName, name);
}

// Returns the one key of `value` among `allowed` that is set.
function oneKey(value, allowed, name) {
    object(value, name);
    const set = Object.keys(value).filter((k) => !isMissing(value[k]));
    if (set.length !== 1 || !allowed.includes(set[0])) {
        fail(`\`${name}\` must have exactly one of: ${allowed.join(", ")}`);
    }
    return set[0];
}

function checkDhatu(dhatu, name = "dhatu") {
    object(dhatu, name);
    if (!isMissing(dhatu.aupadeshika)) {
        fields(dhatu, ["aupadeshika", "gana", "antargana", "sanadi", "prefixes"], name);
        slp1(dhatu.aupadeshika, `${name}.aupadeshika`);
        member(dhatu.gana, Gana, "Gana", `${name}.gana`);
    } else if (!isMissing(dhatu.pratipadika)) {
        fields(dhatu, ["pratipadika", "namaSanadi", "sanadi", "prefixes"], name);
        checkNamaStem(dhatu.pratipadika, `${name}.pratipadika`);
    } else {
        fail(`\`${name}\` needs \`aupadeshika\` and \`gana\`, or \`pratipadika\``);
    }
    optionalMember(dhatu.antargana, Antargana, "Antargana", `${name}.antargana`);
    optionalMember(dhatu.namaSanadi, Sanadi, "Sanadi", `${name}.namaSanadi`);
    for (const x of list(dhatu.sanadi, `${name}.sanadi`)) member(x, Sanadi, "Sanadi", `${name}.sanadi`);
    for (const x of list(dhatu.prefixes, `${name}.prefixes`)) slp1(x, `${name}.prefixes`);
}

// The stem of a nama-dhatu goes to the module as it is, so a krdanta must already be in its form.
function checkNamaStem(value, name) {
    const key = oneKey(value, ["basic", "nyap", "krdanta"], name);
    if (key !== "krdanta") {
        slp1(value[key], `${name}.${key}`);
    } else if (typeof value.krdanta.krt !== "string" && typeof value.krdanta.unadi !== "string") {
        fail(`\`${name}.krdanta\` must be the result of \`createWasmKrdanta\``);
    }
}

function checkKrdanta(args, name = "arguments") {
    fields(args, ["dhatu", "krt", "unadi", "lakara", "prayoga", "upapada"], name);
    checkDhatu(args.dhatu);
    if (isMissing(args.krt) && isMissing(args.unadi)) fail("one of `krt` and `unadi` is required");
    optionalMember(args.krt, Krt, "Krt", "krt");
    optionalMember(args.unadi, Unadi, "Unadi", "unadi");
    optionalMember(args.lakara, Lakara, "Lakara", "lakara");
    optionalMember(args.prayoga, Prayoga, "Prayoga", "prayoga");
    if (!isMissing(args.upapada)) {
        fields(args.upapada, ["stem", "linga", "vibhakti", "vacana"], "upapada");
        slp1(args.upapada.stem, "upapada.stem");
        optionalMember(args.upapada.linga, Linga, "Linga", "upapada.linga");
        optionalMember(args.upapada.vibhakti, Vibhakti, "Vibhakti", "upapada.vibhakti");
        optionalMember(args.upapada.vacana, Vacana, "Vacana", "upapada.vacana");
    }
}

// Converts a pratipadika to the module's form. `allowed` is what the calling method supports.
function pratipadika(value, allowed) {
    switch (oneKey(value, allowed, "pratipadika")) {
        case "basic":
            return { basic: slp1(value.basic, "pratipadika.basic") };
        case "nyap":
            return { nyap: slp1(value.nyap, "pratipadika.nyap") };
        case "krdanta":
            checkKrdanta(value.krdanta, "pratipadika.krdanta");
            return { krdanta: createKrdanta(value.krdanta) };
        default: {
            const t = fields(value.taddhitanta, ["stem", "taddhita"], "pratipadika.taddhitanta");
            return {
                taddhitanta: {
                    stem: slp1(t.stem, "pratipadika.taddhitanta.stem"),
                    taddhita: member(t.taddhita, Taddhita, "Taddhita", "pratipadika.taddhitanta.taddhita"),
                },
            };
        }
    }
}

// API
// ---

export function createWasmKrdanta(args) {
    checkKrdanta(args);
    return createKrdanta(args);
}

export class Vidyut extends WebVidyut {
    deriveDhatus(dhatu) {
        checkDhatu(dhatu);
        return super.deriveDhatus(dhatu);
    }

    deriveTinantas(args) {
        fields(args, ["dhatu", "lakara", "prayoga", "purusha", "vacana", "pada", "skipAtAgama"], "arguments");
        checkDhatu(args.dhatu);
        member(args.lakara, Lakara, "Lakara", "lakara");
        member(args.prayoga, Prayoga, "Prayoga", "prayoga");
        member(args.purusha, Purusha, "Purusha", "purusha");
        member(args.vacana, Vacana, "Vacana", "vacana");
        optionalMember(args.pada, DhatuPada, "DhatuPada", "pada");
        return super.deriveTinantas(args);
    }

    deriveKrdantas(args) {
        checkKrdanta(args);
        return super.deriveKrdantas(args);
    }

    krdantaLingas(args) {
        checkKrdanta(args);
        return super.krdantaLingas(args);
    }

    krdantaSubantaLisp(args, linga) {
        checkKrdanta(args);
        slp1(linga, "linga");
        return super.krdantaSubantaLisp(args, linga);
    }

    deriveSubantas(args) {
        fields(args, ["pratipadika", "linga", "vibhakti", "vacana"], "arguments");
        return this.wasm.deriveSubantas({
            pratipadika: pratipadika(args.pratipadika, ["basic", "nyap", "krdanta", "taddhitanta"]),
            linga: member(args.linga, Linga, "Linga", "linga"),
            vibhakti: member(args.vibhakti, Vibhakti, "Vibhakti", "vibhakti"),
            vacana: member(args.vacana, Vacana, "Vacana", "vacana"),
        });
    }

    deriveTaddhitantas(args) {
        fields(args, ["pratipadika", "taddhita"], "arguments");
        return this.wasm.deriveTaddhitantas({
            pratipadika: pratipadika(args.pratipadika, ["basic", "nyap", "krdanta"]),
            taddhita: member(args.taddhita, Taddhita, "Taddhita", "taddhita"),
        });
    }

    deriveStryantas(stem) {
        return this.wasm.deriveStryantas(pratipadika(stem, ["basic", "krdanta"]));
    }

    loadDhatupatha(tsv) {
        if (typeof tsv !== "string") fail("`tsv` must be a string");
        return super.loadDhatupatha(tsv);
    }

    evaluateLisp(input) {
        if (typeof input !== "string") fail("`input` must be a string");
        return super.evaluateLisp(input);
    }

    encodeLisp(expression) {
        if (typeof expression !== "string") fail("`expression` must be a string");
        return super.encodeLisp(expression);
    }

    decodeLisp(encoded) {
        if (typeof encoded !== "string") fail("`encoded` must be a string");
        return super.decodeLisp(encoded);
    }
}

// Bundled data
// ------------

/** The path of a bundled data file, such as `dataPath("dhatupatha")`. */
export function dataPath(name) {
    return fileURLToPath(new URL(`../data/${name}.tsv`, import.meta.url));
}

/** Loads the bundled dhatupatha into `vidyut`, for `evaluateLisp`. Returns true on success. */
export function loadBundledData(vidyut) {
    return vidyut.loadDhatupatha(readFileSync(dataPath("dhatupatha"), "utf8"));
}

// The file that has the text of the rules of each source.
const RULE_FILES = {
    ashtadhyayi: "sutrapatha",
    varttika: "varttikas",
    kaumudi: "kaumudi",
    dhatupatha: "dhatupatha-ganasutras",
    linganushasanam: "linganushasanam",
    unadi: "unadipatha",
    phit: "phit-sutras",
    kashika: "kashika",
};
const ruleTables = new Map();

function ruleTable(file) {
    if (!ruleTables.has(file)) {
        const rows = readFileSync(dataPath(file), "utf8").split(/\r?\n/).slice(1);
        ruleTables.set(file, new Map(rows.filter(Boolean).map((row) => row.split("\t"))));
    }
    return ruleTables.get(file);
}

/** The text (SLP1) of the rule of a step, such as `step.rule`, or null if it is not bundled. */
export function ruleText({ source, code }) {
    // Some rules of other sources carry their text in the code, after a comma.
    if (source === "anyatra") return code.split(",")[1] ?? null;
    const file = RULE_FILES[source];
    if (!file) return null;
    // A unadi code can have a suffix after a colon.
    const key = source === "unadi" ? code.split(":")[0] : code;
    return ruleTable(file).get(key) ?? null;
}

// Transliteration
// ---------------

let lipiModule = null;

// Loaded on first use, since most programs do not need it.
function transliterate(text, from, to) {
    if (typeof text !== "string") fail("`text` must be a string");
    lipiModule ??= createRequire(import.meta.url)("../lipi/vidyut_lipi.js");
    const { Scheme } = lipiModule;
    return lipiModule.transliterate(text, Scheme[from], Scheme[to]);
}

/** Converts SLP1 text to Devanagari. */
export function toDevanagari(text) {
    return transliterate(text, "Slp1", "Devanagari");
}

/** Converts Devanagari text to SLP1. ASCII characters are kept as they are. */
export function toSlp1(text) {
    // The transliterator writes an accent before a nasal mark (`U^~`), but the engine reads the
    // nasal mark first (`U~^`).
    return transliterate(text, "Devanagari", "Slp1").replace(/([\\^])~/g, "~$1");
}
