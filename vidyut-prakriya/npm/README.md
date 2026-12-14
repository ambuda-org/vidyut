# @ambuda/vidyut-prakriya

A Sanskrit word generator that shows the Paninian derivation (*prakriyā*) of each word, built from
the Rust crate `vidyut-prakriya` as WebAssembly.

This package is built locally. It is not on any package server.

## Requirements

- To use it: Node.js 20.19 or later.
- To build it: Rust, `wasm-pack` and npm.

## Build and install

In `vidyut-prakriya/`:

```sh
make npm_pack      # writes npm/dist/ambuda-vidyut-prakriya-<version>.tgz
make npm_test      # builds, installs the .tgz in a temporary folder and tests it
```

In your project:

```sh
npm install /path/to/vidyut-prakriya/npm/dist/ambuda-vidyut-prakriya-<version>.tgz
```

## First example

```js
import { Gana, Lakara, Prayoga, Purusha, Vacana, Vidyut } from "@ambuda/vidyut-prakriya";

const vidyut = new Vidyut();
const prakriyas = vidyut.deriveTinantas({
    dhatu: { aupadeshika: "BU", gana: Gana.Bhvadi },
    lakara: Lakara.Lat,
    prayoga: Prayoga.Kartari,
    purusha: Purusha.Prathama,
    vacana: Vacana.Eka,
});
console.log(prakriyas.map((p) => p.text)); // [ 'Bavati' ]
```

All Sanskrit text, both arguments and results, is in
[SLP1](https://en.wikipedia.org/wiki/SLP1). `toSlp1` and `toDevanagari` convert to and from
Devanagari.

The package is an ES module. CommonJS code can load it with `require()`.

## Documentation

- [API.md](API.md): every method, its arguments and results.
- [EXPRESSIONS.md](EXPRESSIONS.md): the expression language of `evaluateLisp`. The build adds this
  file to the package from `vidyut-prakriya/examples/lisp_expression.md`.
- [examples/](examples): runnable scripts.

## Licence and credits

MIT; see [LICENSE](LICENSE), which the build copies from `bindings-python/LICENSE.md`. Most of the data files in `data/` come from
[ashtadhyayi.com](https://ashtadhyayi.com), whose author agreed to share them under the MIT licence.
