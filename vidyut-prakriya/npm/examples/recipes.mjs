// Recipes: one stem with every taddhita, one root with every krt, and an Unadi suffix.
import {
    Gana, Krt, Linga, Taddhita, Unadi, Vacana, Vibhakti, Vidyut,
} from "@ambuda/vidyut-prakriya";

const vidyut = new Vidyut();
// The enums are numeric, so `Object.values` also lists their names. Keep the numbers.
const members = (enumeration) => Object.values(enumeration).filter((v) => typeof v === "number");

// Every taddhitanta of `guru`.
let withResults = 0;
for (const taddhita of members(Taddhita)) {
    const prakriyas = vidyut.deriveTaddhitantas({ pratipadika: { basic: "guru" }, taddhita });
    for (const p of prakriyas) {
        console.log(Taddhita[taddhita], p.text);
    }
    withResults += prakriyas.length > 0 ? 1 : 0;
}
console.log(`guru: ${withResults} of ${members(Taddhita).length} taddhitas give results`);

// Every krdanta of `BU`.
withResults = 0;
for (const krt of members(Krt)) {
    const prakriyas = vidyut.deriveKrdantas({ dhatu: { aupadeshika: "BU", gana: Gana.Bhvadi }, krt });
    for (const p of prakriyas) {
        console.log(Krt[krt], p.text);
    }
    withResults += prakriyas.length > 0 ? 1 : 0;
}
console.log(`BU: ${withResults} of ${members(Krt).length} krts give results`);

// An Unadi suffix: tija~ (curAdi, "niSAne") + asun gives tejas. The gana matters: the bhvAdi
// tija~\ gives titikzas.
const tij = { aupadeshika: "tija~", gana: Gana.Curadi };
const [tejas] = vidyut.deriveKrdantas({ dhatu: tij, unadi: Unadi.asun });
console.log(tejas.text);
for (const step of tejas.history) {
    console.log(step.rule.code.padEnd(10), step.result.map((t) => t.text).join(" + "));
}

// The forms of the stem (neuter).
for (const vibhakti of [Vibhakti.Prathama, Vibhakti.Trtiya, Vibhakti.Saptami]) {
    const forms = vidyut.deriveSubantas({
        pratipadika: { krdanta: { dhatu: tij, unadi: Unadi.asun } },
        linga: Linga.Napumsaka,
        vibhakti,
        vacana: Vacana.Eka,
    });
    console.log(Vibhakti[vibhakti], forms.map((p) => p.text).join(", "));
}
