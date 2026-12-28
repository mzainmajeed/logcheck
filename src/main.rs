use colored::Colorize;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::process;

// If more than this percent of requests are errors, the program fails.
const ERROR_THRESHOLD: f64 = 5.0;

// One parsed line from the log file.
struct LogEntry {
    path: String,
    status: u16,
}

// Turns one text line into a LogEntry.
// Returns None if the line is not in the expected format.
fn parse_line(line: &str) -> Option<LogEntry> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() < 4 {
        return None;
    }
    let status = parts[3].parse::<u16>().ok()?;
    Some(LogEntry {
        path: parts[2].to_string(),
        status,
    })
}

// Percentage of requests that were errors.
fn error_rate(errors: u32, total: u32) -> f64 {
    if total == 0 {
        0.0
    } else {
        errors as f64 / total as f64 * 100.0
    }
}

fn main() {
    // Read the file name given on the command line.
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <logfile>", args[0]);
        process::exit(1);
    }

    let content = match fs::read_to_string(&args[1]) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("Could not read {}: {}", args[1], e);
            process::exit(1);
        }
    };

    let mut total: u32 = 0;
    let mut success: u32 = 0;
    let mut redirects: u32 = 0;
    let mut client_errors: u32 = 0;
    let mut server_errors: u32 = 0;
    let mut skipped: u32 = 0;
    let mut error_paths: HashMap<String, u32> = HashMap::new();

    for line in content.lines() {
        if line.trim().is_empty() {
            continue;
        }
        match parse_line(line) {
            Some(entry) => {
                total += 1;
                match entry.status {
                    200..=299 => success += 1,
                    300..=399 => redirects += 1,
                    400..=499 => client_errors += 1,
                    500..=599 => server_errors += 1,
                    _ => {}
                }
                if entry.status >= 400 {
                    *error_paths.entry(entry.path).or_insert(0) += 1;
                }
            }
            None => skipped += 1,
        }
    }

    let rate = error_rate(client_errors + server_errors, total);

    println!("=== logcheck report ===");
    println!("Total requests : {}", total);
    println!("2xx success    : {}", success);
    println!("3xx redirects  : {}", redirects);
    println!("4xx client err : {}", client_errors);
    println!("5xx server err : {}", server_errors);
    println!("Error rate     : {:.1}%", rate);
    if skipped > 0 {
        println!("Skipped lines  : {} (could not parse)", skipped);
    }

    if !error_paths.is_empty() {
        println!();
        println!("Paths with errors:");
        let mut sorted: Vec<(&String, &u32)> = error_paths.iter().collect();
        sorted.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        for (path, count) in sorted {
            println!("  {:<15} {}", path, count);
        }
    }

    if rate > ERROR_THRESHOLD {
        eprintln!();
        let message = format!(
            "FAIL: error rate {:.1}% is above {:.1}%",
            rate, ERROR_THRESHOLD
        );
        eprintln!("{}", message.red().bold());
        process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_valid_line() {
        let entry = parse_line("2026-12-16T10:00:01 GET /api/users 200 12ms").unwrap();
        assert_eq!(entry.path, "/api/users");
        assert_eq!(entry.status, 200);
    }

    #[test]
    fn rejects_a_broken_line() {
        assert!(parse_line("this line is broken").is_none());
    }

    #[test]
    fn error_rate_is_a_percentage() {
        assert_eq!(error_rate(1, 4), 25.0);
    }

    #[test]
    fn error_rate_handles_zero_requests() {
        assert_eq!(error_rate(0, 0), 0.0);
    }
}
