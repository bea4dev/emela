//! What `Std.Reactive` (Experimental `reactive`) refuses. What it does is in the program
//! `reactive.emel` of codegen-c, which every target runs.

use emela_driver::{Typecheck, render};

use super::check_files;

fn rendered(manifest: &str, body: &str) -> String {
    let src = format!(
        "import Std.Reactive\nimport Std.Reactive.{{Writable}}\n\nfn main() {{\n  Reactive.run(|scope| {{\n    \
         with a = Writable(scope, 0) {{\n      {body}\n    }}\n  }})\n}}\n"
    );
    let mut frontend = Typecheck::default();
    let analysis = check_files(
        &[("app/Pome.toml", manifest), ("app/src/main.emel", &src)],
        "app",
        &mut frontend,
    );
    render(&analysis.diagnostics, &analysis.sources, false)
}

const ENABLED: &str = "[experimental]\nreactive = true\n";

/// Without the feature the module does not exist, and the error says how to have it.
#[test]
fn without_the_feature() {
    insta::assert_snapshot!(rendered("", "()"));
}

/// A computation cannot write a state: it has no ticket (E3101), it cannot open a loop of its own
/// to get one (E4302), and it does not get one from outside, where a ticket stays (E4405).
#[test]
fn a_computation_does_not_write() {
    let mut out = String::new();
    for body in [
        "_ = Reactive.memo(scope, || a.set(1))",
        "_ = Reactive.memo(scope, || Reactive.run(|own| Reactive.turn(own, |t| a.set(t, 1))))",
        "t = Reactive.turn(scope, |t| t)\n      _ = Reactive.memo(scope, || a.set(t, 1))",
        "_ = Reactive.turn(scope, |t| Reactive.memo(scope, || a.set(t, 1)))",
    ] {
        out += &format!("---- {body}\n{}\n", rendered(ENABLED, body));
    }
    insta::assert_snapshot!(out);
}

/// Nothing keeps a state longer than the with that opened it.
#[test]
fn a_state_stays_in_its_with() {
    insta::assert_snapshot!(rendered(ENABLED, "|| a.get()"));
}
