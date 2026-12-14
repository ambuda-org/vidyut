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
// wasm-pack writes a .gitignore of "*", which would keep every file out of the package.
for (const file of [".gitignore", "README.md"]) rmSync(join(out, "pkg", file), { force: true });
// The module is CommonJS, unlike the rest of the package.
writeFileSync(join(out, "pkg", "package.json"), '{ "type": "commonjs" }\n');

copy(join(npm, "src", "index.js"), "lib/index.js");
copy(join(npm, "src", "index.d.ts"), "lib/index.d.ts");
copy(join(npm, "src", "wasm-shim.js"), "lib/wasm/vidyut_prakriya.js");
copy(join(crate, "www", "static", "vidyut-prakriya.js"), "lib/vidyut-prakriya.js");
for (const name of DATA) copy(join(crate, "data", `${name}.tsv`), `data/${name}.tsv`);
copy(join(npm, "examples"), "examples");
copy(join(npm, "README.md"), "README.md");
copy(join(npm, "API.md"), "API.md");
copy(join(crate, "..", "bindings-python", "LICENSE.md"), "LICENSE");

// The links of the expression guide open the web demo, which the package does not have.
const guide = readFileSync(join(crate, "examples", "lisp_expression.md"), "utf8");
writeFileSync(join(out, "EXPRESSIONS.md"), guide.replace(/\[(`[^\]]*`)\]\(index\.html[^)]*\)/g, "$1"));

// The version is that of the crate.
const manifest = JSON.parse(readFileSync(join(npm, "package.json"), "utf8"));
manifest.version = /^version = "([^"]+)"/m.exec(readFileSync(join(crate, "Cargo.toml"), "utf8"))[1];
writeFileSync(join(out, "package.json"), `${JSON.stringify(manifest, null, 2)}\n`);

run("npm", ["pack", "--pack-destination", dist], out);
