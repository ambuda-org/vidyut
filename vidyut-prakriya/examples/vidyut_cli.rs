//! A command line interface for Lisp-style expressions: it evaluates an expression and prints the
//! resulting prakriyas. The grammar and evaluation live in `vidyut_prakriya::vyakarana_lisp_wrap`;
//! this file does the terminal work (line editing, scripts, and printing).
//!
//! With no arguments, starts an interactive prompt with line editing and history. Type `help`
//! for examples and `quit` (or Ctrl-D) to exit. Unbalanced parentheses continue onto the next
//! line. `output devanagari` and `output slp1` switch the script of the results (or set
//! `VIDYUT_OUTPUT`). Devanagari input is accepted anywhere that SLP1 is.
//!
//!     cargo run --example vidyut_cli
//!
//! With arguments, evaluates a single expression and exits. Usage:
//!
//!     cargo run --example vidyut_cli -- \
//!         "(tiN (:DAtu (jYA\\ kryAdi) (sanAdi san)) (la~w kartari Prathama eka))"
//!
//!     cargo run --example vidyut_cli -- \
//!         "(tiN (:nAmaDAtu putra kyac) (la~w kartari Prathama eka))"
//!
//! In debug mode, prakriyas will also include debug information. To exclude this debug
//! information, build with `--release` instead.
//!
//!     cargo run --example vidyut_cli -- "(kft (:DAtu (BU BvAdi)) tavya)"
//!
//!     cargo run --example vidyut_cli -- \
//!         "(tadDita (:prAtipadika upagu) aR (arTa tasya-apatyam))"
//!
//!     cargo run --example vidyut_cli -- \
//!         "(sup (:prAtipadika rAma) puM tftIyA eka)"
//!
//!     cargo run --example vidyut_cli -- \
//!         "(samAsa tatpuruza (:sup (:prAtipadika rAjan) puM zazWI eka) \
//!                             (:sup (:prAtipadika puruza) puM praTamA eka))"
//!
//! A samasa starts with its vigraha-vakya, with one line for each compound that it contains:
//!
//!     cargo run --example vidyut_cli -- \
//!         "(samAsa kevala (:avyaya na) (:sup (:prAtipadika eka) puM praTamA eka))"
//!
//!     cargo run --example vidyut_cli -- "(strI (:prAtipadika nara))"
//!//! The grammar is documented in `src/vyakarana_lisp_wrap.rs` and `examples/lisp_expression.md`.
use std::cell::{Cell, RefCell};
use std::process;
use unicode_width::UnicodeWidthStr;
use vidyut_lipi::{Lipika, Scheme};
use vidyut_prakriya::args::VigrahaStep;
use vidyut_prakriya::vyakarana_lisp_codec::{decode_expression, encode_expression};
use vidyut_prakriya::vyakarana_lisp_wrap::*;
use vidyut_prakriya::{Dhatupatha, Vyakarana};

thread_local! {
    /// The script used for output.
    static OUTPUT: Cell<Scheme> = const { Cell::new(Scheme::Slp1) };
    static LIPIKA: RefCell<Lipika> = RefCell::new(Lipika::new());
}

/// Parses an output scheme name: `slp1` or `devanagari` (also `deva`, `dev`).
fn parse_output_scheme(name: &str) -> Result<Scheme, String> {
    match name.to_ascii_lowercase().as_str() {
        "slp1" => Ok(Scheme::Slp1),
        "devanagari" | "deva" | "dev" => Ok(Scheme::Devanagari),
        _ => Err(format!(
            "unknown output scheme `{}` (expected slp1 or devanagari)",
            name
        )),
    }
}

/// Returns the name of `scheme` as used by the `output` command.
fn output_scheme_name(scheme: Scheme) -> &'static str {
    match scheme {
        Scheme::Devanagari => "devanagari",
        _ => "slp1",
    }
}

fn set_output(scheme: Scheme) {
    OUTPUT.with(|o| o.set(scheme));
}

fn output_scheme() -> Scheme {
    OUTPUT.with(|o| o.get())
}

/// Converts SLP1 text to the current output script.
fn to_output(text: &str) -> String {
    let scheme = output_scheme();
    if scheme == Scheme::Slp1 {
        return text.to_string();
    }
    LIPIKA.with(|l| l.borrow_mut().transliterate(text, Scheme::Slp1, scheme))
}

/// Returns true if `text` has a character in the Devanagari block.
fn has_devanagari(text: &str) -> bool {
    text.chars().any(|c| ('\u{0900}'..='\u{097F}').contains(&c))
}

/// Converts `text` to SLP1 if it is Devanagari. Other text is returned as it is.
fn to_slp1(text: &str) -> String {
    if !has_devanagari(text) {
        return text.to_string();
    }
    LIPIKA.with(|l| {
        l.borrow_mut()
            .transliterate(text, Scheme::Devanagari, Scheme::Slp1)
    })
}

/// Converts every Devanagari atom in `sexp` to SLP1, so that Devanagari and SLP1 can be mixed.
///
/// Devanagari digits become ASCII digits, so that the numeric vibhakti and vacana aliases work.
fn normalize(sexp: Sexp) -> Sexp {
    sexp.map_atoms(&mut |a| to_slp1(a))
}

/// Renders `table` as aligned columns. Several forms in one cell are joined with ` / `, and an
/// empty cell is `-`.
fn render_table(table: &Table) -> String {
    // Display width, so that combining marks in Devanagari take no space.
    let width = |s: &str| UnicodeWidthStr::width(s);
    let text: Vec<Vec<String>> = table
        .cells
        .iter()
        .map(|row| {
            row.iter()
                .map(|c| {
                    if c.is_empty() {
                        "-".to_string()
                    } else {
                        c.iter()
                            .map(|x| to_output(x))
                            .collect::<Vec<_>>()
                            .join(" / ")
                    }
                })
                .collect()
        })
        .collect();
    let row_labels: Vec<String> = table.row_labels.iter().map(|x| to_output(x)).collect();
    let col_labels: Vec<String> = table.col_labels.iter().map(|x| to_output(x)).collect();
    let label_w = row_labels.iter().map(|x| width(x)).max().unwrap_or(0);
    let col_w: Vec<usize> = (0..col_labels.len())
        .map(|j| {
            let cells = text.iter().map(|row| width(&row[j]));
            cells.chain([width(&col_labels[j])]).max().unwrap_or(0)
        })
        .collect();

    let mut out = String::new();
    let mut line = |label: &str, cols: Vec<&str>| {
        let pad = |s: &str, w: usize| format!("{}{}", s, " ".repeat(w.saturating_sub(width(s))));
        let mut s = pad(label, label_w);
        for (j, c) in cols.iter().enumerate() {
            s.push_str("  ");
            s.push_str(&pad(c, col_w[j]));
        }
        out.push_str(s.trim_end());
        out.push('\n');
    };
    line("", col_labels.iter().map(|x| x.as_str()).collect());
    for (i, row) in text.iter().enumerate() {
        line(&row_labels[i], row.iter().map(|x| x.as_str()).collect());
    }
    out
}

/// Returns the formatted history of `d`. If `d` is built on stems that were derived from
/// expressions, each derivation comes first, followed by a marker line. A blank line is added
/// where a krdanta or taddhitanta fragment starts or ends.
fn derivation_lines(d: &Derivation) -> Vec<String> {
    let mut lines = Vec::new();
    for base in &d.bases {
        lines.extend(derivation_lines(base));
        lines.push(format!(
            "{:<10} | ==== base derived: {} ====",
            "",
            to_output(&base.text)
        ));
    }
    // The dhatus come just before the history that starts from them.
    for dhatu in &d.dhatus {
        lines.push(format!(
            "{:<10} | ( {} {} )",
            "",
            to_output(&dhatu.upadesha),
            to_output(&dhatu.artha)
        ));
    }
    for (i, step) in d.steps.iter().enumerate() {
        // A blank line separates the fragments of the word that were derived on their own (a
        // krdanta or a taddhitanta), but does not start the history.
        if step.fragment_start && i > 0 {
            lines.push(String::new());
        }
        // The first step of a derivation follows a base that is shown apart, with its own marker.
        if let Some(text) = step.finished_base.as_ref().filter(|_| i > 0) {
            lines.push(format!(
                "{:<10} | ==== base derived: {} ====",
                "",
                to_output(text)
            ));
        }
        // Debug annotations are not Sanskrit, so they are not transliterated.
        let terms: Vec<String> = if step.is_debug {
            step.terms.clone()
        } else {
            step.terms.iter().map(|x| to_output(x)).collect()
        };
        lines.push(format!("{:<10} | {}", step.code, terms.join(" + ")));
    }
    lines
}

/// Prints `evaluation`. Warnings go to stderr.
fn print_evaluation(evaluation: &Evaluation) {
    for warning in &evaluation.warnings {
        eprintln!("warning: {}", warning);
    }
    print_vigraha(&evaluation.vigraha);
    for block in &evaluation.blocks {
        if let Some(title) = &block.title {
            println!("===== {} =====", to_output(title));
        }
        for section in &block.sections {
            if let Some(heading) = &section.heading {
                println!("===== {} =====", to_output(heading));
            }
            match &section.body {
                SectionBody::Derivations(derivations) => {
                    for d in derivations {
                        println!("{}", to_output(&d.text));
                        println!("---------------------------");
                        for line in derivation_lines(d) {
                            println!("{}", line);
                        }
                        println!("---------------------------");
                        println!("\n");
                    }
                }
                SectionBody::Table(table) => {
                    print!("{}", render_table(table));
                    println!();
                }
            }
        }
    }
}

/// Prints the vigraha-vakya of a samasa, one line for the samasa and one for each samasa that is
/// one of its padas. Prints nothing if `steps` is empty.
fn print_vigraha(steps: &[VigrahaStep]) {
    if steps.is_empty() {
        return;
    }
    println!("===== {} =====", to_output("vigraha vAkyam (kftrimam)"));
    for step in steps {
        let mut samasa = step.samasa.join(" / ");
        if let Some(linga) = step.linga {
            samasa = format!("{samasa} ({})", linga.as_str());
        }
        let vigrahas = step.vigrahas.join(" / ");
        println!("{}: {}", to_output(&samasa), to_output(&vigrahas));
    }
    println!();
}

/// Parses, normalizes and evaluates `input`, and prints the result. A samasa starts with its
/// vigraha-vakya.
fn evaluate(lisp: &LispEvaluator, input: &str) -> Result<(), String> {
    let sexp = normalize(parse(input)?);
    print_evaluation(&lisp.evaluate(&sexp)?);
    Ok(())
}

/// An example expression shown by `help`.
struct Example {
    /// The expression head this example belongs to.
    head: &'static str,
    description: &'static str,
    expr: &'static str,
}

/// Example expressions. This is the source of truth for the `help` command and the usage text,
/// and a unit test checks that each one evaluates.
const EXAMPLES: &[Example] = &[
    Example {
        head: "tiN",
        description: "A single tinanta",
        expr: "(tiN (:DAtu (BU BvAdi)) (la~w kartari Prathama eka))",
    },
    Example {
        head: "tiN",
        description: "All vacanas of one purusha",
        expr: "(tiN (:DAtu (BU BvAdi)) (la~w kartari Prathama))",
    },
    Example {
        head: "tiN",
        description: "All purushas and vacanas",
        expr: "(tiN (:DAtu (BU BvAdi)) (la~w kartari))",
    },
    Example {
        head: "tiN",
        description: "A dhatu with a sanadi (mind the `\\` in the upadesha)",
        expr: "(tiN (:DAtu (jYA\\ kryAdi) (sanAdi san)) (la~w kartari Prathama eka))",
    },
    Example {
        head: "tiN",
        description: "A dhatu with prefixes",
        expr: "(tiN (:DAtu (BU BvAdi) (upasarga pra)) (la~w kartari Prathama eka))",
    },
    Example {
        head: "tiN",
        description: "A nama-dhatu",
        expr: "(tiN (:nAmaDAtu putra kyac) (la~w kartari Prathama eka))",
    },
    Example {
        head: "tiN",
        description: "A nama-dhatu with Ric",
        expr: "(tiN (:nAmaDAtu pawu Ric) (la~w kartari Prathama eka))",
    },
    Example {
        head: "kft",
        description: "A krdanta",
        expr: "(kft (:DAtu (BU BvAdi)) tavya)",
    },
    Example {
        head: "kft",
        description: "A krdanta with an artha",
        expr: "(kft (:DAtu (qukf\\Y tanAdi)) Rvul (arTa kartA))",
    },
    Example {
        head: "tadDita",
        description: "A taddhitanta",
        expr: "(tadDita (:prAtipadika upagu) aR (arTa tasya-apatyam))",
    },
    Example {
        head: "tadDita",
        description: "A taddhitanta on a taddhitanta",
        expr: "(tadDita (:tadDita (:prAtipadika upagu) aR) tva)",
    },
    Example {
        head: "tadDita",
        description: "Every pratyaya that has a sense",
        expr: "(tadDita (:prAtipadika go) * (arTa tasya-vikAraH))",
    },
    Example {
        head: "sup",
        description: "A single subanta",
        expr: "(sup (:prAtipadika rAma) puM tftIyA eka)",
    },
    Example {
        head: "sup",
        description: "A full paradigm (24 forms)",
        expr: "(sup (:prAtipadika rAma) puM)",
    },
    Example {
        head: "sup",
        description: "An avyaya",
        expr: "(sup (:avyaya svar))",
    },
    Example {
        head: "sup",
        description: "A stem that ends in a nyAp-pratyaya",
        expr: "(sup (:nyAp nadI) strI praTamA eka)",
    },
    Example {
        head: "sup",
        description: "A subanta on a strI-pratyaya stem",
        expr: "(sup (:strI (:prAtipadika nara)) strI tftIyA eka)",
    },
    Example {
        head: "samAsa",
        description: "A tatpurusha",
        expr: "(samAsa tatpuruza (:sup (:prAtipadika rAjan) puM zazWI eka) \
               (:sup (:prAtipadika puruza) puM praTamA eka))",
    },
    Example {
        head: "vAkya",
        description: "A sentence of a subanta and a tinanta",
        expr: "(vAkya (:sup (:prAtipadika rAma) puM praTamA eka) \
               (:tiN (:DAtu (BU BvAdi)) (la~w kartari praTama eka)))",
    },
    Example {
        head: "strI",
        description: "A strI-pratyaya",
        expr: "(strI (:prAtipadika nara))",
    },
    Example {
        head: "strI",
        description: "A strI-pratyaya with an artha (4.1.20)",
        expr: "(strI (:prAtipadika kumAra) (arTa vayasi-praTame))",
    },
];

/// Grammar summary per head, shown by `help <head>`.
const GRAMMARS: &[(&str, &str)] = &[
    ("tiN", "(tiN DHATU (LAKARA PRAYOGA [PURUSHA] [VACANA]) [(mANyoge true)])"),
    ("kft", "(kft DHATU KRT KRT_OPTION*)"),
    ("tadDita", "(tadDita PRATIPADIKA TADDHITA TADDHITA_OPTION*)"),
    ("sup", "(sup PRATIPADIKA LINGA [VIBHAKTI] [VACANA])"),
    ("samAsa", "(samAsa SAMASA_TYPE SUP SUP+ [(strI true)])"),
    ("strI", "(strI PRATIPADIKA STRI_OPTION*)"),
    ("vAkya", "(vAkya PADA PADA+)  ; PADA := SUP | (:tiN DHATU (LAKARA PRAYOGA [PURUSHA] [VACANA]) [(mANyoge true)])"),
];

const HEADS: &[&str] = &["tiN", "kft", "tadDita", "sup", "samAsa", "strI", "vAkya"];

fn print_examples(heads: &[&str]) {
    for head in heads {
        if let Some((_, grammar)) = GRAMMARS.iter().find(|(h, _)| h == head) {
            println!("{}", grammar);
        }
        for ex in EXAMPLES.iter().filter(|ex| ex.head == *head) {
            println!("  # {}", ex.description);
            println!("  {}", ex.expr);
        }
        println!();
    }
}

fn print_help(topic: Option<&str>) {
    match topic {
        None => {
            println!("Type an expression to evaluate it. Examples:\n");
            print_examples(HEADS);
            println!("Commands:");
            println!(
                "  help [HEAD]  show examples (HEAD is one of: {})",
                HEADS.join(", ")
            );
            println!(
                "  output NAME  print results in slp1 (default) or devanagari; no NAME shows it"
            );
            println!("  encode EXPR  print a short string that holds EXPR and detects changes");
            println!("  decode STR   print the expression that `encode` made STR from");
            println!("  quit         leave (also: exit, Ctrl-D)");
            println!("Run `help HEAD` for one head only. See examples/lisp_expression.md for the");
            println!("full grammar.");
        }
        Some(t) => match HEADS.iter().find(|h| {
            // `taddhita` is an alias of `tadDita`.
            h.eq_ignore_ascii_case(if t.eq_ignore_ascii_case("taddhita") {
                "tadDita"
            } else {
                t
            })
        }) {
            Some(head) => print_examples(&[head]),
            None => println!("unknown head `{}`; choose one of: {}", t, HEADS.join(", ")),
        },
    }
}

/// Returns true if `input` has more `(` than `)`.
fn is_incomplete(input: &str) -> bool {
    let mut depth: i64 = 0;
    for t in tokenize(input) {
        match t.as_str() {
            "(" => depth += 1,
            ")" => depth -= 1,
            _ => {}
        }
    }
    depth > 0
}

/// Lets multi-line expressions be entered by waiting for balanced parentheses.
struct ExprHelper;

impl rustyline::validate::Validator for ExprHelper {
    fn validate(
        &self,
        ctx: &mut rustyline::validate::ValidationContext,
    ) -> rustyline::Result<rustyline::validate::ValidationResult> {
        use rustyline::validate::ValidationResult;
        Ok(if is_incomplete(ctx.input()) {
            ValidationResult::Incomplete
        } else {
            ValidationResult::Valid(None)
        })
    }
}
impl rustyline::completion::Completer for ExprHelper {
    type Candidate = String;
}
impl rustyline::hint::Hinter for ExprHelper {
    type Hint = String;
}
impl rustyline::highlight::Highlighter for ExprHelper {}
impl rustyline::Helper for ExprHelper {}

/// Evaluates `input`, reporting errors and library panics without exiting. Returns true on
/// success.
fn evaluate_reporting(lisp: &LispEvaluator, input: &str) -> bool {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| evaluate(lisp, input)));
    match result {
        Ok(Ok(())) => true,
        Ok(Err(e)) => {
            eprintln!("error: {}", e);
            false
        }
        Err(_) => {
            eprintln!("error: internal error while deriving this expression");
            false
        }
    }
}

/// Writes `sexp` on one line.
fn sexp_to_text(sexp: &Sexp) -> String {
    match sexp {
        Sexp::Atom(a) => a.clone(),
        Sexp::List(items) => {
            let parts: Vec<String> = items.iter().map(sexp_to_text).collect();
            format!("({})", parts.join(" "))
        }
    }
}

/// Runs `encode EXPRESSION` or `decode STRING`. Returns None if `line` is neither, and otherwise
/// whether the command worked.
///
/// `encode` prints a short string that holds the expression and detects changes, and `decode`
/// prints the expression (in SLP1) back from it.
fn run_codec(line: &str) -> Option<bool> {
    let line = line.trim();
    let (command, rest) = line.split_once(char::is_whitespace)?;
    let result = match command {
        "encode" => parse(rest.trim())
            .map_err(|e| format!("cannot encode the expression: {e}"))
            .and_then(|sexp| {
                encode_expression(&sexp_to_text(&normalize(sexp))).map_err(|e| e.to_string())
            }),
        "decode" => decode_expression(rest.trim()).map_err(|e| e.to_string()),
        _ => return None,
    };
    Some(match result {
        Ok(text) => {
            println!("{}", text);
            true
        }
        Err(e) => {
            eprintln!("error: {}", e);
            false
        }
    })
}

fn history_path() -> Option<std::path::PathBuf> {
    std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".vidyut_lisp_history"))
}

/// Runs the interactive loop.
fn repl(lisp: &LispEvaluator) {
    use rustyline::error::ReadlineError;
    use std::io::IsTerminal;

    let interactive = std::io::stdin().is_terminal();
    let mut editor = match rustyline::Editor::<ExprHelper, rustyline::history::FileHistory>::new() {
        Ok(e) => e,
        Err(e) => {
            eprintln!("error: could not start the line editor: {}", e);
            process::exit(1);
        }
    };
    editor.set_helper(Some(ExprHelper));
    let history = history_path();
    if let Some(path) = &history {
        let _ = editor.load_history(path);
    }
    if interactive {
        println!("Type `help` for examples and `quit` to exit.");
    }

    let prompt = if interactive { "vidyut> " } else { "" };
    loop {
        match editor.readline(prompt) {
            Ok(line) => {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                let _ = editor.add_history_entry(line);
                let mut words = line.split_whitespace();
                match (words.next(), words.next(), words.next()) {
                    (Some("quit" | "exit"), None, _) => break,
                    (Some("help" | "?"), topic, None) => print_help(topic),
                    (Some("output"), None, _) => {
                        println!("output: {}", output_scheme_name(output_scheme()))
                    }
                    (Some("output"), Some(name), None) => match parse_output_scheme(name) {
                        Ok(scheme) => set_output(scheme),
                        Err(e) => eprintln!("error: {}", e),
                    },
                    _ => {
                        if run_codec(line).is_none() {
                            evaluate_reporting(lisp, line);
                        }
                    }
                }
            }
            // Ctrl-C: discard the current line.
            Err(ReadlineError::Interrupted) => continue,
            // Ctrl-D.
            Err(ReadlineError::Eof) => break,
            Err(e) => {
                eprintln!("error: {}", e);
                break;
            }
        }
    }

    if let Some(path) = &history {
        let _ = editor.save_history(path);
    }
}

fn main() {
    let input = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    let v = Vyakarana::new();
    let dhatupatha = Dhatupatha::from_text(include_str!("../data/dhatupatha.tsv"))
        .expect("bundled dhatupatha is valid");
    let lisp = LispEvaluator::new(&v, &dhatupatha);
    if let Ok(name) = std::env::var("VIDYUT_OUTPUT") {
        match parse_output_scheme(&name) {
            Ok(scheme) => set_output(scheme),
            Err(e) => eprintln!("warning: VIDYUT_OUTPUT: {}", e),
        }
    }

    if input.trim().is_empty() {
        repl(&lisp);
        return;
    }
    let ok = match run_codec(&input) {
        Some(ok) => ok,
        None => evaluate_reporting(&lisp, &input),
    };
    if !ok {
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lisp() -> LispEvaluator<'static> {
        let v: &'static Vyakarana = Box::leak(Box::new(Vyakarana::new()));
        let patha = Dhatupatha::from_text(include_str!("../data/dhatupatha.tsv"))
            .expect("bundled dhatupatha is valid");
        LispEvaluator::new(v, &patha)
    }

    fn eval(lisp: &LispEvaluator, input: &str) -> Evaluation {
        lisp.evaluate(&normalize(parse(input).unwrap())).unwrap()
    }

    #[test]
    fn all_help_examples_evaluate() {
        let l = lisp();
        for ex in EXAMPLES {
            assert!(HEADS.contains(&ex.head), "{}", ex.head);
            evaluate(&l, ex.expr).unwrap_or_else(|e| panic!("{}: {}", ex.expr, e));
        }
    }

    #[test]
    fn table_renders_aligned_columns() {
        let t = Table::from_entries(vec![
            ("praTama".into(), "eka".into(), vec!["Bavati".into()]),
            (
                "praTama".into(),
                "dvi".into(),
                vec!["BavataH".into(), "x".into()],
            ),
            ("maDyama".into(), "eka".into(), vec!["Bavasi".into()]),
            ("maDyama".into(), "dvi".into(), vec![]),
        ]);
        assert_eq!(
            render_table(&t),
            "         eka     dvi\n\
             praTama  Bavati  BavataH / x\n\
             maDyama  Bavasi  -\n"
        );
    }

    #[test]
    fn devanagari_atoms_are_normalized_to_slp1() {
        let l = lisp();
        let sexp = normalize(parse("(sup (:prAtipadika राम) puM तृतीया ३)").unwrap());
        let args = l.eval_sup(&sexp, false).unwrap();
        let slp1 = l
            .eval_sup(
                &parse("(sup (:prAtipadika rAma) puM tftIyA 3)").unwrap(),
                false,
            )
            .unwrap();
        assert_eq!(args, slp1);
    }

    #[test]
    fn devanagari_dhatu_resolves_to_the_full_upadesha() {
        let l = lisp();
        // `jYA\` is the only jYA in kryAdi.
        let sexp = normalize(parse("(:DAtu (ज्ञा क्र्यादि))").unwrap());
        let d = l.eval_any_dhatu(&sexp).unwrap().remove(0);
        assert_eq!(d.aupadeshika(), Some("jYA\\"));
        let sexp = normalize(parse("(:DAtu (भू भ्वादि))").unwrap());
        let d = l.eval_any_dhatu(&sexp).unwrap().remove(0);
        assert_eq!(d.aupadeshika(), Some("BU"));
    }

    #[test]
    fn devanagari_upasarga_option() {
        let l = lisp();
        let sexp = normalize(parse("(:DAtu (भू भ्वादि) (उपसर्ग प्र))").unwrap());
        let d = l.eval_any_dhatu(&sexp).unwrap().remove(0);
        assert_eq!(d.prefixes(), &["pra".to_string()]);
    }

    #[test]
    fn devanagari_head_aliases() {
        let l = lisp();
        // `:धातु` is `:DAtu`, which `:dhatu` is an alias of.
        let sexp = normalize(parse("(:धातु (भू भ्वादि))").unwrap());
        assert_eq!(l.eval_any_dhatu(&sexp).unwrap().len(), 1);
        let sexp = normalize(parse("(कृत् (:धातु (भू भ्वादि)) तव्य)").unwrap());
        assert!(!l.eval_krdanta(&sexp).unwrap().is_empty());
    }

    #[test]
    fn devanagari_nama_dhatu_head() {
        let l = lisp();
        // `:नामधातु` is `:nAmaDAtu`.
        let sexp = normalize(parse("(:नामधातु putra kyac)").unwrap());
        assert_eq!(l.eval_any_dhatu(&sexp).unwrap().len(), 1);
    }

    #[test]
    fn output_scheme_names() {
        assert_eq!(parse_output_scheme("SLP1").unwrap(), Scheme::Slp1);
        assert_eq!(
            parse_output_scheme("Devanagari").unwrap(),
            Scheme::Devanagari
        );
        assert_eq!(parse_output_scheme("deva").unwrap(), Scheme::Devanagari);
        assert!(parse_output_scheme("iast").is_err());
    }

    #[test]
    fn devanagari_output_is_aligned_by_display_width() {
        set_output(Scheme::Devanagari);
        let t = Table::from_entries(vec![
            ("praTama".into(), "eka".into(), vec!["Bavati".into()]),
            ("praTama".into(), "dvi".into(), vec!["BavataH".into()]),
            ("maDyama".into(), "eka".into(), vec!["Bavasi".into()]),
            ("maDyama".into(), "dvi".into(), vec!["BavaTaH".into()]),
        ]);
        let out = render_table(&t);
        set_output(Scheme::Slp1);
        assert!(out.contains("भवति"), "{}", out);
        // The `dvi` column starts at the same display width in each row.
        let starts: Vec<_> = out
            .lines()
            .skip(1)
            .map(|l| UnicodeWidthStr::width(l.split("  ").next().unwrap()))
            .collect();
        assert_eq!(starts[0], starts[1]);
    }

    #[test]
    fn history_includes_the_derivation_of_a_pratipadika_expression() {
        let l = lisp();
        let r = eval(
            &l,
            "(tadDita (:prAtipadika (kft (:DAtu (dfha~ BvAdi)) kta)) izWan)",
        );
        let SectionBody::Derivations(ds) = &r.blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        let d = ds.iter().find(|d| d.text == "dfhitizWa").expect("derived");
        let lines = derivation_lines(d);
        let marker = lines
            .iter()
            .position(|l| l.contains("==== base derived: dfhita ===="))
            .expect("has marker");
        // The krdanta's derivation (3.2.102, kta) comes before the marker, and the taddhita's
        // after.
        assert!(
            lines[..marker].iter().any(|l| l.starts_with("3.2.102")),
            "{:?}",
            lines
        );
        assert!(
            lines[marker..].iter().any(|l| l.starts_with("5.3.55")),
            "{:?}",
            lines
        );
    }

    #[test]
    fn detects_incomplete_input() {
        assert!(is_incomplete("(sup (:prAtipadika rAma)"));
        assert!(!is_incomplete("(sup (:prAtipadika rAma) puM)"));
        assert!(!is_incomplete("a)"));
        assert!(!is_incomplete(""));
    }
}
