/**
 * A simple demo interface for vidyut-prakriya.
 *
 *
 * Outline
 * =======
 *
 * Focus on `App`, which contains the main code. We use the Alpine framework,
 * which you can think of as a lightweight version of Vue.
 *
 *
 * Constraints
 * ===========
 * - This demo is served on GitHub pages. So, no databases -- everything should
 *   be done client side!
 * - This demo should use our wasm build's public API.
 * - Although this is a production site, the stakes are low -- do things the
 *   hacky way if that fixes the problem.
 */

import { ALWAYS_SHOWN_SUTRAS, abhyastaSpans, boxSeparator, elidedHtml, isAlwaysShownStep, samjnaHtml, stepRows, termGroups, termsToShow, toggleSamjnas, withArthaHighlight, withElidedYan } from './lisp-steps.js';
import { VidyutWidget } from './vidyut-widget.js';
import { groupKrdantas, krdantaSubantaLinks, subantaLinkKey } from './krdanta-subantas.js';
import { PADA_LABELS, PREVIEW_KRTS, UNADI_PRATYAYAS, defaultOpenSections, deriveInBatches, krdantaPreview, lakaraClass, orderUnadis, tinantaHeadClass, tinantaTableClass, TINANTA_TABLE, TINANTA_CELL, unadiLabel, withOpen } from './dhatu-page.js';
import { parseShabdas, filterShabdas } from './shabdapatha.js';
import { resultSummary, searchDhatus } from './dhatu-search.js';
import { THEME_LABELS, applyMode, getStorage, loadMode, nextMode, saveMode } from './theme-mode.js';
import { suggest, applySuggestion, caretPosition, parenSegments, newlineWithIndent, closeParenIndent, formatLisp } from "./lisp-complete.js";
import { initWasm, Krt, Unadi, Gana, Vidyut, Lakara, Prayoga, Purusha, Vacana, DhatuPada, Sanadi, Antargana } from "./vidyut-prakriya.js";

// ===================================================
// vidyut-prakriya
// ===================================================

// Turn the TSV file sutrapatha.tsv into a map.
function parseSutras(tsv) {
    let sutras = {};
    tsv.split(/\r?\n/).forEach(line => {
        const [id, text] = line.split(/\t/);
        sutras[id] = text;
    });
    return sutras;
}
const sutras = fetch("static/data/sutrapatha.tsv").then(resp => resp.text()).then(text => parseSutras(text));
const varttikas = fetch("static/data/varttikas.tsv").then(resp => resp.text()).then(text => parseSutras(text));
const kaumudi = fetch("static/data/kaumudi.tsv").then(resp => resp.text()).then(text => parseSutras(text));
const dhatuGanaSutras = fetch("static/data/dhatupatha-ganasutras.tsv").then(resp => resp.text()).then(text => parseSutras(text));
const linganushasanam = fetch("static/data/linganushasanam.tsv").then(resp => resp.text()).then(text => parseSutras(text));
const unadipatha = fetch("static/data/unadipatha.tsv").then(resp => resp.text()).then(text => parseSutras(text));

// Parse a dhatupatha string into separate objects.
function parseDhatus(vidyut, tsvText) {
    const ganaMap = {
        "01": Gana.Bhvadi,
        "02": Gana.Adadi,
        "03": Gana.Juhotyadi,
        "04": Gana.Divadi,
        "05": Gana.Svadi,
        "06": Gana.Tudadi,
        "07": Gana.Rudhadi,
        "08": Gana.Tanadi,
        "09": Gana.Kryadi,
        "10": Gana.Curadi,
    }
    let dhatus = [];
    tsvText.split(/\r?\n/).forEach((line) => {
        const [code, aupadeshika, artha] = line.split(/\t/);
        // Ignore TSV header, which is just the string "code".
        if (!!code && code !== 'code') {
            const [ganaCode, antarganaCode] = code.split(".");
            const gana = ganaMap[ganaCode];
            let antargana = null;
            if (antarganaCode) {
                const codeNum = parseInt(antarganaCode);
                if (ganaCode === "01" && codeNum >= 867 && codeNum <= 932) {
                    antargana = Antargana.Ghatadi
                } else if (ganaCode === "10") {
                    if (codeNum >= 279 && codeNum <= 337) antargana = Antargana.Asvadiya;
                    else if (codeNum >= 192 && codeNum <= 236) antargana = Antargana.Akusmiya;
                    else if (codeNum >= 338 && codeNum <= 388) antargana = Antargana.Adhrshiya;
                }
            }
            let normalDhatu = "";
            if (aupadeshika !== "-") {
                // TODO: more than 1? for now, just take the first.
                normalDhatu = vidyut.deriveDhatus({ aupadeshika, gana })[0].text
            }
            dhatus.push({
                kind: "mula",
                code,
                aupadeshika,
                title: aupadeshika,
                aupadeshikaNoSvaras: removeSlpSvaras(aupadeshika),
                normalDhatu,
                gana,
                antargana,
                artha
            });
        }
    });
    // Add kandvadi gana dhatus here
    let i = 0;
   [["kaRqUY", "gAtraviGarzaRe"],
       ["mantu", "aparADe"],
       ["valgu", "pUjAmADuryayoH"],
       ["asu", "upatApe"],
       ["mahIN", "pUjAyAm"],
       ["lew", "DOrtye pUrvaBAve svapne ca"],
       ["low", "DOrtye pUrvaBAve svapne ca"],
       ["lelA", "dIptO"],
       ["iraY", "IrzyAyAm"],
       ["iraj", "IrzyAyAm"],
       ["iraY", "IrzyAyAm"]
   ].forEach((x) => {
       i++;
       let code = `kaRqvAdi-${i}`;
       dhatus.push({
           kind: "mula",
           code,
           aupadeshika: x[0],
           title: x[0],
           aupadeshikaNoSvaras: removeSlpSvaras(x[0]),
           normalDhatu: "",
           gana: Gana.Kandvadi,
           antargana: "",
           artha: x[1]
       })
   })
    return dhatus;
}

// Parse a namadhatu list (namadhatu.tsv) into separate objects.
//
// The TSV has the columns `code`, `pratipadika`, `sanadi`, `artha`. `sanadi` is the sanadi pratyaya
// that follows the pratipadika directly (kyac, kyaN, kAmyac, Ric), or "-" if the rules in 3.1
// should choose it.
function parseNamadhatus(vidyut, tsvText) {
    let namadhatus = [];
    tsvText.split(/\r?\n/).forEach((line) => {
        const [code, pratipadika, sanadi, artha] = line.split(/\t/);
        // Ignore TSV header, which is just the string "code".
        if (!code || code === 'code' || !pratipadika) {
            return;
        }
        const namaSanadi = (!sanadi || sanadi === "-") ? null : sanadi;
        if (namaSanadi !== null && Sanadi[namaSanadi] === undefined) {
            console.warn(`namadhatu ${code}: unknown sanadi "${namaSanadi}"; skipping.`);
            return;
        }

        // Used only to make the list searchable by the derived dhatu (e.g. putrIya).
        let normalDhatu = "";
        try {
            const prakriyas = vidyut.deriveDhatus({
                pratipadika: { basic: pratipadika },
                namaSanadi: namaSanadi === null ? null : Sanadi[namaSanadi],
            });
            if (prakriyas.length > 0) {
                normalDhatu = prakriyas[0].text;
            }
        } catch (e) {
            console.warn(`namadhatu ${code}: could not derive a dhatu`, e);
        }

        namadhatus.push({
            kind: "nama",
            code,
            pratipadika,
            pratipadikaNoSvaras: removeSlpSvaras(pratipadika),
            namaSanadi,
            title: namaSanadi === null ? pratipadika : `${pratipadika} + ${namaSanadi}`,
            normalDhatu,
            artha: artha || "",
        });
    });
    return namadhatus;
}

// ===================================================
// Frontend
// ===================================================

// What to call these params in the URL.
const Params = {
    Dhatu: "dhatu",
    Namadhatu: "namadhatu",
    Tab: "tab",
    DhatuPada: "pada",
    Prayoga: "prayoga",
    Sanadi: "sanadi",
    ActivePada: "activePada",
    Upasarga: "upasarga",
    SkipAtAgama: "skipAtAgama",
    Lisp: "lisp",
    LispZ: "lispz",
    SubantaStem: "subantaStem",
}

function setParam(url, key, value) {
    if (value) {
        url.searchParams.set(key, value);
    } else {
        url.searchParams.delete(key);
    }
}

function removeSlpSvaras(s) {
    return s.replaceAll(/[\^\\]/g, '');
}

function fixSvaras(s) {
    return s.replaceAll('^', "̭");
}

// The height of the expression editor, in lines: at least the first, and at most the second once
// the Format button has grown it.
const LISP_MIN_ROWS = 6;
const LISP_MAX_ROWS = 60;

function codeToNumber(code) {
    // Ignore a variant suffix: "1.235:2" is the same sutra as "1.235".
    const [major, minor] = code.split(':')[0].split('.').map(Number);
    // Multiply major by 1000 to "shift" it left, then add minor
    return (major * 1000) + minor;
}

function splitIfComma(str) {
    if (str.includes(',')) {
        return str.split(',').map(s => s.trim()).filter(s => s.length > 0);
    } else {
        return [str.trim()];
    }
}
function parseStepText(input) {
    const regex = /^(.*?)@\[([^:]+):(\d+)\](.*)$/;
    const match = input.match(regex);

    if (!match) {
        return null; // input not in expected form
    }

    const [, text, filename, line, supporting_info] = match;
    return { text, filename, line: parseInt(line, 10), supporting_info };
}

// The widget of the Subantani tab. It is kept out of the Alpine state, which would wrap it.
let subantaHandle = null;

// The widget that is open under a row of the krdanta table of the Dhatu tab, and the subanta links of
// each krdanta (by its arguments), which take a derivation for each linga and are kept so that the
// table does not derive them again each time it is drawn.
let krdantaHandle = null;
const krdantaLinkCache = new Map();
// The run that fills the uRAdi table (see `unadiEnsure`): bumped to drop the results of an older one,
// and the key (dhatu arguments) of the table that it built or is building.
let unadiRun = 0;
let unadiLoadedKey = null;

// The tab named in the URL, so that the page opens on it. Waiting for `readUrlState` would show
// the default tab until the WASM module and the data have loaded, which is slow on a slow network.
function tabFromUrl() {
    try {
        const tab = new URLSearchParams(window.location.search).get(Params.Tab);
        return tab || 'about';
    } catch (e) {
        return 'about';
    }
}

const App = () => ({
    activeTab: tabFromUrl(),

    // Whether the WASM module and the data are still loading, and the URL's state is not applied.
    loading: true,

    // The selected pada for the selected dhatu/pratipadika.
    activePada: null,

    // Dhatus
    // ------
    dhatus: [],
    // The selected dhatu.
    activeDhatu: null,
    // The prakriya for the selected pada.
    dhatuPrakriya: null,

    // Namadhatus
    // ----------
    namadhatus: [],
    // "loading", "ready", or "missing" (if namadhatu.tsv could not be loaded).
    namadhatuStatus: "loading",
    // The selected namadhatu.
    activeNamadhatu: null,

    // Subantas
    // --------

    // The Subantani tab, which shows its forms with the widget in `vidyut-widget.js`. The words come
    // from `data/shabdapatha.tsv` (copied to `static/data/` by `scripts/run-debugger.sh`).
    shabdas: [],
    shabdaFilter: null,
    // `loading`, `ready` or `missing`.
    shabdaStatus: 'loading',
    // The lines of shabdapatha.tsv that were left out, with the reason.
    shabdaWarnings: [],
    // The key of the chosen entry of `shabdas`, or null.
    subantaStem: null,


    // Advanced (Lisp expressions)
    // ---------------------------
    // The expression in the text area.
    lispInput: '',
    // The result of the last evaluation (see `Vidyut.evaluateLisp`), or null.
    lispResult: null,
    // The error message of the last evaluation, or null.
    lispError: null,
    // The suggestions pop-up of the expression editor. `items` are the choices, `active` is the
    // highlighted one, and `left` and `top` place the pop-up under the caret.
    lispSuggest: { open: false, items: [], active: 0, hint: '', left: 0, top: 0, result: null },
    // The form of a table whose prakriya is shown instead of the table (a derivation, see
    // `Vidyut.evaluateLisp`), or null.
    lispActiveForm: null,
    // The caret of the expression editor. Used to highlight the parenthesis that matches the one
    // next to the caret.
    lispCaret: 0,
    lispFormatError: '',
    // Values for the enum-valued slots (see `Vidyut.lispCompletions`).
    lispCompletions: null,

    // UI options
    // ----------
    // The desired prayoga.
    prayoga: null,
    // The desired upasarga.
    upasarga: null,
    // The desired sanAdi pratyaya.
    sanadi: null,
    // A filter to apply to the dhatu list.
    dhatuFilter: null,
    // A filter to apply to the namadhatu list.
    namadhatuFilter: null,
    // Skip AtAgama
    skipAtAgama: false,
    // The open sections of the Dhatu tab (see `defaultOpenSections`): whether the tinantas are
    // open, the lakaras (by `Lakara` name) that are open within them, and whether the krdanta
    // table is open. Only an open section is derived.
    // The subanta that is open under a row of the krdanta table: `{ title, key, lisp }`, or `null`.
    krdantaSubanta: null,
    // The uRAdi table is filled in batches while it is open: its rows so far (`{ title, padas }`),
    // `idle`, `loading` or `done`, and the number of pratyayas tried so far and in all.
    unadiRows: [],
    unadiStatus: 'idle',
    unadiDone: 0,
    unadiTotal: 0,
    ...defaultOpenSections(),

    // The look of the page: `system` (the browser's setting), `light` or `dark` (see theme-mode.js).
    themeMode: 'system',
    // Skip Comman Sutras
    skipCommonSutras: true,
    lispRows: LISP_MIN_ROWS,

    // data
    sutras: {},
    varttikas: {},
    kaumudi: {},
    dhatuGanaSutras: {},
    linganushasanam: {},
    unadipatha: {},

    // Transliteration script (devanagari, iast, telugu, etc.)
    script: 'devanagari',

    async init() {
        // The steps are inserted as HTML, so one handler serves all of their samjna buttons.
        document.addEventListener('click', e => {
            const button = e.target.closest('.samjna-toggle');
            if (button) {
                toggleSamjnas(button);
            }
        });

        this.watchStickyOffset();
        this.themeMode = loadMode(getStorage(window));
        applyMode(document, this.themeMode);

        // Initialize WASM environment.
        await initWasm();

        const resp = await fetch("static/data/dhatupatha.tsv");
        const dhatupatha = await resp.text();

        // Vidyut needs its own copy of the dhatupatha.
        this.vidyut = new Vidyut();
        // Lisp expressions use this to resolve dhatus whose svaras were left out.
        this.vidyut.loadDhatupatha(dhatupatha);
        this.lispCompletions = this.vidyut.lispCompletions();
        console.log("Initialized vidyut-prakriya WASM bindings.");

        this.dhatus = parseDhatus(this.vidyut, dhatupatha);
        await this.loadNamadhatus();
        await this.loadShabdas();

        // TODO: set state earlier. But, our current implemenation needs to
        // wait for the dhatus to load so that we can set activeDhatu.
        this.readUrlState();
        this.loading = false;

        // Save important properties to the URL when they change.
        const watched = ['activeDhatu', 'activeNamadhatu', 'activeTab', 'sanadi', 'prayoga', 'upasarga', 'activePada', 'skipAtAgama', 'subantaStem'];
        this.$watch('script', () => {
            this.subantaRender();
            this.krdantaSubantaRender();
        });
        // A subanta that is open under the krdanta table would no longer match the table.
        this.$watch(() => [this.upasarga, this.sanadi, this.activeDhatu, this.activeTab], () => this.krdantaSubantaClose());
        this.$watch('skipCommonSutras', () => {
            this.subantaRender();
            this.krdantaSubantaRender();
        });
        watched.forEach(prop => {
            this.$watch(prop, () => this.updateUrlState());
        });

        this.sutras = await sutras;
        this.varttikas = await varttikas;
        this.dhatuGanaSutras = await dhatuGanaSutras;
        this.kaumudi = await kaumudi;
        this.linganushasanam = await linganushasanam;
        this.unadipatha = await unadipatha;
    },

    // Mutators

    // Load the application state from the URL, if applicable.
    readUrlState() {
        const params = new URLSearchParams(window.location.search);
        const dhatuCode = params.get(Params.Dhatu);
        const namadhatuCode = params.get(Params.Namadhatu);
        const tab = params.get(Params.Tab);
        const prayoga = params.get(Params.Prayoga);
        const upasarga = params.get(Params.Upasarga);
        const sanadi = params.get(Params.Sanadi);
        const activePada = params.get(Params.ActivePada);
        const skipAtAgama = params.get(Params.SkipAtAgama);
        const lisp = params.get(Params.Lisp);
        const lispz = params.get(Params.LispZ);
        const subantaStem = params.get(Params.SubantaStem);

        console.log(`realUrlState, prayoga=${prayoga}, upasarga=${upasarga}, sanadi=${sanadi},  dhatuCode=${dhatuCode}`);
        if (tab) {
            this.setTab(tab);
        }
        if (subantaStem && this.shabdas.some(x => x.key === subantaStem)) {
            this.subantaStem = subantaStem;
            this.subantaRender();
        }
        if (prayoga) {
            this.prayoga = parseInt(prayoga);
        }
        if (upasarga) {
            this.upasarga = upasarga;
        }
        if (skipAtAgama === "true") {
            this.skipAtAgama = true;
        }
        if (sanadi) {
            this.sanadi = sanadi;
        }
        if (dhatuCode) {
            this.setActiveDhatu(dhatuCode);
        }
        if (namadhatuCode) {
            this.setActiveNamadhatu(namadhatuCode);
        }
        if (activePada) {
            this.setActivePada(JSON.parse(activePada));
        }
        if (lispz) {
            // A compact link. If it was changed, say so and do not guess.
            const decoded = this.vidyut.decodeLisp(lispz);
            if (decoded.value !== null) {
                // Show it laid out, as if Format had been pressed. The text of a decoded link
                // is on one line.
                const shown = this.lispShow(decoded.value);
                this.lispInput = this.lispLayOut(shown) ?? shown;
                this.lispFitRows(this.lispInput);
                // Open the link at its results, not at the editor.
                this.evaluateLisp(true);
            } else {
                this.lispFormatError = 'Cannot open this link: ' + decoded.error + '.';
            }
        } else if (lisp) {
            this.lispInput = lisp;
            this.evaluateLisp();
        }
    },

    // Encode the current application state in the URL so that it can be
    // referenced later.
    updateUrlState() {
        const url = new URL(window.location.href);
        let dhatuCode = null;
        if (this.activeDhatu) {
            dhatuCode = this.activeDhatu.code;
        }
        setParam(url, Params.Dhatu, dhatuCode);
        setParam(url, Params.Namadhatu, this.activeNamadhatu ? this.activeNamadhatu.code : null);
        setParam(url, Params.Tab, this.activeTab);
        setParam(url, Params.SubantaStem, this.subantaStem);
        setParam(url, Params.Prayoga, this.prayoga);
        setParam(url, Params.Sanadi, this.sanadi);
        setParam(url, Params.Upasarga, this.upasarga);
        setParam(url, Params.SkipAtAgama, this.skipAtAgama);
        // The expression goes in the URL as a compact string. If it cannot be encoded (it has a
        // parenthesis too many, for example), the text itself goes there.
        const lispText = this.activeTab === 'advanced' ? this.lispInput.trim() : '';
        const lispz = lispText && this.vidyut ? this.vidyut.encodeLisp(this.lispToSlp1(lispText)) : null;
        setParam(url, Params.LispZ, lispz && lispz.value !== null ? lispz.value : null);
        setParam(url, Params.Lisp, lispText && !(lispz && lispz.value !== null) ? lispText : null);
        if (this.activePada) {
            setParam(url, Params.ActivePada, JSON.stringify(this.activePada));
        } else {
            setParam(url, Params.ActivePada, null);
        }

        console.log(`updateUrlState to: atagama = ${this.skipAtAgama} , href=`, url.href);
        history.replaceState(null, document.title, url.toString());
    },

    // Lisp expressions
    // ----------------

    // Converts Devanagari in `input` to SLP1. Other text is unchanged, so SLP1 and Devanagari can
    // be mixed.
    //
    // Sanscript leaves the Vedic accent marks alone, so convert the two that SLP1 has ourselves:
    // anudatta (U+0952) is `\` and svarita (U+0951) is `^`. ASCII passes through Sanscript as-is.
    lispToSlp1(input) {
        const digits = input.replace(/[\u0966-\u096F]/g, d => String(d.charCodeAt(0) - 0x0966));
        const accents = digits.replace(/\u0952/g, '\\').replace(/[\u0951\u1CE1]/g, '^');
        return accents.replace(/[\u0900-\u097F]+/g, run => Sanscript.t(run, 'devanagari', 'slp1'));
    },

    // Returns a message for the first character in the SLP1 text `slp1` that is not ASCII, or null.
    // Such a character would otherwise reach Rust and fail there.
    lispNonAscii(slp1) {
        for (const ch of slp1) {
            if (ch.codePointAt(0) > 127) {
                const hex = ch.codePointAt(0).toString(16).toUpperCase().padStart(4, '0');
                return `Unsupported character "${ch}" (U+${hex}). Use SLP1 or Devanagari. ` +
                    'Some marks, such as most Vedic tone marks, have no SLP1 equivalent.';
            }
        }
        return null;
    },

    // The suggestions at the caret of the expression editor.
    lispSuggestAt(textarea) {
        return suggest(textarea.value, textarea.selectionStart, {
            dhatus: this.dhatus,
            completions: this.lispCompletions || {},
            toSlp1: (s) => this.lispToSlp1(s),
        });
    },

    // One SLP1 word in Devanagari. Not `deva`, which writes the svarita for display only.
    // Sanscript writes `^` as U+1CE1, but `lispToSlp1` reads U+0951, so use that.
    lispWord(word) {
        return Sanscript.t(word, 'slp1_accented', 'devanagari').replace(/\u1CE1/g, '\u0951');
    },

    // Writes expression text (a suggestion's label, detail or insert) in the chosen script: in
    // Devanagari if that script is chosen, otherwise as it is, in SLP1. Parentheses, colons and
    // spaces stay, and so do `true` and `false`, which are not Sanskrit. `lispToSlp1` reverses
    // this when the expression is evaluated.
    lispShow(text) {
        if (!text || this.script !== 'devanagari') {
            return text;
        }
        return text
            .split(/([\s():]+)/)
            .map((word, i) => (i % 2 === 1 || word === 'true' || word === 'false' ? word : this.lispWord(word)))
            .join('');
    },

    // The text of the expression editor in pieces, so that a matching pair of parentheses can be
    // highlighted behind the text area.
    lispSegments() {
        return parenSegments(this.lispInput, this.lispCaret, (w) => this.lispToSlp1(w)).map((seg, i) => ({ ...seg, key: i }));
    },

    // Copies the scroll position of the text area to the highlight layer behind it.
    lispSyncScroll(textarea) {
        const layer = this.$refs.lispMirror;
        if (layer && textarea) {
            layer.scrollTop = textarea.scrollTop;
            layer.scrollLeft = textarea.scrollLeft;
        }
    },

    // Opens, updates or closes the suggestions pop-up. Call it when the text or the caret changes.
    lispUpdateSuggest(textarea) {
        if (textarea) {
            this.lispCaret = textarea.selectionStart;
        }
        if (!textarea || textarea.selectionStart !== textarea.selectionEnd) {
            this.lispCloseSuggest();
            return;
        }
        const result = this.lispSuggestAt(textarea);
        if (!result.items.length && !result.hint) {
            this.lispCloseSuggest();
            return;
        }
        const pos = caretPosition(textarea, result.range.start);
        this.lispSuggest = {
            open: true,
            items: result.items,
            active: 0,
            hint: result.hint,
            left: Math.max(0, pos.left),
            top: pos.top + pos.height,
            result,
        };
        this.lispRevealSuggestion();
    },

    // Scrolls the suggestions pop-up to the active suggestion. The first one also shows the heading
    // above it.
    lispRevealSuggestion() {
        this.$nextTick(() => {
            const menu = document.getElementById('lisp-suggestions');
            if (!menu) return;
            if (this.lispSuggest.active === 0) {
                menu.scrollTop = 0;
            } else {
                menu.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' });
            }
        });
    },

    lispCloseSuggest() {
        if (this.lispSuggest.open) {
            this.lispSuggest = { ...this.lispSuggest, open: false, items: [], hint: '' };
        }
    },

    // Handles a key in the expression editor. Returns nothing; it prevents the default action of
    // the keys that it uses.
    lispSuggestKey(event) {
        const textarea = event.target;
        const s = this.lispSuggest;
        if (event.key === ' ' && event.ctrlKey && !event.metaKey) {
            event.preventDefault();
            this.lispUpdateSuggest(textarea);
            return;
        }
        const plain = !event.ctrlKey && !event.metaKey && !event.altKey && !event.isComposing;
        const accepting = s.open && s.items.length;
        if (plain && event.key === 'Enter' && !accepting) {
            // Indent the new line by the depth of nesting.
            event.preventDefault();
            const out = newlineWithIndent(textarea.value, textarea.selectionStart, textarea.selectionEnd);
            this.lispEdit(textarea, textarea.selectionStart, textarea.selectionEnd, out.text.slice(textarea.selectionStart, out.cursor));
            return;
        }
        if (plain && event.key === ')' && textarea.selectionStart === textarea.selectionEnd) {
            // A `)` at the start of a line lines up with its `(`.
            const fix = closeParenIndent(textarea.value, textarea.selectionStart);
            if (fix) {
                event.preventDefault();
                this.lispEdit(textarea, fix.start, fix.end, fix.replacement);
                return;
            }
        }
        if (!s.open || event.ctrlKey || event.metaKey || event.altKey) {
            return;
        }
        if (event.key === 'ArrowDown' && s.items.length) {
            event.preventDefault();
            s.active = (s.active + 1) % s.items.length;
            this.lispRevealSuggestion();
        } else if (event.key === 'ArrowUp' && s.items.length) {
            event.preventDefault();
            s.active = (s.active - 1 + s.items.length) % s.items.length;
            this.lispRevealSuggestion();
        } else if ((event.key === 'Enter' || event.key === 'Tab') && s.items.length) {
            event.preventDefault();
            this.lispAccept(textarea, s.active);
        } else if (event.key === 'Escape') {
            event.preventDefault();
            this.lispCloseSuggest();
        }
    },

    // Returns `text` laid out in the chosen script (Devanagari or SLP1), or null if its parentheses
    // do not balance. The layout is worked out in SLP1, so that it does not depend on the script.
    lispLayOut(text) {
        const laidOut = formatLisp(this.lispToSlp1(text));
        return laidOut === null ? null : this.lispShow(laidOut);
    },

    // Grows the editor to show `text`, from LISP_MIN_ROWS up to LISP_MAX_ROWS lines.
    lispFitRows(text) {
        this.lispRows = Math.min(Math.max(text.split('\n').length, LISP_MIN_ROWS), LISP_MAX_ROWS);
    },

    // Lays out the whole expression in the editor. Text with unbalanced parentheses is left as it is.
    lispFormat() {
        const textarea = this.$refs.lispEditor;
        const out = this.lispLayOut(textarea.value);
        if (out === null) {
            this.lispFormatError = 'Cannot format: the parentheses do not balance.';
            return;
        }
        this.lispFormatError = '';
        if (out !== textarea.value) {
            this.lispEdit(textarea, 0, textarea.value.length, out);
        }
        this.lispFitRows(textarea.value);
        // Dragging the resize handle sets an inline height, which wins over `rows`. Drop it so that
        // Format fits the editor to the text again.
        textarea.style.height = '';
    },

    // Replaces `[start, end)` of the editor with `text`. This goes through the browser's editing
    // command when possible, so that undo still works.
    lispEdit(textarea, start, end, text) {
        textarea.focus();
        textarea.setSelectionRange(start, end);
        if (!document.execCommand('insertText', false, text)) {
            textarea.setRangeText(text, start, end, 'end');
            textarea.dispatchEvent(new Event('input', { bubbles: true }));
        }
    },

    // Inserts the `index`-th suggestion. The text area keeps the focus.
    lispAccept(textarea, index) {
        const item = this.lispSuggest.items[index];
        const result = this.lispSuggest.result;
        if (!item || !result) {
            return;
        }
        // What is inserted follows the script, as what is shown does.
        const shown = { ...item, insert: this.lispShow(item.insert) };
        if (item.afterClose) {
            shown.afterClose = this.lispShow(item.afterClose);
        }
        const out = applySuggestion(textarea.value, result, shown);
        this.lispInput = out.text;
        textarea.value = out.text;
        textarea.setSelectionRange(out.cursor, out.cursor);
        textarea.focus();
        this.lispCloseSuggest();
        // Offer the next slot right away.
        this.lispUpdateSuggest(textarea);
    },

    // Evaluates the expression in the text area and shows the result below it.
    // If `scroll` is true, moves the page to the results afterwards (for Evaluate and for a valid
    // compact link, not for the plain `lisp` parameter).
    evaluateLisp(scroll = false) {
        this.lispError = null;
        this.lispResult = null;
        this.lispActiveForm = null;
        const input = this.lispToSlp1(this.lispInput.trim());
        const nonAscii = this.lispNonAscii(input);
        if (nonAscii) {
            this.lispError = nonAscii;
        } else if (input) {
            try {
                const result = this.vidyut.evaluateLisp(input);
                if (result.error) {
                    this.lispError = result.error;
                } else {
                    this.lispResult = result;
                }
            } catch (e) {
                this.lispError = `Internal error while deriving this expression: ${e}`;
            }
        }
        this.updateUrlState();
        if (scroll) {
            this.lispScrollToResults();
        }
    },

    // Scrolls the results (or the error) into view and moves the focus to them, unless their top
    // is already in the upper part of the window.
    lispScrollToResults() {
        this.$nextTick(() => {
            const el = this.$refs.lispResults;
            if (!el) {
                return;
            }
            const top = el.getBoundingClientRect().top;
            if (top < 0 || top > window.innerHeight * 0.6) {
                el.scrollIntoView({ behavior: this.scrollBehavior(), block: 'start' });
            }
            el.focus({ preventScroll: true });
        });
    },

    // Goes back to the expression editor from the results.
    lispBackToTop() {
        const editor = this.$refs.lispEditor;
        editor.scrollIntoView({ behavior: this.scrollBehavior(), block: 'start' });
        editor.focus({ preventScroll: true });
    },

    // 'smooth', or 'auto' (a jump) for people who prefer reduced motion.
    scrollBehavior() {
        return window.matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth';
    },

    // Clears the text area and the result.
    clearLisp() {
        this.lispInput = '';
        this.lispActiveForm = null;
        this.lispCaret = 0;
        this.lispResult = null;
        this.lispError = null;
        this.updateUrlState();
    },

    // Shows the prakriya of a form of a table in place of the table.
    lispOpenForm(derivation) {
        if (!derivation) {
            return;
        }
        this.lispActiveForm = derivation;
        this.lispScrollToResults();
    },

    // Goes back from a form's prakriya to the table.
    lispCloseForm() {
        this.lispActiveForm = null;
    },

    // Returns `d` and the derivations of its bases, in the order that they enter the word, with the
    // bases of each base before it. Each has a `caption`.
    lispChain(d) {
        const part = (x, caption) => ({ caption, text: x.text, history: x.history, dhatus: x.dhatus || [] });
        const bases = (x) => (x.bases || []).flatMap(b => [...bases(b), part(b, 'Base: ' + this.deva(b.text))]);
        return [...bases(d), part(d, this.deva(d.text))];
    },

    // Set the active dhatu (and show its forms)
    setActiveDhatu(s) {
        this.activeDhatu = this.dhatus.find(d => d.code === s);
        console.log("activeDhatu:", this.activeDhatu);
        this.resetOpenSections();
        // Scroll position might be off if the user has scrolled far down the dhatu list.
        window.scrollTo({ top: 0 });
    },

    // Load the (optional) list of namadhatus.
    async loadNamadhatus() {
        try {
            const resp = await fetch("static/data/namadhatu.tsv");
            const namadhatu_text = await resp.text();
            if (!resp.ok) {
                console.warn(`Could not load namadhatu.tsv (HTTP ${resp.status}).`);
                this.namadhatuStatus = "missing";
                return;
            }
            this.namadhatus = parseNamadhatus(this.vidyut, namadhatu_text);
            this.namadhatuStatus = "ready";
        } catch (e) {
            console.warn("Could not load namadhatu.tsv.", e);
            this.namadhatuStatus = "missing";
        }
    },

    // Set the active namadhatu (and show its forms)
    setActiveNamadhatu(s) {
        this.activeNamadhatu = this.namadhatus.find(d => d.code === s) || null;
        console.log("activeNamadhatu:", this.activeNamadhatu);
        this.resetOpenSections();
        // Scroll position might be off if the user has scrolled far down the list.
        window.scrollTo({ top: 0 });
    },

    // Clear the active namadhatu (and show the full namadhatu list).
    clearActiveNamadhatu() {
        // As in `clearActiveDhatu`, clear the entry first.
        this.activeNamadhatu = null;
        this.sanadi = null;
        this.prayoga = null;
        this.skipAtAgama = false;
        this.clearActivePada();
    },

    // Opens the tinantas with only the default lakaras and closes the krdantas, as for a newly
    // chosen dhatu.
    resetOpenSections() {
        Object.assign(this, defaultOpenSections());
        this.krdantaSubantaClose();
        this.unadiReset();
    },

    // The subanta links of the krdanta `pada` of the krdanta table: `{ linga, forms, lisp }` for each
    // linga that suits its krt (none for an avyaya or an uRAdi). See `krdantaSubantaLinks`.
    krdantaLinks(pada) {
        if (!this.vidyut || pada.type !== 'krdanta') {
            return [];
        }
        // An uRAdi word has the lingas that its derivation set, and none if the linga is not known.
        const lingas = pada.args.unadi === undefined ? null : (pada.lingas || []);
        const key = JSON.stringify([pada.args, lingas]);
        let links = krdantaLinkCache.get(key);
        if (!links) {
            links = lingas !== null && lingas.length === 0
                ? []
                : krdantaSubantaLinks(this.vidyut, pada.args, lingas);
            if (krdantaLinkCache.size > 4000) {
                krdantaLinkCache.clear();
            }
            krdantaLinkCache.set(key, links);
        }
        return links;
    },

    // The krdantas of the row of `krt` of the krdanta table, in groups that share their links and show
    // each word once. See `groupKrdantas`.
    krdantaGroups(krt) {
        return groupKrdantas(krt.padas, pada => this.krdantaLinks(pada));
    },

    // Whether a subanta is open under the row of the krt `title` of the krdanta table.
    krdantaSubantaIn(title) {
        return this.krdantaSubanta !== null && this.krdantaSubanta.title === title;
    },

    // Whether the link of `form` is the one that is open.
    krdantaSubantaIs(title, padaIndex, link, form) {
        return this.krdantaSubantaIn(title)
            && this.krdantaSubanta.key === subantaLinkKey(title, padaIndex, link.linga, form);
    },

    // Opens the table of a subanta link under its row, or closes it if it is the open one.
    krdantaSubantaToggle(title, padaIndex, link, form) {
        if (this.krdantaSubantaIs(title, padaIndex, link, form)) {
            this.krdantaSubantaClose();
            return;
        }
        // A form of the row that is already open keeps its place under the row, so the panel is
        // not drawn again: its widget is given the new expression instead. For another row the
        // widget of the row that was open is made again when the new one is drawn.
        const sameRow = this.krdantaSubantaIn(title) && krdantaHandle !== null;
        if (!sameRow) {
            this.krdantaSubantaClose();
        }
        this.krdantaSubanta = {
            title,
            key: subantaLinkKey(title, padaIndex, link.linga, form),
            lisp: link.lisp,
        };
        if (sameRow) {
            this.krdantaSubantaRender();
        }
    },

    // Shows the open subanta in `container`, or in the widget that is open if there is no container.
    krdantaSubantaRender(container = null) {
        const open = this.krdantaSubanta;
        if (!open) {
            return;
        }
        const options = {
            lisp: open.lisp,
            script: this.subantaScript(),
            mainRules: this.skipCommonSutras,
        };
        if (container) {
            if (krdantaHandle) {
                krdantaHandle.destroy();
            }
            krdantaHandle = VidyutWidget.render(container, options);
        } else if (krdantaHandle) {
            krdantaHandle.update(options);
        }
    },

    // Closes the subanta that is open under the krdanta table.
    krdantaSubantaClose() {
        this.krdantaSubanta = null;
        if (krdantaHandle) {
            krdantaHandle.destroy();
            krdantaHandle = null;
        }
    },

    isLakaraOpen(key) {
        return this.openLakaras.includes(key);
    },

    setLakaraOpen(key, isOpen) {
        if (this.isLakaraOpen(key) !== isOpen) {
            this.openLakaras = withOpen(this.openLakaras, key, isOpen);
        }
    },

    // Returns the dhatu or namadhatu that is selected on the current tab, if any.
    currentEntry() {
        if (this.activeTab === 'dhatu') {
            return this.activeDhatu;
        } else if (this.activeTab === 'namadhatu') {
            return this.activeNamadhatu;
        }
        return null;
    },

    // Clear the active dhatu or namadhatu, depending on the current tab.
    clearActiveEntry() {
        if (this.activeTab === 'namadhatu') {
            this.clearActiveNamadhatu();
        } else {
            this.clearActiveDhatu();
        }
    },

    // Set the active pada (and show its prakriya)
    setActivePada(p) {
        this.activePada = p;
        this.dhatuPrakriya = this.createPrakriya();
        window.scrollTo({ top: 0 });
    },

    // Create the active pada (and show all forms for the dhatu)
    clearActivePada() {
        this.activePada = null;
        this.dhatuPrakriya = null;
    },

    // Clear the active dhatu (and show the full dhatu list).
    clearActiveDhatu() {
        // Breaks if we clear `activeDhatu` last -- not sure why. So, clear it first.
        this.activeDhatu = null;
        this.tinantas = null;
        this.sanadi = null;
        this.prayoga = null;
        this.skipAtAgama = false;
        this.clearActivePada();
    },

    // Loads the list of words of the Subantani tab.
    async loadShabdas() {
        try {
            const resp = await fetch("static/data/shabdapatha.tsv");
            if (!resp.ok) {
                console.warn(`Could not load shabdapatha.tsv (HTTP ${resp.status}).`);
                this.shabdaStatus = 'missing';
                return;
            }
            const { entries, warnings } = parseShabdas(await resp.text());
            warnings.forEach(w => console.warn(w));
            this.shabdaWarnings = warnings;
            this.shabdas = entries;
            this.shabdaStatus = 'ready';
        } catch (e) {
            console.warn("Could not load shabdapatha.tsv.", e);
            this.shabdaStatus = 'missing';
        }
    },

    // The words that match the query of the search box. It may be Devanagari, Harvard-Kyoto or SLP1,
    // and is looked for in the word, the linga and, from three characters, the arTa (which is in Devanagari).
    filteredShabdas() {
        return filterShabdas(this.shabdas, this.shabdaFilter, q => [
            Sanscript.t(q, 'devanagari', 'slp1'),
            Sanscript.t(q, 'hk', 'slp1'),
        ], q => [
            Sanscript.t(q, 'hk', 'devanagari'),
            Sanscript.t(q, 'slp1', 'devanagari'),
        ]);
    },

    // The arTa of an entry in the script that was chosen for the page.
    shabdaArtha(entry) {
        return Sanscript.t(entry.artha || '', 'devanagari', this.script);
    },

    // The widget's name for the page's script.
    subantaScript() {
        return this.script === 'devanagari' ? 'deva' : this.script;
    },

    // The chosen entry of `shabdas`, or undefined.
    subantaEntry() {
        return this.shabdas.find(x => x.key === this.subantaStem);
    },

    // The expression of the chosen word, laid out over several lines and in the page's script. An
    // expression whose parentheses do not balance is shown as it is.
    subantaExpression() {
        const entry = this.subantaEntry();
        if (!entry) {
            return '';
        }
        return this.lispLayOut(entry.lisp) ?? this.lispShow(entry.lisp);
    },

    // Chooses a word and shows its table.
    subantaPick(key) {
        this.subantaStem = key;
        this.subantaRender(true);
    },

    // Goes back from a word to the list.
    subantaClear() {
        this.subantaStem = null;
        if (subantaHandle) {
            subantaHandle.destroy();
            subantaHandle = null;
        }
    },

    // Shows the chosen word in the widget. If `reset` is true, shows the table even if a form was
    // open.
    subantaRender(reset = false) {
        const container = this.$refs.subantaWidget;
        const entry = this.subantaEntry();
        if (!container || !entry) {
            return;
        }
        // Choosing a form in the table opens its prakriya inside the widget, with a button back.
        const options = {
            lisp: entry.lisp,
            script: this.subantaScript(),
            // The "Main Sutras" box of the page.
            mainRules: this.skipCommonSutras,
            // The button back to the table sits beside the button of the word.
            backTarget: this.$refs.subantaBack,
            ...(reset ? { view: 'table' } : {}),
        };
        if (subantaHandle) {
            subantaHandle.update(options);
        } else {
            subantaHandle = VidyutWidget.render(container, options);
        }
    },

    // Set the app's active tab.
    setTab(s) {
        // Reset the prakriya so that we don't display a krt pratyaya for tin, etc.
        // The proper fix is to have separate prakriyas for each tab.
        this.clearActivePada();
        // The dhatu and namadhatu tabs share these options, which might not make sense for the
        // other kind of dhatu. So, reset them when moving between those two tabs.
        const kinds = ['dhatu', 'namadhatu'];
        if (kinds.includes(this.activeTab) && kinds.includes(s) && this.activeTab !== s) {
            this.sanadi = null;
            this.upasarga = null;
            this.prayoga = null;
            this.skipAtAgama = false;
        }
        this.activeTab = s;
    },

    // Computed properties

    tab(s) {
        if (s === this.activeTab) {
            return "font-bold p-2 bg-vt-card-head-bg rounded text-vt-card-head-fg";
        } else {
            return "p-2 rounded hover:bg-vt-tab-hover";
        }
    },

    /**
     * The dhatus that match the user's query, best matches first, as `{ dhatu, field }`. `field`
     * says which part matched (see `FIELD`), so that the list can mark it. The query may be
     * Devanagari, SLP1, HK, IAST or ITRANS, or a code such as `1.1`.
     */
    dhatuResults() {
        // The list is read several times for each key press, so keep the last answer.
        const key = `${this.dhatus.length}:${this.dhatuFilter}`;
        if (this._dhatuResultsKey !== key) {
            this._dhatuResultsKey = key;
            this._dhatuResults = searchDhatus(this.dhatus, this.dhatuFilter, Sanscript);
        }
        return this._dhatuResults;
    },

    /** The line under the dhatu search box: how many dhatus match. */
    dhatuSummary() {
        return resultSummary(this.dhatuResults().length, this.dhatus.length, this.dhatuFilter);
    },

    /** Whether the dhatu search matched `field` (see `FIELD`) of the result `r`. */
    dhatuMatched(r, field) {
        return r.field === field;
    },

    /** A filtered list of namadhatus according to a user query. */
    filteredNamadhatus() {
        if (this.namadhatuFilter !== null) {
            const slpQuery = Sanscript.t(this.namadhatuFilter, 'devanagari', 'slp1');
            const hkQuery = Sanscript.t(this.namadhatuFilter, 'hk', 'slp1');
            return this.namadhatus.filter(d =>
                d.code.includes(slpQuery)
                || d.pratipadikaNoSvaras.includes(slpQuery)
                || d.artha.includes(slpQuery)
                || d.normalDhatu.includes(slpQuery)
                || d.pratipadikaNoSvaras.includes(hkQuery)
                || d.artha.includes(hkQuery)
                || d.normalDhatu.includes(hkQuery)
            );
        } else {
            return this.namadhatus;
        }
    },

    display_dhatu_form(lakara) {
        console.log("lakara =", lakara);
        return (['luN', 'laN'].includes(this.to_slp1(lakara)) && this.skipAtAgama ? this.deva('mA') : "");
    },
    createPrakriya() {
        if (!this.activePada) {
            return null;
        }

        const pada = this.activePada;
        let target_text = pada.text;
        let allPrakriyas = [];
        if (pada.type === "tinanta") {
            if (this.skipAtAgama) {
                // Undo the mA before attempting the prakriya
                target_text = pada.text.replace("mA ", "").replace(" sma ", "").replace("[sma] ","");
                console.log("target_text =", target_text);
                // pada.text = target_text;
            }
            allPrakriyas = this.vidyut.deriveTinantas(pada.args);
        } else if (pada.type === "krdanta") {
            allPrakriyas = this.vidyut.deriveKrdantas(pada.args);
        }

        const found = allPrakriyas.find((p) => p.text === target_text);
        return found && { ...found, history: withElidedYan(found.history) };
    },

    // Render the given SLP1 text in Devanagari.
    deva(s) {
        return Sanscript.t(fixSvaras(s), 'slp1_accented', this.script);
    },
    // Render a vigraha-vakya in Devanagari. A word with several forms is written
    // `( form1 / form2 )`. The `/` is a svara mark in `slp1_accented`, so it is kept out of the
    // transliteration: each piece between the ` / ` marks is transliterated by itself.
    devaVigraha(s) {
        return s.split(' / ').map(piece => this.deva(piece)).join(' / ');
    },
    deva_bare(s) {
        return Sanscript.t(s, 'slp1_accented', this.script);
    },
    to_slp1(s) {
        return Sanscript.t(removeSlpSvaras(s), this.script, 'slp1');
    },

    // Render the given SLP1 text in Devanagari without svara marks.
    devaNoSvara(s) {
        return Sanscript.t(removeSlpSvaras(s), 'slp1', this.script);
    },

    renderStepRule(rule) {
        let text = '';
        let annotated_text = 'missing';
        switch (rule.source) {
            case "ashtadhyayi":
                text = this.devaNoSvara(this.sutras[rule.code] || "");
                annotated_text = text;
                break;
            case "kaumudi":
                text = this.devaNoSvara(this.kaumudi[rule.code] || "");
                annotated_text = `<span class="text-vt-src-green">${text}</span>`;
                break;
            case "varttika":
                text = this.devaNoSvara(this.varttikas[rule.code] || "");
                annotated_text = `<span class="text-vt-src-green">${text}</span>`;
                break;
            case "dhatupatha":
                text = this.devaNoSvara(this.dhatuGanaSutras[rule.code] || "");
                annotated_text = `<span class="text-vt-src-orange">${text}</span>`;
                break;
            case "linganushasanam":
                text = this.devaNoSvara(this.linganushasanam[rule.code] || "");
                annotated_text = `<span class="text-vt-src-orange">${text}</span>`;
                break;
            case "unadi":
                text = this.devaNoSvara(this.unadipatha[rule.code.split(":")[0]] || "");
                annotated_text = `<span class="text-vt-src-orange">${text}</span>`;
                break;
            case "anyatra":
                text = this.devaNoSvara(rule.code.split(",")[1] || "");
                annotated_text = `<span class="text-vt-src-orange">${text}</span>`;
                break;
        }
        return annotated_text;
    },

    renderStepRuleLinkText(rule) {
        let prefix = "";
        if (rule.code === "    ") { // For debug statements in prakriya
            return "👀 source";
        } else if (rule.source === "varttika") {
            prefix = "vArttika ";
        } else if (rule.source === "kaumudi") {
            prefix = "kOmudI ";
        } else if (rule.source === "unadi") {
            prefix = "uRAdi ";
        } else if (rule.source === "linganushasanam") {
            prefix = "liNgA ";
        } else if (rule.source === "dhatupatha") {
            prefix = "DAtupAWa ";
        } else if (rule.source === "phit") {
            prefix = "Piw ";
        } else if (rule.source === "anyatra") {
            prefix = rule.code.split(",")[0];
        }

        const text = (rule.source === "anyatra") ? prefix : prefix + rule.code;
        return this.devaNoSvara(text).replaceAll('।', '.')
    },

    renderStepRuleLink(step) {
        let rule = step.rule
        if (rule.code === "    ") { // For debug statements in prakriya
            let x = parseStepText(step.result[0].text);
            if (!x) {
                return '/vidyut-prakriya/src'
            } else {
                let text = x.text.split("---")
                return `/${x.filename}#:~:text=${text[0]}`
            }
        }
        let linkurl = "https://ashtadhyayi.com/"
        switch (rule.source) {
            case "ashtadhyayi":
            case "varttika":
                return `${linkurl}sutraani/${rule.code}`;
            case "kaumudi":
                return `${linkurl}sutraani/sk${rule.code}`;
            case "unadi":
                return `${linkurl}unaadi/?scroll=unaadi-${codeToNumber(rule.code)}`;
            case "dhatupatha":
                return `${linkurl}dhatu/${rule.code}`;
            case "linganushasanam":
                return `${linkurl}linganushasanam?scroll=linganushasanam-${rule.code}`;
            case "anyatra":
                return `${rule.code.split(",")[2]}`;
        }
        return linkurl;
    },

    entryString(entries) {
        let str = entries.map(x => x.text).join(', ');
        return this.devaNoSvara(str);
    },

    lakaraClass(title) {
        this.to_slp1(title)
    },

    // True if no term of the step differs from the previous step (in text or in tags). A term that
    // the step elided is not in `step.result`, so `anyChanged` counts it.
    stepHasNoChange(step) {
        return !step.anyChanged;
    },

    // The classes of a step in the Advanced tab. It hides a step that changed no term, as well as
    // the steps that `stepClasses` hides, except the sutras in `ALWAYS_SHOWN_SUTRAS` and the steps
    // of an `anyatra` rule. Debug lines (no rule code) are left to `skipCommonSutras`.
    lispStepClasses(step) {
        const code = step.rule.code.trim();
        const hide = code !== '' && !isAlwaysShownStep(step, ALWAYS_SHOWN_SUTRAS) && this.stepHasNoChange(step);
        return withArthaHighlight(step, hide ? ['hidden'] : this.stepClasses(step));
    },

    // The tooltip of a highlighted step, which names the arTa, or `null` for other steps.
    arthaTitle(step) {
        return step.taddhitaArtha ? `${this.deva('arTa')}: ${this.deva(step.taddhitaArtha)}` : null;
    },

    // The rows of a part's table in the Advanced tab: each step, whether a blank row goes before
    // it, the text of that row, and the dhatus (with their arthas) that are shown before it. See
    // `stepRows` in lisp-steps.js. A samasa that was derived on its own (a member of the word)
    // names itself in the row that follows it.
    lispStepRows(part) {
        return stepRows(
            part.history,
            part.dhatus,
            step => this.lispStepClasses(step).includes('hidden'),
            text => this.deva(text),
        );
    },

    stepClasses(step) {
        const code = step.rule.code;
        if (code.trim() === "" && this.skipCommonSutras) {
            // Don't print debug messages
            return ["hidden"];
        }
        let minor = new Set(["1.1.37","1.1.51", "1.3.1", "1.3.2", "1.3.3", "1.3.4", "1.3.5", "1.3.6", "1.3.7", "1.3.8", "1.3.9", "1.2.45", "3.4.114", "1.1.43",
            "1.4.58", "1.4.59", "1.4.60", "1.4.80", "6.1.4", "6.1.5", "8.4.68", "3.4.113", "2.3.48", "1.4.17", "2.3.49", "2.4.82", "1.4.7",
        ]);
        let samjna = new Set (["1.2.46", "1.4.14", "3.1.32"]);
        let reversible = new Set(["7.2.67"])
        if (minor.has(code)) {
            if (this.skipCommonSutras) {
                return ["hidden"];
            } else {
                return ["opacity-40"];
            }
        } else if (samjna.has(code)) {
            return ["[&>td:nth-child(2)]:text-vt-samjna-text", "[&>td:nth-child(2)]:font-semibold", "[&>td:nth-child(2)]:border-l-[3px]", "[&>td:nth-child(2)]:border-l-vt-samjna-rail"];
        } else if (reversible.has(code)) {
            return ["[&>td:nth-child(2)]:text-vt-reversible-text", "[&>td:nth-child(2)]:font-semibold", "[&>td:nth-child(2)]:border-l-[3px]", "[&>td:nth-child(2)]:border-l-vt-reversible-rail"];
        } else {
            return [];
        }
    },

    renderStepResult(step) {
        // The html of one term, with its samjnas.
        const termHtml = term => {
            if (term.text.length === 0) {
                return elidedHtml(term, t => this.devaNoSvara(t)) + samjnaHtml(term, name => this.devaNoSvara(name));
            }
            let text = this.devaNoSvara(term.text);
            if (term.wasChanged) {
                text = `<span class="text-vt-changed">${text}</span>`
            }
            if (step.rule.code.trim() === "") {
                let x= parseStepText(term.text)
                if (!x) {
                    text = `<span class="text-vt-number-link">${term.text}</span>`
                } else {
                    text = `<span class="text-vt-info">${x.text} ${x.supporting_info}</span>`
                }
            }
            return text + samjnaHtml(term, name => this.devaNoSvara(name));
        };
        // Traditional prakriyas leave out elided terms, so show one only when it is elided or gains
        // a samjna. A term and its Aadesha share a box; the groups are joined by a plus.
        const plus = '<span class="text-xs text-vt-plus" style="margin: 0 var(--vt-plus-gap, .3em)">+</span>';
        // Square brackets enclose the abhyasta terms. They go outside a box, not within it.
        const terms = termsToShow(step);
        const spans = abhyastaSpans(terms);
        const bracket = (text, side) => `<span class="vt-abhyasta-bracket text-vt-plus" style="margin-${side}: .15em" title="abhyasta">${text}</span>`;
        const boxed = group => {
            const parts = group.map(termHtml);
            if (group.length === 1) {
                return parts[0];
            }
            return '<span class="vt-aadesha-box" style="display: inline-block; border: 1px solid var(--vt-box, #94a3b8); border-radius: .3rem; padding: 0 .35em">'
                + parts.map((html, k) => k === 0 ? html : (boxSeparator(group[k - 1], group[k]) === 'dot'
                    ? '<span class="text-vt-faint" style="margin: 0 .2em" aria-hidden="true">\u00b7</span>'
                    : '<span style="margin-left: .35em"></span>') + html).join('') + '</span>';
        };
        return termGroups(terms).map(group => (spans.some(s => group.includes(s.first)) ? bracket('[', 'right') : '')
            + boxed(group)
            + (spans.some(s => group.includes(s.last)) ? bracket(']', 'left') : '')).join(plus);
    },

    /// Create all tinantas allowed by the given `args`.
    createTinantaParadigm({dhatu, lakara, prayoga, pada}) {
        let purushas = Object.values(Purusha).filter(Number.isInteger);
        let vacanas = Object.values(Vacana).filter(Number.isInteger);
        if (+prayoga === Prayoga.Bhave) {
            // BAve takes only praTama puruza and ekavacana.
            purushas = purushas.slice(0, 1);
            vacanas = vacanas.slice(0, 1);
        }
        let skipAtAgama = this.skipAtAgama;
        let paradigm = [];
        let lakaraAtAgama = [Lakara.Lun, Lakara.Lan].includes(+lakara);
        let includeSma = [Lakara.Lan].includes(+lakara);
        for (const purusha in purushas) {
            let row = [];
            for (const vacana in vacanas) {
                const args = {
                    dhatu,
                    lakara,
                    prayoga,
                    purusha,
                    vacana,
                    skipAtAgama,
                    pada,
                };
                let prakriyas = this.vidyut.deriveTinantas(args);

                let cell = [];
                let seen = new Set();
                prakriyas.forEach((p) => {
                    if (seen.has(p.text)) {
                        return;
                    }
                    seen.add(p.text);
                    cell.push({
                        text: lakaraAtAgama && skipAtAgama ? "mA " + (includeSma ? " sma " : "[sma] ")  + p.text : p.text,
                        type: "tinanta",
                        args
                    });
                });

                if (cell.length === 0) {
                    return [];
                }

                row.push(cell);
            }
            paradigm.push(row);
        }

        return paradigm;
    },

    // Get a nice human-readable name for the given lakara.
    getLakaraTitle(value) {
        const mapping = {
            "Lat": "law",
            "Lit": "liw",
            "Lut": "luw",
            "Lrt": "lfw",
            "Let": "lew",
            "Lot": "low",
            "Lan": "laN",
            "VidhiLin": "viDi-liN",
            "AshirLin": "ASIr-liN",
            "Lun": "luN",
            "Lrn": "lfN",
        };
        const text = mapping[Lakara[value]];
        return this.deva(text);
    },

    /// Creates the dhatu argument for vidyut-prakriya from a dhatu or namadhatu entry.
    buildDhatuArgs(entry, prefixes, sanadi) {
        if (entry.kind === "nama") {
            return {
                pratipadika: { basic: entry.pratipadika },
                namaSanadi: entry.namaSanadi === null ? null : Sanadi[entry.namaSanadi],
                prefixes,
                sanadi,
            };
        }
        return {
            aupadeshika: entry.aupadeshika,
            gana: entry.gana,
            antargana: entry.antargana,
            prefixes,
            sanadi,
        };
    },

    /// Creates a grid of krdantas to show for a specific dhatu.
    // The dhatu arguments of the current entry, with the chosen upasarga and sanadi, or `null`.
    currentDhatuArgs() {
        const entry = this.currentEntry();
        if (!entry) {
            return null;
        }
        const prefixes = this.upasarga ? splitIfComma(this.upasarga) : [];
        const sanadi = this.sanadi ? splitIfComma(this.sanadi).map(sanadi => Sanadi[sanadi]) : [];
        return this.buildDhatuArgs(entry, prefixes, sanadi);
    },

    // The padas of `dhatu` with the krt `krt`. Satf and SAnac also have their karmaRi and lfw forms.
    krdantaPadas(dhatu, krt) {
        const args = { dhatu, krt };
        let allArgs = [args];
        if (krt == Krt.Satf || krt == Krt.SAnac) {
            allArgs = allArgs.concat([
                { ...args, prayoga: Prayoga.Karmani, lakara: Lakara.Lat },
                { ...args, prayoga: Prayoga.Kartari, lakara: Lakara.Lrt },
                { ...args, prayoga: Prayoga.Karmani, lakara: Lakara.Lrt },
            ]);
        }
        return allArgs.flatMap(args => this.vidyut.deriveKrdantas(args).map(p => ({
            text: p.text,
            type: "krdanta",
            args,
        })));
    },

    // Every krdanta of the current entry, one row for each krt that has a form.
    createKrdantas() {
        const dhatu = this.currentDhatuArgs();
        if (!dhatu) {
            return [];
        }
        const krts = Object.values(Krt).filter(Number.isInteger);
        return krts
            .map(krt => ({ title: Krt[krt], padas: this.krdantaPadas(dhatu, krt) }))
            .filter(row => row.padas.length !== 0);
    },

    // A few krdantas of the current entry, shown while the krdanta table is closed. Only the krts
    // that they come from are derived.
    createKrdantaPreview() {
        const dhatu = this.currentDhatuArgs();
        if (!dhatu) {
            return [];
        }
        const all = Object.values(Krt).filter(Number.isInteger).map(krt => Krt[krt]);
        return krdantaPreview(name => this.krdantaPadas(dhatu, Krt[name]), PREVIEW_KRTS, all);
    },

    // The padas of `dhatu` with the uRAdi pratyaya `name` (an `Unadi` name), each text once. Each has
    // the `lingas` that all of the derivations set (empty if the linga is not known, as for most
    // uRAdi words) and the `sutra` of the uRAdi that made it.
    unadiPadas(dhatu, name) {
        const args = { dhatu, unadi: Unadi[name] };
        const prakriyas = this.vidyut.deriveKrdantas(args);
        let lingas = null;
        for (const p of prakriyas) {
            const own = p.lingas || [];
            lingas = lingas === null ? own : lingas.filter(x => own.includes(x));
        }
        const sutraOf = p => {
            const step = p.history.find(h => h.rule.source === 'unadi');
            return step ? step.rule.code.split(':')[0] : null;
        };
        const seen = new Set();
        const padas = [];
        for (const p of prakriyas) {
            if (!seen.has(p.text)) {
                seen.add(p.text);
                padas.push({ text: p.text, type: "krdanta", args, lingas: lingas || [], sutra: sutraOf(p) });
            }
        }
        return padas;
    },

    // The row of the uRAdi table for the pratyaya `name`, or `null` if it makes no form.
    unadiRow(dhatu, name) {
        const padas = this.unadiPadas(dhatu, name);
        if (padas.length === 0) {
            return null;
        }
        const sutras = [...new Set(padas.map(p => p.sutra).filter(x => x))];
        return { title: unadiLabel(name), sutras, padas };
    },

    // Starts the run that fills the uRAdi table if the dhatu arguments changed since the last one. It
    // tries every uRAdi pratyaya, a few at a time, so that the spinner shows and the rows appear
    // as they are found. Called from an effect of the open section, so it also runs again when
    // the dhatu, the upasarga or the sanadi change.
    unadiEnsure() {
        const dhatu = this.currentDhatuArgs();
        const key = JSON.stringify(dhatu);
        if (!dhatu || key === unadiLoadedKey || !this.vidyut) {
            return;
        }
        unadiLoadedKey = key;
        const run = ++unadiRun;
        this.krdantaSubantaClose();
        const all = Object.values(Unadi).filter(Number.isInteger).map(x => Unadi[x]);
        const names = orderUnadis(all);
        this.unadiRows = [];
        this.unadiStatus = 'loading';
        this.unadiDone = 0;
        this.unadiTotal = names.length;
        deriveInBatches({
            names,
            rowOf: name => this.unadiRow(dhatu, name),
            onProgress: (rows, done) => {
                this.unadiRows = rows;
                this.unadiDone = done;
            },
            isStale: () => run !== unadiRun,
        }).then(finished => {
            if (finished) {
                this.unadiStatus = 'done';
            }
        });
    },

    // Drops the uRAdi table and any run that is filling it.
    unadiReset() {
        unadiRun++;
        unadiLoadedKey = null;
        this.unadiRows = [];
        this.unadiStatus = 'idle';
        this.unadiDone = 0;
        this.unadiTotal = 0;
    },

    // A few uRAdis of the current entry, shown while the uRAdi table is closed.
    createUnadiPreview() {
        const dhatu = this.currentDhatuArgs();
        if (!dhatu) {
            return [];
        }
        return krdantaPreview(name => this.unadiPadas(dhatu, name), UNADI_PRATYAYAS, []);
    },

    // The lakaras of the Dhatu tab, in order, without their forms: the `Lakara` value, its name
    // (`key`), and its title.
    lakaraList() {
        return Object.values(Lakara).filter(Number.isInteger).map(lakara => ({
            value: lakara,
            key: Lakara[lakara],
            title: this.getLakaraTitle(lakara),
        }));
    },

    // Whether the forms of `la` (from `lakaraList`) have the At-Agama that mA-yoga removes.
    isAtAgamaLakara(la) {
        return ['Lun', 'Lan'].includes(la.key) && this.skipAtAgama;
    },

    // The tables of the forms of the lakara `lakara` for the current entry: one for parasmaipada
    // and one for Atmanepada, each only if it has forms. Each has the `DhatuPada` name (`pada`),
    // its label (in SLP1), and its rows.
    tinantaTables(lakara) {
        const dhatu = this.currentDhatuArgs();
        if (!dhatu) {
            return [];
        }
        const prayoga = this.prayoga !== null ? this.prayoga : Prayoga.Kartari;
        return Object.values(DhatuPada)
            .filter(Number.isInteger)
            .map(pada => ({
                pada: DhatuPada[pada],
                label: PADA_LABELS[DhatuPada[pada]],
                rows: this.createTinantaParadigm({ dhatu, lakara, prayoga, pada }),
            }))
            .filter(table => table.rows.length !== 0);
    },

    // The classes of a lakara's `<details>` (see `lakaraClass`).
    lakaraClass(la) {
        return lakaraClass(this.isAtAgamaLakara(la));
    },

    // The classes of the card of a table from `tinantaTables` of the lakara `la`, of its title
    // bar, of its table and of a cell (see `tinantaTableClass`).
    tinantaTableClass(table, la) {
        return tinantaTableClass(table.pada, this.isAtAgamaLakara(la));
    },
    tinantaHeadClass(table, la) {
        return tinantaHeadClass(table.pada, this.isAtAgamaLakara(la));
    },
    tinantaTableOnly: TINANTA_TABLE,
    tinantaCell: TINANTA_CELL,

    // Goes to the next look: system, light, dark. The choice is remembered.
    cycleTheme() {
        this.themeMode = nextMode(this.themeMode);
        saveMode(getStorage(window), this.themeMode);
        applyMode(document, this.themeMode);
    },

    // The words for the button of the look.
    themeLabel() {
        return THEME_LABELS[this.themeMode] ?? THEME_LABELS.system;
    },

    // Keeps `--vt-sticky-top` the height of the sticky row of tabs, so that the sticky header of
    // a dhatu sits just below it, even when the options wrap onto a second line.
    watchStickyOffset() {
        const row = document.getElementById('sticky-row');
        if (!row) {
            return;
        }
        const set = () => document.documentElement.style.setProperty('--vt-sticky-top', row.offsetHeight + 'px');
        set();
        if (window.ResizeObserver) {
            new ResizeObserver(set).observe(row);
        }
    },
});

window.Lakara = Lakara;
window.Prayoga = Prayoga;
window.Sanadi = Sanadi;

// Initialize the app.
window.addEventListener('alpine:init', () => {
    Alpine.data("app", App)
});
