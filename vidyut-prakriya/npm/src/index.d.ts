// Types of the Node.js API of vidyut-prakriya. Sanskrit text is in SLP1, except as `toDevanagari`
// and `toSlp1` say.
import type {
    Antargana, BaseKrt, DhatuPada, Gana, Lakara, Linga, Prayoga, Purusha, Sanadi, Taddhita, Unadi,
    Vacana, Vibhakti,
} from "../pkg/vidyut_prakriya.js";

export {
    Antargana, BaseKrt as Krt, DhatuPada, Gana, Lakara, Linga, Prayoga, Purusha, Sanadi, Taddhita,
    Unadi, Vacana, Vibhakti,
} from "../pkg/vidyut_prakriya.js";

// Arguments
// ---------

export interface MulaDhatu {
    aupadeshika: string;
    gana: Gana;
    antargana?: Antargana | null;
    sanadi?: Sanadi[];
    prefixes?: string[];
}

export interface NamaDhatu {
    /** For `krdanta`, pass the result of `createWasmKrdanta`. */
    pratipadika: { basic: string } | { nyap: string } | { krdanta: WasmKrdanta };
    /** The sanadi that follows the pratipadika. If missing, the rules in 3.1 choose it. */
    namaSanadi?: Sanadi | null;
    sanadi?: Sanadi[];
    prefixes?: string[];
}

export type Dhatu = MulaDhatu | NamaDhatu;

/** An opaque value made by `createWasmKrdanta`. */
export type WasmKrdanta = Record<string, unknown>;

export interface Upapada {
    stem: string;
    linga?: Linga;
    vibhakti?: Vibhakti;
    vacana?: Vacana;
}

export interface KrdantaArgs {
    dhatu: Dhatu;
    /** One of `krt` and `unadi` is required. */
    krt?: BaseKrt | null;
    unadi?: Unadi | null;
    /** Only for Satf and SAnac. */
    lakara?: Lakara | null;
    /** Only for Satf and SAnac. */
    prayoga?: Prayoga | null;
    upapada?: Upapada | null;
}

export interface TinantaArgs {
    dhatu: Dhatu;
    lakara: Lakara;
    prayoga: Prayoga;
    purusha: Purusha;
    vacana: Vacana;
    pada?: DhatuPada | null;
    skipAtAgama?: boolean;
}

export type StriStem = { basic: string } | { krdanta: KrdantaArgs };
export type TaddhitaStem = StriStem | { nyap: string };
export type Pratipadika = TaddhitaStem | { taddhitanta: { stem: string; taddhita: Taddhita } };

export interface SubantaArgs {
    pratipadika: Pratipadika;
    linga: Linga;
    vibhakti: Vibhakti;
    vacana: Vacana;
}

export interface TaddhitantaArgs {
    pratipadika: TaddhitaStem;
    taddhita: Taddhita;
}

// Results
// -------

export type RuleSource =
    | "ashtadhyayi" | "varttika" | "dhatupatha" | "kashika" | "linganushasanam" | "kaumudi"
    | "unadi" | "phit" | "anyatra";

export interface Rule {
    source: RuleSource;
    code: string;
}

export interface Term {
    text: string;
    wasChanged: boolean;
    joins?: "previous" | "next";
    isAgama?: boolean;
    samjnas?: string[];
    addedSamjnas?: string[];
    removedSamjnas?: string[];
    elidedText?: string;
}

export interface ElidedTerm {
    position: number;
    samjnas: string[];
    addedSamjnas: string[];
    removedSamjnas: string[];
    elidedText?: string;
}

export interface Step {
    rule: Rule;
    result: Term[];
    elided?: ElidedTerm[];
    anyChanged: boolean;
    isChoice: boolean;
    fragmentStart: boolean;
    finishedBase?: string;
    taddhitaArtha?: string;
}

export interface Prakriya {
    text: string;
    history: Step[];
}

export interface Derivation extends Prakriya {
    bases: Derivation[];
    dhatus: { upadesha: string; artha: string }[];
}

export interface Table {
    rowLabels: string[];
    colLabels: string[];
    cells: string[][][];
    derivations: Derivation[][][];
}

export interface Section {
    heading?: string;
    kind: "table" | "derivations";
    table?: Table;
    derivations: Derivation[];
}

export interface Block {
    title?: string;
    sections: Section[];
}

export interface Evaluation {
    error?: string;
    warnings: string[];
    blocks: Block[];
    vigraha: { samasa: string[]; vigrahas: string[]; linga: string }[];
}

export interface WordSutra {
    word: string;
    sutra: string;
}

export interface Completions {
    krts: string[];
    taddhitas: string[];
    lakaras: string[];
    prayogas: string[];
    purushas: string[];
    vacanas: string[];
    vibhaktis: string[];
    lingas: string[];
    ganas: string[];
    antarganas: string[];
    sanadis: string[];
    namaSanadis: string[];
    samasaTypes: string[];
    krtArthas: string[];
    taddhitaArthas: string[];
    dhatuArthas: string[];
    striArthas: string[];
    samasaArthas: string[];
    gatiPadas: WordSutra[];
    qacKrWords: WordSutra[];
    taddhitaArthaSutras: WordSutra[];
}

export interface CodecResult {
    value: string | null;
    error: string | null;
}

// API
// ---

export function initWasm(): Promise<void>;
export function createWasmKrdanta(args: KrdantaArgs): WasmKrdanta;
export function dataPath(name: string): string;
export function loadBundledData(vidyut: Vidyut): boolean;
export function ruleText(rule: Rule): string | null;
/** Converts SLP1 text to Devanagari. */
export function toDevanagari(text: string): string;
/** Converts Devanagari text to SLP1. ASCII characters are kept as they are. */
export function toSlp1(text: string): string;

export class Vidyut {
    constructor();
    logger: CircularBufferLogger;

    deriveDhatus(dhatu: Dhatu): Prakriya[];
    deriveTinantas(args: TinantaArgs): Prakriya[];
    deriveSubantas(args: SubantaArgs): Prakriya[];
    deriveKrdantas(args: KrdantaArgs): Prakriya[];
    deriveTaddhitantas(args: TaddhitantaArgs): Prakriya[];
    deriveStryantas(stem: StriStem): Prakriya[];
    krdantaLingas(args: KrdantaArgs): ("puM" | "strI" | "napuMsaka")[];
    krdantaSubantaLisp(args: KrdantaArgs, linga: string): string | null;

    loadDhatupatha(tsv: string): boolean;
    evaluateLisp(input: string): Evaluation;
    lispCompletions(): Completions;
    encodeLisp(expression: string): CodecResult;
    decodeLisp(encoded: string): CodecResult;

    /** Writes the steps of `prakriyas` to `logger` and returns them as text. */
    logPrakriya(prakriyas: Prakriya[]): string;
}

export class CircularBufferLogger {
    constructor(minLevel?: "debug" | "info" | "warn" | "error", maxSize?: number);
    setMinLevel(level: string): void;
    log(level: string, message: string): void;
    debug(message: string): void;
    info(message: string): void;
    warn(message: string): void;
    error(message: string): void;
    getLogs(): { timestamp: string; level: string; message: string }[];
    getLogsAsText(): string;
    clear(): void;
}
