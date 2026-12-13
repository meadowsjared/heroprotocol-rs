use std::fs;
use std::path::{Path, PathBuf};
use std::process;

use clap::Parser;
use rayon::prelude::*;
use serde_json::{Map, Value};

use heroprotocol::{
    ReplayArchive, ATTRIBUTES_EVENTS, DETAILS, FILES, GAME_EVENTS, HEADER, INITDATA,
    MESSAGE_EVENTS, TRACKER_EVENTS,
};

#[derive(Parser, Debug)]
#[command(
    name = "extract",
    about = "Extract .StormReplay files to JSON"
)]
struct Args {
    /// Input .StormReplay files or directories, optionally followed by output directory
    #[arg(required = true)]
    paths: Vec<PathBuf>,

    /// Prettify the JSON output
    #[arg(short = 'p', long)]
    pretty: bool,

    /// Scan input folders recursively
    #[arg(short = 'r', long)]
    recursive: bool,

    /// Skip extraction of already existing files
    #[arg(short = 's', long = "skip-existing")]
    skip_existing: bool,

    /// Extract protocol header
    #[arg(short = 'H', long)]
    header: bool,

    /// Extract protocol details
    #[arg(short = 'd', long)]
    details: bool,

    /// Extract protocol initdata
    #[arg(short = 'i', long)]
    initdata: bool,

    /// Extract game events
    #[arg(short = 'g', long)]
    gameevents: bool,

    /// Extract message events
    #[arg(short = 'm', long)]
    messageevents: bool,

    /// Extract tracker events
    #[arg(short = 't', long)]
    trackerevents: bool,

    /// Extract attribute events
    #[arg(short = 'a', long)]
    attributeevents: bool,

    /// Print additional info
    #[arg(short = 'v', long)]
    verbose: bool,
}

fn collect_replays(path: &Path, recursive: bool, top: bool, out: &mut Vec<PathBuf>) {
    if path.is_dir() {
        if !recursive && !top {
            return;
        }
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                collect_replays(&entry.path(), recursive, false, out);
            }
        }
    } else if path.extension().and_then(|s| s.to_str()) == Some("StormReplay") {
        out.push(path.to_path_buf());
    }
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

fn main() {
    let mut args = Args::parse();
    let mut out_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

    if args.paths.len() > 1 {
        let last = &args.paths[args.paths.len() - 1];
        if last.extension().and_then(|s| s.to_str()) != Some("StormReplay") {
            out_dir = args.paths.pop().unwrap();
        }
    }

    let mut replays = Vec::new();
    for p in &args.paths {
        collect_replays(p, args.recursive, true, &mut replays);
    }

    if replays.is_empty() {
        eprintln!("No .StormReplay files found.");
        process::exit(1);
    }

    let selected: Vec<&str> = {
        let mut v = Vec::new();
        if args.header {
            v.push(HEADER);
        }
        if args.details {
            v.push(DETAILS);
        }
        if args.initdata {
            v.push(INITDATA);
        }
        if args.gameevents {
            v.push(GAME_EVENTS);
        }
        if args.messageevents {
            v.push(MESSAGE_EVENTS);
        }
        if args.trackerevents {
            v.push(TRACKER_EVENTS);
        }
        if args.attributeevents {
            v.push(ATTRIBUTES_EVENTS);
        }
        if v.is_empty() {
            FILES.to_vec()
        } else {
            v
        }
    };

    if let Err(e) = fs::create_dir_all(&out_dir) {
        eprintln!("Failed to create output directory {}: {e}", out_dir.display());
        process::exit(1);
    }

    replays.par_iter().for_each(|replay_path| {
        let stem = replay_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("replay");
        let target_dir = out_dir.join(stem);
        if let Err(e) = fs::create_dir_all(&target_dir) {
            eprintln!("Failed to create {}: {e}", target_dir.display());
            return;
        }

        let archive = match ReplayArchive::open(replay_path) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("Failed to open {}: {e}", replay_path.display());
                return;
            }
        };

        for &part in &selected {
            let out_file = target_dir.join(format!("{part}.json"));
            if args.skip_existing && out_file.exists() {
                continue;
            }
            match archive.get(part) {
                Ok(val) => {
                    let sorted = sort_json(val);
                    let content = if args.pretty {
                        serde_json::to_string_pretty(&sorted).unwrap()
                    } else {
                        serde_json::to_string(&sorted).unwrap()
                    };
                    if let Err(e) = fs::write(&out_file, content) {
                        eprintln!("Failed to write {}: {e}", out_file.display());
                    } else if args.verbose {
                        println!("Wrote {}", out_file.display());
                    }
                }
                Err(e) => {
                    eprintln!("Error extracting {part} from {}: {e}", replay_path.display());
                }
            }
        }
    });
}
