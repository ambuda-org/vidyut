// Helpers for the forms of a dhatu (the Dhatu and Namadhatu tabs). They are kept out of the app
// module, which loads wasm, so that tests can import them.

/** The lakaras (by their `Lakara` name) that are open when a dhatu is chosen. */
export const DEFAULT_OPEN_LAKARAS = ["Lat"];

/**
 * The open sections of a newly chosen dhatu: the tinantas, with only the lakaras of
 * `DEFAULT_OPEN_LAKARAS`, and not the krdantas. `openLakaras` is kept apart from `tinantasOpen`, so
 * that closing and reopening the tinantas keeps the lakaras that were open.
 */
export function defaultOpenSections() {
  return { tinantasOpen: true, openLakaras: [...DEFAULT_OPEN_LAKARAS], krdantasOpen: false };
}

/** The krts (by their `Krt` name) whose forms preview the krdantas, before any other krt. */
export const PREVIEW_KRTS = ["tavyat", "anIyar", "kta", "ktavatu", "Satf", "SAnac"];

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
