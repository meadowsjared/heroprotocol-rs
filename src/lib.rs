pub mod decoders;
pub mod error;
pub mod mpq;
pub mod protocol;
pub mod protocols;
pub mod replay;

use std::path::Path;

use serde_json::Value;

pub use decoders::ValueSink;
pub use error::{Error, Result};
pub use mpq::MpqArchive;
pub use protocol::{unit_tag, unit_tag_index, unit_tag_recycle, EventFilter, EventType, Protocol};
pub use protocols::{default_protocol, get_protocol};
pub use replay::{
    ReplayArchive, ATTRIBUTES_EVENTS, DETAILS, FILES, GAME_EVENTS, HEADER, INITDATA,
    MESSAGE_EVENTS, TRACKER_EVENTS,
};

/// Open a `.StormReplay` file and return a [`ReplayArchive`].
pub fn open<P: AsRef<Path>>(path: P) -> Result<ReplayArchive> {
    ReplayArchive::open(path)
}

/// Convenience helper to open a replay file and decode a single section.
pub fn get<P: AsRef<Path>>(part: &str, path: P) -> Result<Value> {
    let archive = ReplayArchive::open(path)?;
    archive.get(part)
}
