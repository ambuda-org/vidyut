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

// The tint of the table of each `DhatuPada`, so that the two tables of a lakara are easy to tell
// apart. A lakara whose forms take mA-yoga is amber instead.
const PADA_TINTS = {
  Parasmaipada: "bg-vt-para-bg border-vt-para-line",
  Atmanepada: "bg-vt-atma-bg border-vt-atma-line",
};
const AT_AGAMA_TINT = "bg-vt-amber-bg border-vt-amber-line-strong";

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

/** The classes of the table of the forms of `pada` (a `DhatuPada` name) of a lakara. */
export function tinantaTableClass(pada, atAgama) {
  const tint = atAgama ? AT_AGAMA_TINT : PADA_TINTS[pada] || "bg-vt-surface border-vt-line";
  return `w-full text-left table-fixed text-xl border rounded-lg shadow-[var(--vt-shadow)] border-separate border-spacing-0 ${tint}`;
}
