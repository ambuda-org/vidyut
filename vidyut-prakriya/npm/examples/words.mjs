// A subanta, a krdanta, a taddhitanta and a feminine stem.
import { Gana, Krt, Linga, Taddhita, Vacana, Vibhakti, Vidyut } from "@ambuda/vidyut-prakriya";

const vidyut = new Vidyut();
const texts = (prakriyas) => prakriyas.map((p) => p.text).join(", ");

console.log(texts(vidyut.deriveSubantas({
    pratipadika: { basic: "rAma" },
    linga: Linga.Pum,
    vibhakti: Vibhakti.Trtiya,
    vacana: Vacana.Eka,
})));
console.log(texts(vidyut.deriveKrdantas({
    dhatu: { aupadeshika: "BU", gana: Gana.Bhvadi },
    krt: Krt.tavya,
})));
console.log(texts(vidyut.deriveTaddhitantas({
    pratipadika: { basic: "upagu" },
    taddhita: Taddhita.aR,
})));
console.log(texts(vidyut.deriveStryantas({ basic: "aja" })));
