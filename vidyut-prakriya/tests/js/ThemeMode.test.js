import { describe, expect, it } from "vitest";
import { THEME_BOOT_SCRIPT, THEME_KEY, THEME_LABELS, THEME_MODES, applyMode, getStorage, loadMode, nextMode, normalizeMode, saveMode } from "../../www/static/theme-mode.js";

// A Storage that can fail, like the one of a browser that does not allow storage.
function memory(items = {}) {
  return { items, getItem: (k) => (k in items ? items[k] : null), setItem: (k, v) => { items[k] = String(v); }, removeItem: (k) => { delete items[k]; } };
}
const broken = { getItem: () => { throw new Error("no"); }, setItem: () => { throw new Error("no"); }, removeItem: () => { throw new Error("no"); } };

describe("the choices", () => {
  it("are system, light and dark, with system first", () => {
    expect(THEME_MODES).toEqual(["system", "light", "dark"]);
    expect(Object.keys(THEME_LABELS)).toEqual(THEME_MODES);
  });

  it("go round in order", () => {
    expect(nextMode("system")).toBe("light");
    expect(nextMode("light")).toBe("dark");
    expect(nextMode("dark")).toBe("system");
  });

  it("treat anything else as system", () => {
    expect(normalizeMode("sepia")).toBe("system");
    expect(normalizeMode(null)).toBe("system");
    expect(nextMode("sepia")).toBe("light");
  });
});

describe("keeping the choice", () => {
  it("remembers light and dark, and forgets system", () => {
    const storage = memory();
    saveMode(storage, "dark");
    expect(storage.items[THEME_KEY]).toBe("dark");
    expect(loadMode(storage)).toBe("dark");
    saveMode(storage, "system");
    expect(THEME_KEY in storage.items).toBe(false);
    expect(loadMode(storage)).toBe("system");
  });

  it("falls back to system when there is no storage, or it fails", () => {
    expect(loadMode(null)).toBe("system");
    expect(loadMode(broken)).toBe("system");
    expect(() => saveMode(broken, "dark")).not.toThrow();
    expect(() => saveMode(null, "dark")).not.toThrow();
  });

  it("ignores a value that is not a choice", () => {
    expect(loadMode(memory({ [THEME_KEY]: "sepia" }))).toBe("system");
  });
});

describe("getStorage", () => {
  it("returns the storage of a window, or null where reading it throws", () => {
    const storage = memory();
    expect(getStorage({ localStorage: storage })).toBe(storage);
    const blocked = {};
    Object.defineProperty(blocked, "localStorage", { get() { throw new Error("blocked"); } });
    expect(getStorage(blocked)).toBeNull();
  });
});

describe("applyMode", () => {
  it("sets data-theme for light and dark and removes it for system", () => {
    applyMode(document, "dark");
    expect(document.documentElement.getAttribute("data-theme")).toBe("dark");
    applyMode(document, "light");
    expect(document.documentElement.getAttribute("data-theme")).toBe("light");
    applyMode(document, "system");
    expect(document.documentElement.hasAttribute("data-theme")).toBe(false);
  });
});

describe("the script that runs before the page is drawn", () => {
  const run = (stored) => {
    document.documentElement.removeAttribute("data-theme");
    const storage = memory(stored);
    new Function("localStorage", THEME_BOOT_SCRIPT)(storage);
    return document.documentElement.getAttribute("data-theme");
  };

  it("does what applyMode does for the kept choice", () => {
    expect(run({ [THEME_KEY]: "dark" })).toBe("dark");
    expect(run({ [THEME_KEY]: "light" })).toBe("light");
    expect(run({})).toBeNull();
    expect(run({ [THEME_KEY]: "sepia" })).toBeNull();
  });

  it("does not fail when storage does", () => {
    expect(() => new Function("localStorage", THEME_BOOT_SCRIPT)(broken)).not.toThrow();
  });
});
