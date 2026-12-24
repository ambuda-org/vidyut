// The rows of a prakriya table in the Advanced tab.

/**
 * Sutras that the Advanced tab shows even when they change nothing. It also shows every step whose
 * rule comes from `anyatra` (a source cited by free text), whatever its code.
 */
export const ALWAYS_SHOWN_SUTRAS = new Set([
  "1.3.72", "1.2.46", "1.4.14", "5.4.156",
  // dvigu: these only add tags
  "2.1.51", "2.4.1", "2.4.17", "4.1.21.1", "4.1.21.2",
  // sic-vrddhi: these block or allow vrddhi, and may change nothing
  "7.2.4", "7.2.5", "7.2.6",
  // blocks the shortening of 1.2.48 (bahuSreyasI), and changes nothing
  "1.2.48.1",
]);

/**
 * Returns whether the Advanced tab shows `step` even when it changes no term: a sutra in
 * `alwaysShownSutras`, any step of an `anyatra` rule (a source cited by free text, so its code
 * cannot be listed), or a step that applied an accepted optional rule (`isChoice`).
 */
export function isAlwaysShownStep(step, alwaysShownSutras) {
  return alwaysShownSutras.has(step.rule.code.trim()) || step.rule.source === "anyatra" || step.isChoice === true;
}

/**
 * Returns `classes` with the highlight of a step that added a taddhita by a sutra or varttika that
 * applies in a particular sense (`taddhitaArtha`). Such a step is never hidden. Other steps keep `classes`.
 */
export function withArthaHighlight(step, classes) {
  if (!step.taddhitaArtha) {
    return classes;
  }
  return [...classes.filter(c => c !== "hidden" && !c.startsWith("bg-")), "bg-vt-artha-row"];
}

/**
 * Returns the index of the first step of `history` that has a term with the text `upadesha`, or
 * `-1` if no step has one.
 */
export function firstStepWith(history, upadesha) {
    return history.findIndex(step => step.result.some(term => term.text === upadesha));
}

/**
 * Returns `history` with the `yaN` that was elided by luk (2.4.74) still shown, as ∅, in the steps
 * up to the dvitva that it causes (6.1.9, by 1.1.62 pratyayalopa pratyayalakzaRam). This is the
 * order of yaN-luk. Elsewhere the history is returned as it is: where `yaN` is elided after dvitva
 * (as before `ac`), it is still there for 6.1.9.
 */
export function withElidedYan(history) {
    const luk = history.findIndex(step => step.rule.code === "2.4.74");
    const dvitva = history.findIndex((step, i) => i > luk && step.rule.code === "6.1.9");
    if (luk < 0 || dvitva < 0) {
        return history;
    }

    const isYan = e => e.elidedText === "ya";
    const fromElided = (history[luk].elided || []).find(isYan);
    const position = fromElided ? fromElided.position : history[luk].result.findIndex(isYan);
    const yan = fromElided || history[luk].result[position];
    if (!yan) {
        return history;
    }

    const isLuk = t => t.text === "" && (t.samjnas || []).includes("luk");
    return history.map((step, i) => {
        if (i <= luk || i > dvitva) {
            return step;
        }
        // A derivation of the Dhatu tab keeps the elided term in `result`. One of the Advanced tab
        // leaves it out, so put it after the dhatu.
        if (step.result.some(isLuk)) {
            return { ...step, result: step.result.map(t => isLuk(t) ? { ...t, keepElided: true } : t) };
        }
        const afterDhatu = step.result.reduce((p, t, j) => (t.samjnas || []).includes("DAtu") ? j + 1 : p, position);
        const entry = { position: afterDhatu, text: "", samjnas: yan.samjnas, keepElided: true };
        return { ...step, elided: [...(step.elided || []), entry] };
    });
}

/**
 * Returns the rows of a table: each step, whether a blank row goes before it, the text of that
 * row, and the dhatus that are shown before it.
 *
 * A blank row separates the fragments of a word that were derived on their own (a krdanta or a
 * taddhitanta). It goes before the first row shown after the fragment starts or ends, and never at
 * the top of a table.
 *
 * Each dhatu in `dhatus` (objects with an `upadesha` and an `artha`) is shown once, before the
 * first step that has it. The dhatu is shown even if that step is hidden, and comes after the
 * blank row, if any.
 *
 * `isHidden(step)` says whether a step is hidden. `labelOf(text)` renders the text of a finished
 * base for the blank row.
 *
 * The step of a row can have the elided `yaN` added to it: see `withElidedYan`.
 */
export function stepRows(history, dhatus, isHidden, labelOf) {
    const dhatuAt = new Map();
    for (const d of dhatus || []) {
        // A dhatu that no step has (this should not happen) is shown before the first step.
        const i = Math.max(firstStepWith(history, d.upadesha), 0);
        dhatuAt.set(i, [...(dhatuAt.get(i) || []), d]);
    }

    let shown = false;
    let pending = false;
    let label = '';
    return withElidedYan(history).map((step, i) => {
        pending = pending || !!step.fragmentStart || !!step.finishedBase;
        label = step.finishedBase ? 'Base: ' + labelOf(step.finishedBase) : label;
        const here = dhatuAt.get(i) || [];
        if (here.length === 0 && isHidden(step)) {
            return { step, breakBefore: false, breakLabel: '', dhatus: [] };
        }
        const breakBefore = shown && pending;
        const breakLabel = breakBefore ? label : '';
        shown = true;
        pending = false;
        label = '';
        return { step, breakBefore, breakLabel, dhatus: here };
    });
}

/**
 * Returns the HTML that goes after a term of a step: a small superscript button with the number of
 * samjnas and it-markers of the term, and the hidden list that the button opens (see
 * `toggleSamjnas`). A name that the step added is red, like a changed term, and a name that the
 * step removed is red and struck through. Returns `''` for a term with nothing to list.
 *
 * `labelOf` converts an SLP1 name to the script of the page.
 */
export function samjnaHtml(term, labelOf) {
    const current = term.samjnas || [];
    const added = new Set(term.addedSamjnas || []);
    const removed = term.removedSamjnas || [];
    if (current.length === 0 && removed.length === 0) {
        return '';
    }

    const span = (className, name) => `<span class="${className}">${labelOf(name)}</span>`;
    const items = current
        .map(name => span(added.has(name) ? 'text-vt-changed' : 'text-vt-muted', name))
        .concat(removed.map(name => span('text-vt-changed line-through', name)));
    return '<button type="button" class="samjna-toggle align-super text-[10px] text-vt-link hover:underline px-1"'
        + ` title="Samjnas" aria-expanded="false">${current.length}</button>`
        + `<span class="samjna-list align-super text-xs" hidden>[${items.join(' · ')}]</span>`;
}

/**
 * Returns the terms of `step` to show, in order. A term with text is shown. An elided term has the
 * text `''` and is shown only if the step elided it (`elidedText` is the text that it had) or added
 * a samjna to it. Such a term is either in
 * `step.result` or, in the Advanced tab, in `step.elided` with its place among the terms of
 * `step.result`.
 */
export function termsToShow(step) {
    const elided = step.elided || [];
    const at = i => elided.filter(e => e.position === i).map(e => ({ ...e, text: '', wasChanged: true }));
    const terms = step.result.flatMap((term, i) => {
        const shown = term.text !== '' || !!term.elidedText || !!term.keepElided || (term.addedSamjnas || []).length > 0;
        return [...at(i), ...(shown ? [term] : [])];
    });
    return terms.concat(at(step.result.length));
}

/** The most terms that a display puts in one box. */
export const MAX_GROUP = 3;

/**
 * Groups the `terms` of a step for display. A term with `joins: "previous"` (an Aadesha such as
 * `uva~N`, or an Agama after its host) joins the group of the term before it. A term with
 * `joins: "next"` (a wit Agama such as `iw`) joins the group of the term after it. A group never
 * has more than MAX_GROUP terms. A display boxes a group of several terms and puts a plus between
 * groups.
 */
export function termGroups(terms) {
    const groups = [];
    let open = false; // whether the term before was a "next" term waiting for its host
    terms.forEach((term) => {
        const last = groups[groups.length - 1];
        const fits = last !== undefined && last.length < MAX_GROUP;
        if (fits && (open || term.joins === "previous")) {
            last.push(term);
        } else {
            groups.push([term]);
        }
        open = term.joins === "next";
    });
    return groups;
}

/**
 * What goes between two terms that share a box: `"dot"` if either is an Agama, so that the Agama
 * stands apart from its host, and `"gap"` otherwise (an Aadesha sits close to its term).
 */
export function boxSeparator(before, after) {
    return before.isAgama || after.isAgama ? "dot" : "gap";
}

/**
 * Returns the runs of `terms` that have the abhyasta samjna, each as `{ first, last }`. A display
 * puts "[" before `first` and "]" after `last`; the two are the same term if the run is one term
 * (such as `jAgf`, by 6.1.6).
 *
 * A term without the samjna ends a run, so that two dvitvas are bracketed apart (such as those of
 * san and of the anuprayoga in pratIzizAmbaBUva, which have `Am` between them). The exceptions are
 * an Agama (such as the `ru~k` of an abhyasa) and an elided term, which stay inside a run that goes
 * on after them.
 */
export function abhyastaSpans(terms) {
    const spans = [];
    let open = null; // the run that the next abhyasta term would extend
    terms.forEach((term) => {
        if ((term.samjnas || []).includes("aByasta")) {
            if (open) {
                open.last = term;
            } else {
                open = { first: term, last: term };
                spans.push(open);
            }
        } else if (!term.isAgama && term.text !== "") {
            open = null;
        }
    });
    return spans;
}

/**
 * Returns the HTML that stands for the elided `term`: the text that it had, struck through, if this
 * step elided it, and a mark otherwise. `labelOf` converts SLP1 text to the script of the page.
 */
export function elidedHtml(term, labelOf) {
    return term.elidedText
        ? `<span class="text-vt-changed line-through" title="Elided term">${labelOf(term.elidedText)}</span>`
        : '<span class="text-vt-faint" title="Elided term">∅</span>';
}

/** Opens or closes the list of samjnas that follows `button`. */
export function toggleSamjnas(button) {
    const list = button.nextElementSibling;
    list.hidden = !list.hidden;
    button.setAttribute('aria-expanded', String(!list.hidden));
}
