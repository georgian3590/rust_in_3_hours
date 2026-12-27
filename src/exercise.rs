//! Exercise discovery, compilation and test execution.
//!
//! Every exercise is a standalone `.rs` file containing `#[cfg(test)]` tests.
//! We compile it with `rustc --test` and run the resulting test binary.
//! An exercise "passes" when it compiles and all of its tests pass.

use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

pub const EDITION: &str = "2024";
const TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Clone, Debug)]
pub struct Exercise {
    pub name: String,
    pub module: String,
    pub path: PathBuf,
    pub title: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Pass,
    Fail,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Pass => "pass",
            Status::Fail => "fail",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Outcome {
    pub status: Status,
    pub output: String,
    pub compile_error: bool,
    pub timed_out: bool,
}

impl Outcome {
    fn fail(output: String, compile_error: bool) -> Self {
        Outcome { status: Status::Fail, output, compile_error, timed_out: false }
    }
}

/// A directory of exercises (normally `exercises/`, or `solutions/` for self-tests).
pub struct Workspace {
    pub root: PathBuf,
    pub dir: PathBuf,
    label: String,
}

impl Workspace {
    pub fn new(dir: &str) -> Self {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let p = Path::new(dir);
        let dir = if p.is_absolute() { p.to_path_buf() } else { root.join(p) };
        let label = dir
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "exercises".into());
        Workspace { root, dir, label }
    }

    /// Path relative to the project root, always with forward slashes.
    pub fn rel(&self, p: &Path) -> String {
        p.strip_prefix(&self.root).unwrap_or(p).to_string_lossy().replace('\\', "/")
    }

    pub fn exercises(&self) -> Vec<Exercise> {
        let mut out = Vec::new();
        for module_dir in read_dir_sorted(&self.dir).into_iter().filter(|p| p.is_dir()) {
            let module = file_name(&module_dir);
            for file in read_dir_sorted(&module_dir) {
                if file.extension().is_some_and(|e| e == "rs") {
                    let name = file.file_stem().unwrap().to_string_lossy().into_owned();
                    let title = read_title(&file).unwrap_or_default();
                    out.push(Exercise { name, module: module.clone(), path: file, title });
                }
            }
        }
        out
    }

    /// Exercises whose name equals `filter` or whose module contains it.
    pub fn filtered(&self, filter: Option<&str>) -> Vec<Exercise> {
        let all = self.exercises();
        match filter {
            None => all,
            Some(f) => all.into_iter().filter(|e| e.name == f || e.module.contains(f)).collect(),
        }
    }

    pub fn find(&self, name: &str) -> Option<Exercise> {
        self.exercises().into_iter().find(|e| e.name == name)
    }

    pub fn hint(&self, ex: &Exercise) -> Option<String> {
        let candidates = [
            self.dir.join(&ex.module).join("hints.txt"),
            self.root.join("exercises").join(&ex.module).join("hints.txt"),
        ];
        candidates
            .iter()
            .find_map(|p| fs::read_to_string(p).ok())
            .and_then(|text| parse_hints(&text).remove(&ex.name))
    }

    pub fn solution_path(&self, ex: &Exercise) -> PathBuf {
        self.root.join("solutions").join(&ex.module).join(ex.path.file_name().unwrap())
    }
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

fn read_dir_sorted(dir: &Path) -> Vec<PathBuf> {
    let mut entries: Vec<PathBuf> = match fs::read_dir(dir) {
        Ok(rd) => rd.filter_map(|e| e.ok().map(|e| e.path())).collect(),
        Err(_) => Vec::new(),
    };
    entries.sort_by_key(|p| natural_key(&file_name(p)));
    entries
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub enum Chunk {
    Num(u64),
    Text(String),
}

/// "basics10" sorts after "basics9".
pub fn natural_key(s: &str) -> Vec<Chunk> {
    let mut chunks = Vec::new();
    let mut chars = s.chars().peekable();
    while let Some(&c) = chars.peek() {
        let digit = c.is_ascii_digit();
        let mut buf = String::new();
        while let Some(&c) = chars.peek() {
            if c.is_ascii_digit() != digit {
                break;
            }
            buf.push(c);
            chars.next();
        }
        chunks.push(if digit { Chunk::Num(buf.parse().unwrap_or(u64::MAX)) } else { Chunk::Text(buf) });
    }
    chunks
}

/// Title comes from the first line shaped like `//! # name — Title`.
fn read_title(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let line = text.lines().find(|l| l.trim_start().starts_with("//! #"))?;
    let heading = line.trim_start().trim_start_matches("//!").trim().trim_start_matches('#').trim();
    let title = heading
        .split_once('—')
        .or_else(|| heading.split_once(" - "))
        .map(|(_, t)| t)
        .unwrap_or(heading);
    Some(title.trim().to_string())
}

/// hints.txt format: a line `=== exercise_name` starts a hint; everything until
/// the next `===` line is the hint body (markdown).
pub fn parse_hints(text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut current: Option<String> = None;
    let mut body = String::new();
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("===") {
            if let Some(prev) = current.take() {
                map.insert(prev, body.trim().to_string());
            }
            body.clear();
            current = Some(name.trim().to_string());
        } else if current.is_some() {
            body.push_str(line);
            body.push('\n');
        }
    }
    if let Some(prev) = current {
        map.insert(prev, body.trim().to_string());
    }
    map
}

/// Compile the exercise with `rustc --test` and run its tests.
pub fn run_exercise(ws: &Workspace, ex: &Exercise, color: bool) -> Outcome {
    let out_dir = ws.root.join("target").join("rustcamp").join(&ws.label);
    if let Err(e) = fs::create_dir_all(&out_dir) {
        return Outcome::fail(format!("cannot create {}: {e}", out_dir.display()), false);
    }
    let bin = out_dir.join(format!("{}{}", ex.name, std::env::consts::EXE_SUFFIX));
    let color_arg = if color { "always" } else { "never" };
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());

    // Compile from the project root with a relative path, so compiler errors and
    // panic locations read `exercises/01_basics/basics1.rs:12` (clickable in most terminals).
    let src = ex.path.strip_prefix(&ws.root).unwrap_or(&ex.path);
    let compiled = Command::new(&rustc)
        .current_dir(&ws.root)
        .args(["--edition", EDITION, "--test", "--color", color_arg, "-C", "debuginfo=0"])
        .arg("--crate-name")
        .arg(&ex.name)
        .arg("-o")
        .arg(&bin)
        .arg(src)
        .stdin(Stdio::null())
        .output();
    let compiled = match compiled {
        Ok(o) => o,
        Err(e) => {
            return Outcome::fail(
                format!("failed to run `{rustc}`: {e}\nIs Rust installed? See https://rustup.rs"),
                true,
            );
        }
    };
    if !compiled.status.success() {
        return Outcome::fail(String::from_utf8_lossy(&compiled.stderr).into_owned(), true);
    }

    let child = Command::new(&bin)
        .args(["--color", color_arg])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => return Outcome::fail(format!("failed to run test binary: {e}"), false),
    };

    // Drain pipes on separate threads so a chatty test can't deadlock us.
    let mut out_pipe = child.stdout.take().unwrap();
    let mut err_pipe = child.stderr.take().unwrap();
    let out_t = thread::spawn(move || {
        let mut b = Vec::new();
        let _ = out_pipe.read_to_end(&mut b);
        b
    });
    let err_t = thread::spawn(move || {
        let mut b = Vec::new();
        let _ = err_pipe.read_to_end(&mut b);
        b
    });

    let deadline = Instant::now() + TIMEOUT;
    let exit = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() > deadline => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
            Ok(None) => thread::sleep(Duration::from_millis(15)),
            Err(_) => break None,
        }
    };

    let mut output = String::from_utf8_lossy(&out_t.join().unwrap_or_default()).into_owned();
    output.push_str(&String::from_utf8_lossy(&err_t.join().unwrap_or_default()));

    match exit {
        Some(s) if s.success() => Outcome { status: Status::Pass, output, compile_error: false, timed_out: false },
        Some(_) => Outcome { status: Status::Fail, output, compile_error: false, timed_out: false },
        None => {
            output.push_str(&format!(
                "\n⏱  Tests did not finish within {}s and were stopped. Infinite loop or deadlock?\n",
                TIMEOUT.as_secs()
            ));
            Outcome { status: Status::Fail, output, compile_error: false, timed_out: true }
        }
    }
}

/// Run `f` over `items` on a small thread pool, preserving order.
fn par_map<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let workers = thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 8);
    let next = AtomicUsize::new(0);
    let slots: Mutex<Vec<Option<R>>> = Mutex::new(items.iter().map(|_| None).collect());
    thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(item) = items.get(i) else { break };
                    let r = f(item);
                    slots.lock().unwrap()[i] = Some(r);
                }
            });
        }
    });
    slots.into_inner().unwrap().into_iter().map(|r| r.expect("every slot is filled")).collect()
}

pub fn run_many(ws: &Workspace, exs: &[Exercise], color: bool) -> Vec<Outcome> {
    par_map(exs, |ex| run_exercise(ws, ex, color))
}

type Stamp = (SystemTime, u64);

fn stamp(p: &Path) -> Option<Stamp> {
    let m = fs::metadata(p).ok()?;
    Some((m.modified().ok()?, m.len()))
}

/// Caches outcomes keyed by file modification time, so re-checking an
/// unchanged exercise is free. Used by `watch` and the web server.
#[derive(Default)]
pub struct Cache {
    results: Mutex<HashMap<PathBuf, (Stamp, Outcome)>>,
    locks: Mutex<HashMap<PathBuf, Arc<Mutex<()>>>>,
}

impl Cache {
    pub fn cached(&self, ex: &Exercise) -> Option<Outcome> {
        let s = stamp(&ex.path)?;
        let map = self.results.lock().unwrap();
        map.get(&ex.path).filter(|(st, _)| *st == s).map(|(_, o)| o.clone())
    }

    pub fn check(&self, ws: &Workspace, ex: &Exercise, color: bool) -> Outcome {
        let lock = self.locks.lock().unwrap().entry(ex.path.clone()).or_default().clone();
        let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(o) = self.cached(ex) {
            return o;
        }
        let before = stamp(&ex.path);
        let outcome = run_exercise(ws, ex, color);
        if let Some(st) = before {
            self.results.lock().unwrap().insert(ex.path.clone(), (st, outcome.clone()));
        }
        outcome
    }

    pub fn check_many(&self, ws: &Workspace, exs: &[Exercise], color: bool) -> Vec<Outcome> {
        par_map(exs, |ex| self.check(ws, ex, color))
    }
}

/// Snapshot of all exercise file stamps, used by `watch` to detect saves.
pub fn snapshot(exs: &[Exercise]) -> Vec<Option<(SystemTime, u64)>> {
    exs.iter().map(|e| stamp(&e.path)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn natural_sort() {
        let mut v = vec!["basics10", "basics2", "basics1"];
        v.sort_by_key(|s| natural_key(s));
        assert_eq!(v, ["basics1", "basics2", "basics10"]);
    }

    #[test]
    fn hints_parse() {
        let h = parse_hints("=== a\nline1\n[i32]\n\n=== b\nx\n");
        assert_eq!(h["a"], "line1\n[i32]");
        assert_eq!(h["b"], "x");
    }
}
