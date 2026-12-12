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

    pub fn done(&self) -> bool {
        self.nextbits == 0 && self.used >= self.data.len()
    }

    pub fn used_bits(&self) -> usize {
        self.used * 8 - self.nextbits as usize
    }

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

    pub fn read_bits(&mut self, bits: u8) -> Result<i64> {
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
pub trait Decoder {
    fn instance(&mut self, type_id: usize) -> Result<Value>;
    fn byte_align(&mut self);
    fn done(&self) -> bool;
    fn used_bits(&self) -> usize;
    fn debug_state(&self) -> String;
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

    fn read_int(&mut self, min: i128, bits: u8) -> Result<i128> {
        let raw = self.buffer.read_bits(bits)? as i128;
        Ok(min + raw)
    }

    fn decode_struct(&mut self, fields: &[StructField]) -> Result<Value> {
        let mut map = Map::new();
        for field in fields {
            if field.name == "__parent" {
                let parent = self.instance(field.type_id)?;
                if let Value::Object(parent_map) = parent {
                    for (k, v) in parent_map {
                        map.insert(k, v);
                    }
                } else if fields.is_empty() {
                    return Ok(parent);
                } else {
                    map.insert(field.name.to_string(), parent);
                }
            } else {
                let val = self.instance(field.type_id)?;
                map.insert(field.name.to_string(), val);
            }
        }
        Ok(Value::Object(map))
    }

    fn decode_choice(&mut self, min: i128, bits: u8, fields: &[ChoiceField]) -> Result<Value> {
        let tag = self.read_int(min, bits)?;
        let field = fields
            .iter()
            .find(|f| f.tag as i128 == tag)
            .ok_or_else(|| Error::Corrupted(self.buffer.debug_state()))?;
        let mut map = Map::new();
        map.insert(field.name.to_string(), self.instance(field.type_id)?);
        Ok(Value::Object(map))
    }
}

impl<'a> Decoder for BitPackedDecoder<'a> {
    fn instance(&mut self, type_id: usize) -> Result<Value> {
        let info = *self
            .typeinfos
            .get(type_id)
            .ok_or_else(|| Error::Corrupted(self.buffer.debug_state()))?;

        match info {
            TypeInfo::Int { min, bits } => Ok(int_to_json(self.read_int(min, bits)?)),
            TypeInfo::Bool => Ok(Value::Bool(self.read_int(0, 1)? != 0)),
            TypeInfo::Null => Ok(Value::Null),
            TypeInfo::Fourcc => {
                let bytes = self.buffer.read_unaligned_bytes(4)?;
                Ok(Value::String(String::from_utf8_lossy(&bytes).into_owned()))
            }
            TypeInfo::Real32 => {
                let bytes = self.buffer.read_unaligned_bytes(4)?;
                let val = f32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
                Ok(serde_json::Number::from_f64(val as f64)
                    .map(Value::Number)
                    .unwrap_or(Value::Null))
            }
            TypeInfo::Real64 => {
                let bytes = self.buffer.read_unaligned_bytes(8)?;
                let val = f64::from_be_bytes([
                    bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
                ]);
                Ok(serde_json::Number::from_f64(val)
                    .map(Value::Number)
                    .unwrap_or(Value::Null))
            }
            TypeInfo::Blob { min, bits } => {
                let len = self.read_int(min, bits)? as usize;
                let bytes = self.buffer.read_aligned_bytes(len)?;
                Ok(Value::String(String::from_utf8_lossy(bytes).into_owned()))
            }
            TypeInfo::BitArray { min, bits } => {
                let len = self.read_int(min, bits)?;
                let bits_val = self.buffer.read_bits(len as u8)?;
                Ok(Value::Array(vec![
                    int_to_json(len),
                    Value::from(bits_val),
                ]))
            }
            TypeInfo::Array { min, bits, type_id } => {
                let len = self.read_int(min, bits)? as usize;
                let mut arr = Vec::with_capacity(len);
                for _ in 0..len {
                    arr.push(self.instance(type_id)?);
                }
                Ok(Value::Array(arr))
            }
            TypeInfo::Optional { type_id } => {
                let exists = self.read_int(0, 1)? != 0;
                if exists {
                    self.instance(type_id)
                } else {
                    Ok(Value::Null)
                }
            }
            TypeInfo::Struct { fields } => self.decode_struct(fields),
            TypeInfo::Choice { min, bits, fields } => self.decode_choice(min, bits, fields),
        }
    }

    fn byte_align(&mut self) {
        self.buffer.byte_align();
    }

    fn done(&self) -> bool {
        self.buffer.done()
    }

    fn used_bits(&self) -> usize {
        self.buffer.used_bits()
    }

    fn debug_state(&self) -> String {
        self.buffer.debug_state()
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

    fn expect_skip(&mut self, expected: u8) -> Result<()> {
        let r = self.buffer.read_bits(8)? as u8;
        if r != expected {
            return Err(Error::Corrupted(self.buffer.debug_state()));
        }
        Ok(())
    }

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

    fn decode_struct(&mut self, fields: &[StructField]) -> Result<Value> {
        self.expect_skip(5)?;
        let mut map = Map::new();
        let len = self.vint()? as usize;

        for _ in 0..len {
            let tag = self.vint()? as i64;
            if let Some(field) = fields.iter().find(|f| f.tag == tag) {
                if field.name == "__parent" {
                    let parent = self.instance(field.type_id)?;
                    if let Value::Object(parent_map) = parent {
                        for (k, v) in parent_map {
                            map.insert(k, v);
                        }
                    } else if fields.is_empty() {
                        return Ok(parent);
                    } else {
                        map.insert(field.name.to_string(), parent);
                    }
                } else {
                    let val = self.instance(field.type_id)?;
                    map.insert(field.name.to_string(), val);
                }
            } else {
                self.skip_instance()?;
            }
        }

        Ok(Value::Object(map))
    }

    fn decode_choice(&mut self, fields: &[ChoiceField]) -> Result<Value> {
        self.expect_skip(3)?;
        let tag = self.vint()?;
        if let Some(field) = fields.iter().find(|f| f.tag as i128 == tag) {
            let mut map = Map::new();
            map.insert(field.name.to_string(), self.instance(field.type_id)?);
            Ok(Value::Object(map))
        } else {
            self.skip_instance()?;
            Ok(Value::Object(Map::new()))
        }
    }
}

impl<'a> Decoder for VersionDecoder<'a> {
    fn instance(&mut self, type_id: usize) -> Result<Value> {
        let info = *self
            .typeinfos
            .get(type_id)
            .ok_or_else(|| Error::Corrupted(self.buffer.debug_state()))?;

        match info {
            TypeInfo::Int { .. } => {
                self.expect_skip(9)?;
                Ok(int_to_json(self.vint()?))
            }
            TypeInfo::Bool => {
                self.expect_skip(6)?;
                Ok(Value::Bool(self.buffer.read_bits(8)? != 0))
            }
            TypeInfo::Null => Ok(Value::Null),
            TypeInfo::Fourcc => {
                self.expect_skip(7)?;
                let bytes = self.buffer.read_aligned_bytes(4)?;
                Ok(Value::String(String::from_utf8_lossy(bytes).into_owned()))
            }
            TypeInfo::Real32 => {
                self.expect_skip(7)?;
                let bytes = self.buffer.read_aligned_bytes(4)?;
                let val = f32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
                Ok(serde_json::Number::from_f64(val as f64)
                    .map(Value::Number)
                    .unwrap_or(Value::Null))
            }
            TypeInfo::Real64 => {
                self.expect_skip(8)?;
                let bytes = self.buffer.read_aligned_bytes(8)?;
                let val = f64::from_be_bytes([
                    bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
                ]);
                Ok(serde_json::Number::from_f64(val)
                    .map(Value::Number)
                    .unwrap_or(Value::Null))
            }
            TypeInfo::Blob { .. } => {
                self.expect_skip(2)?;
                let len = self.vint()? as usize;
                let bytes = self.buffer.read_aligned_bytes(len)?;
                Ok(Value::String(String::from_utf8_lossy(bytes).into_owned()))
            }
            TypeInfo::BitArray { .. } => {
                self.expect_skip(1)?;
                let len = self.vint()?;
                let bytes = self.buffer.read_aligned_bytes(((len + 7) / 8) as usize)?;
                Ok(Value::Array(vec![
                    int_to_json(len),
                    Value::String(String::from_utf8_lossy(bytes).into_owned()),
                ]))
            }
            TypeInfo::Array { type_id, .. } => {
                self.expect_skip(0)?;
                let len = self.vint()? as usize;
                let mut arr = Vec::with_capacity(len);
                for _ in 0..len {
                    arr.push(self.instance(type_id)?);
                }
                Ok(Value::Array(arr))
            }
            TypeInfo::Optional { type_id } => {
                self.expect_skip(4)?;
                let exists = self.buffer.read_bits(8)? != 0;
                if exists {
                    self.instance(type_id)
                } else {
                    Ok(Value::Null)
                }
            }
            TypeInfo::Struct { fields } => self.decode_struct(fields),
            TypeInfo::Choice { fields, .. } => self.decode_choice(fields),
        }
    }

    fn byte_align(&mut self) {
        self.buffer.byte_align();
    }

    fn done(&self) -> bool {
        self.buffer.done()
    }

    fn used_bits(&self) -> usize {
        self.buffer.used_bits()
    }

    fn debug_state(&self) -> String {
        self.buffer.debug_state()
    }
}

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
        let val = dec.instance(2).unwrap();
        assert_eq!(val["a"], 42);
        assert_eq!(val["b"], true);
        assert!(dec.done());
    }
}
