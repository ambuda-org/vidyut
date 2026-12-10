// The choice of the demo page between a light and a dark look, kept apart from the page so that
// tests can run it. The choice is `system` (follow the browser's setting, the default), `light` or
// `dark`. `light` and `dark` are the `data-theme` attribute of <html>, which vidyut-theme.css and
// the widget read; `system` removes it. The choice is kept in localStorage.

export const THEME_KEY = "vidyut-theme";
export const THEME_MODES = ["system", "light", "dark"];

/**
 * The script in the <head> of index.html and of expression_help.html. It sets the attribute before the
 * page is drawn, so that a dark choice does not flash light. Keep it in step with `applyMode`.
 */
export const THEME_BOOT_SCRIPT = `try{var m=localStorage.getItem("${THEME_KEY}");if(m==="light"||m==="dark")document.documentElement.setAttribute("data-theme",m)}catch(e){}`;

/** The `localStorage` of `win`, or null where reading it is not allowed (it can throw). */
export function getStorage(win) {
  try {
    return win.localStorage;
  } catch {
    return null;
  }
}

/** Returns `mode` if it is a choice, and `system` if not. */
export function normalizeMode(mode) {
  return THEME_MODES.includes(mode) ? mode : "system";
}

/** The choice after `mode`, in the order system, light, dark. */
export function nextMode(mode) {
  return THEME_MODES[(THEME_MODES.indexOf(normalizeMode(mode)) + 1) % THEME_MODES.length];
}

/** The choice kept in `storage` (a `Storage`, or null), `system` if there is none. */
export function loadMode(storage) {
  try {
    return normalizeMode(storage?.getItem(THEME_KEY));
  } catch {
    return "system";
  }
}

/** Keeps `mode` in `storage`. `system` is the default, so it removes the entry. */
export function saveMode(storage, mode) {
  try {
    if (normalizeMode(mode) === "system") storage?.removeItem(THEME_KEY);
    else storage?.setItem(THEME_KEY, mode);
  } catch {
    // A browser that does not allow storage still gets the choice for this visit.
  }
}

/** Shows `mode` on `doc`: sets `data-theme` for `light` and `dark`, and removes it for `system`. */
export function applyMode(doc, mode) {
  const root = doc.documentElement;
  if (mode === "light" || mode === "dark") root.setAttribute("data-theme", mode);
  else root.removeAttribute("data-theme");
}

/** The words the button shows and speaks for each choice. */
export const THEME_LABELS = { system: "System", light: "Light", dark: "Dark" };
