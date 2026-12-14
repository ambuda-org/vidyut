// A widget that shows part of the output of a Lisp expression: a table, a row, one form, or the
// derivation of one word. It is for pages that embed the output. The Advanced tab of the demo does
// not use it, and the widget has none of its developer output (debug lines, the marker rows
// between phases, links into the source).
//
// Usage
// -----
//
// ```
// import { VidyutWidget } from "/static/vidyut-widget.js";
//
// VidyutWidget.render(document.getElementById("a"), { lispz: Z });
// VidyutWidget.render(document.getElementById("b"), { lispz: Z, view: "row", row: "saptamI" });
// VidyutWidget.render(document.getElementById("c"), { lispz: Z, view: "derivation", rules: "both" });
// ```
//
// Options (all but the expression are optional)
// ---------------------------------------------
//
// - `lispz`: a link made by the demo. Or `lisp`: the expression in SLP1. Give one; `lispz` wins.
// - `view`: `table` (default), `row`, `cell` or `derivation`. An expression that names one vibhakti
//   and vacana (or the like) has derivations but no table. `table` then shows the derivation of its
//   form, or a list of the forms if there are several. For a samasa, it shows the vigraha-vakya and
//   then the form or forms, each of which opens its derivation. `row` and `cell` need a table.
// - `row`: a row label (`saptamI`) or a number (`7`). Needed by `row` and `cell`.
// - `col`: a column label (`eka`) or a number (`1`). Needed by `cell`.
// - `word`: a form (SLP1) of the result. For `derivation`. Without it, the form at `row` and `col`
//   is used, and without those the first form of the table.
// - `rules`: how a step names its rule: `both` (default: the text of the sutra, vartika or other
//   rule, and its number), `text` or `number`. A rule that has no text is shown by its number.
// - `ruleLinks`: whether a rule links to ashtadhyayi.com. On by default.
// - `linkTarget`: the `target` of those links. `_blank` by default.
// - `script`: `deva` (default), `slp1`, `iast`, `itrans`, `telugu` or `kannada`.
// - `dhatu`: whether to show a dhatu with its artha before its first step. On by default.
// - `interactive`: whether a form of a table is a link that opens its derivation in the widget, with
//   a button that goes back to the table. On by default.
// - `mainRules`: whether to leave out the minor rules (those that only prepare or tidy a term, such
//   as 1.3.9), as the "Main Sutras" box of the demo does. On by default.
// - `samjnas`: whether a term of a step has a small button with the number of its samjnas and
//   it-markers, which opens their list, as in the Advanced tab. A name that the step added is red,
//   and one that it removed is red and struck through. An elided term is shown where the step
//   elided it or gave it a samjna. On by default.
// - `theme`: the stylesheet of the colors (vidyut-theme.css). On by default, which adds a `<link>` to
//   the file beside this one, unless the page already links a stylesheet with a `data-vidyut-theme`
//   attribute. A URL uses that file instead. `false` adds none, for a page that sets the colors
//   itself or is happy with the light defaults. See "Theming" below.
// - `scheme`: `auto` (default), `light` or `dark`. `auto` follows the closest `data-theme` (`light` or
//   `dark`) of the page around the widget, such as `<html data-theme="dark">`, and then the
//   browser's setting. The widget keeps up if either changes. See "Theming" below.
// - `backTarget`: an element in which to put the button back to the table, in place of the top of the
//   widget. A page uses it to line that button up with its own buttons. Not read from a URL.
// - `onSelect`: a function that is called with `{ word, row, col }` (the row and column are
//   1-based) when a form is chosen with the mouse. It only tells; the widget still opens the form.

import { abhyastaSpans, boxSeparator, stepRows, termGroups, termsToShow } from "./lisp-steps.js";

// Theming
// -------
//
// Every color is a custom property `--vt-*`, read as `var(--vt-x, fallback)`. The file
// vidyut-theme.css defines them (and the dark values), so edit that file to re-theme the widget and
// the demo page together, or override one value in the page that embeds the widget:
//
//     html .vw[data-theme] { --vt-head-bg: #fef3c7; --vt-form-link-hover: #b45309; }
//
// Each `.vw` element has a `data-theme` of `light` or `dark`, which the `scheme` option decides.

const VIEWS = ["table", "row", "cell", "derivation"];
const RULES = ["number", "text", "both"];
const SCHEMES = ["auto", "light", "dark"];
const SCRIPTS = { deva: "devanagari", slp1: "slp1", iast: "iast", itrans: "itrans", telugu: "telugu", kannada: "kannada" };

// ===================================================
// Options
// ===================================================

/**
 * Returns what the `theme` option means: `false` for no stylesheet, a URL (a string) for that
 * stylesheet, and `true` for the default one.
 */
export function parseTheme(value) {
    if (value === undefined || value === null || value === "" || value === true || value === "true") {
        return true;
    }
    if (value === false || value === "false" || value === "0") {
        return false;
    }
    return String(value);
}

/**
 * Returns the options with defaults filled in, or `{ error }` that says what is wrong.
 * `raw` is an object or a `URLSearchParams`.
 */
export function parseOptions(raw) {
    const get = (k) => {
        const v = raw instanceof URLSearchParams ? raw.get(k) : raw?.[k];
        return v === undefined || v === null || v === "" ? null : v;
    };
    const flag = (k, dflt) => {
        const v = get(k);
        if (v === null) return dflt;
        return !(v === false || v === "false" || v === "0");
    };
    const oneOf = (k, allowed, dflt) => {
        const v = get(k);
        return v === null ? dflt : allowed.includes(v) ? v : { error: `Unknown ${k} '${v}'; use ${allowed.join(", ")}.` };
    };

    const lispz = get("lispz");
    const lisp = get("lisp");
    if (lispz === null && lisp === null) {
        return { error: "Give an expression with `lispz` or `lisp`." };
    }
    const view = oneOf("view", VIEWS, "table");
    const rules = oneOf("rules", RULES, "both");
    const script = oneOf("script", Object.keys(SCRIPTS), "deva");
    const scheme = oneOf("scheme", SCHEMES, "auto");
    for (const v of [view, rules, script, scheme]) {
        if (v.error) return v;
    }
    const opts = {
        lispz,
        lisp,
        view,
        row: get("row"),
        col: get("col"),
        word: get("word"),
        rules,
        ruleLinks: flag("ruleLinks", true),
        linkTarget: get("linkTarget") ?? "_blank",
        script,
        scheme,
        dhatu: flag("dhatu", true),
        interactive: flag("interactive", true),
        mainRules: flag("mainRules", true),
        samjnas: flag("samjnas", true),
        theme: parseTheme(get("theme")),
        // Set by the widget when a form was chosen in a table: where it is, and whether to offer
        // a way back.
        pos: raw instanceof URLSearchParams ? null : (raw?._pos ?? null),
        back: raw instanceof URLSearchParams ? false : !!raw?._back,
    };
    if ((view === "row" || view === "cell") && opts.row === null) {
        return { error: `\`view=${view}\` needs \`row\`.` };
    }
    if (view === "cell" && opts.col === null) {
        return { error: "`view=cell` needs `col`." };
    }
    return opts;
}

// ===================================================
// Tables
// ===================================================

/** Returns the first table of an evaluated expression, or null. */
export function firstTable(result) {
    for (const block of result?.blocks || []) {
        for (const section of block.sections || []) {
            if (section.kind === "table" && section.table) return section.table;
        }
    }
    return null;
}

// The derivations of a result that has no table, such as `(sup X puM caturTI eka)`. Null if it has
// none.
function listedDerivations(result) {
    for (const block of result?.blocks || []) {
        for (const section of block.sections || []) {
            if (section.kind === "derivations" && section.derivations?.length > 0) return section.derivations;
        }
    }
    return null;
}

// An index in `labels` for a label (compared without case) or a 1-based number. Else -1.
function indexOfLabel(labels, key) {
    const k = String(key).trim();
    if (/^\d+$/.test(k)) {
        const n = Number(k);
        return n >= 1 && n <= labels.length ? n - 1 : -1;
    }
    // A label may start with its number, as in `1 praTamA`.
    const plain = (l) => l.replace(/^\d+\s+/, "").toLowerCase();
    return labels.findIndex((l) => l.toLowerCase() === k.toLowerCase() || plain(l) === k.toLowerCase());
}

// A label without its number: `1 praTamA` is `praTamA`.
const plainLabel = (l) => l.replace(/^\d+\s+/, "");

/** Returns the index of the row `key` of `table`, or -1. */
export function rowIndex(table, key) {
    return indexOfLabel(table.rowLabels, key);
}

/** Returns the index of the column `key` of `table`, or -1. */
export function colIndex(table, key) {
    return indexOfLabel(table.colLabels, key);
}

/**
 * Returns the derivation that `opts` asks for, as `{ derivation, i, j, k }`, or `{ error }`.
 * `opts.word` wins over `row` and `col`. With none of them, it is the first form of the table.
 */
export function pickDerivation(table, opts) {
    const at = (i, j, k) => ({ derivation: table.derivations?.[i]?.[j]?.[k], i, j, k });
    const found = (r) => (r.derivation ? r : { error: "That form has no derivation." });

    if (opts.pos) {
        return found(at(opts.pos.i, opts.pos.j, opts.pos.k));
    }
    if (opts.word) {
        for (let i = 0; i < table.cells.length; i++) {
            for (let j = 0; j < table.cells[i].length; j++) {
                const k = table.cells[i][j].indexOf(opts.word);
                if (k >= 0) return found(at(i, j, k));
            }
        }
        return { error: `The expression does not derive '${opts.word}'.` };
    }
    if (opts.row !== null) {
        const i = rowIndex(table, opts.row);
        if (i < 0) return { error: unknownRow(table, opts.row) };
        let js = table.colLabels.map((_, j) => j);
        if (opts.col !== null) {
            const j = colIndex(table, opts.col);
            if (j < 0) return { error: unknownCol(table, opts.col) };
            js = [j];
        }
        for (const j of js) {
            if (table.cells[i][j]?.length > 0) return found(at(i, j, 0));
        }
        return { error: "That cell is empty." };
    }
    for (let i = 0; i < table.cells.length; i++) {
        for (let j = 0; j < table.cells[i].length; j++) {
            if (table.cells[i][j].length > 0) return found(at(i, j, 0));
        }
    }
    return { error: "The expression has no forms." };
}

export function unknownRow(table, key) {
    return `Unknown row '${key}'; use ${plainLabel(table.rowLabels[0])} or 1–${table.rowLabels.length}.`;
}

export function unknownCol(table, key) {
    return `Unknown column '${key}'; use ${table.colLabels.join(", ")} or 1–${table.colLabels.length}.`;
}

// ===================================================
// Derivations
// ===================================================

/**
 * Returns the derivation `d` and the derivations of its bases, in the order that they enter the
 * word, each as `{ text, history, dhatus, base }`.
 */
export function chainOf(d) {
    const part = (x, base) => ({ text: x.text, history: x.history, dhatus: x.dhatus || [], base });
    const bases = (x) => (x.bases || []).flatMap((b) => [...bases(b), part(b, true)]);
    return [...bases(d), part(d, false)];
}

/**
 * Returns whether the widget leaves out a step. A step without a sutra is developer output: a debug
 * line or a marker between phases.
 */
export function isDeveloperStep(step) {
    return step.rule.code.trim() === "";
}

// Rules that only prepare or tidy a term. The demo's "Main Sutras" box hides them.
const MINOR_RULES = new Set([
    "1.1.37", "1.1.51", "1.3.1", "1.3.2", "1.3.3", "1.3.4", "1.3.5", "1.3.6", "1.3.7", "1.3.8", "1.3.9",
    "1.2.45", "3.4.114", "1.1.43", "1.4.58", "1.4.59", "1.4.60", "1.4.80", "6.1.4", "6.1.5", "8.4.68",
    "3.4.113", "2.3.48", "1.4.17", "2.3.49", "1.4.7",
]);
// Rules that name something (a samjna), and a rule that can be undone. The demo marks them.
const SAMJNA_RULES = new Set(["1.2.46", "1.4.14", "3.1.32"]);
const REVERSIBLE_RULES = new Set(["7.2.67"]);

/** Returns whether a rule is one of the minor rules. */
export function isMinorRule(rule) {
    return MINOR_RULES.has(rule.code);
}

/** Returns the class that marks a step's row: `vw-samjna`, `vw-reversible`, `vw-minor` or "". */
export function stepClass(rule) {
    if (MINOR_RULES.has(rule.code)) return "vw-minor";
    if (SAMJNA_RULES.has(rule.code)) return "vw-samjna";
    if (REVERSIBLE_RULES.has(rule.code)) return "vw-reversible";
    return "";
}

/**
 * Returns the rows of a part: see `stepRows`. `labelOf` renders the text of a finished base. A
 * step without a sutra is left out, and so is a minor rule if `mainRules` is true.
 */
export function widgetStepRows(part, labelOf, mainRules = false) {
    const hidden = (step) => isDeveloperStep(step) || (mainRules && isMinorRule(step.rule));
    return stepRows(part.history, part.dhatus, hidden, labelOf);
}

// ===================================================
// Rule names and links
// ===================================================

// Where each source of a rule lives on ashtadhyayi.com.
const SITE = "https://ashtadhyayi.com/";

/** Returns the page of a rule, or the home page of the site for a rule of an unknown source. */
export function ruleUrl(rule) {
    switch (rule.source) {
        case "ashtadhyayi":
        case "varttika":
            return `${SITE}sutraani/${rule.code}`;
        case "kaumudi":
            return `${SITE}sutraani/sk${rule.code}`;
        case "unadi":
            return `${SITE}unaadi/?scroll=unaadi-${codeToNumber(rule.code)}`;
        case "dhatupatha":
            return `${SITE}dhatu/${rule.code}`;
        case "linganushasanam":
            return `${SITE}linganushasanam?scroll=linganushasanam-${rule.code}`;
        case "anyatra":
            return rule.code.split(",")[2] || SITE;
    }
    return SITE;
}

// "1.235:2" -> 1235. A variant suffix is ignored.
function codeToNumber(code) {
    const [major, minor] = code.split(":")[0].split(".").map(Number);
    return major * 1000 + minor;
}

/** Returns the rule's name in SLP1: its number, with a word for the book if it is not the Ashtadhyayi. */
export function ruleNumber(rule) {
    const prefix = {
        varttika: "vArttika ",
        kaumudi: "kOmudI ",
        unadi: "uRAdi ",
        linganushasanam: "liNgA ",
        dhatupatha: "DAtupAWa ",
        phit: "Piw ",
    }[rule.source];
    if (rule.source === "anyatra") return rule.code.split(",")[0].replaceAll("।", ".");
    return ((prefix || "") + rule.code).replaceAll("।", ".");
}

/**
 * Returns the text of a rule in SLP1 from `texts`, a map of `sutras`, `varttikas`, `kaumudi`,
 * `dhatuGanaSutras`, `linganushasanam` and `unadipatha` to `{ code: text }`. Returns "" if the rule
 * has no text.
 */
export function ruleText(rule, texts) {
    const from = (map, code) => (texts?.[map] && texts[map][code]) || "";
    switch (rule.source) {
        case "ashtadhyayi":
            return from("sutras", rule.code);
        case "kaumudi":
            return from("kaumudi", rule.code);
        case "varttika":
            return from("varttikas", rule.code);
        case "dhatupatha":
            return from("dhatuGanaSutras", rule.code);
        case "linganushasanam":
            return from("linganushasanam", rule.code);
        case "unadi":
            return from("unadipatha", rule.code.split(":")[0]);
        case "anyatra":
            return rule.code.split(",")[1] || "";
    }
    return "";
}

/**
 * Returns what the two rule columns of a step show, in SLP1: `{ text, number }`, each a
 * `{ text, link }` or null. `link` is true if `text` links to the rule. `mode` is `number`, `text`
 * or `both`; a rule without text is shown by its number in every mode.
 */
export function ruleCells(rule, mode, texts) {
    const number = ruleNumber(rule);
    const text = ruleText(rule, texts);
    if (mode === "number" || text === "") return { text: null, number: { text: number, link: true } };
    if (mode === "text") return { text: { text, link: true }, number: null };
    return { text: { text, link: false }, number: { text: number, link: true } };
}

// ===================================================
// Script
// ===================================================

const removeSvaras = (s) => s.replaceAll(/[\^\\]/g, "");

/** Returns `slp1` (without its accent marks) in `script` (a key of `SCRIPTS`). */
export function transliterate(slp1, script, sanscript) {
    const text = removeSvaras(slp1);
    if (script === "slp1" || !sanscript) return text;
    return sanscript.t(text, "slp1", SCRIPTS[script]);
}

// ===================================================
// The engine: wasm, the sutra texts and Sanscript. One per page.
// ===================================================

const SANSCRIPT_URL = "https://cdn.jsdelivr.net/npm/@indic-transliteration/sanscript@1.2.7/sanscript.min.js";

function loadScript(url) {
    return new Promise((resolve, reject) => {
        const el = document.createElement("script");
        el.src = url;
        el.onload = resolve;
        el.onerror = () => reject(new Error(`Could not load ${url}`));
        document.head.appendChild(el);
    });
}

const here = (path) => new URL(path, import.meta.url).href;

async function fetchTsv(path) {
    const resp = await fetch(here(path));
    if (!resp.ok) return {};
    const map = {};
    (await resp.text()).split(/\r?\n/).forEach((line) => {
        const [id, text] = line.split(/\t/);
        map[id] = text;
    });
    return map;
}

let enginePromise = null;

/** Loads the engine once, and returns it as `{ vidyut, texts, sanscript }`. */
export function loadEngine() {
    if (!enginePromise) {
        enginePromise = (async () => {
            const wasm = await import("./vidyut-prakriya.js");
            await wasm.initWasm();
            const vidyut = new wasm.Vidyut();
            const resp = await fetch(here("./data/dhatupatha.tsv"));
            vidyut.loadDhatupatha(await resp.text());
            // Only the texts of the rules are needed, and only for `rules=text` and `both`, but
            // they are small.
            const [sutras, varttikas, kaumudi, dhatuGanaSutras, linganushasanam, unadipatha] = await Promise.all(
                ["sutrapatha", "varttikas", "kaumudi", "dhatupatha-ganasutras", "linganushasanam", "unadipatha"].map((n) =>
                    fetchTsv(`./data/${n}.tsv`),
                ),
            );
            let sanscript = globalThis.Sanscript;
            if (!sanscript) {
                try {
                    await loadScript(SANSCRIPT_URL);
                    sanscript = globalThis.Sanscript;
                } catch (e) {
                    console.warn("Showing SLP1: could not load Sanscript.", e);
                }
            }
            return {
                vidyut,
                sanscript,
                texts: { sutras, varttikas, kaumudi, dhatuGanaSutras, linganushasanam, unadipatha },
            };
        })();
        enginePromise.catch(() => {
            enginePromise = null;
        });
    }
    return enginePromise;
}

/** Evaluates the expression of `opts`: returns the result of `evaluateLisp` or `{ error }`. */
export function evaluate(engine, opts) {
    let input = opts.lisp;
    if (opts.lispz !== null) {
        const decoded = engine.vidyut.decodeLisp(opts.lispz);
        if (decoded.value === null) {
            return { error: `Cannot open this link: ${decoded.error}.` };
        }
        input = decoded.value;
    }
    try {
        const result = engine.vidyut.evaluateLisp(input);
        return result.error ? { error: result.error } : result;
    } catch (e) {
        return { error: `Internal error while deriving this expression: ${e}` };
    }
}

// ===================================================
// Rendering
// ===================================================

const STYLE_ID = "vidyut-widget-style";
// The colors are `var(--vt-*)` with the light value as the fallback, so the widget works without
// vidyut-theme.css. That file holds the same values (a test keeps them equal), and the dark ones.
const STYLE = `
.vw { font-family: inherit; color: inherit; }
.vw table { border-collapse: collapse; width: 100%; margin: .5em 0; }
.vw th, .vw td { border: 1px solid var(--vt-border, #cbd5e1); padding: .35em .7em; text-align: left; vertical-align: top; }
.vw th { background: var(--vt-head-bg, #f1f5f9); }
.vw .vw-rowlabel { background: var(--vt-rowlabel-bg, #f8fafc); color: var(--vt-rowlabel-fg, #334155); }
.vw .vw-changed { color: var(--vt-changed, #b91c1c); }
.vw .vw-plus { color: var(--vt-plus, #4b5563); font-size: .75rem; margin: 0 var(--vt-plus-gap, .3em); }
.vw .vw-box { display: inline-block; border: 1px solid var(--vt-box, #94a3b8); border-radius: .3rem; padding: 0 .35em; }
.vw .vw-gap { display: inline-block; width: .35em; }
.vw .vw-dot { color: var(--vt-faint, #9ca3af); margin: 0 .2em; }
.vw .vw-bracket { color: var(--vt-plus, #4b5563); }
.vw .vw-bracket-open { margin-right: .15em; }
.vw .vw-bracket-close { margin-left: .15em; }
.vw .vw-artha { color: var(--vt-artha, #f97316); }
/* The 8 by 3 table of forms: a soft card, as on the Dhatu tab of the demo. */
.vw table.vw-paradigm { width: 100%; table-layout: fixed; margin: 1rem 0; border: 1px solid var(--vt-line, #e2e8f0); border-collapse: separate; border-spacing: 0; border-radius: var(--vt-radius, .5rem); overflow: hidden; box-shadow: var(--vt-shadow, 0 1px 2px rgba(15, 23, 42, .06)); background: var(--vt-paradigm-bg, #ffffff); text-align: left; font-size: 1.25rem; line-height: 1.75rem; }
.vw table.vw-paradigm th, .vw table.vw-paradigm td { border: 0; padding: .5rem; }
.vw table.vw-paradigm thead tr, .vw table.vw-paradigm th { background: var(--vt-card-head-bg, #e6d9b8); color: var(--vt-card-head-fg, #3b2f14); }
.vw table.vw-paradigm td.vw-rowlabel { background: var(--vt-head-bg, #f1f5f9); font-weight: 600; color: inherit; }
.vw table.vw-paradigm tbody tr:nth-child(even) td:not(.vw-rowlabel) { background: var(--vt-zebra-plain, #f8fafc); }
.vw table.vw-paradigm a.vw-form { color: var(--vt-form-link, #1e293b); text-decoration: none; }
.vw table.vw-paradigm a.vw-form:hover { color: var(--vt-form-link-hover, #0369a1); text-decoration: underline; }
/* The prakriya, as a card too. */
.vw table.vw-prakriya { border: 1px solid var(--vt-line, #e2e8f0); border-collapse: separate; border-spacing: 0; border-radius: var(--vt-radius, .5rem); overflow: hidden; box-shadow: var(--vt-shadow, 0 1px 2px rgba(15, 23, 42, .06)); margin: .5rem 0 1.5rem; }
.vw table.vw-prakriya th, .vw table.vw-prakriya td { border: 0; }
.vw table.vw-prakriya caption { font-weight: 500; font-size: 1.25rem; line-height: 1.75rem; color: var(--vt-card-head-fg, #3b2f14); text-align: left; margin-bottom: .5rem; }
.vw table.vw-prakriya thead { font-weight: 600; border-bottom: 1px solid var(--vt-line, #e2e8f0); }
.vw table.vw-prakriya thead th { background: var(--vt-card-head-bg, #e6d9b8); color: var(--vt-card-head-fg, #3b2f14); padding: .5rem 1rem; }
.vw table.vw-prakriya tr.vw-step:hover { background: var(--vt-step-hover, #f6efd9); }
.vw table.vw-prakriya td.vw-result { padding: .5rem 1rem; font-size: 1rem; line-height: 1.5rem; border-right: 1px solid var(--vt-line, #e2e8f0); }
.vw table.vw-prakriya td.vw-rule { padding: .5rem 1rem; font-size: 1.125rem; line-height: 1.75rem; }
.vw table.vw-prakriya td.vw-rule a { color: inherit; text-decoration: none; }
.vw table.vw-prakriya td.vw-number { font-size: .875rem; text-align: right; padding: 0; }
.vw table.vw-prakriya a.vw-number-link { color: var(--vt-number-link, #3b82f6); text-decoration: underline; display: block; padding: .5rem 1rem .5rem 0; }
.vw table.vw-prakriya a.vw-number-link:hover { color: var(--vt-number-link-hover, #1e3a8a); }
.vw table.vw-prakriya .vw-src-green { color: var(--vt-src-green, #22c55e); }
.vw table.vw-prakriya .vw-src-orange { color: var(--vt-src-orange, #f97316); }
.vw table.vw-prakriya tr.vw-minor { opacity: .4; }
.vw table.vw-prakriya tr.vw-samjna td.vw-rule { color: var(--vt-samjna-text, #2f7d32); font-weight: 600; border-left: 3px solid var(--vt-samjna-rail, #8fb573); }
.vw table.vw-prakriya tr.vw-reversible td.vw-rule { color: var(--vt-reversible-text, #b5472a); font-weight: 600; border-left: 3px solid var(--vt-reversible-rail, #e8b9a3); }
.vw table.vw-prakriya tr.vw-dhatu td { background: var(--vt-dhatu-row, #f8fafc); padding: .5rem 1rem; font-size: 1.125rem; line-height: 1.75rem; font-weight: 600; }
.vw table.vw-prakriya tr.vw-break td { background: var(--vt-break-row, #dfe8d2); height: 1.5rem; padding: 0 1rem; font-size: .875rem; font-weight: 600; color: var(--vt-break-fg, #3d4a2f); }
.vw table.vw-prakriya tr.vw-final td { border-top: 1px solid var(--vt-line, #e2e8f0); padding: .5rem 1rem; font-size: 1.25rem; line-height: 1.75rem; font-weight: 700; }
.vw .vw-forms { font-size: 1.25rem; line-height: 1.75rem; margin: .5rem 0; }
.vw .vw-vigraha { margin: .5rem 0 1rem; }
.vw .vw-vigraha-title { font-weight: 500; font-size: 1.25rem; line-height: 1.75rem; color: var(--vt-card-head-fg, #3b2f14); }
.vw .vw-vigraha table { font-size: 1.25rem; line-height: 1.75rem; }
.vw .vw-vigraha table { table-layout: fixed; width: 100%; }
.vw .vw-vigraha td { overflow-wrap: anywhere; }
.vw .vw-vigraha td.vw-rowlabel { width: 33%; }
.vw[data-theme="dark"] { color: var(--vt-fg); }
.vw .vw-back { background: var(--vt-back-bg, #475569); color: var(--vt-back-fg, #ffffff); border: 0; border-radius: .25rem; padding: .5rem; cursor: pointer; margin: .5rem 0; }
.vw .vw-back:hover { background: var(--vt-back-hover, #1e293b); }
.vw .vw-error { border: 1px solid var(--vt-error-line, #fca5a5); background: var(--vt-error-bg, #fef2f2); color: var(--vt-error-fg, #991b1b); padding: .5em .7em; }
.vw .vw-loading { color: var(--vt-loading, #64748b); }
.vw a { color: var(--vt-link, #2563eb); }
.vw .vw-elided { color: var(--vt-faint, #9ca3af); }
.vw .vw-elided.vw-changed { color: var(--vt-changed, #b91c1c); text-decoration: line-through; }
.vw .vw-samjna-toggle { vertical-align: super; font-size: .625rem; color: var(--vt-samjna-toggle, #2563eb); background: none; border: 0; padding: 0 .25rem; cursor: pointer; }
.vw .vw-samjna-toggle:hover { text-decoration: underline; }
.vw .vw-samjna-list { font-size: .75rem; vertical-align: super; }
.vw .vw-samjna-list .vw-samjna-old { color: var(--vt-samjna-old, #6b7280); }
.vw .vw-samjna-list .vw-samjna-new { color: var(--vt-changed, #b91c1c); }
.vw .vw-samjna-list .vw-samjna-gone { color: var(--vt-changed, #b91c1c); text-decoration: line-through; }
.vw-cell { display: inline; }
`;

// The stylesheet of the colors, beside this file.
const THEME_URL = new URL("vidyut-theme.css", import.meta.url).href;

/**
 * Adds the stylesheet of the colors to `doc`, once. `theme` is as `parseTheme` returns it. A page
 * that links its own copy marks the `<link>` with `data-vidyut-theme`, and then none is added.
 */
export function ensureTheme(doc, theme = true) {
    if (theme === false || doc.querySelector("link[data-vidyut-theme]")) return;
    const link = doc.createElement("link");
    link.rel = "stylesheet";
    link.href = theme === true ? THEME_URL : theme;
    link.setAttribute("data-vidyut-theme", "");
    doc.head.appendChild(link);
}

// ===================================================
// Light and dark
// ===================================================

// The `.vw` elements that follow their page (`scheme: auto`), to be updated when it changes.
const following = new Set();
const watching = new WeakSet();

/**
 * Returns `light` or `dark` for the widget element `el`. `scheme` is the option: `light` and `dark`
 * are returned as they are, and `auto` is the closest `data-theme` of the page around `el`, or else
 * the browser's setting.
 */
export function resolveScheme(el, scheme = "auto") {
    if (scheme === "light" || scheme === "dark") return scheme;
    const host = el.parentElement?.closest("[data-theme]")?.getAttribute("data-theme");
    if (host === "light" || host === "dark") return host;
    const view = el.ownerDocument.defaultView;
    return view?.matchMedia?.("(prefers-color-scheme: dark)")?.matches ? "dark" : "light";
}

function setScheme(el, scheme) {
    const next = resolveScheme(el, scheme);
    // Setting an attribute to its own value is still a mutation, so do not do it.
    if (el.getAttribute("data-theme") !== next) el.setAttribute("data-theme", next);
}

function syncSchemes() {
    for (const el of following) {
        if (el.isConnected) setScheme(el, "auto");
        else following.delete(el);
    }
}

function watchPage(doc) {
    if (watching.has(doc)) return;
    watching.add(doc);
    const view = doc.defaultView;
    if (view?.MutationObserver) {
        new view.MutationObserver(syncSchemes).observe(doc.documentElement, { attributes: true, attributeFilter: ["data-theme"], subtree: true });
    }
    view?.matchMedia?.("(prefers-color-scheme: dark)")?.addEventListener?.("change", syncSchemes);
}

/**
 * Gives `root` (if it is a `.vw`) and each `.vw` inside it a `data-theme`, and, for `auto`, keeps it
 * in step with the page.
 */
export function trackScheme(root, scheme = "auto") {
    const found = [...root.querySelectorAll(".vw")];
    if (root.matches?.(".vw")) found.unshift(root);
    for (const el of found) {
        setScheme(el, scheme);
        if (scheme === "auto") following.add(el);
        else following.delete(el);
    }
    if (scheme === "auto" && found.length > 0) watchPage(root.ownerDocument);
}

function ensureStyle(doc) {
    if (doc.getElementById(STYLE_ID)) return;
    const el = doc.createElement("style");
    el.id = STYLE_ID;
    el.textContent = STYLE;
    doc.head.appendChild(el);
}

function el(doc, tag, props = {}, ...children) {
    const e = doc.createElement(tag);
    const { className, text, ...attrs } = props;
    if (className) e.className = className;
    if (text !== undefined) e.textContent = text;
    for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, v);
    for (const c of children) if (c) e.appendChild(c);
    return e;
}

// A text that is a mix of forms and ` / `, one piece at a time (a `/` is a svara mark in SLP1).
function slashed(s, show) {
    return s.split(" / ").map(show).join(" / ");
}

// The label of the samboDanam row, with or without its number ("8 samboDanam").
export function isSambodhana(rowLabel) {
    return /^(\d+\s+)?samboDanam$/.test(rowLabel);
}

// `onPick({ i, j, k })`, if given, makes each form a link. A form of the samboDanam row is shown
// after "he", as in the Subantani tab.
function renderTable(doc, table, rowIdxs, show, onPick) {
    const formCell = (cell, i, j) => {
        const td = el(doc, "td");
        const shown = (form) => show(isSambodhana(table.rowLabels[i]) ? `he ${form}` : form);
        if (cell.length === 0) {
            td.textContent = "-";
        }
        cell.forEach((form, k) => {
            if (k > 0) td.appendChild(doc.createTextNode(" / "));
            if (!onPick) {
                td.appendChild(doc.createTextNode(shown(form)));
                return;
            }
            const a = el(doc, "a", { href: "#", className: "vw-form", title: "Show the prakriya", text: shown(form) });
            a.addEventListener("click", (event) => {
                event.preventDefault();
                onPick({ i, j, k });
            });
            td.appendChild(a);
        });
        return td;
    };
    // As in the Subantani tab: "praTamA" without its number, and "ekavacanam" for "eka".
    const colTitle = (c) => ({ eka: "ekavacanam", dvi: "dvivacanam", bahu: "bahuvacanam" })[c] || c;
    const rowTitle = (r) => r.replace(/^\d+\s+/, "");
    const thead = el(doc, "thead", {}, el(doc, "tr", {}, el(doc, "th", { text: "\u00a0" }), ...table.colLabels.map((c) => el(doc, "th", { text: show(colTitle(c)) }))));
    const rows = rowIdxs.map((i) =>
        el(
            doc,
            "tr",
            {},
            el(doc, "td", { className: "vw-rowlabel", text: show(rowTitle(table.rowLabels[i])) }),
            ...table.cells[i].map((cell, j) => formCell(cell, i, j)),
        ),
    );
    return el(doc, "table", { className: "vw-paradigm" }, thead, el(doc, "tbody", {}, ...rows));
}

// The samjnas of a term: a button with their number, and the hidden list that it opens. Null for a
// term with none.
function renderSamjnas(doc, term, show) {
    const current = term.samjnas || [];
    const added = new Set(term.addedSamjnas || []);
    const removed = term.removedSamjnas || [];
    if (current.length === 0 && removed.length === 0) return null;

    const items = current
        .map((name) => [name, added.has(name) ? "vw-samjna-new" : "vw-samjna-old"])
        .concat(removed.map((name) => [name, "vw-samjna-gone"]));
    const list = el(doc, "span", { className: "vw-samjna-list", hidden: "" });
    list.appendChild(doc.createTextNode("["));
    items.forEach(([name, className], k) => {
        if (k > 0) list.appendChild(doc.createTextNode(" \u00b7 "));
        list.appendChild(el(doc, "span", { className, text: show(name) }));
    });
    list.appendChild(doc.createTextNode("]"));

    const button = el(doc, "button", { type: "button", className: "vw-samjna-toggle", title: "Samjnas", "aria-expanded": "false", text: String(current.length) });
    button.addEventListener("click", () => {
        list.hidden = !list.hidden;
        button.setAttribute("aria-expanded", String(!list.hidden));
    });
    const wrap = el(doc, "span", { className: "vw-samjnas" }, button, list);
    return wrap;
}

function renderStepResult(doc, step, show, samjnas) {
    const td = el(doc, "td", { className: "vw-result" });
    // Without the samjnas, only the terms with text are shown. With them, an elided term is also
    // shown where the step elided it or gave it a samjna, as in the Advanced tab.
    const terms = samjnas ? termsToShow(step) : termsToShow(step).filter((term) => term.text.length > 0 || term.keepElided);
    // Square brackets enclose the abhyasta terms. They go outside a box, not within it.
    const spans = abhyastaSpans(terms);
    const bracket = (parent, text, side) =>
        parent.appendChild(el(doc, "span", { className: `vw-bracket vw-bracket-${side}`, title: "abhyasta", text }));
    const addTerm = (parent, term) => {
        if (term.text.length === 0) {
            parent.appendChild(
                term.elidedText
                    ? el(doc, "span", { className: "vw-elided vw-changed", title: "Elided term", text: show(term.elidedText) })
                    : el(doc, "span", { className: "vw-elided", title: "Elided term", text: "\u2205" }),
            );
        } else {
            parent.appendChild(el(doc, "span", { className: term.wasChanged ? "vw-changed" : "", text: show(term.text) }));
        }
        if (samjnas) {
            const s = renderSamjnas(doc, term, show);
            if (s) parent.appendChild(s);
        }
    };
    // A term and its Aadesha share a box; the groups are joined by a plus.
    termGroups(terms).forEach((group, k) => {
        if (k > 0) td.appendChild(el(doc, "span", { className: "vw-plus", text: "+" }));
        if (spans.some((s) => group.includes(s.first))) bracket(td, "[", "open");
        if (group.length === 1) {
            addTerm(td, group[0]);
        } else {
            const box = el(doc, "span", { className: "vw-box" });
            group.forEach((term, k) => {
                if (k > 0) {
                    box.appendChild(
                        boxSeparator(group[k - 1], term) === "dot"
                            ? el(doc, "span", { className: "vw-dot", text: "\u00b7" })
                            : el(doc, "span", { className: "vw-gap" }),
                    );
                }
                addTerm(box, term);
            });
            td.appendChild(box);
        }
        if (spans.some((s) => group.includes(s.last))) bracket(td, "]", "close");
    });
    return td;
}

// The text of a rule is coloured by its book, as in the demo: the Ashtadhyayi in the text colour,
// the Kaumudi and the varttikas in green, the others in orange.
const SOURCE_CLASS = {
    kaumudi: "vw-src-green",
    varttika: "vw-src-green",
    dhatupatha: "vw-src-orange",
    linganushasanam: "vw-src-orange",
    unadi: "vw-src-orange",
    anyatra: "vw-src-orange",
};

// The two rule cells of a step: the text of the rule, and its number.
function renderRuleCells(doc, rule, opts, engine, show) {
    const { text, number } = ruleCells(rule, opts.rules, engine.texts);
    const label = (part) => show(part.text).replaceAll("\u0964", ".");
    const linked = (part, className) =>
        opts.ruleLinks && part.link
            ? el(doc, "a", { href: ruleUrl(rule), target: opts.linkTarget, rel: "noopener", className, text: label(part) })
            : doc.createTextNode(label(part));

    const textTd = el(doc, "td", { className: `vw-rule ${SOURCE_CLASS[rule.source] || ""}` });
    if (text) textTd.appendChild(linked(text, ""));
    const numberTd = el(doc, "td", { className: "vw-number" });
    if (number) numberTd.appendChild(linked(number, "vw-number-link"));
    return [textTd, numberTd];
}

function renderDerivation(doc, derivation, opts, engine, show) {
    const wrap = el(doc, "div");
    for (const part of chainOf(derivation)) {
        const table = el(doc, "table", { className: "vw-prakriya" });
        table.appendChild(el(doc, "caption", { text: (part.base ? "Base: " : "") + show(part.text) }));
        table.appendChild(
            el(doc, "thead", {}, el(doc, "tr", {}, el(doc, "th", { text: "Result" }), el(doc, "th", { colspan: "2", text: show("sUtram") }))),
        );
        const dhatus = opts.dhatu ? part.dhatus : [];
        for (const row of widgetStepRows({ ...part, dhatus }, show, opts.mainRules)) {
            const tbody = el(doc, "tbody");
            if (row.breakBefore) {
                tbody.appendChild(el(doc, "tr", { className: "vw-break" }, el(doc, "td", { colspan: "3", text: row.breakLabel })));
            }
            for (const d of row.dhatus) {
                const text = d.artha ? slashed(d.artha, show) : "";
                tbody.appendChild(
                    el(doc, "tr", { className: "vw-dhatu" },
                        el(doc, "td", { colspan: "3" },
                            el(doc, "span", { text: show(d.upadesha) }),
                            doc.createTextNode(" "),
                            el(doc, "span", { className: "vw-artha", text })),
                    ),
                );
            }
            const hidden = isDeveloperStep(row.step) || (opts.mainRules && isMinorRule(row.step.rule));
            if (!hidden) {
                const [textTd, numberTd] = renderRuleCells(doc, row.step.rule, opts, engine, show);
                tbody.appendChild(el(doc, "tr", { className: `vw-step ${stepClass(row.step.rule)}` }, renderStepResult(doc, row.step, show, opts.samjnas), textTd, numberTd));
            }
            table.appendChild(tbody);
        }
        table.appendChild(
            el(doc, "tbody", {}, el(doc, "tr", { className: "vw-final" }, el(doc, "td", { text: show(part.text) }), el(doc, "td"), el(doc, "td"))),
        );
        wrap.appendChild(table);
    }
    return wrap;
}

// The forms of a result that has no table, as links that open their derivations. A form that
// repeats is numbered, so that its derivations can be told apart.
function renderFormList(doc, derivations, show, onPick) {
    const wrap = el(doc, "div", { className: "vw-forms" });
    const seen = {};
    derivations.forEach((d, k) => {
        seen[d.text] = (seen[d.text] || 0) + 1;
        const label = show(d.text) + (seen[d.text] > 1 ? ` (${seen[d.text]})` : "");
        if (k > 0) wrap.appendChild(doc.createTextNode(" / "));
        if (!onPick) {
            wrap.appendChild(doc.createTextNode(label));
            return;
        }
        const a = el(doc, "a", { href: "#", className: "vw-form", title: "Show the prakriya", text: label });
        a.addEventListener("click", (event) => {
            event.preventDefault();
            onPick({ k });
        });
        wrap.appendChild(a);
    });
    return wrap;
}

// The vigraha-vakya of a samasa, one row for the samasa and one for each compound in it, as in the
// Lisp tab. `steps` is the `vigraha` of the result; the block is null if it has none.
export function renderVigraha(doc, steps, show) {
    if (!steps || steps.length === 0) return null;
    const rows = steps.map((step) =>
        el(
            doc,
            "tr",
            {},
            el(doc, "td", { className: "vw-rowlabel", text: step.samasa.map(show).join(" / ") + (step.linga ? ` (${show(step.linga)})` : "") }),
            el(doc, "td", { text: step.vigrahas.map(show).join(" / ") }),
        ),
    );
    return el(doc, "div", { className: "vw-vigraha" }, el(doc, "div", { className: "vw-vigraha-title", text: show("vigrahavAkyam") }), el(doc, "table", {}, el(doc, "tbody", {}, ...rows)));
}

/**
 * Fills `container` with the view that `opts` asks for, from the evaluated `result`. `engine` is
 * `{ texts, sanscript }`. `hooks` is `{ onPick({ i, j, k }), onBack(), backTarget }`: the first is called
 * when a form of a table is chosen, and the second when the button back to the table is pressed.
 * `backTarget`, if given, is the element that holds that button, in place of the top of the view. Returns `{ error }` if the view cannot be shown, and then shows the
 * error.
 */
export function renderView(container, result, opts, engine, hooks = {}) {
    const doc = container.ownerDocument;
    ensureStyle(doc);
    ensureTheme(doc, opts.theme);
    const show = (s) => transliterate(s, opts.script, engine.sanscript);
    // The button back to the table is never left over from an earlier view.
    hooks.backTarget?.replaceChildren();
    const fail = (message) => {
        container.replaceChildren(el(doc, "div", { className: "vw vw-error", role: "alert", text: message }));
        trackScheme(container, opts.scheme);
        return { error: message };
    };

    const table = firstTable(result);
    const listed = table ? null : listedDerivations(result);
    if (!table && (!listed || opts.view === "row" || opts.view === "cell")) {
        return fail("This expression has no table of forms.");
    }

    const onPick = opts.interactive ? hooks.onPick : undefined;
    // A derivation, with the button back to the table or list that it was chosen from.
    const derivationView = (derivation) => {
        const content = renderDerivation(doc, derivation, opts, engine, show);
        if (!opts.back || !hooks.onBack) return content;
        const button = el(doc, "button", { type: "button", className: "vw-back", text: "\u00d7 " + show(derivation.text) });
        button.addEventListener("click", hooks.onBack);
        if (!hooks.backTarget) return el(doc, "div", {}, button, content);
        // `.vw` carries the colors of the theme.
        hooks.backTarget.appendChild(el(doc, "span", { className: "vw" }, button));
        trackScheme(hooks.backTarget, opts.scheme);
        return content;
    };
    let content;
    if (listed) {
        const vigraha = opts.view === "table" ? renderVigraha(doc, result.vigraha, show) : null;
        if (opts.view === "table" && (listed.length > 1 || vigraha)) {
            content = renderFormList(doc, listed, show, onPick);
            if (vigraha) content = el(doc, "div", {}, vigraha, content);
        } else {
            let k = opts.view === "derivation" ? (opts.pos?.k ?? 0) : 0;
            if (opts.view === "derivation" && !opts.pos && opts.word) {
                k = listed.findIndex((d) => d.text === opts.word);
                if (k < 0) return fail(`The expression does not derive '${opts.word}'.`);
            }
            content = derivationView(listed[k]);
        }
    } else if (opts.view === "table") {
        content = renderTable(doc, table, table.rowLabels.map((_, i) => i), show, onPick);
        // The vigraha of a samasa comes before its table.
        const vigraha = renderVigraha(doc, result.vigraha, show);
        if (vigraha) content = el(doc, "div", {}, vigraha, content);
    } else if (opts.view === "row") {
        const i = rowIndex(table, opts.row);
        if (i < 0) return fail(unknownRow(table, opts.row));
        content = renderTable(doc, table, [i], show, onPick);
    } else if (opts.view === "cell") {
        const i = rowIndex(table, opts.row);
        if (i < 0) return fail(unknownRow(table, opts.row));
        const j = colIndex(table, opts.col);
        if (j < 0) return fail(unknownCol(table, opts.col));
        const forms = table.cells[i][j];
        content = el(doc, "span", { className: "vw-cell", text: forms.length === 0 ? "-" : forms.map((f) => show(isSambodhana(table.rowLabels[i]) ? `he ${f}` : f)).join(" / ") });
    } else {
        const picked = pickDerivation(table, opts);
        if (picked.error) return fail(picked.error);
        content = derivationView(picked.derivation);
    }
    container.replaceChildren(el(doc, opts.view === "cell" ? "span" : "div", { className: "vw" }, content));
    trackScheme(container, opts.scheme);
    return {};
}

export const VidyutWidget = {
    /**
     * Shows a view of an expression in `container`. `options` is as in the comment at the top of
     * this file. `env.engine`, if given, is used in place of the one that is loaded from this
     * file's directory (for tests).
     *
     * Returns `{ ready, update(options), destroy(), result }`. `ready` is a promise that is
     * resolved when the first view is shown. `result` is the evaluated expression, or null.
     */
    render(container, options, env = {}) {
        const doc = container.ownerDocument;
        ensureStyle(doc);
        ensureTheme(doc, parseTheme(options?.theme));
        let current = options;
        const handle = { result: null };

        // A form chosen in a table opens its derivation. The view that was asked for is kept for the way back.
        const hooks = {
            get backTarget() {
                return current.backTarget;
            },
            onPick: ({ i, j, k }) => {
                const table = firstTable(handle.result);
                const word = table ? table.cells?.[i]?.[j]?.[k] : listedDerivations(handle.result)?.[k]?.text;
                if (typeof current.onSelect === "function") {
                    // A form of a list has no row or column.
                    current.onSelect(table ? { word, row: i + 1, col: j + 1 } : { word });
                }
                current = { ...current, _pos: { i, j, k }, _back: true };
                handle.ready = show();
            },
            onBack: () => {
                current = { ...current, _pos: null, _back: false };
                handle.ready = show();
            },
        };

        const show = async () => {
            // The form that was chosen in a table is shown by the derivation view.
            const opts = parseOptions(current._pos ? { ...current, view: "derivation" } : current);
            const failWith = (message) => {
                container.replaceChildren(el(doc, "div", { className: "vw vw-error", role: "alert", text: message }));
                trackScheme(container, opts.scheme);
            };
            if (opts.error) return failWith(opts.error);
            container.replaceChildren(el(doc, "div", { className: "vw vw-loading", text: "…" }));
            trackScheme(container, opts.scheme);
            let engine;
            try {
                engine = env.engine ?? (await loadEngine());
            } catch (e) {
                return failWith(`Could not load the engine: ${e.message ?? e}`);
            }
            const result = evaluate(engine, opts);
            if (result.error) {
                handle.result = null;
                return failWith(result.error);
            }
            handle.result = result;
            renderView(container, result, opts, engine, hooks);
        };

        handle.ready = show();
        handle.update = (next) => {
            // A new expression or view drops the form that was chosen in a table.
            const resets = ("lisp" in next && next.lisp !== current.lisp) || ("lispz" in next && next.lispz !== current.lispz) || "view" in next;
            current = { ...current, ...next, ...(resets ? { _pos: null, _back: false } : {}) };
            handle.ready = show();
            return handle.ready;
        };
        handle.destroy = () => {
            container.replaceChildren();
            current.backTarget?.replaceChildren();
        };
        return handle;
    },
};
