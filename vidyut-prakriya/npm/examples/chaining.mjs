// Compounds, sentences and chained derivations, which the typed methods cannot express.
import { Vidyut, loadBundledData } from "@ambuda/vidyut-prakriya";

const vidyut = new Vidyut();
loadBundledData(vidyut);

// The forms of an expression, from its tables and its lists of derivations.
function forms(expression) {
    const { error, blocks } = vidyut.evaluateLisp(expression);
    if (error) throw new Error(error);
    const all = blocks.flatMap((b) => b.sections).flatMap((s) =>
        s.kind === "table" ? s.table.cells.flat(2) : s.derivations.map((d) => d.text));
    return [...new Set(all)].join(", ");
}

const compound = "(:sup (:prAtipadika rAjan) puM zazWI eka) (:sup (:prAtipadika puruza) puM praTamA eka)";

// A samasa, and a subanta of it.
console.log(forms(`(samAsa tatpuruza ${compound})`));
console.log(forms(`(sup (:samAsa tatpuruza ${compound}) puM tftIyA eka)`));
// A sentence.
console.log(forms("(vAkya (:sup (:prAtipadika rAma) puM praTamA eka) (:tiN (:DAtu (BU BvAdi)) (la~w kartari praTama eka)))"));
// A taddhita on a taddhita.
console.log(forms("(tadDita (:tadDita (:prAtipadika upagu) aR) tva)"));
// A subanta on a taddhitanta that is built on a krdanta.
console.log(forms("(sup (:tadDita (:kft (:DAtu (qukf\\Y tanAdi)) tfc) tva) napuMsaka praTamA eka)"));
// A subanta on a feminine stem.
console.log(forms("(sup (:strI (:prAtipadika nara)) strI tftIyA eka)"));
// An avyaya.
console.log(forms("(sup (:avyaya svar))"));
