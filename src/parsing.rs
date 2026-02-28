use std::{fs, io};

use eyre::Context;

use crate::model::{Args, LogLine};

pub struct ParseResult {
    pub total_lines: usize,
    pub bad_lines: usize,
    pub events: Vec<LogLine>,
}

// This takes an io::BufRead rather than creating one because io::Stdio is
// already buffered and using io::Stdio is idiomatic
pub fn parse_lines(fd: impl io::BufRead) -> io::Result<ParseResult> {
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

pub fn parse_lines_from_args(args: &Args) -> eyre::Result<ParseResult> {
    if let Some(input) = &args.input {
        parse_lines(io::BufReader::new(
            fs::File::open(input).wrap_err("Failed to open input file")?,
        ))
        .wrap_err("Failed read input file")
    } else {
        parse_lines(io::stdin().lock()).wrap_err("Failed read input file")
    }
}
