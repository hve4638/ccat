//! Integration tests: drive the built `ccat` binary against hermetic fixtures
//! written into Cargo's per-test temp dir, asserting the body-blanking contract
//! for every supported language plus CLI behaviour (headers, errors, stdin-less
//! edges, and best-effort handling of malformed input).

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_ccat")
}

/// Write a fixture into the integration-test temp dir and return its path.
fn fixture(name: &str, content: &str) -> PathBuf {
    let p = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::write(&p, content).unwrap();
    p
}

/// Run ccat, returning (stdout, stderr, exit_code).
fn run(args: &[&str]) -> (String, String, i32) {
    let out = Command::new(bin()).args(args).output().unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code().unwrap_or(-1),
    )
}

/// Run ccat with `input` piped to stdin.
fn run_stdin(args: &[&str], input: &str) -> (String, String, i32) {
    let mut child = Command::new(bin())
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code().unwrap_or(-1),
    )
}

#[test]
fn typescript_blanks_bodies_keeps_everything_else() {
    let f = fixture(
        "t1.ts",
        "// note\nimport { x } from \"./x\";\nconst ABC: number = 42;\nfunction abc(a: number): number {\n  return a + 1;\n}\nconst double = (n: number) => n * 2;\n",
    );
    let (out, _err, code) = run(&[f.to_str().unwrap()]);
    assert_eq!(code, 0);
    assert!(out.contains("// note"), "comment kept");
    assert!(out.contains("import { x }"), "import kept");
    assert!(out.contains("const ABC: number = 42"), "const value kept");
    assert!(out.contains("function abc(a: number): number {}"), "body emptied");
    assert!(!out.contains("return a + 1"), "body contents gone");
    assert!(out.contains("const double = (n: number) => n * 2"), "expr arrow untouched");
}

#[test]
fn go_blanks_bodies_keeps_struct() {
    let f = fixture(
        "t1.go",
        "package main\nconst Max int = 3\ntype Shape struct {\n\tName string\n}\nfunc abc(a int) int {\n\treturn a\n}\n",
    );
    let (out, _err, code) = run(&[f.to_str().unwrap()]);
    assert_eq!(code, 0);
    assert!(out.contains("const Max int = 3"), "const kept");
    assert!(out.contains("type Shape struct {\n\tName string\n}"), "struct kept whole");
    assert!(out.contains("func abc(a int) int {}"), "body emptied");
    assert!(!out.contains("return a"), "body gone");
}

#[test]
fn rust_blanks_fn_keeps_signature_only_trait_method() {
    let f = fixture(
        "t1.rs",
        "const MAX: u32 = 3;\ntrait Greeter {\n    fn greet(&self) -> String;\n    fn shout(&self) -> String {\n        String::new()\n    }\n}\nfn abc(a: i32) -> i32 {\n    a + 1\n}\n",
    );
    let (out, _err, code) = run(&[f.to_str().unwrap()]);
    assert_eq!(code, 0);
    assert!(out.contains("const MAX: u32 = 3"), "const kept");
    assert!(out.contains("fn greet(&self) -> String;"), "signature-only method untouched");
    assert!(out.contains("fn shout(&self) -> String {}"), "provided method emptied");
    assert!(out.contains("fn abc(a: i32) -> i32 {}"), "fn emptied");
    assert!(!out.contains("a + 1"), "body gone");
}

#[test]
fn python_blanks_to_ellipsis_with_valid_indentation() {
    let f = fixture(
        "t1.py",
        "import os\nX = 3\n@staticmethod\ndef abc(a):\n    return a + 1\nclass Foo:\n    def bar(self):\n        return 1\n",
    );
    let (out, _err, code) = run(&[f.to_str().unwrap()]);
    assert_eq!(code, 0);
    assert!(out.contains("import os"), "import kept");
    assert!(out.contains("X = 3"), "assignment kept");
    assert!(out.contains("@staticmethod"), "decorator kept");
    assert!(out.contains("def abc(a):\n    ..."), "body -> indented ellipsis");
    assert!(out.contains("def bar(self):\n        ..."), "method body -> ellipsis");
    assert!(!out.contains("return"), "bodies gone");
}

#[test]
fn javascript_blanks_function_and_object_method() {
    let f = fixture(
        "t1.js",
        "const { readFile } = require(\"fs\");\nconst N = 3;\nfunction abc(a) {\n  return a;\n}\nconst api = {\n  greet() {\n    return \"hi\";\n  },\n};\n",
    );
    let (out, _err, code) = run(&[f.to_str().unwrap()]);
    assert_eq!(code, 0);
    assert!(out.contains("require(\"fs\")"), "require kept");
    assert!(out.contains("const N = 3"), "const kept");
    assert!(out.contains("function abc(a) {}"), "fn emptied");
    assert!(out.contains("greet() {}"), "object method emptied");
    assert!(!out.contains("return"), "bodies gone");
}

#[test]
fn extension_is_inferred_and_override_flag_wins() {
    // No extension -> needs an override flag.
    let f = fixture("noext_fixture", "function a(){ return 1 }\n");
    let (out, _err, code) = run(&["--ts", f.to_str().unwrap()]);
    assert_eq!(code, 0);
    assert!(out.contains("function a(){}"), "override applied to extensionless file");
}

#[test]
fn multiple_files_get_headers() {
    let a = fixture("h1.ts", "function a(){ return 1 }\n");
    let b = fixture("h2.go", "package m\nfunc B() {}\n");
    let (out, _err, code) = run(&[a.to_str().unwrap(), b.to_str().unwrap()]);
    assert_eq!(code, 0);
    assert!(out.contains("==> "), "header present");
    assert!(out.contains("h1.ts <=="), "first file header");
    assert!(out.contains("h2.go <=="), "second file header");
}

#[test]
fn single_file_has_no_header() {
    let f = fixture("solo.ts", "function a(){ return 1 }\n");
    let (out, _err, _code) = run(&[f.to_str().unwrap()]);
    assert!(!out.contains("==>"), "no header for a single file");
}

#[test]
fn empty_file_yields_empty_output_and_success() {
    let f = fixture("empty.ts", "");
    let (out, _err, code) = run(&[f.to_str().unwrap()]);
    assert_eq!(code, 0);
    assert!(out.is_empty(), "empty in, empty out");
}

#[test]
fn unknown_extension_errors_nonzero() {
    let f = fixture("mystery.unknownext", "whatever\n");
    let (_out, err, code) = run(&[f.to_str().unwrap()]);
    assert_ne!(code, 0, "unknown extension is an error");
    assert!(err.contains("cannot determine language"), "explains the failure");
}

#[test]
fn unsupported_language_flag_errors_nonzero() {
    let f = fixture("x.ts", "function a(){}\n");
    let (_out, err, code) = run(&["--cpp", f.to_str().unwrap()]);
    assert_ne!(code, 0, "unsupported override is fatal");
    assert!(err.contains("not yet supported"), "explains it is unsupported");
}

#[test]
fn stdin_with_language_flag_is_blanked() {
    let (out, _err, code) = run_stdin(&["-", "--ts"], "function a(){ return 1 }\n");
    assert_eq!(code, 0);
    assert!(out.contains("function a(){}"), "stdin body emptied");
    assert!(!out.contains("return 1"), "body gone");
}

#[test]
fn stdin_without_language_flag_errors_nonzero() {
    let (_out, err, code) = run_stdin(&["-"], "function a(){ return 1 }\n");
    assert_ne!(code, 0, "stdin needs an explicit language");
    assert!(err.contains("stdin requires a language flag"), "friendly stdin error");
}

#[test]
fn stdin_in_multifile_uses_standard_input_header() {
    // The single --ts override applies to every arg, so both inputs are TS.
    let f = fixture("with_stdin.ts", "function B(){ return 2 }\n");
    let (out, _err, code) = run_stdin(&["-", f.to_str().unwrap(), "--ts"], "function a(){}\n");
    assert_eq!(code, 0);
    assert!(out.contains("==> standard input <=="), "stdin header label");
    assert!(out.contains("with_stdin.ts <=="), "file header still present");
}

#[test]
fn malformed_input_warns_and_exits_nonzero_but_still_prints() {
    let f = fixture("broken.ts", "function f( {\n  broken\n");
    let (out, err, code) = run(&[f.to_str().unwrap()]);
    assert_ne!(code, 0, "syntax error -> non-zero exit");
    assert!(err.contains("syntax error"), "warns on stderr");
    assert!(!out.is_empty(), "best-effort output is still printed");
}
