use serde_json::{Map, Value};

use crate::decoders::{BitPackedBuffer, BitPackedDecoder, Decoder, TypeInfo, VersionDecoder};
use crate::error::{Error, Result};

/// Mapping from a protocol event ID to its `typeinfos` index and event name.
#[derive(Debug, Clone, Copy)]
pub struct EventType {
    pub id: u64,
    pub type_id: usize,
    pub name: &'static str,
}

/// A version-specific Heroes of the Storm replay protocol definition.
#[derive(Debug, Clone, Copy)]
pub struct Protocol {
    pub typeinfos: &'static [TypeInfo],
    pub game_event_types: &'static [EventType],
    pub message_event_types: &'static [EventType],
    pub tracker_event_types: &'static [EventType],
    pub game_eventid_typeid: usize,
    pub message_eventid_typeid: usize,
    pub tracker_eventid_typeid: usize,
    pub svaruint32_typeid: usize,
    pub replay_userid_typeid: usize,
    pub replay_header_typeid: usize,
    pub game_details_typeid: usize,
    pub replay_initdata_typeid: usize,
}

impl Protocol {
    /// Decode the replay header (`NNet.Replay.SHeader`).
    pub fn decode_replay_header(&self, contents: &[u8]) -> Result<Value> {
        let mut decoder = VersionDecoder::new(contents, self.typeinfos);
        decoder.instance(self.replay_header_typeid)
    }

    /// Decode `replay.details` (`NNet.Game.SDetails`).
    pub fn decode_replay_details(&self, contents: &[u8]) -> Result<Value> {
        let mut decoder = VersionDecoder::new(contents, self.typeinfos);
        decoder.instance(self.game_details_typeid)
    }

    /// Decode `replay.initdata` (`NNet.Replay.SInitData`).
    pub fn decode_replay_initdata(&self, contents: &[u8]) -> Result<Value> {
        let mut decoder = BitPackedDecoder::new(contents, self.typeinfos);
        decoder.instance(self.replay_initdata_typeid)
    }

    /// Decode all events from `replay.game.events`.
    pub fn decode_replay_game_events(&self, contents: &[u8]) -> Result<Vec<Value>> {
        let mut decoder = BitPackedDecoder::new(contents, self.typeinfos);
        self.decode_event_stream(
            &mut decoder,
            self.game_eventid_typeid,
            self.game_event_types,
            true,
        )
    }

    /// Decode all events from `replay.message.events`.
    pub fn decode_replay_message_events(&self, contents: &[u8]) -> Result<Vec<Value>> {
        let mut decoder = BitPackedDecoder::new(contents, self.typeinfos);
        self.decode_event_stream(
            &mut decoder,
            self.message_eventid_typeid,
            self.message_event_types,
            true,
        )
    }

    /// Decode all events from `replay.tracker.events`.
    pub fn decode_replay_tracker_events(&self, contents: &[u8]) -> Result<Vec<Value>> {
        let mut decoder = VersionDecoder::new(contents, self.typeinfos);
        self.decode_event_stream(
            &mut decoder,
            self.tracker_eventid_typeid,
            self.tracker_event_types,
            false,
        )
    }

    /// Decode `replay.attributes.events`.
    pub fn decode_replay_attributes_events(&self, contents: &[u8]) -> Result<Value> {
        let mut buffer = BitPackedBuffer::new(contents, false);
        let mut attributes = Map::new();

        if !buffer.done() {
            let source = buffer.read_bits(8)?;
            let map_namespace = buffer.read_bits(32)?;
            let _count = buffer.read_bits(32)?;

            attributes.insert("source".to_string(), Value::from(source));
            attributes.insert("mapNameSpace".to_string(), Value::from(map_namespace));

            let mut scopes: std::collections::BTreeMap<u64, std::collections::BTreeMap<u64, Vec<Value>>> =
                std::collections::BTreeMap::new();

            while !buffer.done() {
                let namespace = buffer.read_bits(32)? as u64;
                let attrid = buffer.read_bits(32)? as u64;
                let scope = buffer.read_bits(8)? as u64;
                let raw_val = buffer.read_aligned_bytes(4)?;

                let reversed = [raw_val[3], raw_val[2], raw_val[1], raw_val[0]];
                let mut slice: &[u8] = &reversed;
                while slice.first() == Some(&0) {
                    slice = &slice[1..];
                }
                while slice.last() == Some(&0) {
                    slice = &slice[..slice.len() - 1];
                }

                let mut entry = Map::new();
                entry.insert("namespace".to_string(), Value::from(namespace));
                entry.insert("attrid".to_string(), Value::from(attrid));
                entry.insert(
                    "value".to_string(),
                    Value::String(String::from_utf8_lossy(slice).into_owned()),
                );

                scopes
                    .entry(scope)
                    .or_default()
                    .entry(attrid)
                    .or_default()
                    .push(Value::Object(entry));
            }

            let mut scopes_map = Map::new();
            for (scope, attrs) in scopes {
                let mut attrs_map = Map::new();
                for (attrid, vals) in attrs {
                    attrs_map.insert(attrid.to_string(), Value::Array(vals));
                }
                scopes_map.insert(scope.to_string(), Value::Object(attrs_map));
            }

            attributes.insert("scopes".to_string(), Value::Object(scopes_map));
        }

        Ok(Value::Object(attributes))
    }

    fn decode_event_stream<D: Decoder>(
        &self,
        decoder: &mut D,
        eventid_typeid: usize,
        event_types: &[EventType],
        decode_user_id: bool,
    ) -> Result<Vec<Value>> {
        let mut events = Vec::new();
        let mut gameloop: u64 = 0;

        while !decoder.done() {
            let start_bits = decoder.used_bits();

            let delta_val = decoder.instance(self.svaruint32_typeid)?;
            let delta = varuint32_value(&delta_val)
                .ok_or_else(|| Error::Corrupted("invalid svaruint32".to_string()))?;
            gameloop += delta;

            let userid = if decode_user_id {
                Some(decoder.instance(self.replay_userid_typeid)?)
            } else {
                None
            };

            let eventid_val = decoder.instance(eventid_typeid)?;
            let eventid = eventid_val
                .as_u64()
                .ok_or_else(|| Error::Corrupted("invalid eventid".to_string()))?;

            let event_type = event_types
                .iter()
                .find(|e| e.id == eventid)
                .ok_or_else(|| {
                    Error::Corrupted(format!(
                        "eventid({eventid}) at {}",
                        decoder.debug_state()
                    ))
                })?;

            let mut event = decoder.instance(event_type.type_id)?;
            decoder.byte_align();
            let bits = (decoder.used_bits() - start_bits) as u64;

            if let Value::Object(ref mut map) = event {
                map.insert("_event".to_string(), Value::String(event_type.name.to_string()));
                map.insert("_eventid".to_string(), Value::from(eventid));
                map.insert("_gameloop".to_string(), Value::from(gameloop));
                if let Some(uid) = userid {
                    map.insert("_userid".to_string(), uid);
                }
                map.insert("_bits".to_string(), Value::from(bits));
            }

            events.push(event);
        }

        Ok(events)
    }
}

fn varuint32_value(value: &Value) -> Option<u64> {
    value
        .as_object()
        .and_then(|map| map.values().next())
        .and_then(|v| v.as_u64())
}

/// Combine a unit tag index and recycle count into a single unit tag.
pub fn unit_tag(unit_tag_index: u32, unit_tag_recycle: u32) -> u32 {
    (unit_tag_index << 18) + unit_tag_recycle
}

/// Extract the unit tag index from a combined unit tag.
pub fn unit_tag_index(unit_tag: u32) -> u32 {
    (unit_tag >> 18) & 0x0000_3FFF
}

/// Extract the unit tag recycle count from a combined unit tag.
pub fn unit_tag_recycle(unit_tag: u32) -> u32 {
    unit_tag & 0x0003_FFFF
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_tag_roundtrip() {
        let tag = unit_tag(42, 7);
        assert_eq!(unit_tag_index(tag), 42);
        assert_eq!(unit_tag_recycle(tag), 7);
    }
}
