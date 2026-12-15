"""Type stubs for `vidyut.prakriya`. All Sanskrit text is in SLP1."""

from os import PathLike
from typing import List, Optional, Tuple, Union

from vidyut.kosha import DhatuEntry, PadaEntry, PratipadikaEntry

# API
# ---

class Vyakarana:
    def __init__(
        self,
        *,
        log_steps: bool = True,
        is_chandasi: bool = False,
        use_svaras: bool = False,
        nlp_mode: bool = False,
    ) -> None: ...
    def derive(
        self,
        args: Union[
            Dhatu, Pratipadika, Pada, DhatuEntry, PratipadikaEntry, PadaEntry
        ],
    ) -> List[Prakriya]: ...
    def evaluate(self, expression: str) -> Evaluation: ...

def rule_text(source: Source, code: str) -> Optional[str]: ...
def completions() -> Completions: ...
def encode_expression(expression: str) -> str: ...
def decode_expression(encoded: str) -> str: ...

# Data types
# ----------

class Data:
    def __init__(self, path: Union[str, PathLike[str], None] = None) -> None: ...
    def load_dhatu_entries(self) -> List[DhatupathaEntry]: ...
    def load_sutras(self) -> List[Sutra]: ...

class DhatupathaEntry:
    def __init__(self, code: str, dhatu: Dhatu, artha: str) -> None: ...
    @property
    def code(self) -> str: ...
    @property
    def dhatu(self) -> Dhatu: ...
    @property
    def artha(self) -> str: ...

# Deprecated
Entry = DhatupathaEntry

class Sutra:
    def __init__(self, source: Source, code: str, text: str) -> None: ...
    @property
    def source(self) -> Source: ...
    @property
    def code(self) -> str: ...
    @property
    def text(self) -> str: ...

# Input types
# -----------

class Dhatu:
    @staticmethod
    def mula(
        aupadeshika: str,
        gana: Gana,
        *,
        antargana: Optional[Antargana] = None,
        prefixes: Optional[List[str]] = None,
        sanadi: Optional[List[Sanadi]] = None,
    ) -> Dhatu: ...
    @staticmethod
    def nama(
        pratipadika: Pratipadika, *, nama_sanadi: Optional[Sanadi] = None
    ) -> Dhatu: ...
    def with_prefixes(self, prefixes: List[str]) -> Dhatu: ...
    def with_sanadi(self, sanadi: List[Sanadi]) -> Dhatu: ...
    @property
    def aupadeshika(self) -> str: ...
    @property
    def gana(self) -> Optional[Gana]: ...
    @property
    def antargana(self) -> Optional[Antargana]: ...
    @property
    def prefixes(self) -> List[str]: ...
    @property
    def sanadi(self) -> List[Sanadi]: ...
    @property
    def anubandhas(self) -> List[Anubandha]: ...

class Pratipadika:
    @staticmethod
    def basic(text: str, is_avyaya: bool = False) -> Pratipadika: ...
    @staticmethod
    def nyap(text: str) -> Pratipadika: ...
    @staticmethod
    def krdanta(
        dhatu: Dhatu,
        krt: Union[Krt, Unadi],
        prayoga: Optional[Prayoga] = ...,
        lakara: Optional[Lakara] = ...,
        upapada: Optional[str] = None,
    ) -> Pratipadika: ...
    @staticmethod
    def stryanta(pratipadika: Pratipadika) -> Pratipadika: ...
    @staticmethod
    def taddhitanta(pratipadika: Pratipadika, taddhita: Taddhita) -> Pratipadika: ...
    @property
    def text(self) -> Optional[str]: ...
    @property
    def is_avyaya(self) -> bool: ...
    @property
    def is_nyap(self) -> bool: ...

class Pada:
    class Subanta(Pada):
        def __init__(
            self,
            pratipadika: Pratipadika,
            linga: Optional[Linga],
            vibhakti: Optional[Vibhakti],
            vacana: Optional[Vacana],
        ) -> None: ...

    class Tinanta(Pada):
        def __init__(
            self,
            dhatu: Dhatu,
            prayoga: Prayoga,
            lakara: Lakara,
            purusha: Purusha,
            vacana: Vacana,
            *,
            dhatu_pada: Optional[DhatuPada] = None,
            skip_at_agama: bool = False,
        ) -> None: ...

    @staticmethod
    def make_avyaya(pratipadika: Pratipadika) -> Pada: ...

# Output types
# ------------

class Term:
    def __init__(self, text: str, was_changed: bool = False) -> None: ...
    @property
    def text(self) -> str: ...
    @property
    def was_changed(self) -> bool: ...

class Step:
    def __init__(self, source: Source, code: str, result: List[Term]) -> None: ...
    @property
    def source(self) -> Source: ...
    @property
    def code(self) -> str: ...
    @property
    def result(self) -> List[Term]: ...

class Prakriya:
    @property
    def text(self) -> str: ...
    @property
    def history(self) -> List[Step]: ...

class Evaluation:
    @property
    def warnings(self) -> List[str]: ...
    @property
    def blocks(self) -> List[Block]: ...
    @property
    def vigraha(self) -> List[VigrahaStep]: ...

class Block:
    @property
    def title(self) -> Optional[str]: ...
    @property
    def sections(self) -> List[Section]: ...

class Section:
    @property
    def heading(self) -> Optional[str]: ...
    @property
    def table(self) -> Optional[Table]: ...
    @property
    def derivations(self) -> List[Derivation]: ...

class Table:
    @property
    def row_labels(self) -> List[str]: ...
    @property
    def col_labels(self) -> List[str]: ...
    @property
    def cells(self) -> List[List[List[str]]]: ...
    @property
    def derivations(self) -> List[List[List[Derivation]]]: ...

class Derivation:
    @property
    def text(self) -> str: ...
    @property
    def history(self) -> List[DerivationStep]: ...
    @property
    def bases(self) -> List[Derivation]: ...
    @property
    def dhatus(self) -> List[DhatuInfo]: ...

class DerivationStep:
    @property
    def source(self) -> Source: ...
    @property
    def code(self) -> str: ...
    @property
    def result(self) -> List[DerivationTerm]: ...
    @property
    def elided(self) -> List[ElidedTerm]: ...
    @property
    def any_changed(self) -> bool: ...
    @property
    def is_choice(self) -> bool: ...
    @property
    def is_debug(self) -> bool: ...
    @property
    def fragment_start(self) -> bool: ...
    @property
    def finished_base(self) -> Optional[str]: ...
    @property
    def taddhita_artha(self) -> Optional[str]: ...

class DerivationTerm:
    @property
    def text(self) -> str: ...
    @property
    def was_changed(self) -> bool: ...
    @property
    def joins(self) -> str: ...
    @property
    def is_agama(self) -> bool: ...
    @property
    def samjnas(self) -> List[str]: ...
    @property
    def added_samjnas(self) -> List[str]: ...
    @property
    def removed_samjnas(self) -> List[str]: ...

class ElidedTerm:
    @property
    def position(self) -> int: ...
    @property
    def text(self) -> Optional[str]: ...
    @property
    def samjnas(self) -> List[str]: ...
    @property
    def added_samjnas(self) -> List[str]: ...
    @property
    def removed_samjnas(self) -> List[str]: ...

class DhatuInfo:
    @property
    def upadesha(self) -> str: ...
    @property
    def artha(self) -> str: ...

class VigrahaStep:
    @property
    def samasa(self) -> List[str]: ...
    @property
    def vigrahas(self) -> List[str]: ...
    @property
    def linga(self) -> Optional[Linga]: ...

class Completions:
    @property
    def krts(self) -> List[str]: ...
    @property
    def taddhitas(self) -> List[str]: ...
    @property
    def lakaras(self) -> List[str]: ...
    @property
    def prayogas(self) -> List[str]: ...
    @property
    def purushas(self) -> List[str]: ...
    @property
    def vacanas(self) -> List[str]: ...
    @property
    def vibhaktis(self) -> List[str]: ...
    @property
    def lingas(self) -> List[str]: ...
    @property
    def ganas(self) -> List[str]: ...
    @property
    def antarganas(self) -> List[str]: ...
    @property
    def sanadis(self) -> List[str]: ...
    @property
    def nama_sanadis(self) -> List[str]: ...
    @property
    def samasa_types(self) -> List[str]: ...
    @property
    def krt_arthas(self) -> List[str]: ...
    @property
    def taddhita_arthas(self) -> List[str]: ...
    @property
    def dhatu_arthas(self) -> List[str]: ...
    @property
    def stri_arthas(self) -> List[str]: ...
    @property
    def samasa_arthas(self) -> List[str]: ...
    @property
    def gati_padas(self) -> List[Tuple[str, str]]: ...
    @property
    def qac_kr_words(self) -> List[Tuple[str, str]]: ...
    @property
    def taddhita_artha_sutras(self) -> List[Tuple[str, str]]: ...

# Enums
# -----
#
# `name` is the Python name of a value and `value` is its SLP1 name.

class _Enum:
    def __init__(self, val: str) -> None: ...
    def __getitem__(self, val: str) -> _Enum: ...
    @property
    def name(self) -> str: ...
    @property
    def value(self) -> str: ...

class Agama(_Enum):
    aw: Agama
    Aw: Agama
    Anuk: Agama
    Apuk: Agama
    iw: Agama
    iruw: Agama
    Iw: Agama
    Muk: Agama
    juk: Agama
    juw: Agama
    kuk: Agama
    wuk: Agama
    Ruk: Agama
    Nuw: Agama
    Ruw: Agama
    tuk: Agama
    tuw: Agama
    Tuk: Agama
    Tuw: Agama
    duk: Agama
    Duk: Agama
    guk: Agama
    duw: Agama
    Duw: Agama
    nIk: Agama
    nuk: Agama
    nuw: Agama
    num: Agama
    puk: Agama
    buk: Agama
    maw: Agama
    muk: Agama
    muw: Agama
    yAsuw: Agama
    yAw: Agama
    yiw: Agama
    yuk: Agama
    yuw: Agama
    rIk: Agama
    rik: Agama
    ruk: Agama
    ruw: Agama
    luk: Agama
    vuk: Agama
    zuk: Agama
    Suw: Agama
    sIyuw: Agama
    suw: Agama
    syAw: Agama
    huk: Agama
    tiTuk: Agama
    iTuk: Agama
    @staticmethod
    def choices() -> List[Agama]: ...
    @staticmethod
    def from_string(val: str) -> Agama: ...
    @property
    def drshya(self) -> str: ...
    @property
    def anubandhas(self) -> List[Anubandha]: ...

class Antargana(_Enum):
    Ghatadi: Antargana
    Kutadi: Antargana
    Asvadiya: Antargana
    Adhrshiya: Antargana
    Akusmiya: Antargana
    @staticmethod
    def choices() -> List[Antargana]: ...
    @staticmethod
    def from_string(val: str) -> Antargana: ...

class Anubandha(_Enum):
    adit: Anubandha
    Adit: Anubandha
    idit: Anubandha
    Idit: Anubandha
    udit: Anubandha
    Udit: Anubandha
    fdit: Anubandha
    xdit: Anubandha
    edit: Anubandha
    odit: Anubandha
    kit: Anubandha
    Kit: Anubandha
    Git: Anubandha
    Nit: Anubandha
    cit: Anubandha
    Cit: Anubandha
    jit: Anubandha
    Jit: Anubandha
    Yit: Anubandha
    wit: Anubandha
    Wit: Anubandha
    qit: Anubandha
    Qit: Anubandha
    Rit: Anubandha
    tit: Anubandha
    nit: Anubandha
    pit: Anubandha
    Pit: Anubandha
    mit: Anubandha
    rit: Anubandha
    lit: Anubandha
    Sit: Anubandha
    zit: Anubandha
    sit: Anubandha
    irit: Anubandha
    YIt: Anubandha
    wvit: Anubandha
    qvit: Anubandha
    @staticmethod
    def choices() -> List[Anubandha]: ...
    @staticmethod
    def from_string(val: str) -> Anubandha: ...

class DhatuPada(_Enum):
    Parasmaipada: DhatuPada
    Atmanepada: DhatuPada
    @staticmethod
    def choices() -> List[DhatuPada]: ...
    @staticmethod
    def from_string(val: str) -> DhatuPada: ...

class Gana(_Enum):
    Bhvadi: Gana
    Adadi: Gana
    Juhotyadi: Gana
    Divadi: Gana
    Svadi: Gana
    Tudadi: Gana
    Rudhadi: Gana
    Tanadi: Gana
    Kryadi: Gana
    Curadi: Gana
    Kandvadi: Gana
    @staticmethod
    def choices() -> List[Gana]: ...
    @staticmethod
    def from_string(val: str) -> Gana: ...

class Krt(_Enum):
    a: Krt
    aN: Krt
    ac: Krt
    aR: Krt
    aDyE: Krt
    aDyEn: Krt
    atfn: Krt
    aTuc: Krt
    ani: Krt
    anIyar: Krt
    ap: Krt
    ase: Krt
    asen: Krt
    Aluc: Krt
    Aru: Krt
    ika: Krt
    ikavaka: Krt
    iY: Krt
    itra: Krt
    in_: Krt
    ini: Krt
    izRuc: Krt
    u: Krt
    ukaY: Krt
    Uka: Krt
    ka: Krt
    kaY: Krt
    kaDyE: Krt
    kaDyEn: Krt
    kamul: Krt
    kasun: Krt
    kap: Krt
    kase: Krt
    kasen: Krt
    kAnac: Krt
    ki: Krt
    kin: Krt
    kurac: Krt
    kelimar: Krt
    kta: Krt
    ktavatu: Krt
    ktic: Krt
    ktin: Krt
    ktri: Krt
    ktvA: Krt
    knu: Krt
    kmarac: Krt
    kyap: Krt
    kru: Krt
    krukan: Krt
    klukan: Krt
    kvanip: Krt
    kvarap: Krt
    kvasu: Krt
    ksnu: Krt
    kvin: Krt
    kvip: Krt
    Kac: Krt
    KaS: Krt
    Kal: Krt
    KizRuc: Krt
    KukaY: Krt
    Kyun: Krt
    Ga: Krt
    GaY: Krt
    GinuR: Krt
    Gurac: Krt
    Nvanip: Krt
    cAnaS: Krt
    Yyuw: Krt
    wa: Krt
    wak: Krt
    qa: Krt
    qara: Krt
    qu: Krt
    Ra: Krt
    Ramul: Krt
    Rini: Krt
    Ryat: Krt
    Ryuw: Krt
    Rvi: Krt
    Rvuc: Krt
    Rvul: Krt
    taveN: Krt
    taven: Krt
    tavE: Krt
    tavya: Krt
    tavyat: Krt
    tumun: Krt
    tfc: Krt
    tfn: Krt
    tosun: Krt
    Takan: Krt
    naN: Krt
    najiN: Krt
    nan: Krt
    ni: Krt
    manin: Krt
    ya: Krt
    yat: Krt
    yuc: Krt
    ra: Krt
    ru: Krt
    lyu: Krt
    lyuw: Krt
    vanip: Krt
    varac: Krt
    vic: Krt
    viw: Krt
    vuY: Krt
    vun: Krt
    zAkan: Krt
    zwran: Krt
    zvun: Krt
    Sa: Krt
    Satf: Krt
    SaDyE: Krt
    SaDyEn: Krt
    SAnac: Krt
    SAnan: Krt
    se: Krt
    sen: Krt
    Rac: Krt
    @staticmethod
    def choices() -> List[Krt]: ...
    @staticmethod
    def from_string(val: str) -> Krt: ...
    @property
    def drshya(self) -> str: ...
    @property
    def anubandhas(self) -> List[Anubandha]: ...

class Lakara(_Enum):
    Lat: Lakara
    Lit: Lakara
    Lut: Lakara
    Lrt: Lakara
    Let: Lakara
    Lot: Lakara
    Lan: Lakara
    VidhiLin: Lakara
    AshirLin: Lakara
    Lun: Lakara
    Lrn: Lakara
    @staticmethod
    def choices() -> List[Lakara]: ...
    @staticmethod
    def from_string(val: str) -> Lakara: ...

class Linga(_Enum):
    Pum: Linga
    Stri: Linga
    Napumsaka: Linga
    @staticmethod
    def choices() -> List[Linga]: ...
    @staticmethod
    def from_string(val: str) -> Linga: ...

class Prayoga(_Enum):
    Kartari: Prayoga
    Karmani: Prayoga
    Bhave: Prayoga
    @staticmethod
    def choices() -> List[Prayoga]: ...
    @staticmethod
    def from_string(val: str) -> Prayoga: ...

class Purusha(_Enum):
    Prathama: Purusha
    Madhyama: Purusha
    Uttama: Purusha
    @staticmethod
    def choices() -> List[Purusha]: ...
    @staticmethod
    def from_string(val: str) -> Purusha: ...

class Sanadi(_Enum):
    san: Sanadi
    yaN: Sanadi
    yaNluk: Sanadi
    Ric: Sanadi
    kAmyac: Sanadi
    kyaN: Sanadi
    kyac: Sanadi
    @staticmethod
    def choices() -> List[Sanadi]: ...
    @staticmethod
    def from_string(val: str) -> Sanadi: ...
    @property
    def drshya(self) -> str: ...
    @property
    def anubandhas(self) -> List[Anubandha]: ...

class Source(_Enum):
    Ashtadhyayi: Source
    Dhatupatha: Source
    Kashika: Source
    Kaumudi: Source
    Linganushasana: Source
    Phit: Source
    Unadipatha: Source
    Varttika: Source
    Anyatra: Source
    @staticmethod
    def choices() -> List[Source]: ...
    @staticmethod
    def from_string(val: str) -> Source: ...

class Stri(_Enum):
    cAp: Stri
    wAp: Stri
    qAp: Stri
    NIn: Stri
    NIp: Stri
    NIz: Stri
    UN: Stri
    @staticmethod
    def choices() -> List[Stri]: ...
    @staticmethod
    def from_string(val: str) -> Stri: ...
    @property
    def drshya(self) -> str: ...
    @property
    def anubandhas(self) -> List[Anubandha]: ...

class Taddhita(_Enum):
    a: Taddhita
    akac: Taddhita
    ac: Taddhita
    aWac: Taddhita
    aR: Taddhita
    aY: Taddhita
    at: Taddhita
    atasuc: Taddhita
    anic: Taddhita
    ap: Taddhita
    asic: Taddhita
    astAti: Taddhita
    Akinic: Taddhita
    Arak: Taddhita
    iY: Taddhita
    itac: Taddhita
    inac: Taddhita
    ini: Taddhita
    imanic: Taddhita
    ila: Taddhita
    ilac: Taddhita
    izWan: Taddhita
    Ikak: Taddhita
    Ikan: Taddhita
    Iyasun: Taddhita
    eRya: Taddhita
    Erak: Taddhita
    ka: Taddhita
    kak: Taddhita
    kawac: Taddhita
    kan: Taddhita
    kap: Taddhita
    kalpap: Taddhita
    kftvasuc: Taddhita
    kuwArac: Taddhita
    kuRap: Taddhita
    Ka: Taddhita
    KaY: Taddhita
    Ga: Taddhita
    Gac: Taddhita
    Gan: Taddhita
    Gas: Taddhita
    caRap: Taddhita
    caraw: Taddhita
    cuYcup: Taddhita
    cPaY: Taddhita
    cvi: Taddhita
    qAc: Taddhita
    Ca: Taddhita
    CaR: Taddhita
    Cas: Taddhita
    jAtIyar: Taddhita
    jAhac: Taddhita
    Ya: Taddhita
    YiWa: Taddhita
    Yya: Taddhita
    YyaN: Taddhita
    Yyaw: Taddhita
    wac: Taddhita
    waq: Taddhita
    wiWan: Taddhita
    wIwac: Taddhita
    weRyaR: Taddhita
    wyaR: Taddhita
    wyu: Taddhita
    wyul: Taddhita
    wlaY: Taddhita
    Wak: Taddhita
    Wac: Taddhita
    WaY: Taddhita
    Wan: Taddhita
    Wap: Taddhita
    qaw: Taddhita
    qati: Taddhita
    qatarac: Taddhita
    qatamac: Taddhita
    qupac: Taddhita
    qmatup: Taddhita
    qyaR: Taddhita
    qvalac: Taddhita
    qvun: Taddhita
    Qak: Taddhita
    QakaY: Taddhita
    Qa: Taddhita
    QaY: Taddhita
    Qinuk: Taddhita
    Qrak: Taddhita
    Ra: Taddhita
    Rini: Taddhita
    Rya: Taddhita
    tamap: Taddhita
    tayap: Taddhita
    tarap: Taddhita
    tal: Taddhita
    tasi: Taddhita
    tasil: Taddhita
    ti: Taddhita
    tikan: Taddhita
    tIya: Taddhita
    tyak: Taddhita
    tyakan: Taddhita
    tyap: Taddhita
    tyu: Taddhita
    tyul: Taddhita
    tral: Taddhita
    trA: Taddhita
    tva: Taddhita
    Tamu: Taddhita
    Tyan: Taddhita
    TAl: Taddhita
    daGnac: Taddhita
    dA: Taddhita
    dAnIm: Taddhita
    deSya: Taddhita
    deSIyar: Taddhita
    dvayasac: Taddhita
    DA: Taddhita
    na: Taddhita
    naY: Taddhita
    nAwac: Taddhita
    Pak: Taddhita
    PaY: Taddhita
    PiY: Taddhita
    bahuc: Taddhita
    biqac: Taddhita
    birIsac: Taddhita
    Baktal: Taddhita
    Brawac: Taddhita
    ma: Taddhita
    matup: Taddhita
    map: Taddhita
    mayaw: Taddhita
    mAtrac: Taddhita
    pASap: Taddhita
    piwac: Taddhita
    ya: Taddhita
    yak: Taddhita
    yaY: Taddhita
    yat: Taddhita
    yan: Taddhita
    yus: Taddhita
    urac: Taddhita
    ra: Taddhita
    rUpap: Taddhita
    rhil: Taddhita
    rUpya: Taddhita
    lac: Taddhita
    va: Taddhita
    vati: Taddhita
    vatup: Taddhita
    vaya: Taddhita
    valac: Taddhita
    vini: Taddhita
    viDal: Taddhita
    vuk: Taddhita
    vuY: Taddhita
    vun: Taddhita
    vyat: Taddhita
    vyan: Taddhita
    Sa: Taddhita
    SaNkawac: Taddhita
    SAlac: Taddhita
    Sas: Taddhita
    za: Taddhita
    zac: Taddhita
    zkan: Taddhita
    zwarac: Taddhita
    zWac: Taddhita
    zWan: Taddhita
    zWal: Taddhita
    zPak: Taddhita
    zyaN: Taddhita
    zyaY: Taddhita
    sa: Taddhita
    sna: Taddhita
    sAti: Taddhita
    suc: Taddhita
    snaY: Taddhita
    ha: Taddhita
    qa: Taddhita
    tamaw: Taddhita
    @staticmethod
    def choices() -> List[Taddhita]: ...
    @staticmethod
    def from_string(val: str) -> Taddhita: ...
    @property
    def drshya(self) -> str: ...
    @property
    def anubandhas(self) -> List[Anubandha]: ...

class Unadi(_Enum):
    a: Unadi
    aknuc: Unadi
    aNgac: Unadi
    radAnuk: Unadi
    ac: Unadi
    aji: Unadi
    awan: Unadi
    awi: Unadi
    aWa: Unadi
    aRqan: Unadi
    atac: Unadi
    ati: Unadi
    ati_: Unadi
    atran: Unadi
    atrin: Unadi
    aTa: Unadi
    adi: Unadi
    an: Unadi
    ani: Unadi
    anuN: Unadi
    anya: Unadi
    anyuc: Unadi
    apa: Unadi
    abaka: Unadi
    ambac: Unadi
    aBac: Unadi
    ama: Unadi
    amac: Unadi
    ambaj: Unadi
    ayu: Unadi
    ara: Unadi
    aran: Unadi
    aran_: Unadi
    aru: Unadi
    al: Unadi
    alac: Unadi
    alic: Unadi
    avi: Unadi
    asa: Unadi
    asac: Unadi
    asAnac: Unadi
    asi: Unadi
    asun: Unadi
    A: Unadi
    Aka: Unadi
    AgUc: Unadi
    Awac: Unadi
    ARaka: Unadi
    Atu: Unadi
    Atfkan: Unadi
    Anaka: Unadi
    Anac: Unadi
    Anuk: Unadi
    Anya: Unadi
    Ayya: Unadi
    Aran: Unadi
    Ala: Unadi
    Alac: Unadi
    AlaY: Unadi
    AlIyac: Unadi
    Asa: Unadi
    Asi: Unadi
    i: Unadi
    ikan: Unadi
    iji: Unadi
    iY: Unadi
    iR: Unadi
    ita: Unadi
    itac: Unadi
    itan: Unadi
    iti: Unadi
    itnuc: Unadi
    itra: Unadi
    itvan: Unadi
    iTin: Unadi
    in_: Unadi
    inac: Unadi
    inaR: Unadi
    inan: Unadi
    ini: Unadi
    imanic: Unadi
    imanin: Unadi
    ilac: Unadi
    izWac: Unadi
    izWuc: Unadi
    izRuc: Unadi
    isan: Unadi
    isi: Unadi
    isin: Unadi
    I: Unadi
    Ikan: Unadi
    Ici: Unadi
    Ida: Unadi
    Irac: Unadi
    Iran: Unadi
    Izan: Unadi
    u: Unadi
    ukan: Unadi
    uqac: Unadi
    uR: Unadi
    uti: Unadi
    utra: Unadi
    una: Unadi
    unan: Unadi
    unasi: Unadi
    uni: Unadi
    unta: Unadi
    unti: Unadi
    uma: Unadi
    umBa: Unadi
    urac: Unadi
    uran: Unadi
    uran_: Unadi
    urin: Unadi
    ulac: Unadi
    uli: Unadi
    uzac: Unadi
    usi: Unadi
    U: Unadi
    Uka: Unadi
    UkaR: Unadi
    UKa: Unadi
    UTan: Unadi
    Uma: Unadi
    Ur: Unadi
    Uran: Unadi
    Uzan: Unadi
    f: Unadi
    ftin: Unadi
    fn_: Unadi
    eRu: Unadi
    eRya: Unadi
    erak: Unadi
    elimac: Unadi
    otac: Unadi
    oran: Unadi
    olac: Unadi
    ka: Unadi
    kak: Unadi
    kaNkaRa: Unadi
    kaRa: Unadi
    katu: Unadi
    katnic: Unadi
    katra: Unadi
    kTan: Unadi
    kan: Unadi
    kanasi: Unadi
    kanin: Unadi
    kanum: Unadi
    kanyan: Unadi
    kanyuc: Unadi
    kapa: Unadi
    kapan: Unadi
    kamin: Unadi
    kayan: Unadi
    karan: Unadi
    kala: Unadi
    kAku: Unadi
    kAlan: Unadi
    kikan: Unadi
    kitac: Unadi
    kindac: Unadi
    kirac: Unadi
    kizyan: Unadi
    kIkac: Unadi
    kIkan: Unadi
    kIwan: Unadi
    ku: Unadi
    kuk: Unadi
    kukan: Unadi
    kuzan: Unadi
    kU: Unadi
    kta: Unadi
    ktnu: Unadi
    ktra: Unadi
    kTin: Unadi
    kna: Unadi
    knin: Unadi
    kmalan: Unadi
    kyu: Unadi
    kyun: Unadi
    kran: Unadi
    kraran: Unadi
    kri: Unadi
    krin: Unadi
    krukan: Unadi
    krun: Unadi
    kla: Unadi
    kvan: Unadi
    kvanip: Unadi
    kvin: Unadi
    kvip: Unadi
    kvun: Unadi
    ksaran: Unadi
    ksi: Unadi
    ksu: Unadi
    kseyya: Unadi
    ksna: Unadi
    Ka: Unadi
    ga: Unadi
    gak: Unadi
    gaR: Unadi
    gan: Unadi
    GaTin: Unadi
    caw: Unadi
    catu: Unadi
    cik: Unadi
    Jac: Unadi
    Jic: Unadi
    YuR: Unadi
    wa: Unadi
    wan: Unadi
    wizac: Unadi
    Wa: Unadi
    qa: Unadi
    qau: Unadi
    qraw: Unadi
    qati: Unadi
    qavatu: Unadi
    qimi: Unadi
    qutac: Unadi
    qun: Unadi
    qumsun: Unadi
    qU: Unadi
    qE: Unadi
    qEsi: Unadi
    qo: Unadi
    qosi: Unadi
    qO: Unadi
    qri: Unadi
    Qa: Unadi
    Ritran: Unadi
    Ru: Unadi
    Rukan: Unadi
    ta: Unadi
    takan: Unadi
    tan: Unadi
    tanan: Unadi
    taSan: Unadi
    taSasun: Unadi
    ti: Unadi
    tikan: Unadi
    tu: Unadi
    tun: Unadi
    tfc: Unadi
    tfn: Unadi
    tnaR: Unadi
    tyuk: Unadi
    tra: Unadi
    tran: Unadi
    trin: Unadi
    trip: Unadi
    tvan: Unadi
    Tak: Unadi
    da: Unadi
    dan: Unadi
    Duk: Unadi
    na: Unadi
    nak: Unadi
    ni: Unadi
    nu: Unadi
    pa: Unadi
    pAsa: Unadi
    Pak: Unadi
    ban: Unadi
    Ba: Unadi
    Ban: Unadi
    mak: Unadi
    madik: Unadi
    man: Unadi
    mani: Unadi
    maniR: Unadi
    manin: Unadi
    mi: Unadi
    min: Unadi
    muk: Unadi
    ya: Unadi
    yak: Unadi
    yat: Unadi
    yatuc: Unadi
    yuk: Unadi
    yuc: Unadi
    yun: Unadi
    ra: Unadi
    rak: Unadi
    ran: Unadi
    ru: Unadi
    lak: Unadi
    va: Unadi
    vaR: Unadi
    van: Unadi
    vanip: Unadi
    varaw: Unadi
    valaY: Unadi
    vAlac: Unadi
    vAlan: Unadi
    vin: Unadi
    vun: Unadi
    Sak: Unadi
    Sun: Unadi
    SvaR: Unadi
    zivan: Unadi
    zwran: Unadi
    zvarac: Unadi
    sa: Unadi
    san: Unadi
    sara: Unadi
    sikan: Unadi
    Tan: Unadi
    sman: Unadi
    sya: Unadi
    syan: Unadi
    @staticmethod
    def choices() -> List[Unadi]: ...
    @staticmethod
    def from_string(val: str) -> Unadi: ...
    @property
    def drshya(self) -> str: ...
    @property
    def anubandhas(self) -> List[Anubandha]: ...

class Vacana(_Enum):
    Eka: Vacana
    Dvi: Vacana
    Bahu: Vacana
    @staticmethod
    def choices() -> List[Vacana]: ...
    @staticmethod
    def from_string(val: str) -> Vacana: ...

class Vibhakti(_Enum):
    Prathama: Vibhakti
    Dvitiya: Vibhakti
    Trtiya: Vibhakti
    Caturthi: Vibhakti
    Panchami: Vibhakti
    Sasthi: Vibhakti
    Saptami: Vibhakti
    Sambodhana: Vibhakti
    @staticmethod
    def choices() -> List[Vibhakti]: ...
    @staticmethod
    def from_string(val: str) -> Vibhakti: ...

class Vikarana(_Enum):
    aN: Vikarana
    u: Vikarana
    ksa: Vikarana
    caN: Vikarana
    ciR: Vikarana
    cli: Vikarana
    tAsi: Vikarana
    yak: Vikarana
    Sa: Vikarana
    Sap: Vikarana
    Snam: Vikarana
    SnA: Vikarana
    Snu: Vikarana
    Syan: Vikarana
    sic: Vikarana
    sya: Vikarana
    sip: Vikarana
    @staticmethod
    def choices() -> List[Vikarana]: ...
    @staticmethod
    def from_string(val: str) -> Vikarana: ...
    @property
    def drshya(self) -> str: ...
    @property
    def anubandhas(self) -> List[Anubandha]: ...
