import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import { THEME_BOOT_SCRIPT } from "../../www/static/theme-mode.js";
import { ensureTheme, parseOptions, parseTheme } from "../../www/static/vidyut-widget.js";

const read = (path) => readFileSync(resolve(process.cwd(), "../../www", path), "utf8");
const theme = read("static/vidyut-theme.css");
const widget = read("static/vidyut-widget.js");
const page = read("index.html");
const pageClasses = read("static/dhatu-page.js") + read("static/vidyut-prakriya-app.js") + read("static/lisp-steps.js");

const normalize = (value) => value.replace(/\s+/g, " ").trim().toLowerCase();
const declarations = (css) => Object.fromEntries([...css.matchAll(/(--vt-[\w-]+):\s*([^;]+);/g)].map((m) => [m[1], normalize(m[2])]));

// The light values: the first block. The dark ones: the block of `data-theme="dark"`, which the
// block of the browser's setting must repeat.
const lightStart = theme.indexOf(':root,\n.vw[data-theme="light"] {');
const darkStart = theme.indexOf(':root[data-theme="dark"],');
const mediaStart = theme.indexOf("@media");
const root = declarations(theme.slice(lightStart, darkStart));
const dark = declarations(theme.slice(darkStart, mediaStart));
const darkForSystem = declarations(theme.slice(mediaStart));

describe("vidyut-theme.css", () => {
  it("has the three blocks, in order", () => {
    expect(lightStart).toBeGreaterThan(0);
    expect(darkStart).toBeGreaterThan(lightStart);
    expect(mediaStart).toBeGreaterThan(darkStart);
    expect(theme).toContain(":root:not([data-theme])");
  });

  it("gives the browser's dark setting the same values as data-theme=dark", () => {
    expect(darkForSystem).toEqual(dark);
  });

  it("has a dark value for every color, except the ones that are the same", () => {
    const same = ["--vt-radius", "--vt-plus-gap"];
    const missing = Object.keys(root).filter((name) => !(name in dark) && !same.includes(name));
    expect(missing).toEqual([]);
  });

  it("is warm and dark: a dark page and light text", () => {
    expect(dark["--vt-page-bg"]).toBe("#1c1810");
    expect(dark["--vt-fg"]).toBe("#ece3c8");
  });

  it("has a dark value only for a color that has a light one", () => {
    for (const name of Object.keys(dark)) {
      expect(root, name).toHaveProperty([name]);
    }
  });
});

describe("the colors of the widget", () => {
  // The style string of the widget, without the comments around it.
  const start = widget.indexOf("const STYLE = `");
  const style = widget.slice(start, widget.indexOf("`;", start));
  // `var(--vt-x, fallback)`, where the fallback may have one level of parentheses (rgba).
  const uses = [...style.matchAll(/var\((--vt-[\w-]+),\s*((?:[^()]|\([^()]*\))*)\)/g)];

  it("uses only colors that the theme defines", () => {
    expect(uses.length).toBeGreaterThan(30);
    for (const [, name] of uses) {
      expect(root, name).toHaveProperty([name]);
    }
  });

  it("has the light value of the theme as each fallback", () => {
    for (const [, name, fallback] of uses) {
      expect(normalize(fallback), name).toBe(root[name]);
    }
  });

  it("has no color of its own", () => {
    const bare = style.replace(/var\((--vt-[\w-]+),\s*((?:[^()]|\([^()]*\))*)\)/g, "");
    expect(bare.match(/#[0-9a-fA-F]{3,6}\b/g)).toBeNull();
  });
});

describe("the colors of the expression reference", () => {
  const help = read("expression_help.html");
  const uses = [...help.matchAll(/var\((--vt-[\w-]+),\s*((?:[^()]|\([^()]*\))*)\)/g)];

  it("uses only colors that the theme defines, with the light value as the fallback", () => {
    expect(uses.length).toBeGreaterThan(8);
    for (const [, name, fallback] of uses) {
      expect(root, name).toHaveProperty([name]);
      expect(normalize(fallback), name).toBe(root[name]);
    }
  });

  it("links the theme", () => {
    expect(help).toContain('<link rel="stylesheet" href="static/vidyut-theme.css">');
  });

  it("follows the same choice of the look as the demo page, and has no dark colors of its own", () => {
    expect(help).toContain(`<script>${THEME_BOOT_SCRIPT}</script>`);
    expect(help).not.toContain("prefers-color-scheme");
  });
});

describe("the colors of the demo page", () => {
  const names = [...page.slice(page.indexOf("colors: Object.fromEntries(["), page.indexOf("].map(name")).matchAll(/'([\w-]+)'/g)].map((m) => m[1]);

  it("names to Tailwind only colors that the theme defines", () => {
    expect(names.length).toBeGreaterThan(20);
    for (const name of names) {
      expect(root, name).toHaveProperty([`--vt-${name}`]);
    }
  });

  it("uses only Tailwind classes of those names", () => {
    const used = new Set();
    for (const text of [page, pageClasses]) {
      for (const m of text.matchAll(/\b(?:[a-z-]+:)*(?:bg|text|border)-vt-([a-z-]+)/g)) {
        used.add(m[1].replace(/-$/, ""));
      }
    }
    expect(used.size).toBeGreaterThan(15);
    for (const name of used) {
      expect(names, name).toContain(name);
    }
  });

  it("has no Tailwind palette color, which would stay light in the dark look", () => {
    const palette = /\b(?:bg|text|border|ring|outline|caret|fill|stroke)-(?:white|black|slate|gray|red|blue|sky|orange|yellow|green|lime|amber|purple)(?:-\d+)?\b/g;
    for (const [name, text] of [["index.html", page], ["the page scripts", pageClasses]]) {
      expect(text.match(palette) ?? [], name).toEqual([]);
    }
  });

  it("draws the history chart with theme colors, whose fallbacks are the light values", () => {
    expect(page).not.toMatch(/(?:fill|stroke)="#/);
    // `--vt-sticky-top` is a length that the page sets, not a color of the theme.
    const uses = [...page.matchAll(/var\((--vt-[\w-]+),\s*((?:[^()]|\([^()]*\))*)\)/g)].filter((m) => m[1] !== "--vt-sticky-top");
    expect(uses.length).toBeGreaterThan(8);
    for (const [, name, fallback] of uses) {
      expect(root, name).toHaveProperty([name]);
      expect(normalize(fallback), name).toBe(root[name]);
    }
  });

  it("sets the look before the page is drawn, from the setting that the button keeps", () => {
    expect(page).toContain(`<script>${THEME_BOOT_SCRIPT}</script>`);
    expect(page).toContain('<meta name="color-scheme" content="light dark">');
  });

  it("links the theme and marks the link for the widget", () => {
    expect(page).toMatch(/<link rel="stylesheet" href="static\/vidyut-theme.css" data-vidyut-theme>/);
  });
});

describe("the theme option", () => {
  const links = () => [...document.head.querySelectorAll("link[data-vidyut-theme]")];
  beforeEach(() => links().forEach((link) => link.remove()));

  it("is on by default, off for false, and a URL otherwise", () => {
    expect(parseTheme(undefined)).toBe(true);
    expect(parseTheme("")).toBe(true);
    expect(parseTheme("false")).toBe(false);
    expect(parseTheme(false)).toBe(false);
    expect(parseTheme("/css/mine.css")).toBe("/css/mine.css");
    expect(parseOptions({ lisp: "x" }).theme).toBe(true);
    expect(parseOptions({ lisp: "x", theme: "0" }).theme).toBe(false);
  });

  it("adds the stylesheet beside the widget, once", () => {
    ensureTheme(document, true);
    ensureTheme(document, true);
    expect(links()).toHaveLength(1);
    expect(links()[0].href).toMatch(/\/vidyut-theme\.css$/);
  });

  it("adds nothing for false, or if the page has its own link", () => {
    ensureTheme(document, false);
    expect(links()).toHaveLength(0);

    const own = document.createElement("link");
    own.setAttribute("data-vidyut-theme", "");
    document.head.appendChild(own);
    ensureTheme(document, true);
    expect(links()).toHaveLength(1);
  });

  it("uses the URL that it is given", () => {
    ensureTheme(document, "https://example.com/mine.css");
    expect(links()[0].href).toBe("https://example.com/mine.css");
  });
});
