import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import { ensureTheme, parseOptions, parseTheme } from "../../www/static/vidyut-widget.js";

const read = (path) => readFileSync(resolve(process.cwd(), "../../www", path), "utf8");
const theme = read("static/vidyut-theme.css");
const widget = read("static/vidyut-widget.js");
const page = read("index.html");
const pageClasses = read("static/dhatu-page.js") + read("static/vidyut-prakriya-app.js");

const normalize = (value) => value.replace(/\s+/g, " ").trim().toLowerCase();
const declarations = (css) => Object.fromEntries([...css.matchAll(/(--vt-[\w-]+):\s*([^;]+);/g)].map((m) => [m[1], normalize(m[2])]));

// The light values: the `:root` block. The dark ones: the `.vw` block of the media query.
const root = declarations(theme.slice(theme.indexOf(":root {"), theme.indexOf("@media")));
const dark = declarations(theme.slice(theme.indexOf("@media")));

describe("vidyut-theme.css", () => {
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
