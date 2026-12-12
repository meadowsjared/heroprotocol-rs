use napi::bindgen_prelude::*;
use napi_derive::napi;
use serde_json::Value;

use heroprotocol::{
    ReplayArchive as RustReplayArchive, ATTRIBUTES_EVENTS, DETAILS, FILES, GAME_EVENTS, HEADER,
    INITDATA, MESSAGE_EVENTS, TRACKER_EVENTS,
};

#[napi(js_name = "HEADER")]
pub const NAPI_HEADER: &str = HEADER;

#[napi(js_name = "DETAILS")]
pub const NAPI_DETAILS: &str = DETAILS;

#[napi(js_name = "INITDATA")]
pub const NAPI_INITDATA: &str = INITDATA;

#[napi(js_name = "GAME_EVENTS")]
pub const NAPI_GAME_EVENTS: &str = GAME_EVENTS;

#[napi(js_name = "MESSAGE_EVENTS")]
pub const NAPI_MESSAGE_EVENTS: &str = MESSAGE_EVENTS;

#[napi(js_name = "TRACKER_EVENTS")]
pub const NAPI_TRACKER_EVENTS: &str = TRACKER_EVENTS;

#[napi(js_name = "ATTRIBUTES_EVENTS")]
pub const NAPI_ATTRIBUTES_EVENTS: &str = ATTRIBUTES_EVENTS;

#[napi]
pub fn files() -> Vec<&'static str> {
    FILES.to_vec()
}

/// An opened `.StormReplay` archive bound to its matching protocol version.
#[napi]
pub struct ReplayArchive {
    inner: RustReplayArchive,
}

#[napi]
impl ReplayArchive {
    /// Open a `.StormReplay` file from disk.
    #[napi(factory)]
    pub fn open(path: String) -> Result<Self> {
        let inner = RustReplayArchive::open(&path)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        Ok(Self { inner })
    }

    /// Parse a `.StormReplay` from an in-memory Node.js `Buffer`.
    #[napi(factory)]
    pub fn from_buffer(buffer: Buffer) -> Result<Self> {
        let inner = RustReplayArchive::from_bytes(buffer.to_vec())
            .map_err(|e| Error::from_reason(e.to_string()))?;
        Ok(Self { inner })
    }

    /// Return the detected `baseBuild` protocol version.
    #[napi(getter)]
    pub fn base_build(&self) -> u32 {
        self.inner.base_build()
    }

    /// Return the decoded replay header.
    #[napi]
    pub fn header(&self) -> Value {
        self.inner.header().clone()
    }

    /// Decode a supported replay section (`header`, `replay.details`, `replay.initdata`,
    /// `replay.game.events`, `replay.message.events`, `replay.tracker.events`,
    /// or `replay.attributes.events`).
    #[napi]
    pub fn get(&self, part: String) -> Result<Value> {
        self.inner
            .get(&part)
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Read raw, undecoded bytes for any file inside the MPQ archive.
    #[napi]
    pub fn read_raw(&self, filename: String) -> Result<Buffer> {
        let bytes = self
            .inner
            .read_raw(&filename)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        Ok(Buffer::from(bytes))
    }
}

/// Open a `.StormReplay` file and return a `ReplayArchive`.
#[napi]
pub fn open(path: String) -> Result<ReplayArchive> {
    ReplayArchive::open(path)
}

/// Open a `.StormReplay` file and decode a single section.
#[napi]
pub fn get(part: String, path: String) -> Result<Value> {
    heroprotocol::get(&part, &path).map_err(|e| Error::from_reason(e.to_string()))
}
