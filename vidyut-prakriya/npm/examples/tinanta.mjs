// The present tense of BU, with the derivation of the first form.
import { Gana, Lakara, Prayoga, Purusha, Vacana, Vidyut, ruleText } from "@ambuda/vidyut-prakriya";

const vidyut = new Vidyut();
const [prakriya] = vidyut.deriveTinantas({
    dhatu: { aupadeshika: "BU", gana: Gana.Bhvadi },
    lakara: Lakara.Lat,
    prayoga: Prayoga.Kartari,
    purusha: Purusha.Prathama,
    vacana: Vacana.Eka,
});

console.log(prakriya.text);
for (const step of prakriya.history) {
    const terms = step.result.map((t) => t.text).filter(Boolean).join(" + ");
    console.log(`${step.rule.code.padEnd(10)} ${terms.padEnd(24)} ${ruleText(step.rule) ?? ""}`);
}
