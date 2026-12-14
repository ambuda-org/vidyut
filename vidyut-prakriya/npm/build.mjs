// Builds the npm package of vidyut-prakriya into npm/dist/. It publishes nothing.
//
// Usage: node npm/build.mjs
import { execFileSync } from "node:child_process";
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { join } from "node:path";

const npm = fileURLToPath(new URL(".", import.meta.url));
const crate = join(npm, "..");
const out = join(npm, "build", "package");
const dist = join(npm, "dist");

const DATA = [
    "dhatupatha", "sutrapatha", "varttikas", "kaumudi", "unadipatha", "linganushasanam",
    "phit-sutras", "kashika", "dhatupatha-ganasutras",
];

const copy = (from, to) => cpSync(from, join(out, to), { recursive: true });
const run = (command, args, cwd) => execFileSync(command, args, { cwd, stdio: "inherit" });

rmSync(join(npm, "build"), { recursive: true, force: true });
rmSync(dist, { recursive: true, force: true });
mkdirSync(join(out, "lib", "wasm"), { recursive: true });
mkdirSync(join(out, "data"));
mkdirSync(dist);

run("wasm-pack", ["build", "--target", "nodejs", "--release", "--out-dir", join(out, "pkg"), "--", "--features", "serde"], crate);
// The transliterator, for toDevanagari and toSlp1.
run("wasm-pack", ["build", "--target", "nodejs", "--release", "--out-dir", join(out, "lipi")], join(crate, "..", "vidyut-lipi"));
for (const module of ["pkg", "lipi"]) {
    // wasm-pack writes a .gitignore of "*", which would keep every file out of the package.
    for (const file of [".gitignore", "README.md"]) rmSync(join(out, module, file), { force: true });
    // The modules are CommonJS, unlike the rest of the package.
    writeFileSync(join(out, module, "package.json"), '{ "type": "commonjs" }\n');
}

copy(join(npm, "src", "index.js"), "lib/index.js");
copy(join(npm, "src", "index.d.ts"), "lib/index.d.ts");
copy(join(npm, "src", "wasm-shim.js"), "lib/wasm/vidyut_prakriya.js");
copy(join(crate, "www", "static", "vidyut-prakriya.js"), "lib/vidyut-prakriya.js");
for (const name of DATA) copy(join(crate, "data", `${name}.tsv`), `data/${name}.tsv`);
copy(join(npm, "examples"), "examples");
copy(join(npm, "README.md"), "README.md");
copy(join(npm, "API.md"), "API.md");
copy(join(crate, "..", "bindings-python", "LICENSE.md"), "LICENSE");

// The expression guide is written for the command line and the web demo. Say how to read it here,
// and remove its links, which open the web demo.
const NOTE = [
    "> **In this package:** pass these expressions to `vidyut.evaluateLisp` (see [API.md](API.md)).",
    "> Ignore what is said about `vidyut_cli`, `cargo`, the web app and test files.",
].join("\n");
const guide = readFileSync(join(crate, "examples", "lisp_expression.md"), "utf8");
const title = /^# .*$/m;
if (!title.test(guide)) throw new Error("lisp_expression.md has no title");
writeFileSync(join(out, "EXPRESSIONS.md"), guide
    .replace(title, (heading) => `${heading}\n\n${NOTE}`)
    .replace(/\[(`[^\]]*`)\]\(index\.html[^)]*\)/g, "$1"));

// The version is that of the crate.
const manifest = JSON.parse(readFileSync(join(npm, "package.json"), "utf8"));
manifest.version = /^version = "([^"]+)"/m.exec(readFileSync(join(crate, "Cargo.toml"), "utf8"))[1];
writeFileSync(join(out, "package.json"), `${JSON.stringify(manifest, null, 2)}\n`);

run("npm", ["pack", "--pack-destination", dist], out);
