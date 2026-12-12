use std::fs;
use std::io::Read;
use std::path::Path;

use bzip2::read::BzDecoder;
use flate2::read::ZlibDecoder;

use crate::error::{Error, Result};

const MPQ_FILE_COMPRESS: u32 = 0x0000_0200;
const MPQ_FILE_ENCRYPTED: u32 = 0x0001_0000;
const MPQ_FILE_SINGLE_UNIT: u32 = 0x0100_0000;
const MPQ_FILE_SECTOR_CRC: u32 = 0x0400_0000;
const MPQ_FILE_EXISTS: u32 = 0x8000_0000;

#[derive(Debug, Clone, Copy)]
enum HashType {
    HashA = 1,
    HashB = 2,
    Table = 3,
}

#[derive(Debug, Clone)]
pub struct MpqUserDataHeader {
    pub magic: [u8; 4],
    pub user_data_size: u32,
    pub mpq_header_offset: u32,
    pub user_data_header_size: u32,
    pub content: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct MpqFileHeader {
    pub magic: [u8; 4],
    pub header_size: u32,
    pub archive_size: u32,
    pub format_version: u16,
    pub sector_size_shift: u16,
    pub hash_table_offset: u32,
    pub block_table_offset: u32,
    pub hash_table_entries: u32,
    pub block_table_entries: u32,
    pub offset: u32,
    pub user_data_header: Option<MpqUserDataHeader>,
}

#[derive(Debug, Clone, Copy)]
pub struct MpqHashTableEntry {
    pub hash_a: u32,
    pub hash_b: u32,
    pub locale: u16,
    pub platform: u16,
    pub block_table_index: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct MpqBlockTableEntry {
    pub offset: u32,
    pub archived_size: u32,
    pub size: u32,
    pub flags: u32,
}

/// Reader for MPQ (MoPaQ) archives used by `.StormReplay` files.
pub struct MpqArchive {
    data: Vec<u8>,
    pub header: MpqFileHeader,
    pub hash_table: Vec<MpqHashTableEntry>,
    pub block_table: Vec<MpqBlockTableEntry>,
    pub files: Option<Vec<String>>,
    encryption_table: [u32; 0x500],
}

impl MpqArchive {
    /// Open an MPQ archive from a file path, reading `(listfile)` by default.
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        let data = fs::read(path)?;
        Self::from_bytes(data, true)
    }

    /// Parse an MPQ archive from an in-memory byte buffer.
    pub fn from_bytes(data: Vec<u8>, read_listfile: bool) -> Result<Self> {
        let encryption_table = build_encryption_table();
        let header = read_header(&data)?;

        let hash_key = hash_string("(hash table)", HashType::Table, &encryption_table);
        let hash_raw = slice_checked(
            &data,
            header.hash_table_offset as usize + header.offset as usize,
            header.hash_table_entries as usize * 16,
        )?;
        let hash_words = decrypt_u32_words(hash_raw, hash_key, &encryption_table);
        let hash_table = hash_words
            .as_chunks::<4>()
            .0
            .iter()
            .map(|w| MpqHashTableEntry {
                hash_a: w[0],
                hash_b: w[1],
                locale: (w[2] & 0xFFFF) as u16,
                platform: (w[2] >> 16) as u16,
                block_table_index: w[3],
            })
            .collect();

        let block_key = hash_string("(block table)", HashType::Table, &encryption_table);
        let block_raw = slice_checked(
            &data,
            header.block_table_offset as usize + header.offset as usize,
            header.block_table_entries as usize * 16,
        )?;
        let block_words = decrypt_u32_words(block_raw, block_key, &encryption_table);
        let block_table = block_words
            .as_chunks::<4>()
            .0
            .iter()
            .map(|w| MpqBlockTableEntry {
                offset: w[0],
                archived_size: w[1],
                size: w[2],
                flags: w[3],
            })
            .collect();

        let mut archive = Self {
            data,
            header,
            hash_table,
            block_table,
            files: None,
            encryption_table,
        };

        if read_listfile
            && let Ok(listfile_bytes) = archive.read_file("(listfile)")
        {
            let text = String::from_utf8_lossy(&listfile_bytes);
            let files = text
                .trim()
                .split("\r\n")
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .collect();
            archive.files = Some(files);
        }

        Ok(archive)
    }

    /// Return the raw user data header content (used to decode the replay header).
    pub fn user_data_content(&self) -> Option<&[u8]> {
        self.header
            .user_data_header
            .as_ref()
            .map(|u| u.content.as_slice())
    }

    /// Read and decompress a file from the MPQ archive by name.
    pub fn read_file(&self, filename: &str) -> Result<Vec<u8>> {
        self.read_file_with_options(filename, false)
    }

    /// Read a file from the MPQ archive, optionally forcing decompression.
    pub fn read_file_with_options(&self, filename: &str, force_decompress: bool) -> Result<Vec<u8>> {
        let hash_a = hash_string(filename, HashType::HashA, &self.encryption_table);
        let hash_b = hash_string(filename, HashType::HashB, &self.encryption_table);

        let hash_entry = self
            .hash_table
            .iter()
            .find(|e| e.hash_a == hash_a && e.hash_b == hash_b)
            .ok_or_else(|| Error::FileNotFound(filename.to_string()))?;

        let block_entry = self
            .block_table
            .get(hash_entry.block_table_index as usize)
            .ok_or_else(|| Error::FileNotFound(filename.to_string()))?;

        if (block_entry.flags & MPQ_FILE_EXISTS) == 0 {
            return Err(Error::FileNotFound(filename.to_string()));
        }
        if block_entry.archived_size == 0 {
            return Ok(Vec::new());
        }
        if (block_entry.flags & MPQ_FILE_ENCRYPTED) != 0 {
            return Err(Error::EncryptedFile);
        }

        let offset = block_entry.offset as usize + self.header.offset as usize;
        let file_data = slice_checked(&self.data, offset, block_entry.archived_size as usize)?;

        if (block_entry.flags & MPQ_FILE_SINGLE_UNIT) == 0 {
            let sector_size = 512usize << self.header.sector_size_shift;
            let mut sectors = (block_entry.size as usize / sector_size) + 1;
            let has_crc = (block_entry.flags & MPQ_FILE_SECTOR_CRC) != 0;
            if has_crc {
                sectors += 1;
            }

            let mut positions = Vec::with_capacity(sectors + 1);
            for i in 0..=sectors {
                positions.push(read_u32_le(file_data, i * 4)? as usize);
            }

            let sector_count = positions.len() - if has_crc { 2 } else { 1 };
            let mut result = Vec::with_capacity(block_entry.size as usize);
            let mut sector_bytes_left = block_entry.size as usize;

            for i in 0..sector_count {
                let start = positions[i];
                let end = positions[i + 1];
                if end < start || end > file_data.len() {
                    return Err(Error::Corrupted(format!(
                        "invalid sector bounds [{start}..{end}] in {filename}"
                    )));
                }
                let sector = &file_data[start..end];
                if (block_entry.flags & MPQ_FILE_COMPRESS) != 0
                    && (force_decompress || sector_bytes_left > sector.len())
                {
                    let decompressed = decompress_sector(sector)?;
                    sector_bytes_left = sector_bytes_left.saturating_sub(decompressed.len());
                    result.extend_from_slice(&decompressed);
                } else {
                    sector_bytes_left = sector_bytes_left.saturating_sub(sector.len());
                    result.extend_from_slice(sector);
                }
            }

            Ok(result)
        } else if (block_entry.flags & MPQ_FILE_COMPRESS) != 0
            && (force_decompress || block_entry.size > block_entry.archived_size)
        {
            decompress_sector(file_data)
        } else {
            Ok(file_data.to_vec())
        }
    }
}

fn decompress_sector(data: &[u8]) -> Result<Vec<u8>> {
    if data.is_empty() {
        return Ok(Vec::new());
    }
    match data[0] {
        0 => Ok(data.to_vec()),
        2 => {
            let mut decoder = ZlibDecoder::new(&data[1..]);
            let mut out = Vec::new();
            decoder
                .read_to_end(&mut out)
                .map_err(|e| Error::Decompression(e.to_string()))?;
            Ok(out)
        }
        16 => {
            let mut decoder = BzDecoder::new(&data[1..]);
            let mut out = Vec::new();
            decoder
                .read_to_end(&mut out)
                .map_err(|e| Error::Decompression(e.to_string()))?;
            Ok(out)
        }
        other => Err(Error::UnsupportedCompression(other)),
    }
}

fn read_header(data: &[u8]) -> Result<MpqFileHeader> {
    if data.len() < 4 {
        return Err(Error::InvalidMpqHeader("file too short".to_string()));
    }
    match &data[0..4] {
        b"MPQ\x1a" => read_mpq_header(data, 0, None),
        b"MPQ\x1b" => {
            let user_data = read_user_data_header(data)?;
            let offset = user_data.mpq_header_offset;
            read_mpq_header(data, offset, Some(user_data))
        }
        other => Err(Error::InvalidMpqHeader(format!("unexpected magic: {other:?}"))),
    }
}

fn read_user_data_header(data: &[u8]) -> Result<MpqUserDataHeader> {
    let hdr = slice_checked(data, 0, 16)?;
    let user_data_size = read_u32_le(hdr, 4)?;
    let mpq_header_offset = read_u32_le(hdr, 8)?;
    let user_data_header_size = read_u32_le(hdr, 12)?;
    let content = slice_checked(data, 16, user_data_header_size as usize)?.to_vec();

    Ok(MpqUserDataHeader {
        magic: [hdr[0], hdr[1], hdr[2], hdr[3]],
        user_data_size,
        mpq_header_offset,
        user_data_header_size,
        content,
    })
}

fn read_mpq_header(
    data: &[u8],
    offset: u32,
    user_data_header: Option<MpqUserDataHeader>,
) -> Result<MpqFileHeader> {
    let hdr = slice_checked(data, offset as usize, 32)?;
    Ok(MpqFileHeader {
        magic: [hdr[0], hdr[1], hdr[2], hdr[3]],
        header_size: read_u32_le(hdr, 4)?,
        archive_size: read_u32_le(hdr, 8)?,
        format_version: read_u16_le(hdr, 12)?,
        sector_size_shift: read_u16_le(hdr, 14)?,
        hash_table_offset: read_u32_le(hdr, 16)?,
        block_table_offset: read_u32_le(hdr, 20)?,
        hash_table_entries: read_u32_le(hdr, 24)?,
        block_table_entries: read_u32_le(hdr, 28)?,
        offset,
        user_data_header,
    })
}

fn build_encryption_table() -> [u32; 0x500] {
    let mut table = [0u32; 0x500];
    let mut seed: u32 = 0x0010_0001;
    for i in 0..256 {
        let mut index = i;
        for _ in 0..5 {
            seed = (seed * 125 + 3) % 0x2AAAAB;
            let t1 = (seed & 0xFFFF) << 0x10;
            seed = (seed * 125 + 3) % 0x2AAAAB;
            let t2 = seed & 0xFFFF;
            table[index] = t1 | t2;
            index += 0x100;
        }
    }
    table
}

fn hash_string(s: &str, hash_type: HashType, table: &[u32; 0x500]) -> u32 {
    let mut seed1: u32 = 0x7FED_7FED;
    let mut seed2: u32 = 0xEEEE_EEEE;
    let table_offset = (hash_type as usize) << 8;

    for &b in s.as_bytes() {
        let ch = b.to_ascii_uppercase() as u32;
        let value = table[table_offset + ch as usize];
        seed1 = value ^ seed1.wrapping_add(seed2);
        seed2 = seed1
            .wrapping_add(seed2)
            .wrapping_add(ch)
            .wrapping_add(seed2 << 5)
            .wrapping_add(3);
    }

    seed1
}

fn decrypt_u32_words(data: &[u8], key: u32, table: &[u32; 0x500]) -> Vec<u32> {
    let mut seed1 = key;
    let mut seed2: u32 = 0xEEEE_EEEE;
    let count = data.len() / 4;
    let mut out = Vec::with_capacity(count);

    for i in 0..count {
        seed2 = seed2.wrapping_add(table[0x400 + (seed1 & 0xFF) as usize]);
        let raw = u32::from_le_bytes([
            data[i * 4],
            data[i * 4 + 1],
            data[i * 4 + 2],
            data[i * 4 + 3],
        ]);
        let value = raw ^ seed1.wrapping_add(seed2);

        seed1 = ((!seed1) << 0x15).wrapping_add(0x1111_1111) | (seed1 >> 0x0B);
        seed2 = value
            .wrapping_add(seed2)
            .wrapping_add(seed2 << 5)
            .wrapping_add(3);
        out.push(value);
    }

    out
}

fn slice_checked(data: &[u8], start: usize, len: usize) -> Result<&[u8]> {
    let end = start
        .checked_add(len)
        .ok_or_else(|| Error::Truncated("integer overflow in slice bounds".to_string()))?;
    if end > data.len() {
        return Err(Error::Truncated(format!(
            "requested [{start}..{end}] from buffer of length {}",
            data.len()
        )));
    }
    Ok(&data[start..end])
}

fn read_u32_le(data: &[u8], offset: usize) -> Result<u32> {
    let bytes = slice_checked(data, offset, 4)?;
    Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn read_u16_le(data: &[u8], offset: usize) -> Result<u16> {
    let bytes = slice_checked(data, offset, 2)?;
    Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
}
