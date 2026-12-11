//! Generates `www/vishnu.html` from `scripts/vishnu/vishnu-output.csv`.
//!
//! The page has one row per word of the Vishnu Sahasranama: its Devanagari, its SLP1, the BASya
//! comments, and the Lisp expression that derives it. A click on the Devanagari or the SLP1 shows
//! the derivation below the row, with the widget (`www/static/vidyut-widget.js`). Cmd-click,
//! Ctrl-click and middle-click open the Advanced tab of `index.html` with that expression, as does
//! a plain click if the script cannot run (for one, if the page is opened as a file).
//!
//! The CSV needs a header row with these columns, in any order (other columns are ignored):
//!
//! - `BASya comments`: free text, shown as is. Use `--` for no comment.
//! - `Devanagari`: the word. The page shows it as `ॐ <word> नमः`.
//! - `SLP1`: the word in SLP1.
//! - `Lisp`: the expression, in Devanagari or SLP1. Shown as is (a field may span several lines).
//!
//! Usage (from `vidyut-prakriya/`):
//!
//! ```text
//! cargo run --release --example make_vishnu_html
//! cargo run --release --example make_vishnu_html -- --start 501 --end 1000 --output www/vishnu2.html
//! ```
//!
//! Options (all optional):
//!
//! - `--input FILE`: the CSV. Default: `scripts/vishnu/vishnu-output.csv`.
//! - `--output FILE`: the page. Default: `www/vishnu.html`.
//! - `--copy FILE`: also copy the page to `FILE`. Default: `www-release/vishnu.html`, but only if
//!   `--output` is not given, so a trial page never replaces the released one.
//! - `--no-copy`: do not copy.
//! - `--start N`, `--end N`: the rows to include, counting the rows after the header from 1.
//!   Default: 1 to 500.
//!
//! The link of a row is `index.html?tab=advanced&lispz=...`, where `lispz` is the compact encoding
//! of the expression in SLP1. The Devanagari of the expression becomes SLP1 as the web app does it
//! (`lispToSlp1` in `www/static/vidyut-prakriya-app.js`): Devanagari digits become ASCII digits,
//! the anudatta mark is `\` and the svarita mark is `^`, and every other run of Devanagari is
//! transliterated.
//!
//! Run it again whenever the CSV changes.

use std::fs;
use std::process::exit;

use vidyut_lipi::{Lipika, Scheme};
use vidyut_prakriya::vyakarana_lisp_codec::encode_expression;

const CSS: &str = "  body { font-family: system-ui, sans-serif; margin: 1rem; }
  table.words { border-collapse: collapse; }
  table.words > * > tr > th, table.words > * > tr > td { border: 1px solid #bbb; padding: 4px 8px; vertical-align: top; text-align: left; }
  table.words > thead > tr > th { position: sticky; top: 0; background: #eee; z-index: 1; }
  table.words > tbody > tr.open > td { background: #f3ead0; }
  table.words > tbody > tr.panel > td { background: #fbf6e9; border-left: 4px solid #b9a36a; }
  div.prakriya { max-width: 60rem; }
  div.prakriya table.vw-prakriya, div.prakriya .vw-vigraha table { background: #fff; }
  /* The vigraha-vakya is smaller than the word below it, which is the link (1.25rem). */
  div.prakriya .vw-vigraha-title, div.prakriya .vw-vigraha table { font-size: 1rem; line-height: 1.5rem; }
  /* The button stays in view while a long derivation scrolls, below the header of the page. */
  div.bar { position: sticky; top: 2.5rem; max-width: 60rem; text-align: right; }
  button.close { background: #e6d9b8; color: #3b2f14; border: 1px solid #b9a36a; border-radius: 4px; padding: 2px 10px; cursor: pointer; }
  td.n { text-align: right; }
  td.dev { font-size: 1.1em; }
  td.bhasya { min-width: 12ch; }
  pre.lisp { margin: 0; width: 60ch; overflow-x: auto; white-space: pre; font-size: 0.85em; }
";

/// Shows the derivation of a word below its row.
const SCRIPT: &str = r##"import { VidyutWidget } from "./static/vidyut-widget.js";

const words = document.querySelector("table.words");
let open = null; // { row, panel, widget }

function close() {
  open?.widget.destroy();
  open?.panel.remove();
  open?.row.classList.remove("open");
  open = null;
}

words.addEventListener("click", (event) => {
  const link = event.target.closest("a.word");
  if (!link || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
  const lispz = new URL(link.href).searchParams.get("lispz");
  if (!lispz) return;
  event.preventDefault();

  const row = link.closest("tr");
  const again = open?.row === row;
  const top = row.getBoundingClientRect().top;
  close();
  if (!again) {
    const panel = document.createElement("tr");
    panel.className = "panel";
    const cell = panel.appendChild(document.createElement("td"));
    cell.colSpan = row.cells.length;
    const bar = cell.appendChild(document.createElement("div"));
    bar.className = "bar";
    const button = bar.appendChild(document.createElement("button"));
    button.type = "button";
    button.className = "close";
    button.textContent = "Close \u00d7";
    button.addEventListener("click", () => {
      close();
      // The button may be far below its row.
      row.scrollIntoView({ block: "nearest" });
    });
    const div = cell.appendChild(document.createElement("div"));
    div.className = "prakriya";
    row.classList.add("open");
    row.after(panel);
    open = { row, panel, widget: VidyutWidget.render(div, { lispz, scheme: "light" }) };
  }
  // Closing a panel above this row would move the row. Keep it where it was.
  window.scrollBy(0, row.getBoundingClientRect().top - top);
});

document.querySelector("#help").textContent =
  "Click a word to see its derivation below it. Click it again, or Close, to close it. Cmd-click or Ctrl-click opens the Advanced tab.";
"##;

struct Options {
    input: String,
    output: String,
    copy: Option<String>,
    start: usize,
    end: usize,
}

fn parse_options() -> Options {
    let mut o = Options {
        input: "scripts/vishnu/vishnu-output.csv".to_string(),
        output: "www/vishnu.html".to_string(),
        copy: Some("www-release/vishnu.html".to_string()),
        start: 1,
        end: 500,
    };
    let mut output_given = false;
    let mut copy_given = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = |name: &str| {
            args.next().unwrap_or_else(|| {
                eprintln!("{name} needs a value");
                exit(2);
            })
        };
        match arg.as_str() {
            "--input" => o.input = value("--input"),
            "--output" => {
                o.output = value("--output");
                output_given = true;
            }
            "--copy" => {
                o.copy = Some(value("--copy"));
                copy_given = true;
            }
            "--no-copy" => {
                o.copy = None;
                copy_given = true;
            }
            "--start" => o.start = value("--start").parse().expect("--start is a number"),
            "--end" => o.end = value("--end").parse().expect("--end is a number"),
            _ => {
                eprintln!("unknown option `{arg}` (see the top of this file)");
                exit(2);
            }
        }
    }
    if output_given && !copy_given {
        o.copy = None;
    }
    o
}

/// Splits CSV text into records of fields. A quoted field may contain commas and newlines, and a
/// `""` inside it is a quote.
fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let mut records = Vec::new();
    let mut record = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(c);
            }
        } else {
            match c {
                '"' => in_quotes = true,
                ',' => record.push(std::mem::take(&mut field)),
                '\r' => {}
                '\n' => {
                    record.push(std::mem::take(&mut field));
                    records.push(std::mem::take(&mut record));
                }
                _ => field.push(c),
            }
        }
    }
    if !field.is_empty() || !record.is_empty() {
        record.push(field);
        records.push(record);
    }
    records
}

/// Escapes text for HTML, as Python's `html.escape` does.
fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            _ => out.push(c),
        }
    }
    out
}

/// Percent-encodes `s` (UTF-8) for a query parameter.
fn percent_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn is_devanagari(c: char) -> bool {
    ('\u{0900}'..='\u{097F}').contains(&c)
}

/// Converts the Devanagari in `input` to SLP1 and leaves other text as it is. This is
/// `lispToSlp1` of the web app.
fn lisp_to_slp1(lipika: &mut Lipika, input: &str) -> String {
    let mut prepared = String::with_capacity(input.len());
    for c in input.chars() {
        match c {
            '\u{0966}'..='\u{096F}' => prepared.push((b'0' + (c as u32 - 0x0966) as u8) as char),
            '\u{0952}' => prepared.push('\\'),
            '\u{0951}' | '\u{1CE1}' => prepared.push('^'),
            _ => prepared.push(c),
        }
    }

    let mut out = String::with_capacity(prepared.len());
    let mut run = String::new();
    let flush = |lipika: &mut Lipika, run: &mut String, out: &mut String| {
        if !run.is_empty() {
            out.push_str(&lipika.transliterate(run.as_str(), Scheme::Devanagari, Scheme::Slp1));
            run.clear();
        }
    };
    for c in prepared.chars() {
        if is_devanagari(c) {
            run.push(c);
        } else {
            flush(lipika, &mut run, &mut out);
            out.push(c);
        }
    }
    flush(lipika, &mut run, &mut out);
    out
}

fn main() {
    let o = parse_options();
    let text = fs::read_to_string(&o.input).unwrap_or_else(|e| {
        eprintln!("cannot read {}: {e}", o.input);
        exit(1);
    });
    let records = parse_csv(&text);
    let header = records.first().unwrap_or_else(|| {
        eprintln!("{} is empty", o.input);
        exit(1);
    });
    let column = |name: &str| {
        header
            .iter()
            .position(|h| h.trim() == name)
            .unwrap_or_else(|| {
                eprintln!("{} has no `{name}` column", o.input);
                exit(1);
            })
    };
    let (c_comment, c_dev, c_slp, c_lisp) = (
        column("BASya comments"),
        column("Devanagari"),
        column("SLP1"),
        column("Lisp"),
    );

    let mut lipika = Lipika::new();
    let mut rows = String::new();
    let mut failed = 0;
    for (i, record) in records.iter().enumerate().skip(1) {
        let n = i; // The rows after the header, counted from 1.
        if n < o.start || n > o.end {
            continue;
        }
        let get = |c: usize| record.get(c).map(String::as_str).unwrap_or("");
        let (comment, dev, slp, lisp) = (get(c_comment), get(c_dev), get(c_slp), get(c_lisp));

        // A word with no expression has no link.
        let href = if lisp.trim().is_empty() {
            None
        } else {
            let expression = lisp_to_slp1(&mut lipika, lisp.trim());
            Some(match encode_expression(&expression) {
                Ok(z) => format!("index.html?tab=advanced&amp;lispz={z}"),
                Err(e) => {
                    // Keep the link, with the text itself, as the web app does.
                    eprintln!("row {n} ({slp}): cannot encode the expression: {e}");
                    failed += 1;
                    format!(
                        "index.html?tab=advanced&amp;lisp={}",
                        escape(&percent_encode(lisp.trim()))
                    )
                }
            })
        };
        let link = |text: String| match &href {
            Some(href) => format!("<a class=\"word\" href=\"{href}\">{text}</a>"),
            None => text,
        };
        let comment = if comment.trim().is_empty() {
            "--"
        } else {
            comment
        };
        rows.push_str(&format!(
            "<tr><td class=\"n\">{n}</td>\
             <td class=\"dev\">{dev}</td>\
             <td class=\"slp\">{slp}</td>\
             <td class=\"bhasya\">{comment}</td>\
             <td><pre class=\"lisp\">{lisp}</pre></td></tr>\n",
            dev = link(format!("ॐ {} नमः", escape(dev))),
            slp = link(escape(slp)),
            comment = escape(comment),
            lisp = escape(lisp),
        ));
    }

    let html = format!(
        "<!DOCTYPE html>\n<html lang=\"sa\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>Vishnu Sahasranama derivations</title>\n<style>\n{CSS}</style>\n</head>\n<body>\n\
         <h1>Vishnu Sahasranama derivations</h1>\n\
         <p>Rows {start}&ndash;{end}. <span id=\"help\">Each word links to the Advanced tab of \
         <a href=\"index.html\">index.html</a> with its expression.</span></p>\n\
         <table class=\"words\">\n<thead><tr><th>#</th><th>Devanagari</th><th>SLP1</th>\
         <th>BASya comments</th><th>Lisp expression</th></tr></thead>\n<tbody>\n\
         {rows}</tbody>\n</table>\n<script type=\"module\">\n{SCRIPT}</script>\n</body>\n</html>\n",
        start = o.start,
        end = o.end,
    );
    fs::write(&o.output, html).unwrap_or_else(|e| {
        eprintln!("cannot write {}: {e}", o.output);
        exit(1);
    });
    if let Some(copy) = &o.copy {
        fs::copy(&o.output, copy).unwrap_or_else(|e| {
            eprintln!("cannot copy to {copy}: {e}");
            exit(1);
        });
        println!("copied to {copy}");
    }
    let count = rows.lines().filter(|l| l.starts_with("<tr>")).count();
    println!("wrote {} ({count} rows, {failed} not encoded)", o.output);
}
