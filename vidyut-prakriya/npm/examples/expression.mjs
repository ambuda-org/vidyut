// Evaluates an expression (see EXPRESSIONS.md).
import { Vidyut, loadBundledData } from "@ambuda/vidyut-prakriya";

const vidyut = new Vidyut();
loadBundledData(vidyut);

const { error, blocks } = vidyut.evaluateLisp("(sup (:prAtipadika rAma) puM)");
if (error) throw new Error(error);
const { table } = blocks[0].sections[0];
table.cells.forEach((row, i) => {
    console.log(table.rowLabels[i].padEnd(12), row.map((forms) => forms.join("/")).join("  "));
});
