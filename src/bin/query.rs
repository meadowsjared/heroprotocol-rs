use std::fs;
use std::path::{Path, PathBuf};
use std::process;

use clap::Parser;
use serde_json::Value;

use heroprotocol::{
    ReplayArchive, ATTRIBUTES_EVENTS, DETAILS, GAME_EVENTS, HEADER, INITDATA, MESSAGE_EVENTS,
    TRACKER_EVENTS,
};

#[derive(Parser, Debug)]
#[command(
    name = "query",
    about = "Query fields from .StormReplay files"
)]
struct Args {
    /// .StormReplay file or directory containing replays
    path: PathBuf,

    /// Archive file on which to perform the query
    #[arg(
        short = 'f',
        long = "file",
        value_parser = [
            "header",
            "details",
            "initdata",
            "game.events",
            "message.events",
            "tracker.events",
            "attributes.events"
        ]
    )]
    file: String,

    /// Path in the file to query (e.g. m_playerList[m_toon.m_id != 0].m_name)
    #[arg(short = 'q', long = "query")]
    query: String,
}

fn map_archive_part(name: &str) -> &'static str {
    match name {
        "header" => HEADER,
        "details" => DETAILS,
        "initdata" => INITDATA,
        "game.events" => GAME_EVENTS,
        "message.events" => MESSAGE_EVENTS,
        "tracker.events" => TRACKER_EVENTS,
        "attributes.events" => ATTRIBUTES_EVENTS,
        _ => unreachable!(),
    }
}

fn collect_replays(path: &Path) -> Result<Vec<PathBuf>, String> {
    if path.is_dir() {
        let mut out = Vec::new();
        let entries = fs::read_dir(path).map_err(|e| e.to_string())?;
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()) == Some("StormReplay") {
                out.push(p);
            }
        }
        Ok(out)
    } else if path.extension().and_then(|s| s.to_str()) == Some("StormReplay") {
        Ok(vec![path.to_path_buf()])
    } else {
        Err("File must be a .StormReplay".to_string())
    }
}

fn value_equals_str(val: &Value, target: &str) -> bool {
    match val {
        Value::String(s) => s == target,
        Value::Number(n) => n.to_string() == target,
        Value::Bool(b) => b.to_string() == target,
        Value::Null => target == "null",
        _ => false,
    }
}

fn filter_array(arr: &[Value], expr: &str) -> Result<Vec<Value>, String> {
    let (left, op, right) = if let Some(idx) = expr.find("!=") {
        (&expr[..idx], "!=", &expr[idx + 2..])
    } else if let Some(idx) = expr.find('=') {
        (&expr[..idx], "=", &expr[idx + 1..])
    } else {
        return Err(format!("Unsupported filter: {expr}"));
    };

    let left = left.trim();
    let right = right.trim();

    let mut out = Vec::new();
    for item in arr {
        let val = find(item, left)?;
        let matches = value_equals_str(&val, right);
        if (op == "=" && matches) || (op == "!=" && !matches) {
            out.push(item.clone());
        }
    }
    Ok(out)
}

fn find(obj: &Value, query: &str) -> Result<Value, String> {
    if query.is_empty() {
        return Ok(obj.clone());
    }

    if let (Some(open), Some(close)) = (query.find('['), query.find(']'))
        && open < close
    {
            let part = &query[..open];
            let sub = &query[open + 1..close];
            let rest = query[close + 1..].trim_start_matches('.');

            let target = if part.is_empty() {
                obj
            } else {
                obj.get(part).unwrap_or(&Value::Null)
            };

            let arr = target
                .as_array()
                .ok_or_else(|| format!("Expected array for filter [{sub}]"))?;
            let filtered = filter_array(arr, sub)?;

            if rest.is_empty() {
                return Ok(Value::Array(filtered));
            }
            let mapped: Result<Vec<Value>, String> =
                filtered.iter().map(|item| find(item, rest)).collect();
            return Ok(Value::Array(mapped?));
    }

    if let Some(dot) = query.find('.') {
        let part = &query[..dot];
        let next = &query[dot + 1..];
        let child = obj.get(part).unwrap_or(&Value::Null);
        find(child, next)
    } else {
        Ok(obj.get(query).cloned().unwrap_or(Value::Null))
    }
}

fn main() {
    let args = Args::parse();
    let replays = match collect_replays(&args.path) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e}");
            process::exit(1);
        }
    };

    let part = map_archive_part(&args.file);

    for replay_path in replays {
        match ReplayArchive::open(&replay_path).and_then(|a| a.get(part)) {
            Ok(data) => match find(&data, &args.query) {
                Ok(result) => println!("{}", serde_json::to_string_pretty(&result).unwrap()),
                Err(e) => {
                    eprintln!("Query error on {}: {e}", replay_path.display());
                    process::exit(1);
                }
            },
            Err(e) => {
                eprintln!("Error reading {}: {e}", replay_path.display());
                process::exit(1);
            }
        }
    }
}
