use std::collections::BTreeMap;

use serde_json::Value;

use crate::decoders::{
    BitPackedBuffer, BitPackedDecoder, Decoder, JsonSink, TypeInfo, ValueSink, VersionDecoder,
};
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
        self.decode_replay_header_with(contents, &mut JsonSink)
    }

    pub fn decode_replay_header_with<S: ValueSink>(
        &self,
        contents: &[u8],
        sink: &mut S,
    ) -> Result<S::Value> {
        let mut decoder = VersionDecoder::new(contents, self.typeinfos);
        decoder.instance(self.replay_header_typeid, sink)
    }

    /// Decode `replay.details` (`NNet.Game.SDetails`).
    pub fn decode_replay_details(&self, contents: &[u8]) -> Result<Value> {
        self.decode_replay_details_with(contents, &mut JsonSink)
    }

    pub fn decode_replay_details_with<S: ValueSink>(
        &self,
        contents: &[u8],
        sink: &mut S,
    ) -> Result<S::Value> {
        let mut decoder = VersionDecoder::new(contents, self.typeinfos);
        decoder.instance(self.game_details_typeid, sink)
    }

    /// Decode `replay.initdata` (`NNet.Replay.SInitData`).
    pub fn decode_replay_initdata(&self, contents: &[u8]) -> Result<Value> {
        self.decode_replay_initdata_with(contents, &mut JsonSink)
    }

    pub fn decode_replay_initdata_with<S: ValueSink>(
        &self,
        contents: &[u8],
        sink: &mut S,
    ) -> Result<S::Value> {
        let mut decoder = BitPackedDecoder::new(contents, self.typeinfos);
        decoder.instance(self.replay_initdata_typeid, sink)
    }

    /// Decode all events from `replay.game.events`.
    pub fn decode_replay_game_events(&self, contents: &[u8]) -> Result<Vec<Value>> {
        let mut decoder = BitPackedDecoder::new(contents, self.typeinfos);
        self.decode_event_stream_vec(
            &mut decoder,
            self.game_eventid_typeid,
            self.game_event_types,
            true,
            &mut JsonSink,
        )
    }

    pub fn decode_replay_game_events_with<S: ValueSink>(
        &self,
        contents: &[u8],
        sink: &mut S,
    ) -> Result<S::Value> {
        let mut decoder = BitPackedDecoder::new(contents, self.typeinfos);
        self.decode_event_stream_sink(
            &mut decoder,
            self.game_eventid_typeid,
            self.game_event_types,
            true,
            sink,
        )
    }

    /// Decode all events from `replay.message.events`.
    pub fn decode_replay_message_events(&self, contents: &[u8]) -> Result<Vec<Value>> {
        let mut decoder = BitPackedDecoder::new(contents, self.typeinfos);
        self.decode_event_stream_vec(
            &mut decoder,
            self.message_eventid_typeid,
            self.message_event_types,
            true,
            &mut JsonSink,
        )
    }

    pub fn decode_replay_message_events_with<S: ValueSink>(
        &self,
        contents: &[u8],
        sink: &mut S,
    ) -> Result<S::Value> {
        let mut decoder = BitPackedDecoder::new(contents, self.typeinfos);
        self.decode_event_stream_sink(
            &mut decoder,
            self.message_eventid_typeid,
            self.message_event_types,
            true,
            sink,
        )
    }

    /// Decode all events from `replay.tracker.events`.
    pub fn decode_replay_tracker_events(&self, contents: &[u8]) -> Result<Vec<Value>> {
        let mut decoder = VersionDecoder::new(contents, self.typeinfos);
        self.decode_event_stream_vec(
            &mut decoder,
            self.tracker_eventid_typeid,
            self.tracker_event_types,
            false,
            &mut JsonSink,
        )
    }

    pub fn decode_replay_tracker_events_with<S: ValueSink>(
        &self,
        contents: &[u8],
        sink: &mut S,
    ) -> Result<S::Value> {
        let mut decoder = VersionDecoder::new(contents, self.typeinfos);
        self.decode_event_stream_sink(
            &mut decoder,
            self.tracker_eventid_typeid,
            self.tracker_event_types,
            false,
            sink,
        )
    }

    /// Decode `replay.attributes.events`.
    pub fn decode_replay_attributes_events(&self, contents: &[u8]) -> Result<Value> {
        self.decode_replay_attributes_events_with(contents, &mut JsonSink)
    }

    pub fn decode_replay_attributes_events_with<S: ValueSink>(
        &self,
        contents: &[u8],
        sink: &mut S,
    ) -> Result<S::Value> {
        let mut buffer = BitPackedBuffer::new(contents, false);
        let mut attributes = sink.new_object(3)?;

        if !buffer.done() {
            let source = buffer.read_bits(8)?;
            let map_namespace = buffer.read_bits(32)?;
            let _count = buffer.read_bits(32)?;

            let source_val = sink.int(source as i128)?;
            let ns_val = sink.int(map_namespace as i128)?;
            sink.object_insert(&mut attributes, "source", source_val)?;
            sink.object_insert(&mut attributes, "mapNameSpace", ns_val)?;

            let mut scopes: BTreeMap<u64, BTreeMap<u64, Vec<S::Value>>> = BTreeMap::new();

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

                let mut entry = sink.new_object(3)?;
                let ns_entry = sink.int(namespace as i128)?;
                let attr_entry = sink.int(attrid as i128)?;
                let val_entry = sink.bytes_lossy(slice)?;
                sink.object_insert(&mut entry, "namespace", ns_entry)?;
                sink.object_insert(&mut entry, "attrid", attr_entry)?;
                sink.object_insert(&mut entry, "value", val_entry)?;
                let entry_val = sink.finish_object(entry)?;

                scopes
                    .entry(scope)
                    .or_default()
                    .entry(attrid)
                    .or_default()
                    .push(entry_val);
            }

            let mut scopes_obj = sink.new_object(scopes.len())?;
            for (scope, attrs) in scopes {
                let mut attrs_obj = sink.new_object(attrs.len())?;
                for (attrid, vals) in attrs {
                    let mut arr = sink.new_array(vals.len())?;
                    for (idx, v) in vals.into_iter().enumerate() {
                        sink.array_set(&mut arr, idx, v)?;
                    }
                    let arr_val = sink.finish_array(arr)?;
                    sink.object_insert_dynamic(&mut attrs_obj, &attrid.to_string(), arr_val)?;
                }
                let attrs_val = sink.finish_object(attrs_obj)?;
                sink.object_insert_dynamic(&mut scopes_obj, &scope.to_string(), attrs_val)?;
            }

            let scopes_val = sink.finish_object(scopes_obj)?;
            sink.object_insert(&mut attributes, "scopes", scopes_val)?;
        }

        sink.finish_object(attributes)
    }

    fn decode_event_stream_vec<S: ValueSink, D: Decoder<S>>(
        &self,
        decoder: &mut D,
        eventid_typeid: usize,
        event_types: &[EventType],
        decode_user_id: bool,
        sink: &mut S,
    ) -> Result<Vec<S::Value>> {
        let mut events = Vec::new();
        self.decode_event_stream_each(
            decoder,
            eventid_typeid,
            event_types,
            decode_user_id,
            sink,
            |ev| {
                events.push(ev);
                Ok(())
            },
        )?;
        Ok(events)
    }

    fn decode_event_stream_sink<S: ValueSink, D: Decoder<S>>(
        &self,
        decoder: &mut D,
        eventid_typeid: usize,
        event_types: &[EventType],
        decode_user_id: bool,
        sink: &mut S,
    ) -> Result<S::Value> {
        let events = self.decode_event_stream_vec(
            decoder,
            eventid_typeid,
            event_types,
            decode_user_id,
            sink,
        )?;
        let mut arr = sink.new_array(events.len())?;
        for (idx, ev) in events.into_iter().enumerate() {
            sink.array_set(&mut arr, idx, ev)?;
        }
        sink.finish_array(arr)
    }

    fn decode_event_stream_each<S: ValueSink, D: Decoder<S>>(
        &self,
        decoder: &mut D,
        eventid_typeid: usize,
        event_types: &[EventType],
        decode_user_id: bool,
        sink: &mut S,
        mut on_event: impl FnMut(S::Value) -> Result<()>,
    ) -> Result<()> {
        let mut gameloop: u64 = 0;

        while !decoder.done() {
            let start_bits = decoder.used_bits();

            let delta = decoder.read_varuint32(self.svaruint32_typeid)?;
            gameloop += delta;

            let userid = if decode_user_id {
                Some(decoder.instance(self.replay_userid_typeid, sink)?)
            } else {
                None
            };

            let eventid = decoder.read_uint(eventid_typeid)?;

            let event_type = event_types
                .get(eventid as usize)
                .filter(|e| e.id == eventid)
                .or_else(|| event_types.iter().find(|e| e.id == eventid))
                .ok_or_else(|| {
                    Error::Corrupted(format!(
                        "eventid({eventid}) at {}",
                        decoder.debug_state()
                    ))
                })?;

            let mut event = decoder.instance(event_type.type_id, sink)?;
            decoder.byte_align();
            let bits = (decoder.used_bits() - start_bits) as u64;

            sink.append_event_meta(&mut event, event_type.name, eventid, gameloop, userid, bits)?;
            on_event(event)?;
        }

        Ok(())
    }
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
