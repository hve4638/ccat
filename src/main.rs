use std::io::Read;
use std::process::ExitCode;

use clap::Parser as ClapParser;
use tree_sitter::{Language, Node, Parser};

/// Per-language description of what to blank and how.
///
/// This table is the single extension point: adding js/rust/py/c/cpp/cs
/// later is just another `LangSpec` entry plus its grammar dependency.
struct LangSpec {
    /// Canonical name (used for override-flag dispatch and messages).
    name: &'static str,
    /// Node kinds whose `body` field should be emptied.
    function_like: &'static [&'static str],
    /// The node kind that a real (brace-delimited) body has.
    block_kind: &'static str,
    /// Replacement token emitted in place of a body's contents.
    empty_body: &'static str,
    /// tree-sitter grammar for this language.
    language: fn() -> Language,
}

fn go_spec() -> LangSpec {
    LangSpec {
        name: "go",
        function_like: &["function_declaration", "method_declaration", "func_literal"],
        block_kind: "block",
        empty_body: "{}",
        language: || tree_sitter_go::LANGUAGE.into(),
    }
}

/// Function-like node kinds shared by the JavaScript and TypeScript grammars.
const ECMASCRIPT_FUNCTION_LIKE: &[&str] = &[
    "function_declaration",
    "function_expression",
    "arrow_function",
    "method_definition",
    "generator_function",
    "generator_function_declaration",
];

fn typescript_spec() -> LangSpec {
    LangSpec {
        name: "typescript",
        function_like: ECMASCRIPT_FUNCTION_LIKE,
        block_kind: "statement_block",
        empty_body: "{}",
        language: || tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
    }
}

fn javascript_spec() -> LangSpec {
    LangSpec {
        name: "javascript",
        function_like: ECMASCRIPT_FUNCTION_LIKE,
        block_kind: "statement_block",
        empty_body: "{}",
        language: || tree_sitter_javascript::LANGUAGE.into(),
    }
}

fn rust_spec() -> LangSpec {
    LangSpec {
        name: "rust",
        // `function_item` covers free functions plus impl/trait methods.
        // Signature-only trait methods are `function_signature_item` (no body),
        // so they're left untouched. Closures live inside these bodies and are
        // blanked along with their parent, so they need no separate entry.
        function_like: &["function_item"],
        block_kind: "block",
        empty_body: "{}",
        language: || tree_sitter_rust::LANGUAGE.into(),
    }
}

fn python_spec() -> LangSpec {
    LangSpec {
        // Python has no braces: a real body is an indented `block` (suite),
        // and the empty body is `...` (Ellipsis), which is valid Python.
        name: "python",
        function_like: &["function_definition"],
        block_kind: "block",
        empty_body: "...",
        language: || tree_sitter_python::LANGUAGE.into(),
    }
}

/// Resolve a canonical language name to its spec, if supported.
fn spec_for(name: &str) -> Option<LangSpec> {
    match name {
        "go" => Some(go_spec()),
        "typescript" => Some(typescript_spec()),
        "javascript" => Some(javascript_spec()),
        "rust" => Some(rust_spec()),
        "python" => Some(python_spec()),
        _ => None,
    }
}

/// A CLI override flag resolves to either a supported spec or a
/// "recognized but unsupported" marker.
enum LangChoice {
    Supported(&'static str),
    NotYet(&'static str),
}

/// Infer canonical language name from a file extension.
fn lang_from_extension(path: &str) -> Option<&'static str> {
    let ext = path.rsplit('.').next().unwrap_or("");
    match ext {
        "ts" | "mts" | "cts" => Some("typescript"),
        "js" | "mjs" | "cjs" | "jsx" => Some("javascript"),
        "go" => Some("go"),
        "rs" => Some("rust"),
        "py" | "pyi" => Some("python"),
        _ => None,
    }
}

/// Read a source argument: `-` means standard input, anything else is a file.
fn read_source(path: &str) -> std::io::Result<String> {
    if path == "-" {
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s)?;
        Ok(s)
    } else {
        std::fs::read_to_string(path)
    }
}

/// Recursively collect byte ranges of outermost function-like bodies.
fn collect_body_ranges(node: Node, spec: &LangSpec, ranges: &mut Vec<(usize, usize)>) {
    if spec.function_like.contains(&node.kind()) {
        if let Some(body) = node.child_by_field_name("body") {
            if body.kind() == spec.block_kind {
                let r = body.byte_range();
                ranges.push((r.start, r.end));
                // Do not recurse: nested functions are blanked with the parent.
                return;
            }
        }
        // No body, or non-block body (arrow expr, abstract, interface spec):
        // leave untouched, but still descend in case children hold functions.
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_body_ranges(child, spec, ranges);
    }
}

/// Outcome of blanking: the transformed source plus whether the parse tree
/// contained syntax errors (best-effort output is still produced).
struct Blanked {
    output: String,
    has_error: bool,
}

/// Produce the blanked output for `src` under `spec`.
fn blank_bodies(src: &str, spec: &LangSpec) -> Result<Blanked, String> {
    let mut parser = Parser::new();
    parser
        .set_language(&(spec.language)())
        .map_err(|e| format!("failed to load {} grammar: {e}", spec.name))?;
    let tree = parser
        .parse(src, None)
        .ok_or_else(|| "tree-sitter failed to parse input".to_string())?;
    let has_error = tree.root_node().has_error();

    let mut ranges: Vec<(usize, usize)> = Vec::new();
    collect_body_ranges(tree.root_node(), spec, &mut ranges);
    ranges.sort_by_key(|&(start, _)| start);

    let bytes = src.as_bytes();
    let mut out = String::with_capacity(src.len());
    let mut pos = 0usize;
    for (start, end) in ranges {
        if start < pos {
            // Overlap guard (shouldn't happen given outermost-only collection).
            continue;
        }
        out.push_str(std::str::from_utf8(&bytes[pos..start]).map_err(|e| e.to_string())?);
        out.push_str(spec.empty_body);
        pos = end;
    }
    out.push_str(std::str::from_utf8(&bytes[pos..]).map_err(|e| e.to_string())?);
    Ok(Blanked {
        output: out,
        has_error,
    })
}

#[derive(ClapParser)]
#[command(
    name = "ccat",
    about = "Like cat, but prints files with all function/method bodies emptied out."
)]
struct Cli {
    /// Files to print.
    #[arg(required = true)]
    files: Vec<String>,

    // Language override flags (apply to every file given).
    #[arg(long = "ts", alias = "typescript", help = "Treat files as TypeScript")]
    ts: bool,
    #[arg(long = "go", alias = "golang", help = "Treat files as Go")]
    go: bool,
    #[arg(long = "js", alias = "javascript", help = "Treat files as JavaScript")]
    js: bool,
    #[arg(long = "rs", alias = "rust", help = "Treat files as Rust")]
    rs: bool,
    #[arg(long = "py", alias = "python", help = "Treat files as Python")]
    py: bool,
    #[arg(long = "c", help = "(not yet supported in MVP)")]
    c: bool,
    #[arg(long = "cpp", alias = "c++", help = "(not yet supported in MVP)")]
    cpp: bool,
    #[arg(long = "cs", alias = "csharp", help = "(not yet supported in MVP)")]
    cs: bool,
}

/// Determine the user's explicit language override, if any.
fn override_choice(cli: &Cli) -> Option<LangChoice> {
    if cli.ts {
        Some(LangChoice::Supported("typescript"))
    } else if cli.go {
        Some(LangChoice::Supported("go"))
    } else if cli.rs {
        Some(LangChoice::Supported("rust"))
    } else if cli.py {
        Some(LangChoice::Supported("python"))
    } else if cli.js {
        Some(LangChoice::Supported("javascript"))
    } else if cli.c {
        Some(LangChoice::NotYet("c"))
    } else if cli.cpp {
        Some(LangChoice::NotYet("cpp"))
    } else if cli.cs {
        Some(LangChoice::NotYet("csharp"))
    } else {
        None
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let choice = override_choice(&cli);

    // An unsupported override flag is fatal for the whole run.
    if let Some(LangChoice::NotYet(name)) = &choice {
        eprintln!("ccat: language '{name}' is not yet supported in MVP");
        return ExitCode::FAILURE;
    }

    let multiple = cli.files.len() > 1;
    let mut had_error = false;
    let mut first_printed = true;

    for path in &cli.files {
        // Resolve the spec: explicit override wins over extension inference.
        let lang_name = match &choice {
            Some(LangChoice::Supported(name)) => Some(*name),
            _ => lang_from_extension(path),
        };

        let spec = match lang_name.and_then(spec_for) {
            Some(s) => s,
            None => {
                if path == "-" {
                    eprintln!(
                        "ccat: reading from stdin requires a language flag (e.g. --ts, --go)"
                    );
                } else {
                    eprintln!(
                        "ccat: cannot determine language for '{path}' (unknown extension; use a language flag like --ts or --go)"
                    );
                }
                had_error = true;
                continue;
            }
        };

        let src = match read_source(path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("ccat: {path}: {e}");
                had_error = true;
                continue;
            }
        };

        let blanked = match blank_bodies(&src, &spec) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("ccat: {path}: {e}");
                had_error = true;
                continue;
            }
        };

        // Best-effort output is still printed, but a syntax error is signalled
        // on stderr and via a non-zero exit code.
        if blanked.has_error {
            eprintln!("ccat: {path}: input has syntax errors; output is best-effort");
            had_error = true;
        }
        let output = blanked.output;

        if multiple {
            if !first_printed {
                println!();
            }
            let label = if path == "-" { "standard input" } else { path };
            println!("==> {label} <==");
            println!();
        }
        first_printed = false;
        print!("{output}");
    }

    if had_error {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
