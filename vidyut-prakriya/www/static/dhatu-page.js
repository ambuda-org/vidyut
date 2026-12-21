// Helpers for the forms of a dhatu (the Dhatu and Namadhatu tabs). They are kept out of the app
// module, which loads wasm, so that tests can import them.

/** The lakaras (by their `Lakara` name) that are open when a dhatu is chosen. */
export const DEFAULT_OPEN_LAKARAS = ["Lat"];

/**
 * The open sections of a newly chosen dhatu: the tinantas, with only the lakaras of
 * `DEFAULT_OPEN_LAKARAS`, and not the krdantas or the uRAdis. `openLakaras` is kept apart from `tinantasOpen`, so
 * that closing and reopening the tinantas keeps the lakaras that were open.
 */
export function defaultOpenSections() {
  return { tinantasOpen: true, openLakaras: [...DEFAULT_OPEN_LAKARAS], krdantasOpen: false, unadisOpen: false };
}

/** The krts (by their `Krt` name) whose forms preview the krdantas, before any other krt. */
export const PREVIEW_KRTS = ["tavyat", "anIyar", "kta", "ktavatu", "Satf", "SAnac"];

/**
 * The uRAdi pratyayas (by their `Unadi` name) of the uRAdi section, in order. asun, manin, in and
 * zwran apply to any dhatu; the others only to the dhatus that their sutras list.
 */
export const UNADI_PRATYAYAS = ["uR", "asun", "manin", "in_", "zwran", "u", "kvin", "qa", "tun"];

/**
 * The names of every uRAdi pratyaya, in the order of the uRAdi table: the pratyayas of
 * `UNADI_PRATYAYAS` first, then the others in the order of `all` (the `Unadi` names). A name of
 * `UNADI_PRATYAYAS` that is not in `all` is left out.
 */
export function orderUnadis(all, preferred = UNADI_PRATYAYAS) {
  const known = new Set(all);
  const first = preferred.filter((name) => known.has(name));
  const rest = all.filter((name) => !preferred.includes(name));
  return [...first, ...rest];
}

/**
 * Builds the rows of a table by trying each of `names` in turn, a few at a time, so that a page can
 * paint (a spinner, the rows so far) while a long run goes on.
 *
 * `rowOf(name)` returns the row of `name`, or `null` if it has none. After each batch of
 * `batchSize` names, `onProgress(rows, done, total)` gets all the rows so far (a new list each
 * time), and then `pause()` is awaited, which lets the page paint. It is also awaited once before
 * the first batch. If `isStale()` returns true after a pause, the run stops and `false` is
 * returned, without any more calls to `onProgress`. Otherwise the result is `true`.
 */
export async function deriveInBatches({
  names,
  rowOf,
  onProgress,
  isStale = () => false,
  batchSize = 20,
  pause = () => new Promise((resolve) => setTimeout(resolve, 0)),
}) {
  const rows = [];
  await pause();
  if (isStale()) {
    return false;
  }
  for (let start = 0; start < names.length; start += batchSize) {
    for (const name of names.slice(start, start + batchSize)) {
      const row = rowOf(name);
      if (row) {
        rows.push(row);
      }
    }
    onProgress([...rows], Math.min(start + batchSize, names.length), names.length);
    await pause();
    if (isStale()) {
      return false;
    }
  }
  return true;
}

/** The label (in SLP1) of the uRAdi pratyaya `name`: its `Unadi` name without a trailing `_`. */
export function unadiLabel(name) {
  return name.replace(/_$/, "");
}

/**
 * Returns up to `n` padas that preview the krdantas: the first form of each krt in `preferred`,
 * then of each other krt in `all`, in order. `formsOf(name)` returns the padas of the krt with that
 * name, each with a `text`. It is called only until there are `n` padas, so only those krts are
 * derived. A text that is already in the preview is not repeated.
 */
export function krdantaPreview(formsOf, preferred, all, n = 5) {
  const names = [...preferred, ...all.filter((name) => !preferred.includes(name))];
  const seen = new Set();
  const ret = [];
  for (const name of names) {
    if (ret.length >= n) {
      break;
    }
    const pada = formsOf(name).find((p) => p.text && !seen.has(p.text));
    if (pada) {
      seen.add(pada.text);
      ret.push(pada);
    }
  }
  return ret;
}

/** Returns the list `open` with `key` in it if `isOpen` and without it otherwise. */
export function withOpen(open, key, isOpen) {
  const rest = open.filter((k) => k !== key);
  return isOpen ? [...rest, key] : rest;
}

/** The label (in SLP1) of the table of each `DhatuPada`. */
export const PADA_LABELS = { Parasmaipada: "parasmEpadam", Atmanepada: "Atmanepadam" };

// The title bar of both tables of a lakara is the same tan: the pada is named in its text, and the
// tables stand in two columns. A lakara whose forms take mA-yoga is amber instead.
const HEAD = "bg-vt-card-head-bg";
const AT_AGAMA_HEAD = "bg-vt-amber-line";

/**
 * The classes of a lakara's `<details>`: a soft pill while it is closed, and a full row with no
 * pill while it is open. `atAgama` is whether the lakara is highlighted for mA-yoga.
 */
export function lakaraClass(atAgama) {
  const tint = atAgama
    ? "border-vt-amber-line bg-vt-amber-bg hover:bg-vt-amber-hover"
    : "border-vt-pill-line bg-vt-pill-bg hover:bg-vt-pill-hover";
  return `group rounded-full border px-3 ${tint} open:basis-full open:rounded-none open:border-0 open:bg-transparent open:px-0`;
}

// The thin line on top of a card: blue for parasmaipada, green for Atmanepada. A lakara of
// mA-yoga keeps its amber one.
const TOP_LINES = {
  Parasmaipada: "border-t-vt-pada-para-accent",
  Atmanepada: "border-t-vt-pada-atma-accent",
};
const top = (pada, atAgama) => (atAgama ? "border-t-vt-amber-line-strong" : TOP_LINES[pada] || "border-t-vt-line");

/**
 * The classes of the card (a title bar and a table) of the forms of `pada` (a `DhatuPada` name) of
 * a lakara.
 */
export function tinantaTableClass(pada, atAgama) {
  const line = atAgama ? "border-vt-amber-line-strong" : "border-vt-line";
  return `overflow-hidden rounded-lg border border-t-[3px] bg-vt-cell-bg shadow-[var(--vt-shadow)] ${line} ${top(pada, atAgama)}`;
}

/** The classes of the title bar of that card. */
export function tinantaHeadClass(pada, atAgama) {
  const tint = atAgama ? AT_AGAMA_HEAD : HEAD;
  return `px-2 py-1 text-center text-base font-medium text-vt-card-head-fg ${tint}`;
}

/** The classes of the table of the forms inside that card. */
export const TINANTA_TABLE = "w-full table-fixed text-left text-lg";

/** The classes of a cell of that table. */
export const TINANTA_CELL = "border-t border-vt-line px-2 py-1";
