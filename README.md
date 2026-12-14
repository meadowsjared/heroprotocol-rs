# heroprotocol-rs

Rust-powered Heroes of the Storm (`.StormReplay`) parser with native Node.js (`napi-rs`) bindings, TypeScript definitions, and standalone CLI tools.

## Supported Replay Sections

- `header` (`NNet.Replay.SHeader`)
- `replay.details` (`NNet.Game.SDetails`)
- `replay.initdata` (`NNet.Replay.SInitData`)
- `replay.game.events`
- `replay.message.events`
- `replay.tracker.events`
- `replay.attributes.events`

Supports all 390 protocol builds from `29406` through `96477` (deduplicated into 32 protocol modules in `src/protocols/`).

## Node.js / TypeScript Usage

Currently ships a prebuilt native addon for **Linux x64** (or run `npm run build` with Rust installed on other platforms).

```bash
npm install heroprotocol-rs
```

### ESM / TypeScript

```ts
import { open, get, getMany, DETAILS, GAME_EVENTS, TRACKER_EVENTS } from "heroprotocol-rs";

const archive = open("map.StormReplay");
const details = archive.get(DETAILS);
console.log("Map:", details.m_title);

// Filter game events in Rust to skip allocating unused events
const cmdEvents = archive.get(GAME_EVENTS, { eventIds: [27] });

// Or decode multiple sections in a single N-API call
const data = getMany(
  [
    { part: DETAILS },
    { part: TRACKER_EVENTS },
    { part: GAME_EVENTS, options: { events: ["NNet.Game.SCmdEvent"] } },
    { part: "replay.server.battlelobby" },
  ],
  archive
);
```

### CommonJS

```js
const heroprotocol = require("heroprotocol-rs");

const details = heroprotocol.get(heroprotocol.DETAILS, "map.StormReplay");
console.log("Map:", details.m_title);
```

## Rust Usage

### Build & Test

```bash
cargo build --release
cargo test --workspace
```

### As a Rust library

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
