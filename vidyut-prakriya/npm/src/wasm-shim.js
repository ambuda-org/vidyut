// Stands where the wrapper (vidyut-prakriya.js) expects the web build of the WebAssembly module,
// and hands it the Node build instead. The Node build is CommonJS and loads its `.wasm` file as
// soon as it is required, so there is nothing to initialize.
import { createRequire } from "node:module";

const wasm = createRequire(import.meta.url)("../../pkg/vidyut_prakriya.js");

export const {
    Antargana, BaseKrt, DhatuPada, Gana, Lakara, Linga, Prayoga, Purusha, Sanadi, Taddhita, Unadi,
    Vacana, Vibhakti, Vidyut,
} = wasm;

// The web build needs `await init()` before use. Here it does nothing, so that the same code runs
// in a browser and in Node.
export default async function init() {}
