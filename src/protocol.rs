use std::collections::BTreeMap;

use serde_json::Value;

use crate::decoders::{
    BitPackedBuffer, BitPackedDecoder, Decoder, JsonSink, NullSink, TypeInfo, ValueSink,
    VersionDecoder,
};
use crate::error::{Error, Result};

/// Optional filter for event streams (`replay.game.events`, `replay.message.events`, `replay.tracker.events`).
#[derive(Debug, Default, Clone, Copy)]
pub struct EventFilter<'a> {
    pub names: Option<&'a [&'a str]>,
    pub ids: Option<&'a [u64]>,
}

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
        self.decode_replay_game_events_filtered_with(contents, None, sink)
    }

    pub fn decode_replay_game_events_filtered_with<S: ValueSink>(
        &self,
        contents: &[u8],
        filter: Option<&EventFilter<'_>>,
        sink: &mut S,
    ) -> Result<S::Value>
    where
        for<'a> BitPackedDecoder<'a>: Decoder<S>,
    {
        let mut decoder = BitPackedDecoder::new(contents, self.typeinfos);
        self.decode_event_stream_sink(
            &mut decoder,
            self.game_eventid_typeid,
            self.game_event_types,
            true,
            filter,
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
        self.decode_replay_message_events_filtered_with(contents, None, sink)
    }

    pub fn decode_replay_message_events_filtered_with<S: ValueSink>(
        &self,
        contents: &[u8],
        filter: Option<&EventFilter<'_>>,
        sink: &mut S,
    ) -> Result<S::Value>
    where
        for<'a> BitPackedDecoder<'a>: Decoder<S>,
    {
        let mut decoder = BitPackedDecoder::new(contents, self.typeinfos);
        self.decode_event_stream_sink(
            &mut decoder,
            self.message_eventid_typeid,
            self.message_event_types,
            true,
            filter,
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
        self.decode_replay_tracker_events_filtered_with(contents, None, sink)
    }

    pub fn decode_replay_tracker_events_filtered_with<S: ValueSink>(
        &self,
        contents: &[u8],
        filter: Option<&EventFilter<'_>>,
        sink: &mut S,
    ) -> Result<S::Value>
    where
        for<'a> VersionDecoder<'a>: Decoder<S>,
    {
        let mut decoder = VersionDecoder::new(contents, self.typeinfos);
        self.decode_event_stream_sink(
            &mut decoder,
            self.tracker_eventid_typeid,
            self.tracker_event_types,
            false,
            filter,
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

    fn decode_event_stream_vec<S: ValueSink, D: Decoder<S> + Decoder<NullSink>>(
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
            None,
            sink,
            |ev| {
                events.push(ev);
                Ok(())
            },
        )?;
        Ok(events)
    }

    fn decode_event_stream_sink<S: ValueSink, D: Decoder<S> + Decoder<NullSink>>(
        &self,
        decoder: &mut D,
        eventid_typeid: usize,
        event_types: &[EventType],
        decode_user_id: bool,
        filter: Option<&EventFilter<'_>>,
        sink: &mut S,
    ) -> Result<S::Value> {
        let mut events = Vec::new();
        self.decode_event_stream_each(
            decoder,
            eventid_typeid,
            event_types,
            decode_user_id,
            filter,
            sink,
            |ev| {
                events.push(ev);
                Ok(())
            },
        )?;
        let mut arr = sink.new_array(events.len())?;
        for (idx, ev) in events.into_iter().enumerate() {
            sink.array_set(&mut arr, idx, ev)?;
        }
        sink.finish_array(arr)
    }

    #[allow(clippy::too_many_arguments)]
    fn decode_event_stream_each<S: ValueSink, D: Decoder<S> + Decoder<NullSink>>(
        &self,
        decoder: &mut D,
        eventid_typeid: usize,
        event_types: &[EventType],
        decode_user_id: bool,
        filter: Option<&EventFilter<'_>>,
        sink: &mut S,
        mut on_event: impl FnMut(S::Value) -> Result<()>,
    ) -> Result<()> {
        let mut gameloop: u64 = 0;
        let allowed_mask: Option<Vec<bool>> = filter.map(|f| {
            let max_id = event_types.iter().map(|e| e.id).max().unwrap_or(0) as usize;
            let mut mask = vec![false; max_id + 1];
            for et in event_types {
                let by_name = f.names.is_some_and(|names| names.contains(&et.name));
                let by_id = f.ids.is_some_and(|ids| ids.contains(&et.id));
                if by_name || by_id {
                    mask[et.id as usize] = true;
                }
            }
            mask
        });

        while !<D as Decoder<S>>::done(decoder) {
            let start_bits = <D as Decoder<S>>::used_bits(decoder);

            let delta = <D as Decoder<S>>::read_varuint32(decoder, self.svaruint32_typeid)?;
            gameloop += delta;

            let mut skip_uid = false;
            let userid_start_only = if decode_user_id && allowed_mask.is_some() {
                skip_uid = true;
                None
            } else if decode_user_id {
                Some(<D as Decoder<S>>::instance(decoder, self.replay_userid_typeid, sink)?)
            } else {
                None
            };

            // If we deferred userid decoding because a filter is active, decode userid into NullSink
            // only if we end up skipping, or capture the userid integer directly.
            let userid_int = if skip_uid {
                Some(<D as Decoder<S>>::read_userid(decoder, self.replay_userid_typeid)?)
            } else {
                None
            };

            let eventid = <D as Decoder<S>>::read_uint(decoder, eventid_typeid)?;

            let event_type = event_types
                .get(eventid as usize)
                .filter(|e| e.id == eventid)
                .or_else(|| event_types.iter().find(|e| e.id == eventid))
                .ok_or_else(|| {
                    Error::Corrupted(format!(
                        "eventid({eventid}) at {}",
                        <D as Decoder<S>>::debug_state(decoder)
                    ))
                })?;

            let keep = allowed_mask
                .as_ref()
                .is_none_or(|mask| mask.get(eventid as usize).copied().unwrap_or(false));

            if keep {
                let userid = if let Some(uid) = userid_int {
                    let mut uid_obj = sink.new_object(1)?;
                    let uid_val = sink.int(uid as i128)?;
                    sink.object_insert(&mut uid_obj, "m_userId", uid_val)?;
                    Some(sink.finish_object(uid_obj)?)
                } else {
                    userid_start_only
                };

                let mut event = <D as Decoder<S>>::instance(decoder, event_type.type_id, sink)?;
                <D as Decoder<S>>::byte_align(decoder);
                let bits = (<D as Decoder<S>>::used_bits(decoder) - start_bits) as u64;

                sink.append_event_meta(&mut event, event_type.name, eventid, gameloop, userid, bits)?;
                on_event(event)?;
            } else {
                <D as Decoder<NullSink>>::instance(decoder, event_type.type_id, &mut NullSink)?;
                <D as Decoder<NullSink>>::byte_align(decoder);
            }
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
