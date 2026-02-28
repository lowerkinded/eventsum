use std::{cmp::Ordering, collections::HashMap};

use crate::model::{LogLevel, LogLine, TopUser};

pub fn counts_per_level(events: &[LogLine]) -> HashMap<LogLevel, usize> {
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

pub fn top_users(events: &[LogLine], n: usize) -> Vec<TopUser> {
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

pub struct DurationStats {
    pub p95_duration_ms: u32,
    pub outlier: Option<LogLine>,
}

pub fn duration_stats(events: &[LogLine]) -> DurationStats {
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
