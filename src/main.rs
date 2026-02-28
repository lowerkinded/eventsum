use std::{cmp::Ordering, collections::HashMap, fs, io, process};

use clap::Parser;
use eyre::Context;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "UPPERCASE")]
enum LogLevel {
    Info,
    Warn,
    Error,
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
struct LogLine {
    // Assignment said ts doesn't need parsing
    ts: String,
    level: LogLevel,
    user: String,
    action: String,
    duration_ms: u32,
}

#[derive(serde::Serialize)]
struct TopUser {
    user: String,
    count: usize,
}

#[derive(serde::Serialize)]
struct Output {
    total_lines: usize,
    bad_lines: usize,
    events: usize,
    // HashMap is overkill but enum maps aren't a thing and I'd rather use this
    // than spam a separate struct with members
    by_level: HashMap<LogLevel, usize>,
    top_users: Vec<TopUser>,
    p95_duration_ms: u32,
    outlier: Option<LogLine>,
}

// Short args are a nice addition
#[derive(clap::Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Path of input file
    #[arg(short, long)]
    input: Option<String>,
    // The assignment doesn't specify whether the output should be pretty by
    // default but I assume not
    /// Pretty-print the output
    #[arg(short, long)]
    pretty: bool,
    #[arg(short, long, default_value_t = 3)]
    top: usize,
}

struct ParseResult {
    total_lines: usize,
    bad_lines: usize,
    events: Vec<LogLine>,
}

// This takes an io::BufRead rather than creating one because io::Stdio is
// already buffered and using io::Stdio is idiomatic
fn parse_lines(fd: impl io::BufRead) -> io::Result<ParseResult> {
    let mut total_lines = 0;
    let mut events = Vec::new();
    let mut invalid_lines = 0;

    for line in fd.lines() {
        // I/O errors can be propagated
        let line = line?;

        if line.is_empty() {
            continue;
        }

        total_lines += 1;

        match serde_json::from_str(&line) {
            Ok(parsed_line) => {
                events.push(parsed_line);
            }
            Err(_) => {
                // Nothing needs to be done about the errors
                invalid_lines += 1;
            }
        }
    }

    Ok(ParseResult {
        total_lines,
        bad_lines: invalid_lines,
        events,
    })
}

fn parse_lines_from_args(args: &Args) -> eyre::Result<ParseResult> {
    if let Some(input) = &args.input {
        parse_lines(io::BufReader::new(
            fs::File::open(input).wrap_err("Failed to open input file")?,
        ))
        .wrap_err("Failed read input file")
    } else {
        parse_lines(io::stdin().lock()).wrap_err("Failed read input file")
    }
}

fn counts_per_level(events: &[LogLine]) -> HashMap<LogLevel, usize> {
    // Assignment didn't say whether levels that have a count of 0 need to be
    // listed. If they don't then this initialization stuff wouldn't be needed
    // and I would use .entry() instead.

    let mut result = HashMap::from_iter([
        (LogLevel::Info, 0),
        (LogLevel::Warn, 0),
        (LogLevel::Error, 0),
    ]);

    for event in events {
        let count = result
            .get_mut(&event.level)
            .expect("log level not initialized");

        *count += 1;
    }

    result
}

fn top_users(events: &[LogLine], n: usize) -> Vec<TopUser> {
    // Using &str instead of a copied String because that's faster

    let mut counts_per_user = HashMap::<&str, usize>::new();

    for event in events {
        let count = counts_per_user.entry(&event.user).or_insert(0);

        *count += 1;
    }

    let mut top_users: Vec<_> = counts_per_user
        .into_iter()
        .map(|(user, count)| TopUser {
            user: user.into(),
            count,
        })
        .collect();

    top_users.sort_by(|a, b| {
        let cmp_count = Ord::cmp(&b.count, &a.count);
        let cmp_user = Ord::cmp(&a.user, &b.user);

        if let Ordering::Equal = cmp_count {
            cmp_user
        } else {
            cmp_count
        }
    });

    if top_users.len() > n {
        top_users.drain(n..);
    }

    top_users
}

struct DurationStats {
    p95_duration_ms: u32,
    outlier: Option<LogLine>,
}

fn duration_stats(events: &[LogLine]) -> DurationStats {
    let mut events = Vec::from(events);

    events.sort_by(|a, b| Ord::cmp(&a.duration_ms, &b.duration_ms));

    let p95_rank = f64::ceil(0.95 * events.len() as f64) as usize;
    let p95_duration_ms = if p95_rank > 0 {
        events[p95_rank - 1].duration_ms
    } else {
        0
    };

    let outlier = if !events.is_empty() {
        Some(events.remove(events.len() - 1))
    } else {
        None
    };

    DurationStats {
        p95_duration_ms,
        outlier,
    }
}

fn main() -> eyre::Result<()> {
    let args = Args::try_parse().wrap_err("CLI arguments invalid")?;

    let parse_result = match parse_lines_from_args(&args) {
        Ok(x) => x,
        Err(e) => {
            eprintln!("{e:#}");
            process::exit(2);
        }
    };
    let counts_per_level = counts_per_level(&parse_result.events);
    let top_users = top_users(&parse_result.events, args.top);
    let duration_stats = duration_stats(&parse_result.events);

    let output = Output {
        total_lines: parse_result.total_lines,
        bad_lines: parse_result.bad_lines,
        events: parse_result.events.len(),
        by_level: counts_per_level,
        top_users,
        p95_duration_ms: duration_stats.p95_duration_ms,
        outlier: duration_stats.outlier,
    };
    let output_string = if args.pretty {
        serde_json::to_string_pretty(&output).expect("failed to serialize")
    } else {
        serde_json::to_string(&output).expect("failed to serialize")
    };

    println!("{output_string}");

    Ok(())
}
