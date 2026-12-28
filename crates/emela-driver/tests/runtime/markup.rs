//! Markup in `.emelx` files (experimental, Project Calyx) through `emela check` and `emela run`.
//! The programs are the examples in `experiments/emelx/examples`.

use std::path::Path;

use emela_driver::{CoreJs, Input, Lower, MemoryFiles, Output, RunOptions, check, run};

const HTML: &str = include_str!("../../../../experiments/emelx/examples/html_text/html.emel");
const HTML_MAIN: &str = include_str!("../../../../experiments/emelx/examples/html_text/main.emelx");

/// Runs the project and returns the exit code, the output and the codes of the warnings. There must
/// be no error.
fn run_project_warned(name: &str, files: &[(&str, &str)]) -> (i32, String, Vec<String>) {
    // On disk: the JS output copies the host files (`dom.mjs`) from the source root.
    let dir = std::env::temp_dir().join(format!(
        "emela-driver-markup-src-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    for (path, text) in [("app/Pome.toml", "")].iter().chain(files) {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let fs = emela_driver::OsFs;
    let input = Input::resolve(&fs, &dir.join("app")).unwrap();
    let options = RunOptions {
        out_dir: std::env::temp_dir()
            .join(format!("emela-driver-markup-{}-{name}", std::process::id())),
        js_host: "node".into(),
        args: Vec::new(),
        output: Output::Capture,
    };
    let (analysis, output) = run(
        &fs,
        &input,
        &mut Lower::default(),
        &mut CoreJs,
        &options,
        |_, _| {},
    );
    let _ = std::fs::remove_dir_all(&options.out_dir);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        analysis
            .diagnostics
            .iter()
            .all(|d| d.severity == emela_driver::Severity::Warning),
        "{:?}",
        analysis.diagnostics
    );
    let warnings = analysis
        .diagnostics
        .iter()
        .map(|d| d.code.map_or_else(|| d.message.clone(), str::to_owned))
        .collect();
    let output = output.unwrap();
    (
        output.code,
        String::from_utf8(output.stdout).unwrap(),
        warnings,
    )
}

/// [`run_project_warned`] for a project without warnings.
fn run_project(name: &str, files: &[(&str, &str)]) -> (i32, String) {
    let (code, stdout, warnings) = run_project_warned(name, files);
    assert!(warnings.is_empty(), "{warnings:?}");
    (code, stdout)
}

fn check_codes(files: &[(&str, &str)]) -> Vec<String> {
    let mut sources = vec![("app/Pome.toml", "")];
    sources.extend(files.iter().copied());
    let fs = MemoryFiles::new(sources);
    let input = Input::resolve(&fs, Path::new("app")).unwrap();
    let (analysis, _) = check(&fs, &input, &mut Lower::default());
    analysis
        .diagnostics
        .iter()
        .map(|d| d.code.map_or_else(|| d.message.clone(), str::to_owned))
        .collect()
}

#[test]
fn html_text_example_runs() {
    let (code, stdout) = run_project(
        "html",
        &[
            ("app/src/html.emel", HTML),
            ("app/src/main.emelx", HTML_MAIN),
        ],
    );
    assert_eq!(code, 0);
    assert_eq!(
        stdout,
        concat!(
            "<div class=\"page\"><h1>Hello, &lt;Ann&gt; &amp; co</h1><br><ul><li>one</li>",
            "<li>two</li></ul><p>it's   two lines</p><a href=\"/about?a=1&amp;b=2\">About</a>",
            "</div>\nTrue\n"
        )
    );
}

/// Markup is only read in `.emelx`; a `.emel` and a `.emelx` of the same name are one module.
#[test]
fn emelx_is_a_module_and_emel_has_no_markup() {
    let codes = check_codes(&[
        (
            "app/src/main.emel",
            "import Html.{p, text}\n\nfn main() {\n  x = <p>a</p>\n}\n",
        ),
        ("app/src/html.emel", HTML),
    ]);
    assert!(codes.iter().any(|c| c == "E1102"), "{codes:?}");

    let codes = check_codes(&[
        ("app/src/main.emelx", "fn main() {\n  ()\n}\n"),
        ("app/src/main.emel", "fn main() {\n  ()\n}\n"),
    ]);
    assert_eq!(codes, ["E2003"]);
}

/// The errors of markup are collected together: syntax, names, and the types of the calls it
/// desugars to.
#[test]
fn markup_errors_are_collected() {
    let main = r#"import Html.{a, br, div, p, text}

fn page() -> String {
  <div class="x">
    <span>x</span>
    <a href={1} target="_blank">go</a>
    <br></br>
    <p aria-label="x">y</p>
  </div>
}

fn main() {
  page()
  ()
}
"#;
    let codes = check_codes(&[("app/src/html.emel", HTML), ("app/src/main.emelx", main)]);
    assert_eq!(
        codes,
        ["E1503", "E2101", "E3001", "E3103", "E3103", "E3103"],
        "{codes:?}"
    );
}

/// Default values of parameters (experimental): a call that names the fn and leaves out a
/// parameter with a default value gets the value, by position or by name, with type parameters
/// and effect sets in the parameter's type.
#[test]
fn default_values_fill_missing_arguments() {
    let main = r##"import Std.Console.{Console, SystemConsole}

fn connect(host: String, port: Int = 5432, tls: Bool = False) -> String {
  "#{host}:#{port}#{if tls { " tls" } else { "" }}"
}

fn wrap[A](x: A, more: List[A] = []) -> List[A] {
  [x, ..more]
}

fn shout[R](f: fn() -> String fails {} uses { R } = || "hey") -> String uses { R } {
  f()
}

fn main() {
  with SystemConsole {
    console <- Console
    console.print_line(connect("a"))
    console.print_line(connect("b", 1))
    console.print_line(connect("c", tls: True))
    console.print_line(connect(host: "d", tls: True, port: 2))
    console.print_line("#{List.length(wrap(1))} #{List.length(wrap(1, [2, 3]))}")
    console.print_line(shout())
    console.print_line(shout(|| "ho"))
  }
}
"##;
    let (code, stdout) = run_project("defaults", &[("app/src/main.emel", main)]);
    assert_eq!(code, 0);
    assert_eq!(stdout, "a:5432\nb:1\nc:5432 tls\nd:2 tls\n1 3\nhey\nho\n");
}

/// A fn that calls itself may leave out a parameter with a default value too.
#[test]
fn a_recursive_call_fills_missing_arguments() {
    let main = "fn sum(n: Int, step: Int = 1) -> Int {
  if n <= 0 { 0 } else { n + sum(n - step) }
}

fn main() {
  _ = dbg(sum(4))
}
";
    assert_eq!(
        check_codes(&[("app/src/main.emel", main)]),
        Vec::<String>::new()
    );
}

/// A default value only on a top-level fn (E2190); it sees the names of the module, not the
/// other parameters (E2101), and uses no effect (E4301).
#[test]
fn default_values_are_checked() {
    let codes = check_codes(&[(
        "app/src/main.emel",
        "effect Log {\n  fn info(msg: String, level: Int = 0) -> ()\n}\n\n\
         fn uses_param(a: Int, b: Int = a) -> Int {\n  a + b\n}\n\n\
         fn effectful(x: Int = noisy()) -> Int {\n  x\n}\n\n\
         fn noisy() -> Int uses { Log } {\n  1\n}\n\n\
         fn main() {\n  fn inner(y: Int = 2) -> Int {\n    y\n  }\n  _ = uses_param(1)\n  _ = effectful()\n  ()\n}\n",
    )]);
    let mut codes = codes;
    codes.sort();
    assert_eq!(codes, ["E2101", "E2190", "E2190", "E4301"]);
}

/// W4410 (experimental): a function passed to `child` reads `State[Model]` by name, and `child`
/// runs it inside a `State.run` of its own `Model`, so it reads that one. With another type the
/// state outside is read and there is no warning.
#[test]
fn an_effect_provided_again_inside_the_callee_is_warned() {
    let src = "import Std.State.{State}

type Model(n: Int)
type Other(n: Int)

fn component[M, R](init: M, body: fn() -> Int fails {} uses { State[M], R }) -> Int uses { R } {
  (v, _) = State.run(init, || body())
  v
}

fn child[R](step: fn() -> Int fails {} uses { R }) -> Int uses { R } {
  component(Model(n: 0), || step())
}

fn same() -> Int uses { State[Model] } {
  m <- State[Model]
  child(|| m.get().n)
}

fn other() -> Int uses { State[Other] } {
  o <- State[Other]
  child(|| o.get().n)
}

fn main() {
  (_, _) = State.run(Model(n: 1), || same())
  (_, _) = State.run(Other(n: 1), || other())
  ()
}
";
    assert_eq!(check_codes(&[("app/src/main.emel", src)]), ["W4410"]);
}

/// An effect alias written as an argument passes the capability of the name E to a `use E`
/// parameter (experimental, the replacement for `f(use E)`, W4401). Anywhere else but the receiver
/// of an operation it is still E4404.
#[test]
fn an_effect_alias_is_passed_as_an_argument() {
    let main = "import Std.Console.{Console, SystemConsole}
import Std.Queue.{Queue}

fn drain(q: use Queue[Int]) -> Int {
  q.try_take() match {
    Some(n) -> n + drain(q)
    None -> 0
  }
}

fn main() {
  with SystemConsole, Queue[Int](capacity: 4) {
    q <- Queue[Int]
    _ = q.try_offer(1)
    _ = q.try_offer(2)
    console <- Console
    console.print_line(\"#{drain(q)}\")
    _ = q.try_offer(3)
    console.print_line(\"#{drain(q:)}\")
  }
}
";
    let (code, stdout) = run_project("alias-arg", &[("app/src/main.emel", main)]);
    assert_eq!((code, stdout.as_str()), (0, "3\n3\n"));
    let codes = check_codes(&[(
        "app/src/main.emel",
        "import Std.Queue.{Queue}\n\nfn main() {\n  with Queue[Int](capacity: 4) {\n    q <- Queue[Int]\n    x = q\n    ()\n  }\n}\n",
    )]);
    assert!(codes.iter().any(|c| c == "E4404"), "{codes:?}");
}

/// What an effect alias is as an argument ends with the call: nothing that the call returns can have
/// it (E4405), or it would reach the handler after its `with`. What keeps its arguments takes no
/// alias (E4404).
#[test]
fn an_effect_alias_as_an_argument_ends_with_the_call() {
    let codes = |body: &str| {
        let src = format!(
            "\
import Std.State.{{State}}

effect Logger {{
  fn info(msg: String) -> ()
}}

handler Quiet: Logger {{
  fn info(_) {{ () }}
}}

handler Wrap(log: use Logger): Logger {{
  init(log: use Logger) {{ Self(log:) }}
  fn info(msg) {{ self.log.info(msg) }}
}}

type Box(log: use Logger, n: Int)

fn hold(log: use Logger) {{ || log.info(\"late\") }}

fn same[A](x: A) -> A {{ x }}

fn into[A](x: A, keep: use State[Option[A]]) -> () {{ keep.set(Some(x)) }}

fn main() {{
  with keep = State(None), Quiet {{
    log <- Logger
{body}
    ()
  }}
}}
"
        );
        check_codes(&[("app/src/main.emel", &src)])
    };
    for leaks in [
        "    _ = hold(log)",
        "    k = hold(log)\n    k()",
        "    _ = Box(log:, n: 1)",
        "    _ = [same(log)]",
        "    into(log, keep)",
    ] {
        assert!(codes(leaks).contains(&"E4405".to_owned()), "{leaks}");
    }
    for keeps in [
        "    with w = Wrap(log) { w.info(\"x\") }",
        "    _ = log |> hold()",
        "    y = log",
    ] {
        assert!(codes(keeps).contains(&"E4404".to_owned()), "{keeps}");
    }
}

/// `scoped with` needs statements after it (E1511), and `use` alone in a set stands in the result
/// of a function type that receives a capability (E1512). `@opens` names a top-level fn that takes
/// the body of the with (E1513), and what `with` opens so is not a handler elsewhere (E2106).
#[test]
fn scoped_with_and_opens_are_checked() {
    let src = "\
import Std.State.{State}

type Node[M](go: fn() -> () fails {} uses { M })

@opens(Cell)
fn cell[M](body: fn(use State[Int]) -> Node[{ use, M }]) -> () uses { M } {
  ()
}

@opens(Nothing)
fn nothing() -> Int { 1 }

@opens
fn unnamed(body: fn(Int) -> Int) -> Int { body(1) }

fn late() {
  scoped with s = State(1)
}

fn misplaced(n: Node[{ use }], f: fn(Int) -> Node[{ use }]) -> () { () }

layer All { Cell() }

fn main() { () }
";
    let codes = check_codes(&[("app/src/main.emel", src)]);
    assert_eq!(
        codes,
        ["E1513", "E1513", "E1511", "E1512", "E1512", "E2106"]
    );
}

/// A capability that a function type gives may be in the result only where the type says so.
#[test]
fn a_received_capability_leaves_only_as_written() {
    let program = |result: &str| {
        format!(
            "\
import Std.State.{{State}}

type Node[M](go: fn() -> () fails {{}} uses {{ M }})

@opens(Cell)
fn cell[M](body: fn(use State[Int]) -> Node[{result}] fails {{}} uses {{}}) -> Node[{{ M }}] {{
  Node(go: || {{
    with st = State(1) {{ (body(st).go)() }}
  }})
}}

fn main() {{
  scoped with n = Cell()
  Node(go: || n.set(2))
}}
"
        )
    };
    let codes = |result: &str| check_codes(&[("app/src/main.emel", &program(result))]);
    assert_eq!(codes("{ use, M }"), ["W3001"]);
    assert!(codes("{ M }").contains(&"E4405".to_owned()));
}

/// A closure or a local fn with a name that takes a type bound to a capability cannot keep it, nor
/// give it back.
#[test]
fn a_named_closure_does_not_keep_what_it_takes() {
    let codes = |body: &str| {
        let src = format!(
            "\
import Std.State.{{State}}

effect Desk {{
  fn stamp() -> Ticket
}}

type Ticket(n: Int) uses Desk

handler Counter: Desk {{
  fn stamp() {{ Ticket(n: 7) }}
}}

fn pressed[A, Q](f: fn(Ticket) -> A fails {{}} uses {{ Q }}) -> A uses {{ Q }} {{
  with desk = Counter {{ f(desk.stamp()) }}
}}

fn main() {{
  with sum = State(0), kept = State(None) {{
{body}
  }}
}}
"
        );
        check_codes(&[("app/src/main.emel", &src)])
    };
    let none: [&str; 0] = [];
    assert_eq!(
        codes("    add = |t: Ticket| sum.set(t.n)\n    kept.set(Some(1))\n    pressed(add)"),
        none
    );
    for leaks in [
        "    add = |t: Ticket| kept.set(Some(t))\n    pressed(add)",
        "    fn add(t: Ticket) { kept.set(Some(t)) }\n    pressed(add)",
        "    same = |t: Ticket| t\n    sum.set(1)\n    _ = pressed(same)\n    kept.set(Some(1))",
        "    fn same(t: Ticket) { t }\n    _ = pressed(same)\n    kept.set(Some(1))",
    ] {
        assert!(codes(leaks).contains(&"E4405".to_owned()), "{leaks}");
    }
}

/// Markup is an expression wherever one can be: bound to a name, as an argument, on either side.
#[test]
fn markup_is_an_expression_anywhere() {
    let main = "\
import Html.{fragment, p, text}
import Std.Console.{Console, SystemConsole}

fn main() {
  with SystemConsole {
    console <- Console
    one = <p>1</p>
    both: String = <>#{one}<p>2</p></>
    console.print_line(both)
  }
}
";
    let (code, stdout) = run_project(
        "bound",
        &[("app/src/html.emel", HTML), ("app/src/main.emelx", main)],
    );
    assert_eq!(
        (code, stdout.trim_end()),
        (0, "&lt;p&gt;1&lt;/p&gt;<p>2</p>")
    );
}

/// A part that is written with its type passes its children on: `M` of what it calls is what the
/// children say, and not all that the result type has besides `R`.
#[test]
fn a_part_with_a_type_passes_its_children_on() {
    let src = "\
effect Screen {
  fn draw(text: String) -> ()
}

pub opaque type Node[M](mount: fn() -> () fails {} uses { M })

pub fn container[M, R: Immediate](
  settings: fn() -> Int fails {} uses { R },
  children: List[fn() -> Node[M] fails {} uses { R }],
) -> Node[{ Screen, M, R }] {
  Node(mount: || {
    screen <- Screen
    screen.draw(\"#{settings()}\")
    children.each(|child| child().mount())
  })
}

pub fn column[M, R: Immediate](
  children: List[fn() -> Node[M] fails {} uses { R }],
  style: fn() -> Int fails {} uses { R } = || 0,
) -> Node[{ Screen, M, R }] {
  container(|| style() + 1, children)
}

pub fn pressed[M, R: Immediate, Q: Immediate](
  on: fn() -> () fails {} uses { Q },
  children: List[fn() -> Node[M] fails {} uses { R }],
) -> Node[{ Screen, M, R, Q }] {
  Node(mount: || {
    on()
    column(children, || 2).mount()
  })
}

fn main() { () }
";
    let none: [&str; 0] = [];
    assert_eq!(check_codes(&[("app/src/main.emelx", src)]), none);
}

/// What `widen` adds to the set of its argument goes to the parameter for that, and not to the one
/// that the argument fixes, also through another call.
#[test]
fn what_a_fixed_set_cannot_hold_goes_to_the_other_parameter() {
    let src = "\
enum Job[M] {
  Stays(fn() -> () fails {} uses { M })
}

enum Node[M] {
  Written(String)
  Made(fn() -> List[Job[M]] fails {} uses { M })
}

fn mount[M](node: Node[M]) -> List[Job[M]] uses { M } {
  node match {
    Written(_) -> []
    Made(make) -> make()
  }
}

fn widen[M, R](jobs: List[Job[M]]) -> List[Job[{ M, R }]] {
  jobs.map(|job| {
    Stays(run) = job
    Stays(|| run())
  })
}

fn mount_all[M, R](children: List[fn() -> Node[M] fails {} uses { R }]) -> List[Job[{ M, R }]]
  uses { M, R } {
  children.flat_map(|child| {
    node = child()
    jobs = mount(node)
    more = widen(jobs)
    more
  })
}

fn container[M, R](children: List[fn() -> Node[M] fails {} uses { R }]) -> Node[{ M, R }] {
  Made(|| {
    all = mount_all(children)
    more = widen(all)
    more
  })
}

fn main() { () }
";
    let none: [&str; 0] = [];
    assert_eq!(check_codes(&[("app/src/main.emel", src)]), none);
}
