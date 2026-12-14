// Devanagari in and out.
import { Vidyut, toDevanagari, toSlp1 } from "@ambuda/vidyut-prakriya";

const vidyut = new Vidyut();
const expression = toSlp1("(sup (:prAtipadika राम) puM तृतीया ३)");
const { error, blocks } = vidyut.evaluateLisp(expression);
if (error) throw new Error(error);
const { kind, table, derivations } = blocks[0].sections[0];
const forms = kind === "table" ? table.cells.flat(2) : derivations.map((d) => d.text);
console.log(expression, "=>", forms.map(toDevanagari).join(", "));
