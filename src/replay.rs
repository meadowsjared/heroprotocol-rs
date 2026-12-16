use std::path::Path;

use serde_json::Value;

use crate::decoders::{BitPackedDecoder, Decoder, JsonSink, ValueSink, VersionDecoder};
use crate::error::{Error, Result};
use crate::mpq::MpqArchive;
use crate::protocol::{EventFilter, Protocol};
use crate::protocols::{default_protocol, get_protocol, latest_protocol};

pub const HEADER: &str = "header";
pub const DETAILS: &str = "replay.details";
pub const INITDATA: &str = "replay.initdata";
pub const GAME_EVENTS: &str = "replay.game.events";
pub const MESSAGE_EVENTS: &str = "replay.message.events";
pub const TRACKER_EVENTS: &str = "replay.tracker.events";
pub const ATTRIBUTES_EVENTS: &str = "replay.attributes.events";

pub const FILES: &[&str] = &[
    HEADER,
    DETAILS,
    INITDATA,
    GAME_EVENTS,
    MESSAGE_EVENTS,
    TRACKER_EVENTS,
    ATTRIBUTES_EVENTS,
];

/// An opened `.StormReplay` archive bound to its matching protocol version.
pub struct ReplayArchive {
    mpq: MpqArchive,
    base_build: u32,
    protocol: &'static Protocol,
    header: Value,
}

impl ReplayArchive {
    /// Open a `.StormReplay` file from disk and detect its protocol build.
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        Self::open_with_options(path, false)
    }

    /// Open a `.StormReplay` file from disk, optionally falling back to the latest
    /// known protocol when `allow_unknown_build` is `true`.
    pub fn open_with_options<P: AsRef<Path>>(path: P, allow_unknown_build: bool) -> Result<Self> {
        let mpq = MpqArchive::open(path)?;
        Self::from_mpq(mpq, allow_unknown_build)
    }

    /// Parse a `.StormReplay` from in-memory bytes and detect its protocol build.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self> {
        Self::from_bytes_with_options(bytes, false)
    }

    /// Parse a `.StormReplay` from in-memory bytes, optionally falling back to the latest
    /// known protocol when `allow_unknown_build` is `true`.
    pub fn from_bytes_with_options(bytes: Vec<u8>, allow_unknown_build: bool) -> Result<Self> {
        let mpq = MpqArchive::from_bytes(bytes, true)?;
        Self::from_mpq(mpq, allow_unknown_build)
    }

    fn from_mpq(mpq: MpqArchive, allow_unknown_build: bool) -> Result<Self> {
        let user_data = mpq
            .user_data_content()
            .ok_or_else(|| Error::InvalidMpqHeader("missing MPQ user data header".to_string()))?;

        let initial_header = default_protocol().decode_replay_header(user_data)?;
        let base_build = initial_header
            .get("m_version")
            .and_then(|v| v.get("m_baseBuild"))
            .and_then(|v| v.as_u64())
            .ok_or_else(|| Error::Corrupted("missing m_version.m_baseBuild in header".to_string()))?
            as u32;

        let protocol = if allow_unknown_build {
            get_protocol(base_build).unwrap_or_else(latest_protocol)
        } else {
            get_protocol(base_build).ok_or(Error::UnsupportedProtocol(base_build))?
        };
        let header = protocol.decode_replay_header(user_data)?;

        Ok(Self {
            mpq,
            base_build,
            protocol,
            header,
        })
    }

    pub fn base_build(&self) -> u32 {
        self.base_build
    }

    pub fn protocol(&self) -> &'static Protocol {
        self.protocol
    }

    pub fn mpq(&self) -> &MpqArchive {
        &self.mpq
    }

    pub fn header(&self) -> &Value {
        &self.header
    }

    /// Decode a supported replay section (`header`, `replay.details`, `replay.initdata`,
    /// `replay.game.events`, `replay.message.events`, `replay.tracker.events`,
    /// or `replay.attributes.events`).
    pub fn get(&self, part: &str) -> Result<Value> {
        self.get_with(part, &mut JsonSink)
    }

    /// Decode a supported replay section directly into a custom [`ValueSink`].
    pub fn get_with<S: ValueSink>(&self, part: &str, sink: &mut S) -> Result<S::Value>
    where
        for<'a> BitPackedDecoder<'a>: Decoder<S>,
        for<'a> VersionDecoder<'a>: Decoder<S>,
    {
        self.get_filtered_with(part, None, sink)
    }

    /// Decode a supported replay section with an optional [`EventFilter`].
    pub fn get_filtered(&self, part: &str, filter: Option<&EventFilter<'_>>) -> Result<Value> {
        self.get_filtered_with(part, filter, &mut JsonSink)
    }

    /// Decode a supported replay section directly into a custom [`ValueSink`] with an optional [`EventFilter`].
    pub fn get_filtered_with<S: ValueSink>(
        &self,
        part: &str,
        filter: Option<&EventFilter<'_>>,
        sink: &mut S,
    ) -> Result<S::Value>
    where
        for<'a> BitPackedDecoder<'a>: Decoder<S>,
        for<'a> VersionDecoder<'a>: Decoder<S>,
    {
        match part {
            HEADER => {
                let user_data = self.mpq.user_data_content().ok_or_else(|| {
                    Error::InvalidMpqHeader("missing MPQ user data header".to_string())
                })?;
                self.protocol.decode_replay_header_with(user_data, sink)
            }
            DETAILS => {
                let bytes = self.mpq.read_file(DETAILS)?;
                self.protocol.decode_replay_details_with(&bytes, sink)
            }
            INITDATA => {
                let bytes = self.mpq.read_file(INITDATA)?;
                self.protocol.decode_replay_initdata_with(&bytes, sink)
            }
            GAME_EVENTS => {
                let bytes = self.mpq.read_file(GAME_EVENTS)?;
                self.protocol
                    .decode_replay_game_events_filtered_with(&bytes, filter, sink)
            }
            MESSAGE_EVENTS => {
                let bytes = self.mpq.read_file(MESSAGE_EVENTS)?;
                self.protocol
                    .decode_replay_message_events_filtered_with(&bytes, filter, sink)
            }
            TRACKER_EVENTS => {
                let bytes = self.mpq.read_file(TRACKER_EVENTS)?;
                self.protocol
                    .decode_replay_tracker_events_filtered_with(&bytes, filter, sink)
            }
            ATTRIBUTES_EVENTS => {
                let bytes = self.mpq.read_file(ATTRIBUTES_EVENTS)?;
                self.protocol
                    .decode_replay_attributes_events_with(&bytes, sink)
            }
            other => Err(Error::FileNotFound(other.to_string())),
        }
    }

    /// Read raw, undecoded bytes for any file inside the MPQ archive (e.g. `replay.server.battlelobby`).
    pub fn read_raw(&self, filename: &str) -> Result<Vec<u8>> {
        self.mpq.read_file(filename)
    }
}
