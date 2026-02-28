mod model;
mod parsing;
mod stats;

use std::process;

use clap::Parser;
use eyre::Context;

fn main() -> eyre::Result<()> {
    let args = model::Args::try_parse().wrap_err("CLI arguments invalid")?;

    let parse_result = match parsing::parse_lines_from_args(&args) {
        Ok(x) => x,
        Err(e) => {
            eprintln!("{e:#}");
            process::exit(2);
        }
    };
    let counts_per_level = stats::counts_per_level(&parse_result.events);
    let top_users = stats::top_users(&parse_result.events, args.top);
    let duration_stats = stats::duration_stats(&parse_result.events);

    let output = model::Output {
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
