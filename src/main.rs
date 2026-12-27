//! rustcamp: the runner for "Rust in 3 Hours".
//!
//! `cargo run` starts the web app; the other sub-commands give you a
//! terminal-first workflow (watch / verify / run / hint / list).

mod exercise;
mod server;
mod term;

use std::io::{self, BufRead, Write};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use exercise::{Cache, Exercise, Outcome, Status, Workspace};
use term::{bold, cyan, dim, green, progress_bar, red, yellow};

const USAGE: &str = "\
🦀 Rust in 3 Hours: interactive course runner

USAGE:
    cargo run -- <COMMAND> [ARGS] [--dir <DIR>] [--port <PORT>]

COMMANDS:
    serve              Start the web app on http://localhost:7878  (default)
    watch              Re-check your current exercise every time you save
    verify [FILTER]    Check exercises in order; stop at the first failure
    run <NAME>         Check a single exercise and print its full output
    hint <NAME>        Show the hint for an exercise
    list [FILTER]      Show pass/fail status of every exercise
    solution <NAME>    Print the reference solution (no peeking too early!)
    gen-manifest       Regenerate the [[test]] targets in Cargo.toml (IDE support)

OPTIONS:
    --dir <DIR>        Exercise directory (default: exercises). Use `solutions`
                       to verify the reference solutions.
    --port <PORT>      Port for `serve` (default: 7878)

FILTER matches an exercise name exactly, or any part of a module name
(e.g. `verify 03` or `verify ownership`).
";

fn main() {
    let mut dir = String::from("exercises");
    let mut port: u16 = 7878;
    let mut positional = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--dir" => dir = args.next().unwrap_or_else(|| die("--dir needs a value")),
            "--port" => {
                port = args
                    .next()
                    .and_then(|p| p.parse().ok())
                    .unwrap_or_else(|| die("--port needs a number"))
            }
            "-h" | "--help" | "help" => {
                print!("{USAGE}");
                return;
            }
            _ => positional.push(arg),
        }
    }

    let ws = Workspace::new(&dir);
    if !ws.dir.is_dir() {
        die(&format!("exercise directory not found: {}", ws.dir.display()));
    }
    let cmd = positional.first().map(String::as_str).unwrap_or("serve");
    let arg = positional.get(1).map(String::as_str);

    let code = match cmd {
        "serve" => server::serve(ws, port),
        "watch" => cmd_watch(&ws),
        "verify" => cmd_verify(&ws, arg),
        "run" => with_exercise(&ws, arg, cmd_run),
        "hint" => with_exercise(&ws, arg, cmd_hint),
        "solution" => with_exercise(&ws, arg, cmd_solution),
        "list" => cmd_list(&ws, arg),
        "gen-manifest" => cmd_gen_manifest(&ws),
        other => {
            eprintln!("{} unknown command `{other}`\n", red("error:"));
            eprint!("{USAGE}");
            2
        }
    };
    std::process::exit(code);
}

fn die(msg: &str) -> ! {
    eprintln!("{} {msg}", red("error:"));
    std::process::exit(2)
}

fn with_exercise(ws: &Workspace, name: Option<&str>, f: fn(&Workspace, &Exercise) -> i32) -> i32 {
    let Some(name) = name else {
        eprintln!("{} this command needs an exercise name, e.g. `cargo run -- run basics1`", red("error:"));
        return 2;
    };
    match ws.find(name) {
        Some(ex) => f(ws, &ex),
        None => {
            eprintln!("{} no exercise named `{name}` (see `cargo run -- list`)", red("error:"));
            2
        }
    }
}

fn report(ws: &Workspace, ex: &Exercise, o: &Outcome) {
    match o.status {
        Status::Pass => println!("\n{} {} passed! 🎉", green("✓"), bold(&ex.name)),
        Status::Fail => {
            let what = if o.compile_error {
                "does not compile yet"
            } else if o.timed_out {
                "timed out"
            } else {
                "has failing tests"
            };
            println!("\n{} {} {what}.", red("✗"), bold(&ex.name));
            println!(
                "  Edit {}   ·   stuck? {}",
                cyan(&ws.rel(&ex.path)),
                yellow(&format!("cargo run -- hint {}", ex.name))
            );
        }
    }
}

fn cmd_run(ws: &Workspace, ex: &Exercise) -> i32 {
    println!("{} {} {}", bold("Checking"), ex.name, dim(&format!("({})", ws.rel(&ex.path))));
    let o = exercise::run_exercise(ws, ex, term::enabled());
    print!("{}", o.output);
    report(ws, ex, &o);
    if o.status == Status::Pass { 0 } else { 1 }
}

fn cmd_hint(ws: &Workspace, ex: &Exercise) -> i32 {
    match ws.hint(ex) {
        Some(h) if !h.is_empty() => println!("{} {}\n\n{h}", yellow("💡 Hint for"), bold(&ex.name)),
        _ => println!("No hint for {}. Read the test names and assertions carefully!", ex.name),
    }
    0
}

fn cmd_solution(ws: &Workspace, ex: &Exercise) -> i32 {
    let path = ws.solution_path(ex);
    match std::fs::read_to_string(&path) {
        Ok(src) => {
            println!("{} {}\n", bold("Reference solution:"), dim(&ws.rel(&path)));
            println!("{src}");
            0
        }
        Err(_) => {
            eprintln!("{} no solution file at {}", red("error:"), path.display());
            1
        }
    }
}

fn cmd_verify(ws: &Workspace, filter: Option<&str>) -> i32 {
    let exs = ws.filtered(filter);
    if exs.is_empty() {
        eprintln!("{} no exercises match `{}`", red("error:"), filter.unwrap_or(""));
        return 2;
    }
    let total = exs.len();
    for (i, ex) in exs.iter().enumerate() {
        print!("{} [{}/{total}] {} ", dim("…"), i + 1, ex.name);
        let _ = io::stdout().flush();
        let o = exercise::run_exercise(ws, ex, term::enabled());
        if o.status == Status::Pass {
            println!("\r{} [{}/{total}] {:<22} {}", green("✓"), i + 1, ex.name, dim(&ex.title));
        } else {
            println!("\r{} [{}/{total}] {:<22} {}\n", red("✗"), i + 1, ex.name, ex.title);
            print!("{}", o.output);
            report(ws, ex, &o);
            return 1;
        }
    }
    println!("\n{} All {total} exercises pass. You're a Rustacean now. 🦀", green("✓"));
    0
}

fn cmd_list(ws: &Workspace, filter: Option<&str>) -> i32 {
    let exs = ws.filtered(filter);
    eprintln!("{}", dim(&format!("Checking {} exercises…", exs.len())));
    let outcomes = exercise::run_many(ws, &exs, false);
    let mut module = String::new();
    let mut passed = 0;
    for (ex, o) in exs.iter().zip(&outcomes) {
        if ex.module != module {
            module = ex.module.clone();
            println!("\n{}", bold(&module));
        }
        let icon = if o.status == Status::Pass {
            passed += 1;
            green("✓")
        } else {
            red("✗")
        };
        println!("  {icon} {:<20} {:<44} {}", ex.name, ex.title, dim(&ws.rel(&ex.path)));
    }
    println!("\n{} {passed}/{} exercises passing", progress_bar(passed, exs.len(), 30), exs.len());
    0
}

fn cmd_watch(ws: &Workspace) -> i32 {
    let cache = Cache::default();
    let (tx, rx) = mpsc::channel::<String>();
    thread::spawn(move || {
        for line in io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            if tx.send(line.trim().to_lowercase()).is_err() {
                break;
            }
        }
    });

    let mut show_hint = false;
    let mut show_list = false;
    let mut first = true;
    loop {
        let exs = ws.exercises();
        if first {
            println!("{}", dim(&format!("Checking {} exercises (first run compiles everything)…", exs.len())));
            first = false;
        }
        let outcomes = cache.check_many(ws, &exs, term::enabled());
        let passed = outcomes.iter().filter(|o| o.status == Status::Pass).count();
        let current = exs.iter().zip(&outcomes).find(|(_, o)| o.status == Status::Fail);

        term::clear_screen();
        match current {
            Some((ex, o)) => {
                print!("{}", o.output);
                report(ws, ex, o);
                if show_hint {
                    let hint = ws.hint(ex).unwrap_or_else(|| "No hint for this one.".into());
                    println!("\n{}\n{hint}", yellow("💡 Hint"));
                }
            }
            None => println!("{} Every exercise passes. Outstanding work! 🦀", green("✓")),
        }
        if show_list {
            println!();
            for (ex, o) in exs.iter().zip(&outcomes) {
                let icon = if o.status == Status::Pass { green("✓") } else { red("✗") };
                println!("  {icon} {:<20} {}", ex.name, dim(&ex.title));
            }
        }
        println!(
            "\n{} {passed}/{} done   {}",
            progress_bar(passed, exs.len(), 30),
            exs.len(),
            dim("watching for saves… [h]int  [l]ist  [Enter] re-run  [q]uit")
        );

        let before = exercise::snapshot(&exs);
        loop {
            match rx.recv_timeout(Duration::from_millis(400)) {
                Ok(cmd) => match cmd.as_str() {
                    "q" | "quit" | "exit" => return 0,
                    "h" | "hint" => {
                        show_hint = !show_hint;
                        break;
                    }
                    "l" | "list" => {
                        show_list = !show_list;
                        break;
                    }
                    _ => break,
                },
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => thread::sleep(Duration::from_millis(400)),
            }
            if exercise::snapshot(&ws.exercises()) != before {
                show_hint = false;
                break;
            }
        }
    }
}

fn cmd_gen_manifest(ws: &Workspace) -> i32 {
    const BEGIN: &str = "# BEGIN EXERCISES (generated by `cargo run -- gen-manifest`)";
    const END: &str = "# END EXERCISES";
    let manifest = ws.root.join("Cargo.toml");
    let text = std::fs::read_to_string(&manifest).expect("read Cargo.toml");
    let exs = Workspace::new("exercises").exercises();

    let mut block = format!("{BEGIN}\n");
    for ex in &exs {
        block.push_str(&format!("[[test]]\nname = \"{}\"\npath = \"{}\"\n\n", ex.name, ws.rel(&ex.path)));
    }
    block.push_str(END);

    let new_text = match (text.find(BEGIN), text.find(END)) {
        (Some(b), Some(e)) if e > b => format!("{}{}{}", &text[..b], block, &text[e + END.len()..]),
        _ => format!("{}\n{block}\n", text.trim_end()),
    };
    std::fs::write(&manifest, new_text).expect("write Cargo.toml");
    println!("{} registered {} exercises as test targets in Cargo.toml", green("✓"), exs.len());
    0
}
