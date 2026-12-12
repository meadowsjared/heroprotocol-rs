use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process;

use clap::Parser;
use serde_json::{Map, Value};

use heroprotocol::{
    ReplayArchive, ATTRIBUTES_EVENTS, DETAILS, GAME_EVENTS, HEADER, INITDATA, MESSAGE_EVENTS,
    TRACKER_EVENTS,
};

#[derive(Parser, Debug)]
#[command(
    name = "heroprotocol",
    about = "Decode Heroes of the Storm (.StormReplay) files"
)]
struct Args {
    /// Path to .StormReplay file
    replay_file: PathBuf,

    /// Print protocol header
    #[arg(short = 'H', long)]
    header: bool,

    /// Print protocol details
    #[arg(short = 'd', long)]
    details: bool,

    /// Print protocol initdata
    #[arg(short = 'i', long)]
    initdata: bool,

    /// Print game events
    #[arg(short = 'g', long)]
    gameevents: bool,

    /// Print message events
    #[arg(short = 'm', long)]
    messageevents: bool,

    /// Print tracker events
    #[arg(short = 't', long)]
    trackerevents: bool,

    /// Print attribute events
    #[arg(short = 'a', long)]
    attributeevents: bool,

    /// Print event bit statistics
    #[arg(short = 's', long)]
    stats: bool,

    /// Print output in JSON format
    #[arg(long)]
    json: bool,
}

fn sort_json(val: Value) -> Value {
    match val {
        Value::Object(map) => {
            let mut sorted: Vec<(String, Value)> = map.into_iter().collect();
            sorted.sort_by(|a, b| a.0.cmp(&b.0));
            let mut out = Map::new();
            for (k, v) in sorted {
                out.insert(k, sort_json(v));
            }
            Value::Object(out)
        }
        Value::Array(arr) => Value::Array(arr.into_iter().map(sort_json).collect()),
        other => other,
    }
}

fn log_value(val: Value, json_pretty: bool, stats: &mut BTreeMap<String, (u64, u64)>) {
    if let Value::Object(ref map) = val
        && let (Some(Value::String(ev)), Some(bits)) =
            (map.get("_event"), map.get("_bits").and_then(|v| v.as_u64()))
    {
        let entry = stats.entry(ev.clone()).or_insert((0, 0));
        entry.0 += 1;
        entry.1 += bits;
    }
    let sorted = sort_json(val);
    if json_pretty {
        println!("{}", serde_json::to_string_pretty(&sorted).unwrap());
    } else {
        println!("{}", serde_json::to_string(&sorted).unwrap());
    }
}

fn main() {
    let args = Args::parse();
    let archive = match ReplayArchive::open(&args.replay_file) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("Error opening replay {}: {e}", args.replay_file.display());
            process::exit(1);
        }
    };

    let mut stats: BTreeMap<String, (u64, u64)> = BTreeMap::new();

    let sections = [
        (args.header, HEADER, false),
        (args.details, DETAILS, false),
        (args.initdata, INITDATA, false),
        (args.gameevents, GAME_EVENTS, true),
        (args.messageevents, MESSAGE_EVENTS, true),
        (args.trackerevents, TRACKER_EVENTS, true),
        (args.attributeevents, ATTRIBUTES_EVENTS, false),
    ];

    for (enabled, part, is_stream) in sections {
        if !enabled {
            continue;
        }
        match archive.get(part) {
            Ok(Value::Array(events)) if is_stream => {
                for ev in events {
                    log_value(ev, args.json, &mut stats);
                }
            }
            Ok(val) => {
                log_value(val, args.json, &mut stats);
            }
            Err(e) => {
                eprintln!("Error decoding {part}: {e}");
                process::exit(1);
            }
        }
    }

    if args.stats {
        let mut sorted_stats: Vec<_> = stats.into_iter().collect();
        sorted_stats.sort_by_key(|a| std::cmp::Reverse(a.1 .1));
        for (name, (count, bits)) in sorted_stats {
            println!("{name}, {count}, {bits}");
        }
    }
}
