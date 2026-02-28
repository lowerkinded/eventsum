use std::{collections::HashMap, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum LogLevel {
    Info,
    Warn,
    Error,
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct LogLine {
    // Assignment said ts doesn't need parsing
    pub ts: String,
    pub level: LogLevel,
    pub user: String,
    pub action: String,
    pub duration_ms: u32,
}

#[derive(serde::Serialize)]
pub struct TopUser {
    pub user: String,
    pub count: usize,
}

#[derive(serde::Serialize)]
pub struct Output {
    pub total_lines: usize,
    pub bad_lines: usize,
    pub events: usize,
    // HashMap is overkill but enum maps aren't a thing and I'd rather use this
    // than spam a separate struct with members
    pub by_level: HashMap<LogLevel, usize>,
    pub top_users: Vec<TopUser>,
    pub p95_duration_ms: u32,
    pub outlier: Option<LogLine>,
}

// Short args are a nice addition
#[derive(clap::Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// Path of input file
    #[arg(short, long, value_name = "FILE")]
    pub input: Option<PathBuf>,
    // The assignment doesn't specify whether the output should be pretty by
    // default but I assume not
    /// Pretty-print the output
    #[arg(short, long)]
    pub pretty: bool,
    /// Max number of top users
    #[arg(short, long, value_name = "N", default_value_t = 3)]
    pub top: usize,
}
