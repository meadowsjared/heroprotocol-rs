use serde_json::{Map, Value};

use crate::error::{Error, Result};

/// A struct field descriptor in a protocol's `typeinfos` table.
#[derive(Debug, Clone, Copy)]
pub struct StructField {
    pub name: &'static str,
    pub type_id: usize,
    pub tag: i64,
}

/// A choice variant descriptor in a protocol's `typeinfos` table.
#[derive(Debug, Clone, Copy)]
pub struct ChoiceField {
    pub tag: u64,
    pub name: &'static str,
    pub type_id: usize,
}

/// Static decoding instruction for a protocol type.
#[derive(Debug, Clone, Copy)]
pub enum TypeInfo {
    Int { min: i128, bits: u8 },
    Bool,
    Null,
    Fourcc,
    Real32,
    Real64,
    Blob { min: i128, bits: u8 },
    BitArray { min: i128, bits: u8 },
    Array { min: i128, bits: u8, type_id: usize },
    Optional { type_id: usize },
    Struct { fields: &'static [StructField] },
    Choice { min: i128, bits: u8, fields: &'static [ChoiceField] },
}

/// Target representation builder used by decoders to avoid intermediate allocations.
pub trait ValueSink {
    type Value;
    type Array;
    type Object;

    fn null(&mut self) -> Result<Self::Value>;
    fn bool(&mut self, v: bool) -> Result<Self::Value>;
    fn int(&mut self, v: i128) -> Result<Self::Value>;
    fn f32(&mut self, v: f32) -> Result<Self::Value>;
    fn f64(&mut self, v: f64) -> Result<Self::Value>;
    fn str(&mut self, s: &str) -> Result<Self::Value>;
    fn bytes_lossy(&mut self, b: &[u8]) -> Result<Self::Value>;

    fn new_array(&mut self, len: usize) -> Result<Self::Array>;
    fn array_set(&mut self, arr: &mut Self::Array, idx: usize, val: Self::Value) -> Result<()>;
    fn finish_array(&mut self, arr: Self::Array) -> Result<Self::Value>;

    fn new_object(&mut self, capacity: usize) -> Result<Self::Object>;
    fn object_insert(&mut self, obj: &mut Self::Object, key: &'static str, val: Self::Value) -> Result<()>;
    fn object_insert_dynamic(&mut self, obj: &mut Self::Object, key: &str, val: Self::Value) -> Result<()>;
    /// If `parent` is an object, merge its properties into `obj` and return `true`.
    fn object_extend(&mut self, obj: &mut Self::Object, parent: Self::Value) -> Result<bool>;
    fn finish_object(&mut self, obj: Self::Object) -> Result<Self::Value>;

    /// Append standard `_event`, `_eventid`, `_gameloop`, `_userid`, `_bits` metadata to a decoded event object.
    fn append_event_meta(
        &mut self,
        event: &mut Self::Value,
        name: &'static str,
        event_id: u64,
        gameloop: u64,
        userid: Option<Self::Value>,
        bits: u64,
    ) -> Result<()>;
}

/// Zero-allocation [`ValueSink`] used to advance past skipped events in a stream.
#[derive(Debug, Default, Clone, Copy)]
pub struct NullSink;

impl ValueSink for NullSink {
    type Value = ();
    type Array = ();
    type Object = ();

    #[inline(always)]
    fn null(&mut self) -> Result<()> {
        Ok(())
    }

    #[inline(always)]
    fn bool(&mut self, _v: bool) -> Result<()> {
        Ok(())
    }

    #[inline(always)]
    fn int(&mut self, _v: i128) -> Result<()> {
        Ok(())
    }

    #[inline(always)]
    fn f32(&mut self, _v: f32) -> Result<()> {
        Ok(())
    }

    #[inline(always)]
    fn f64(&mut self, _v: f64) -> Result<()> {
        Ok(())
    }

    #[inline(always)]
    fn str(&mut self, _s: &str) -> Result<()> {
        Ok(())
    }

    #[inline(always)]
    fn bytes_lossy(&mut self, _b: &[u8]) -> Result<()> {
        Ok(())
    }

    #[inline(always)]
    fn new_array(&mut self, _len: usize) -> Result<()> {
        Ok(())
    }

    #[inline(always)]
    fn array_set(&mut self, _arr: &mut (), _idx: usize, _val: ()) -> Result<()> {
        Ok(())
    }

    #[inline(always)]
    fn finish_array(&mut self, _arr: ()) -> Result<()> {
        Ok(())
    }

    #[inline(always)]
    fn new_object(&mut self, _capacity: usize) -> Result<()> {
        Ok(())
    }

    #[inline(always)]
    fn object_insert(&mut self, _obj: &mut (), _key: &'static str, _val: ()) -> Result<()> {
        Ok(())
    }

    #[inline(always)]
    fn object_insert_dynamic(&mut self, _obj: &mut (), _key: &str, _val: ()) -> Result<()> {
        Ok(())
    }

    #[inline(always)]
    fn object_extend(&mut self, _obj: &mut (), _parent: ()) -> Result<bool> {
        Ok(true)
    }

    #[inline(always)]
    fn finish_object(&mut self, _obj: ()) -> Result<()> {
        Ok(())
    }

    #[inline(always)]
    fn append_event_meta(
        &mut self,
        _event: &mut (),
        _name: &'static str,
        _event_id: u64,
        _gameloop: u64,
        _userid: Option<()>,
        _bits: u64,
    ) -> Result<()> {
        Ok(())
    }
}

/// Default [`ValueSink`] producing [`serde_json::Value`].
#[derive(Debug, Default, Clone, Copy)]
pub struct JsonSink;

impl ValueSink for JsonSink {
    type Value = Value;
    type Array = Vec<Value>;
    type Object = Map<String, Value>;

    #[inline]
    fn null(&mut self) -> Result<Value> {
        Ok(Value::Null)
    }

    #[inline]
    fn bool(&mut self, v: bool) -> Result<Value> {
        Ok(Value::Bool(v))
    }

    #[inline]
    fn int(&mut self, v: i128) -> Result<Value> {
        Ok(int_to_json(v))
    }

    #[inline]
    fn f32(&mut self, v: f32) -> Result<Value> {
        Ok(serde_json::Number::from_f64(v as f64)
            .map(Value::Number)
            .unwrap_or(Value::Null))
    }

    #[inline]
    fn f64(&mut self, v: f64) -> Result<Value> {
        Ok(serde_json::Number::from_f64(v)
            .map(Value::Number)
            .unwrap_or(Value::Null))
    }

    #[inline]
    fn str(&mut self, s: &str) -> Result<Value> {
        Ok(Value::String(s.to_string()))
    }

    #[inline]
    fn bytes_lossy(&mut self, b: &[u8]) -> Result<Value> {
        Ok(Value::String(String::from_utf8_lossy(b).into_owned()))
    }

    #[inline]
    fn new_array(&mut self, len: usize) -> Result<Vec<Value>> {
        Ok(Vec::with_capacity(len))
    }

    #[inline]
    fn array_set(&mut self, arr: &mut Vec<Value>, _idx: usize, val: Value) -> Result<()> {
        arr.push(val);
        Ok(())
    }

    #[inline]
    fn finish_array(&mut self, arr: Vec<Value>) -> Result<Value> {
        Ok(Value::Array(arr))
    }

    #[inline]
    fn new_object(&mut self, capacity: usize) -> Result<Map<String, Value>> {
        Ok(Map::with_capacity(capacity))
    }

    #[inline]
    fn object_insert(&mut self, obj: &mut Map<String, Value>, key: &'static str, val: Value) -> Result<()> {
        obj.insert(key.to_string(), val);
        Ok(())
    }

    #[inline]
    fn object_insert_dynamic(&mut self, obj: &mut Map<String, Value>, key: &str, val: Value) -> Result<()> {
        obj.insert(key.to_string(), val);
        Ok(())
    }

    #[inline]
    fn object_extend(&mut self, obj: &mut Map<String, Value>, parent: Value) -> Result<bool> {
        if let Value::Object(parent_map) = parent {
            for (k, v) in parent_map {
                obj.insert(k, v);
            }
            Ok(true)
        } else {
            Ok(false)
        }
    }

    #[inline]
    fn finish_object(&mut self, obj: Map<String, Value>) -> Result<Value> {
        Ok(Value::Object(obj))
    }

    #[inline]
    fn append_event_meta(
        &mut self,
        event: &mut Value,
        name: &'static str,
        event_id: u64,
        gameloop: u64,
        userid: Option<Value>,
        bits: u64,
    ) -> Result<()> {
        if let Value::Object(map) = event {
            map.insert("_event".to_string(), Value::String(name.to_string()));
            map.insert("_eventid".to_string(), Value::from(event_id));
            map.insert("_gameloop".to_string(), Value::from(gameloop));
            if let Some(uid) = userid {
                map.insert("_userid".to_string(), uid);
            }
            map.insert("_bits".to_string(), Value::from(bits));
        }
        Ok(())
    }
}

/// Bit-level reader supporting big-endian (default) and little-endian bit packing.
pub struct BitPackedBuffer<'a> {
    data: &'a [u8],
    used: usize,
    next: u8,
    nextbits: u8,
    bigendian: bool,
}

impl<'a> BitPackedBuffer<'a> {
    pub fn new(data: &'a [u8], bigendian: bool) -> Self {
        Self {
            data,
            used: 0,
            next: 0,
            nextbits: 0,
            bigendian,
        }
    }

    #[inline(always)]
    pub fn done(&self) -> bool {
        self.nextbits == 0 && self.used >= self.data.len()
    }

    #[inline(always)]
    pub fn used_bits(&self) -> usize {
        self.used * 8 - self.nextbits as usize
    }

    #[inline(always)]
    pub fn byte_align(&mut self) {
        self.nextbits = 0;
    }

    pub fn debug_state(&self) -> String {
        let cur = if self.used < self.data.len() {
            format!("{:x}", self.data[self.used])
        } else {
            "--".to_string()
        };
        let next_val = if self.nextbits > 0 { self.next } else { 0 };
        format!("buffer({next_val:x}/{},[{}]={cur})", self.nextbits, self.used)
    }

    #[inline]
    pub fn read_aligned_bytes(&mut self, bytes: usize) -> Result<&'a [u8]> {
        self.byte_align();
        let end = self
            .used
            .checked_add(bytes)
            .ok_or_else(|| Error::Truncated(self.debug_state()))?;
        if end > self.data.len() {
            self.used = end;
            return Err(Error::Truncated(self.debug_state()));
        }
        let slice = &self.data[self.used..end];
        self.used = end;
        Ok(slice)
    }

    #[inline(always)]
    pub fn read_bits(&mut self, bits: u8) -> Result<i64> {
        if bits > 0 && bits <= self.nextbits {
            let mask = ((1u16 << bits) - 1) as u8;
            let val = (self.next & mask) as i64;
            self.next = self.next.checked_shr(bits as u32).unwrap_or(0);
            self.nextbits -= bits;
            return Ok(val);
        }

        let mut result: i32 = 0;
        let mut resultbits: u32 = 0;
        let total_bits = bits as u32;

        while resultbits != total_bits {
            if self.nextbits == 0 {
                if self.done() {
                    return Err(Error::Truncated(self.debug_state()));
                }
                self.next = self.data[self.used];
                self.used += 1;
                self.nextbits = 8;
            }

            let copybits = (total_bits - resultbits).min(self.nextbits as u32);
            let mask = ((1u16 << copybits) - 1) as u8;
            let copy = (self.next & mask) as i32;

            if self.bigendian {
                result |= copy.wrapping_shl(total_bits - resultbits - copybits);
            } else {
                result |= copy.wrapping_shl(resultbits);
            }

            self.next = self.next.checked_shr(copybits).unwrap_or(0);
            self.nextbits -= copybits as u8;
            resultbits += copybits;
        }

        Ok(result as i64)
    }

    pub fn read_unaligned_bytes(&mut self, bytes: usize) -> Result<Vec<u8>> {
        let mut out = Vec::with_capacity(bytes);
        for _ in 0..bytes {
            out.push(self.read_bits(8)? as u8);
        }
        Ok(out)
    }
}

/// Common interface implemented by both `BitPackedDecoder` and `VersionDecoder`.
pub trait Decoder<S: ValueSink = JsonSink> {
    fn instance(&mut self, type_id: usize, sink: &mut S) -> Result<S::Value>;
    fn byte_align(&mut self);
    fn done(&self) -> bool;
    fn used_bits(&self) -> usize;
    fn debug_state(&self) -> String;
    /// Decode a `SVarUint32` delta directly as `u64` without allocating an object.
    fn read_varuint32(&mut self, type_id: usize) -> Result<u64>;
    /// Decode an integer type directly as `u64` without allocating a `Value`.
    fn read_uint(&mut self, type_id: usize) -> Result<u64>;
    /// Decode `NNet.Replay.SGameUserId` (`{ m_userId }`) directly as `u64` without allocating.
    fn read_userid(&mut self, type_id: usize) -> Result<u64>;
}

/// Decoder for bit-packed streams (`replay.initdata`, `replay.game.events`, `replay.message.events`).
pub struct BitPackedDecoder<'a> {
    buffer: BitPackedBuffer<'a>,
    typeinfos: &'static [TypeInfo],
}

impl<'a> BitPackedDecoder<'a> {
    pub fn new(contents: &'a [u8], typeinfos: &'static [TypeInfo]) -> Self {
        Self {
            buffer: BitPackedBuffer::new(contents, true),
            typeinfos,
        }
    }

    #[inline]
    fn read_int(&mut self, min: i128, bits: u8) -> Result<i128> {
        let raw = self.buffer.read_bits(bits)? as i128;
        Ok(min + raw)
    }

    fn decode_struct<S: ValueSink>(
        &mut self,
        fields: &[StructField],
        sink: &mut S,
    ) -> Result<S::Value> {
        let mut obj = sink.new_object(fields.len())?;
        for field in fields {
            let val = self.instance(field.type_id, sink)?;
            if field.name == "__parent" {
                if !sink.object_extend(&mut obj, val)? {
                    return sink.finish_object(obj);
                }
            } else {
                sink.object_insert(&mut obj, field.name, val)?;
            }
        }
        sink.finish_object(obj)
    }

    fn decode_choice<S: ValueSink>(
        &mut self,
        min: i128,
        bits: u8,
        fields: &[ChoiceField],
        sink: &mut S,
    ) -> Result<S::Value> {
        let tag = self.read_int(min, bits)?;
        let field = fields
            .get(tag as usize)
            .filter(|f| f.tag as i128 == tag)
            .or_else(|| fields.iter().find(|f| f.tag as i128 == tag))
            .ok_or_else(|| Error::Corrupted(self.buffer.debug_state()))?;
        let mut obj = sink.new_object(1)?;
        let val = self.instance(field.type_id, sink)?;
        sink.object_insert(&mut obj, field.name, val)?;
        sink.finish_object(obj)
    }
}

impl<'a, S: ValueSink> Decoder<S> for BitPackedDecoder<'a> {
    fn instance(&mut self, type_id: usize, sink: &mut S) -> Result<S::Value> {
        let info = *self
            .typeinfos
            .get(type_id)
            .ok_or_else(|| Error::Corrupted(self.buffer.debug_state()))?;

        match info {
            TypeInfo::Int { min, bits } => sink.int(self.read_int(min, bits)?),
            TypeInfo::Bool => sink.bool(self.read_int(0, 1)? != 0),
            TypeInfo::Null => sink.null(),
            TypeInfo::Fourcc => {
                let bytes = self.buffer.read_unaligned_bytes(4)?;
                sink.bytes_lossy(&bytes)
            }
            TypeInfo::Real32 => {
                let bytes = self.buffer.read_unaligned_bytes(4)?;
                let val = f32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
                sink.f32(val)
            }
            TypeInfo::Real64 => {
                let bytes = self.buffer.read_unaligned_bytes(8)?;
                let val = f64::from_be_bytes([
                    bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
                ]);
                sink.f64(val)
            }
            TypeInfo::Blob { min, bits } => {
                let len = self.read_int(min, bits)? as usize;
                let bytes = self.buffer.read_aligned_bytes(len)?;
                sink.bytes_lossy(bytes)
            }
            TypeInfo::BitArray { min, bits } => {
                let len = self.read_int(min, bits)?;
                let bits_val = self.buffer.read_bits(len as u8)?;
                let mut arr = sink.new_array(2)?;
                let len_val = sink.int(len)?;
                let bits_val_js = sink.int(bits_val as i128)?;
                sink.array_set(&mut arr, 0, len_val)?;
                sink.array_set(&mut arr, 1, bits_val_js)?;
                sink.finish_array(arr)
            }
            TypeInfo::Array { min, bits, type_id } => {
                let len = self.read_int(min, bits)? as usize;
                let mut arr = sink.new_array(len)?;
                for idx in 0..len {
                    let item = self.instance(type_id, sink)?;
                    sink.array_set(&mut arr, idx, item)?;
                }
                sink.finish_array(arr)
            }
            TypeInfo::Optional { type_id } => {
                let exists = self.read_int(0, 1)? != 0;
                if exists {
                    self.instance(type_id, sink)
                } else {
                    sink.null()
                }
            }
            TypeInfo::Struct { fields } => self.decode_struct(fields, sink),
            TypeInfo::Choice { min, bits, fields } => self.decode_choice(min, bits, fields, sink),
        }
    }

    #[inline]
    fn byte_align(&mut self) {
        self.buffer.byte_align();
    }

    #[inline]
    fn done(&self) -> bool {
        self.buffer.done()
    }

    #[inline]
    fn used_bits(&self) -> usize {
        self.buffer.used_bits()
    }

    fn debug_state(&self) -> String {
        self.buffer.debug_state()
    }

    #[inline]
    fn read_varuint32(&mut self, type_id: usize) -> Result<u64> {
        let info = *self
            .typeinfos
            .get(type_id)
            .ok_or_else(|| Error::Corrupted(self.buffer.debug_state()))?;
        if let TypeInfo::Choice { min, bits, fields } = info {
            let tag = self.read_int(min, bits)?;
            let field = fields
                .get(tag as usize)
                .filter(|f| f.tag as i128 == tag)
                .or_else(|| fields.iter().find(|f| f.tag as i128 == tag))
                .ok_or_else(|| Error::Corrupted(self.buffer.debug_state()))?;
            <BitPackedDecoder<'a> as Decoder<S>>::read_uint(self, field.type_id)
        } else {
            Err(Error::Corrupted("expected Choice for svaruint32".to_string()))
        }
    }

    #[inline]
    fn read_uint(&mut self, type_id: usize) -> Result<u64> {
        let info = *self
            .typeinfos
            .get(type_id)
            .ok_or_else(|| Error::Corrupted(self.buffer.debug_state()))?;
        if let TypeInfo::Int { min, bits } = info {
            Ok(self.read_int(min, bits)? as u64)
        } else {
            Err(Error::Corrupted("expected Int".to_string()))
        }
    }

    #[inline]
    fn read_userid(&mut self, type_id: usize) -> Result<u64> {
        let info = *self
            .typeinfos
            .get(type_id)
            .ok_or_else(|| Error::Corrupted(self.buffer.debug_state()))?;
        if let TypeInfo::Struct { fields } = info
            && let Some(field) = fields.first()
        {
            return <BitPackedDecoder<'a> as Decoder<S>>::read_uint(self, field.type_id);
        }
        Err(Error::Corrupted("expected SGameUserId struct".to_string()))
    }
}

/// Decoder for version-tagged streams (`header`, `replay.details`, `replay.tracker.events`).
pub struct VersionDecoder<'a> {
    buffer: BitPackedBuffer<'a>,
    typeinfos: &'static [TypeInfo],
}

impl<'a> VersionDecoder<'a> {
    pub fn new(contents: &'a [u8], typeinfos: &'static [TypeInfo]) -> Self {
        Self {
            buffer: BitPackedBuffer::new(contents, true),
            typeinfos,
        }
    }

    #[inline]
    fn expect_skip(&mut self, expected: u8) -> Result<()> {
        let r = self.buffer.read_bits(8)? as u8;
        if r != expected {
            return Err(Error::Corrupted(self.buffer.debug_state()));
        }
        Ok(())
    }

    #[inline]
    fn vint(&mut self) -> Result<i128> {
        let mut b = self.buffer.read_bits(8)? as u8;
        let negative = (b & 1) != 0;
        let mut result: u64 = ((b >> 1) & 0x3f) as u64;
        let mut bits: u32 = 6;

        while (b & 0x80) != 0 {
            b = self.buffer.read_bits(8)? as u8;
            result |= ((b & 0x7f) as u64) << bits;
            bits += 7;
        }

        let val = result as i128;
        Ok(if negative { -val } else { val })
    }

    fn skip_instance(&mut self) -> Result<()> {
        let skip = self.buffer.read_bits(8)? as u8;
        match skip {
            0 => {
                let len = self.vint()? as usize;
                for _ in 0..len {
                    self.skip_instance()?;
                }
            }
            1 => {
                let len = self.vint()? as usize;
                self.buffer.read_aligned_bytes(len.div_ceil(8))?;
            }
            2 => {
                let len = self.vint()? as usize;
                self.buffer.read_aligned_bytes(len)?;
            }
            3 => {
                let _tag = self.vint()?;
                self.skip_instance()?;
            }
            4 => {
                let exists = self.buffer.read_bits(8)? != 0;
                if exists {
                    self.skip_instance()?;
                }
            }
            5 => {
                let len = self.vint()? as usize;
                for _ in 0..len {
                    let _tag = self.vint()?;
                    self.skip_instance()?;
                }
            }
            6 => {
                self.buffer.read_aligned_bytes(1)?;
            }
            7 => {
                self.buffer.read_aligned_bytes(4)?;
            }
            8 => {
                self.buffer.read_aligned_bytes(8)?;
            }
            9 => {
                self.vint()?;
            }
            _ => return Err(Error::Corrupted(self.buffer.debug_state())),
        }
        Ok(())
    }

    fn decode_struct<S: ValueSink>(
        &mut self,
        fields: &[StructField],
        sink: &mut S,
    ) -> Result<S::Value> {
        self.expect_skip(5)?;
        let len = self.vint()? as usize;
        let mut obj = sink.new_object(len)?;

        for _ in 0..len {
            let tag = self.vint()? as i64;
            if let Some(field) = fields.iter().find(|f| f.tag == tag) {
                let val = self.instance(field.type_id, sink)?;
                if field.name == "__parent" {
                    if !sink.object_extend(&mut obj, val)? && fields.is_empty() {
                        return sink.finish_object(obj);
                    }
                } else {
                    sink.object_insert(&mut obj, field.name, val)?;
                }
            } else {
                self.skip_instance()?;
            }
        }

        sink.finish_object(obj)
    }

    fn decode_choice<S: ValueSink>(
        &mut self,
        fields: &[ChoiceField],
        sink: &mut S,
    ) -> Result<S::Value> {
        self.expect_skip(3)?;
        let tag = self.vint()?;
        if let Some(field) = fields
            .get(tag as usize)
            .filter(|f| f.tag as i128 == tag)
            .or_else(|| fields.iter().find(|f| f.tag as i128 == tag))
        {
            let mut obj = sink.new_object(1)?;
            let val = self.instance(field.type_id, sink)?;
            sink.object_insert(&mut obj, field.name, val)?;
            sink.finish_object(obj)
        } else {
            self.skip_instance()?;
            let obj = sink.new_object(0)?;
            sink.finish_object(obj)
        }
    }
}

impl<'a, S: ValueSink> Decoder<S> for VersionDecoder<'a> {
    fn instance(&mut self, type_id: usize, sink: &mut S) -> Result<S::Value> {
        let info = *self
            .typeinfos
            .get(type_id)
            .ok_or_else(|| Error::Corrupted(self.buffer.debug_state()))?;

        match info {
            TypeInfo::Int { .. } => {
                self.expect_skip(9)?;
                sink.int(self.vint()?)
            }
            TypeInfo::Bool => {
                self.expect_skip(6)?;
                sink.bool(self.buffer.read_bits(8)? != 0)
            }
            TypeInfo::Null => sink.null(),
            TypeInfo::Fourcc => {
                self.expect_skip(7)?;
                let bytes = self.buffer.read_aligned_bytes(4)?;
                sink.bytes_lossy(bytes)
            }
            TypeInfo::Real32 => {
                self.expect_skip(7)?;
                let bytes = self.buffer.read_aligned_bytes(4)?;
                let val = f32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
                sink.f32(val)
            }
            TypeInfo::Real64 => {
                self.expect_skip(8)?;
                let bytes = self.buffer.read_aligned_bytes(8)?;
                let val = f64::from_be_bytes([
                    bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
                ]);
                sink.f64(val)
            }
            TypeInfo::Blob { .. } => {
                self.expect_skip(2)?;
                let len = self.vint()? as usize;
                let bytes = self.buffer.read_aligned_bytes(len)?;
                sink.bytes_lossy(bytes)
            }
            TypeInfo::BitArray { .. } => {
                self.expect_skip(1)?;
                let len = self.vint()?;
                let bytes = self.buffer.read_aligned_bytes(((len + 7) / 8) as usize)?;
                let mut arr = sink.new_array(2)?;
                let len_val = sink.int(len)?;
                let bytes_val = sink.bytes_lossy(bytes)?;
                sink.array_set(&mut arr, 0, len_val)?;
                sink.array_set(&mut arr, 1, bytes_val)?;
                sink.finish_array(arr)
            }
            TypeInfo::Array { type_id, .. } => {
                self.expect_skip(0)?;
                let len = self.vint()? as usize;
                let mut arr = sink.new_array(len)?;
                for idx in 0..len {
                    let item = self.instance(type_id, sink)?;
                    sink.array_set(&mut arr, idx, item)?;
                }
                sink.finish_array(arr)
            }
            TypeInfo::Optional { type_id } => {
                self.expect_skip(4)?;
                let exists = self.buffer.read_bits(8)? != 0;
                if exists {
                    self.instance(type_id, sink)
                } else {
                    sink.null()
                }
            }
            TypeInfo::Struct { fields } => self.decode_struct(fields, sink),
            TypeInfo::Choice { fields, .. } => self.decode_choice(fields, sink),
        }
    }

    #[inline]
    fn byte_align(&mut self) {
        self.buffer.byte_align();
    }

    #[inline]
    fn done(&self) -> bool {
        self.buffer.done()
    }

    #[inline]
    fn used_bits(&self) -> usize {
        self.buffer.used_bits()
    }

    fn debug_state(&self) -> String {
        self.buffer.debug_state()
    }

    #[inline]
    fn read_varuint32(&mut self, type_id: usize) -> Result<u64> {
        let info = *self
            .typeinfos
            .get(type_id)
            .ok_or_else(|| Error::Corrupted(self.buffer.debug_state()))?;
        if let TypeInfo::Choice { fields, .. } = info {
            self.expect_skip(3)?;
            let tag = self.vint()?;
            let field = fields
                .get(tag as usize)
                .filter(|f| f.tag as i128 == tag)
                .or_else(|| fields.iter().find(|f| f.tag as i128 == tag))
                .ok_or_else(|| Error::Corrupted(self.buffer.debug_state()))?;
            <VersionDecoder<'a> as Decoder<S>>::read_uint(self, field.type_id)
        } else {
            Err(Error::Corrupted("expected Choice for svaruint32".to_string()))
        }
    }

    #[inline]
    fn read_uint(&mut self, _type_id: usize) -> Result<u64> {
        self.expect_skip(9)?;
        Ok(self.vint()? as u64)
    }

    #[inline]
    fn read_userid(&mut self, _type_id: usize) -> Result<u64> {
        self.expect_skip(5)?;
        let len = self.vint()?;
        if len >= 1 {
            let _tag = self.vint()?;
            self.expect_skip(9)?;
            Ok(self.vint()? as u64)
        } else {
            Err(Error::Corrupted("expected SGameUserId struct".to_string()))
        }
    }
}

#[inline]
fn int_to_json(val: i128) -> Value {
    if val >= 0 {
        if let Ok(u) = u64::try_from(val) {
            return Value::from(u);
        }
    } else if let Ok(i) = i64::try_from(val) {
        return Value::from(i);
    }
    Value::String(val.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitpacked_buffer_big_and_little_endian() {
        let data = [0b1011_0100, 0b0110_1001];
        let mut be = BitPackedBuffer::new(&data, true);
        assert_eq!(be.read_bits(4).unwrap(), 0b0100);
        assert_eq!(be.used_bits(), 4);
        assert_eq!(be.read_bits(4).unwrap(), 0b1011);
        assert!(!be.done());
        assert_eq!(be.read_bits(8).unwrap(), 0b0110_1001);
        assert!(be.done());

        let mut le = BitPackedBuffer::new(&data, false);
        assert_eq!(le.read_bits(12).unwrap(), 0b1001_1011_0100);
    }

    #[test]
    fn bitpacked_buffer_truncated_error() {
        let data = [0xFF];
        let mut buf = BitPackedBuffer::new(&data, true);
        assert!(buf.read_bits(8).is_ok());
        assert!(matches!(buf.read_bits(1), Err(Error::Truncated(_))));
    }

    #[test]
    fn version_decoder_vint_and_struct() {
        static FIELDS: &[StructField] = &[
            StructField { name: "a", type_id: 0, tag: 0 },
            StructField { name: "b", type_id: 1, tag: 1 },
        ];
        static TYPEINFOS: &[TypeInfo] = &[
            TypeInfo::Int { min: 0, bits: 8 },
            TypeInfo::Bool,
            TypeInfo::Struct { fields: FIELDS },
        ];
        // struct(5), len=2 (vint=4), tag=0 (vint=0), int(9), val=42 (vint=84), tag=1 (vint=2), bool(6), true(1)
        let bytes = [5, 4, 0, 9, 84, 2, 6, 1];
        let mut dec = VersionDecoder::new(&bytes, TYPEINFOS);
        let mut sink = JsonSink;
        let val = dec.instance(2, &mut sink).unwrap();
        assert_eq!(val["a"], 42);
        assert_eq!(val["b"], true);
        assert!(<VersionDecoder<'_> as Decoder<JsonSink>>::done(&dec));
    }
}
