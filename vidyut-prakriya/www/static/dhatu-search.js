// Search of the Dhatu tab. It lives apart from the app module, which loads wasm, so that tests can
// import it.
//
// A dhatu is `{ code, aupadeshika, aupadeshikaNoSvaras, normalDhatu, artha }`, all in SLP1. The
// query may be Devanagari, SLP1, Harvard-Kyoto, IAST or ITRANS, or a code such as `1.1`.

/** The tiers of a match, best first. A lower tier is listed before a higher one. */
export const TIER = { Exact: 0, Prefix: 1, Substring: 2, Artha: 3 };

/** Which part of a dhatu matched. */
export const FIELD = { Code: "code", Dhatu: "dhatu", Artha: "artha" };

/** A dhatu without its it-marks and accents: `eDa~\` is `eDa`, and `ga\mx~` is `gamx`. */
export function bareForm(s) {
    return s.replaceAll(/[~\\^/]/g, "");
}

/**
 * Returns the SLP1 spellings that a query might mean, without repeats. A Devanagari query has one.
 * Any other query is tried as SLP1 as typed, then as Harvard-Kyoto, IAST and ITRANS.
 *
 * `sanscript` is the Sanscript library, whose `t(text, from, to)` converts text.
 */
export function queryCandidates(query, sanscript) {
    const q = query.trim();
    if (q === "") return [];
    const out = [];
    const add = (s) => {
        if (s !== "" && !out.includes(s)) out.push(s);
    };
    if (/[ऀ-ॿ]/.test(q)) {
        add(sanscript.t(q, "devanagari", "slp1"));
    } else {
        add(q);
        for (const scheme of ["hk", "iast", "itrans"]) {
            add(sanscript.t(q, scheme, "slp1"));
        }
    }
    return out;
}

/**
 * Reads a query such as `1.1`, `01.0001`, `1.0001` or `6.` as a dhatu code. Returns
 * `{ gana, index }`, where `index` is null if only a gana was given, or null if `query` is not a
 * code.
 */
export function parseCodeQuery(query) {
    const m = /^(\d{1,2})\.(\d{0,4})$/.exec(query.trim());
    if (!m) return null;
    return { gana: parseInt(m[1], 10), index: m[2] === "" ? null : parseInt(m[2], 10) };
}

/** Returns the gana and index of a code such as `01.0001`, or null (`kaRqvAdi-1`). */
function codeParts(code) {
    const m = /^(\d{2})\.(\d{4})$/.exec(code);
    return m ? { gana: parseInt(m[1], 10), index: parseInt(m[2], 10) } : null;
}

/** The best match of `dhatu` for one SLP1 candidate, as `{ tier, field }`, or null. */
function matchOne(dhatu, c) {
    const forms = [bareForm(dhatu.aupadeshika), dhatu.normalDhatu];
    if (forms.some((f) => f === c)) return { tier: TIER.Exact, field: FIELD.Dhatu };
    if (forms.some((f) => f.startsWith(c))) return { tier: TIER.Prefix, field: FIELD.Dhatu };
    if (forms.some((f) => f.includes(c)) || dhatu.aupadeshikaNoSvaras.includes(c)) {
        return { tier: TIER.Substring, field: FIELD.Dhatu };
    }
    if (dhatu.artha.includes(c)) return { tier: TIER.Artha, field: FIELD.Artha };
    return null;
}

/**
 * Returns the dhatus that match `query`, as `{ dhatu, tier, field }`, best matches first and
 * otherwise in the order of `dhatus`. An empty query matches every dhatu, with a null field.
 */
export function searchDhatus(dhatus, query, sanscript) {
    const q = query === null || query === undefined ? "" : query.trim();
    if (q === "") {
        return dhatus.map((dhatu) => ({ dhatu, tier: TIER.Substring, field: null }));
    }

    const results = [];
    const wanted = parseCodeQuery(q);
    if (wanted) {
        for (const dhatu of dhatus) {
            const parts = codeParts(dhatu.code);
            if (!parts || parts.gana !== wanted.gana) continue;
            if (wanted.index === null) {
                results.push({ dhatu, tier: TIER.Prefix, field: FIELD.Code });
            } else if (parts.index === wanted.index) {
                results.push({ dhatu, tier: TIER.Exact, field: FIELD.Code });
            }
        }
        return results;
    }

    const candidates = queryCandidates(q, sanscript);
    for (const dhatu of dhatus) {
        let best = null;
        for (const c of candidates) {
            const m = matchOne(dhatu, c);
            if (m && (best === null || m.tier < best.tier)) best = m;
        }
        if (best) results.push({ dhatu, ...best });
    }
    // `sort` is stable, so equal tiers keep the order of `dhatus`.
    return results.sort((a, b) => a.tier - b.tier);
}

/** The line under the search box, in English: how many dhatus match. */
export function resultSummary(shown, total, query) {
    if (query === null || query === undefined || query.trim() === "") return `${total} dhatus`;
    if (shown === 0) return `No dhatus match "${query.trim()}"`;
    return `${shown} of ${total} dhatus`;
}
