import { defineConfig } from "vitest/config";
import { fileURLToPath } from "node:url";
import { dirname, resolve } from "node:path";

const __dirname = dirname(fileURLToPath(import.meta.url));

// console.log(__dirname);


export default defineConfig({
  resolve: {
    alias: {
      "/static/vidyut-prakriya.js": resolve(__dirname, "../../www/static/vidyut-prakriya.js"),
      "./wasm/vidyut_prakriya.js": resolve(__dirname, "pkg-node/vidyut_prakriya.js"),
    },
  },
  test: {
    environment: "jsdom",
    globals: true,
  },
});
