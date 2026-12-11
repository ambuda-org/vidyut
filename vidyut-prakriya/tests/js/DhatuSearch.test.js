import { describe, expect, it } from "vitest";
import { FIELD, TIER, bareForm, parseCodeQuery, queryCandidates, resultSummary, searchDhatus } from "../../www/static/dhatu-search.js";

// A small stand-in for Sanscript. It knows only the spellings that these tests use.
const TABLE = {
    "hk:bhU": "BU",
    "iast:bhū": "BU",
    "itrans:bhU": "BU",
    "devanagari:भू": "BU",
    "hk:gam": "gam",
    "iast:gam": "gam",
    "itrans:gam": "gam",
};
const sanscript = { t: (text, from) => TABLE[`${from}:${text}`] ?? text };

const dhatu = (code, aupadeshika, normalDhatu, artha) => ({
    code,
    aupadeshika,
    aupadeshikaNoSvaras: aupadeshika.replaceAll(/[\^\\]/g, ""),
    normalDhatu,
    artha,
});
const DHATUS = [
    dhatu("01.0001", "BU", "BU", "sattAyAm"),
    dhatu("01.0002", "eDa~\\", "eD", "vfdDO"),
    dhatu("01.0003", "agi~", "ag", "gatO"),
    dhatu("01.0004", "ga\\mx~", "gam", "gatO"),
    dhatu("01.0005", "sagam", "sagam", "gamane"),
    dhatu("02.0001", "ad", "ad", "Bakzaje"),
    dhatu("kaRqvAdi-1", "kaRqUY", "", "gAtraviGarzaRe"),
];
const codes = (rs) => rs.map((r) => r.dhatu.code);

describe("bareForm", () => {
    it("drops the it-marks and accents", () => {
        expect(bareForm("eDa~\\")).toBe("eDa");
        expect(bareForm("ga\\mx~")).toBe("gamx");
        expect(bareForm("BU")).toBe("BU");
    });
});

describe("queryCandidates", () => {
    it("has one SLP1 spelling for a Devanagari query", () => {
        expect(queryCandidates("भू", sanscript)).toEqual(["BU"]);
    });

    it("tries SLP1 as typed, then Harvard-Kyoto, IAST and ITRANS, without repeats", () => {
        expect(queryCandidates("BU", sanscript)).toEqual(["BU"]);
        expect(queryCandidates("bhU", sanscript)).toEqual(["bhU", "BU"]);
        expect(queryCandidates("bhū", sanscript)).toEqual(["bhū", "BU"]);
    });

    it("has nothing for an empty query", () => {
        expect(queryCandidates("  ", sanscript)).toEqual([]);
    });
});

describe("parseCodeQuery", () => {
    it("reads short and long codes", () => {
        expect(parseCodeQuery("1.1")).toEqual({ gana: 1, index: 1 });
        expect(parseCodeQuery("01.0001")).toEqual({ gana: 1, index: 1 });
        expect(parseCodeQuery("1.0001")).toEqual({ gana: 1, index: 1 });
        expect(parseCodeQuery(" 10.12 ")).toEqual({ gana: 10, index: 12 });
    });

    it("reads a gana with a trailing dot", () => {
        expect(parseCodeQuery("6.")).toEqual({ gana: 6, index: null });
    });

    it("is null for a word or a bare number", () => {
        expect(parseCodeQuery("BU")).toBeNull();
        expect(parseCodeQuery("12")).toBeNull();
        expect(parseCodeQuery("1.a")).toBeNull();
    });
});

describe("searchDhatus", () => {
    it("matches every dhatu for an empty query", () => {
        expect(searchDhatus(DHATUS, "", sanscript)).toHaveLength(DHATUS.length);
        expect(searchDhatus(DHATUS, null, sanscript)).toHaveLength(DHATUS.length);
    });

    it("lists the exact dhatu first, then prefixes, then substrings", () => {
        const rs = searchDhatus(DHATUS, "gam", sanscript);
        // `gam` is exact for ga\mx~ (by its normal form). `sagam` only contains it.
        expect(codes(rs)).toEqual(["01.0004", "01.0005"]);
        expect(rs[0].tier).toBe(TIER.Exact);
        expect(rs[1].tier).toBe(TIER.Substring);
    });

    it("keeps dhatupatha order within a tier", () => {
        const rs = searchDhatus(DHATUS, "a", sanscript);
        const tiers = rs.map((r) => r.tier);
        expect(tiers).toEqual([...tiers].sort((a, b) => a - b));
        const prefixes = rs.filter((r) => r.tier === TIER.Prefix).map((r) => r.dhatu.code);
        expect(prefixes).toEqual([...prefixes].sort());
    });

    it("finds a dhatu by Devanagari, SLP1, Harvard-Kyoto and IAST", () => {
        for (const q of ["भू", "BU", "bhU", "bhū"]) {
            const rs = searchDhatus(DHATUS, q, sanscript);
            expect(rs[0].dhatu.code).toBe("01.0001");
            expect(rs[0].tier).toBe(TIER.Exact);
        }
    });

    it("matches a dhatu typed with its it-marks", () => {
        expect(codes(searchDhatus(DHATUS, "eDa~", sanscript))).toEqual(["01.0002"]);
    });

    it("says which field matched", () => {
        expect(searchDhatus(DHATUS, "vfdDO", sanscript)[0].field).toBe(FIELD.Artha);
        expect(searchDhatus(DHATUS, "eD", sanscript)[0].field).toBe(FIELD.Dhatu);
    });

    it("finds a dhatu by its short code", () => {
        for (const q of ["1.1", "01.0001", "1.0001"]) {
            const rs = searchDhatus(DHATUS, q, sanscript);
            expect(codes(rs)).toEqual(["01.0001"]);
            expect(rs[0].field).toBe(FIELD.Code);
        }
        expect(codes(searchDhatus(DHATUS, "2.1", sanscript))).toEqual(["02.0001"]);
    });

    it("lists a whole gana for `N.`", () => {
        expect(codes(searchDhatus(DHATUS, "1.", sanscript))).toEqual([
            "01.0001", "01.0002", "01.0003", "01.0004", "01.0005",
        ]);
    });

    it("has no matches for a code that is not there", () => {
        expect(searchDhatus(DHATUS, "3.1", sanscript)).toEqual([]);
    });

    it("has no matches for a word that is not there", () => {
        expect(searchDhatus(DHATUS, "zzz", sanscript)).toEqual([]);
    });
});

describe("resultSummary", () => {
    it("gives the total for an empty query", () => {
        expect(resultSummary(7, 7, "")).toBe("7 dhatus");
        expect(resultSummary(7, 7, null)).toBe("7 dhatus");
    });

    it("gives the count of matches", () => {
        expect(resultSummary(2, 7, "gam")).toBe("2 of 7 dhatus");
    });

    it("says when nothing matches", () => {
        expect(resultSummary(0, 7, " zzz ")).toBe('No dhatus match "zzz"');
    });
});
