use std::{
    env, fs, io,
    path::Path,
    process::{Command, ExitCode},
};

const STAGES: [&str; 17] = [
    "Listen on localhost",
    "Send a first response",
    "Read a complete head",
    "Borrow the request line",
    "Parse header fields",
    "Route and decode paths",
    "Write responses and handle HEAD",
    "Read binary bodies",
    "Stream static files",
    "Commit an upload",
    "Reuse connections",
    "Decode chunked requests",
    "Serve byte ranges",
    "Handle idle clients",
    "Serve concurrent clients",
    "Bound the worker pool",
    "Drain and shut down",
];
const PROGRESS: &str = ".course-progress";
const USAGE: &str = "cargo course status | test [1-17] [--only] [-v] | reset";
const FINAL: &str = "All 17 stages passed. Read stages/18.md to trace a deployed request.";

#[derive(Debug, PartialEq)]
enum Action {
    Status,
    Reset,
    Help,
    Test {
        target: Option<usize>,
        only: bool,
        verbose: bool,
    },
}

fn parse(args: &[String]) -> Result<Action, String> {
    let mut args = args.iter().map(String::as_str);
    let mut target = None;
    let (mut only, mut verbose) = (false, false);
    match args.next() {
        None | Some("--help" | "-h") => return Ok(Action::Help),
        Some("status") if args.len() == 0 => return Ok(Action::Status),
        Some("reset") if args.len() == 0 => return Ok(Action::Reset),
        Some("test") => (),
        _ => return Err(USAGE.into()),
    }
    for arg in args {
        match arg {
            "-v" | "--verbose" => verbose = true,
            "--only" => only = true,
            s if target.is_none() => {
                target = Some(
                    s.parse()
                        .ok()
                        .filter(|n| (1..=STAGES.len()).contains(n))
                        .ok_or_else(|| format!("Invalid stage {s:?}. {USAGE}"))?,
                );
            }
            _ => return Err(USAGE.into()),
        }
    }
    if only && target.is_none() {
        return Err("--only needs a stage number".into());
    }
    Ok(Action::Test {
        target,
        only,
        verbose,
    })
}

fn progress(path: &Path) -> io::Result<usize> {
    match fs::read_to_string(path) {
        Ok(s) => s
            .trim()
            .parse()
            .ok()
            .filter(|&n| n <= STAGES.len())
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Invalid progress file. Use cargo course reset to start tracking again.",
                )
            }),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(0),
        Err(e) => Err(e),
    }
}

fn range(passed: usize, target: Option<usize>, only: bool) -> std::ops::RangeInclusive<usize> {
    let last = target.unwrap_or((passed + 1).min(STAGES.len()));
    (if only { last } else { 1 })..=last
}

fn run(action: Action) -> io::Result<bool> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let path = root.join(PROGRESS);
    match action {
        Action::Help => println!("{USAGE}"),
        Action::Reset => match fs::remove_file(path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => println!("Progress reset. Your source is unchanged."),
        },
        Action::Status => {
            let passed = progress(&path)?;
            for (i, title) in STAGES.iter().enumerate() {
                let mark = match i.cmp(&passed) {
                    std::cmp::Ordering::Less => "pass",
                    std::cmp::Ordering::Equal => "next",
                    std::cmp::Ordering::Greater => "    ",
                };
                println!("{mark}  stages/{:02}.md  {title}", i + 1);
            }
            if passed == STAGES.len() {
                println!("{FINAL}");
            }
        }
        Action::Test {
            target,
            only,
            verbose,
        } => {
            let passed = progress(&path)?;
            let selection = range(passed, target, only);
            let last = *selection.end();
            for n in selection {
                println!("\nStage {n} · {} · stages/{n:02}.md", STAGES[n - 1]);
                let mut cmd = Command::new(env!("CARGO"));
                cmd.current_dir(root)
                    .args([
                        "test",
                        "--offline",
                        "--quiet",
                        "--features",
                        "course",
                        "--test",
                        "course",
                        "--",
                    ])
                    .arg(n.to_string());
                if verbose {
                    cmd.arg("-v");
                }
                if !cmd.status()?.success() {
                    if n <= passed {
                        eprintln!("Stage {n} passed before. Check your recent changes.");
                    }
                    eprintln!(
                        "Review stages/{n:02}.md. Retry with cargo course test {n} --only -v"
                    );
                    return Ok(false);
                }
                if !only && n > passed {
                    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
                    fs::write(&tmp, format!("{n}\n"))?;
                    fs::rename(tmp, &path)?;
                }
            }
            if only {
                println!("Stage {last} passed. Progress unchanged.");
            } else if last.max(passed) == STAGES.len() {
                println!("{FINAL}");
            } else {
                println!(
                    "Passed through {last}. Next up · stages/{:02}.md",
                    last.max(passed) + 1
                );
            }
        }
    }
    Ok(true)
}

fn main() -> ExitCode {
    let action = match parse(&env::args().skip(1).collect::<Vec<_>>()) {
        Ok(action) => action,
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::from(2);
        }
    };
    match run(action) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("Course runner failed · {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn command(args: &str) -> Result<Action, String> {
        parse(
            &args
                .split_whitespace()
                .map(str::to_owned)
                .collect::<Vec<_>>(),
        )
    }
    #[test]
    fn accepts_isolation_and_trace_in_any_order() {
        assert_eq!(
            command("test -v 6 --only"),
            Ok(Action::Test {
                target: Some(6),
                only: true,
                verbose: true
            })
        );
    }
    #[test]
    fn rejects_invalid_commands() {
        for args in [
            "test --only",
            "test 0",
            "test 18",
            "test 2 4",
            "test junk",
            "reset 3",
            "status -v",
        ] {
            assert!(command(args).is_err(), "{args}");
        }
    }
    #[test]
    fn selection_rechecks_history_and_stops_at_last_stage() {
        assert_eq!(range(0, None, false), 1..=1);
        assert_eq!(range(4, None, false), 1..=5);
        assert_eq!(range(17, None, false), 1..=17);
        assert_eq!(range(4, Some(2), false), 1..=2);
        assert_eq!(range(4, Some(8), true), 8..=8);
    }
}
