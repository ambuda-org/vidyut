// The subantas of a krdanta, for the krdanta table of the Dhatu tab: beside each krdanta word, the
// first case, singular words in the lingas that suit its krt (puM, strI, napuMsaka). Choosing one
// shows its table in the widget.
//
// A krt that makes avyayas, such as ktvA, has no lingas, and neither does an uRAdi pratyaya: the
// lingas of an uRAdi word are the ones that its own derivation set (`WebPrakriya.lingas`), and a
// word with none has no links. The lingas of the other krts come from Rust (`Vidyut.krdantaLingas`): ktin gives only strI (3.3.94),
// lyuw only napuMsaka (3.3.115), and any other krt gives all three.

import { Linga, Vacana, Vibhakti } from "./vidyut-prakriya.js";

// The lingas, as the expression writes them, with the `Linga` of the engine.
const LINGAS = { puM: Linga.Pum, strI: Linga.Stri, napuMsaka: Linga.Napumsaka };

/**
 * Returns the subanta links of a krdanta. `args` is what `Vidyut.deriveKrdantas` takes: `dhatu`
 * and `krt` (or `unadi`), and for Satf and SAnac also `lakara` and `prayoga`.
 *
 * Each link is `{ linga, forms, lisp }`: the name of the linga, the texts of the first case
 * singular (a strI of Satf has two, `tudatI` and `tudantI`), and the expression
 * `(sup (:kft ...) LINGA)` for the widget. The result is empty if the krdanta has no lingas.
 *
 * `lingas` (names such as `puM`) replaces the lingas that Rust gives for the krt. An uRAdi
 * krdanta has none from its krt, so the page passes the lingas that its derivation set, and an
 * empty list for a word whose linga is not known: such a word has no links.
 */
export function krdantaSubantaLinks(vidyut, args, lingas = null) {
    const links = [];
    for (const linga of lingas ?? vidyut.krdantaLingas(args)) {
        const lisp = vidyut.krdantaSubantaLisp(args, linga);
        if (!lisp) {
            continue;
        }
        const forms = vidyut.deriveSubantas({
            pratipadika: { krdanta: args },
            linga: LINGAS[linga],
            vibhakti: Vibhakti.Prathama,
            vacana: Vacana.Eka,
        }).map(p => p.text);
        const unique = [...new Set(forms)];
        if (unique.length !== 0) {
            links.push({ linga, forms: unique, lisp });
        }
    }
    return links;
}

/**
 * The key of a form link in a table: the krdanta's own position (`row`, `pada`) with the linga and
 * the form, so that the page can tell which link is open.
 */
export function subantaLinkKey(row, pada, linga, form) {
    return [row, pada, linga, form].join('|');
}

/**
 * Groups the krdantas of one krt for the table, so that no word is shown twice. Krdantas whose
 * subanta links are the same share one group: the same krdanta can come from two sets of arguments
 * (Satf and SAnac with other lakAras and prayogas give the same words), and two spellings of one
 * word (`BAvizyamARa` and `BavizyamARa`) have the same subantas, since a derivation gives both.
 *
 * `padas` are the krdantas of the krt (each with `text`), and `linksOf(pada)` returns the links of
 * one (see `krdantaSubantaLinks`). Each group is `{ padas, links }`: the krdantas, each text once
 * and in order, and the links, which are shown once. A krdanta with no links is a group of its own
 * if its text is new.
 */
export function groupKrdantas(padas, linksOf) {
    const groups = [];
    const bySignature = new Map();
    const seen = new Set();
    for (const pada of padas) {
        if (seen.has(pada.text)) {
            continue;
        }
        seen.add(pada.text);
        const links = linksOf(pada);
        const signature = JSON.stringify(links.map(l => [l.linga, l.forms]));
        // Without links there is nothing to compare, so such a krdanta stays by itself.
        const group = links.length === 0 ? undefined : bySignature.get(signature);
        if (group) {
            group.padas.push(pada);
        } else {
            const created = { padas: [pada], links };
            groups.push(created);
            if (links.length !== 0) {
                bySignature.set(signature, created);
            }
        }
    }
    return groups;
}
