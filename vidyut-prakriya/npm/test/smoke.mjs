// Builds the package, installs the .tgz in an empty project and runs test/consumer.mjs and the
// examples there.
//
// Usage: node npm/test/smoke.mjs
import { execFileSync } from "node:child_process";
import { cpSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const npm = fileURLToPath(new URL("..", import.meta.url));
const crate = join(npm, "..");
const run = (command, args, cwd, env) =>
    execFileSync(command, args, { cwd, stdio: "inherit", env: { ...process.env, ...env } });

run("node", [join(npm, "build.mjs")], crate);
run("cargo", ["build", "-q", "--release", "--example", "vidyut_cli"], crate);

const project = mkdtempSync(join(tmpdir(), "vidyut-npm-"));
try {
    writeFileSync(join(project, "package.json"), '{ "private": true, "type": "module" }\n');
    const tarball = join(npm, "dist", readdirSync(join(npm, "dist")).find((f) => f.endsWith(".tgz")));
    run("npm", ["install", "--offline", "--no-audit", "--no-fund", tarball], project);
    cpSync(join(npm, "test", "consumer.mjs"), join(project, "consumer.mjs"));
    run("node", ["consumer.mjs"], project, {
        VIDYUT_CLI: join(crate, "..", "target", "release", "examples", "vidyut_cli"),
    });
    cpSync(join(project, "node_modules", "@ambuda", "vidyut-prakriya", "examples"), join(project, "examples"), { recursive: true });
    for (const file of readdirSync(join(project, "examples"))) {
        console.log(`--- examples/${file}`);
        run("node", [join("examples", file)], project);
    }
    console.log("The package passed.");
} finally {
    rmSync(project, { recursive: true, force: true });
}
