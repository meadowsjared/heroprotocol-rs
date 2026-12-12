# heroprotocol

Rust library and CLI tools to decode Heroes of the Storm replay files (`.StormReplay`).

## Supported Replay Sections

- `header` (`NNet.Replay.SHeader`)
- `replay.details` (`NNet.Game.SDetails`)
- `replay.initdata` (`NNet.Replay.SInitData`)
- `replay.game.events`
- `replay.message.events`
- `replay.tracker.events`
- `replay.attributes.events`

Supports all 390 protocol builds from `29406` through `96477` (deduplicated into 32 protocol definitions in `src/protocols/`).

## Build & Test

```bash
cargo build --release
cargo test
```

## Usage

### As a library

Add `heroprotocol` to your `Cargo.toml`, then open and decode a replay:

```rust
use heroprotocol::{ReplayArchive, DETAILS};

fn main() -> heroprotocol::Result<()> {
    let archive = ReplayArchive::open("map.StormReplay")?;
    let details = archive.get(DETAILS)?;

    println!("Map: {}", details["m_title"]);
    if let Some(players) = details["m_playerList"].as_array() {
        for player in players {
            println!("Player: {}", player["m_name"]);
        }
    }
    Ok(())
}
```

### Command-line tools

#### `heroprotocol`

```bash
cargo run --bin heroprotocol -- map.StormReplay -H --json
```

Flags:
- `-H, --header` — print protocol header
- `-d, --details` — print protocol details
- `-i, --initdata` — print protocol initdata
- `-g, --gameevents` — print game events
- `-m, --messageevents` — print message events
- `-t, --trackerevents` — print tracker events
- `-a, --attributeevents` — print attribute events
- `-s, --stats` — print event bit statistics
- `--json` — pretty-print JSON output

#### `extract`

```bash
cargo run --bin extract -- map.StormReplay extractionDir/ --pretty
```

Flags:
- `-p, --pretty` — prettify JSON output
- `-r, --recursive` — scan input directories recursively
- `-s, --skip-existing` — skip already extracted files
- `-H, -d, -i, -g, -m, -t, -a` — extract specific sections (defaults to all)
- `-v, --verbose` — print written file paths

#### `query`

```bash
cargo run --bin query -- map.StormReplay -f details -q "m_playerList[m_toon.m_id != 0].m_name"
```

## License

Open sourced under the ISC license and MIT license. See [LICENSE](LICENSE) for details.
