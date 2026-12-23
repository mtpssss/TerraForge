use std::collections::BTreeMap;
use std::io::Write;
use flate2::write::{GzEncoder, ZlibEncoder};
use flate2::Compression;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum NbtTag {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    ByteArray(Vec<i8>),
    String(String),
    List(u8, Vec<NbtTag>),
    Compound(BTreeMap<String, NbtTag>),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
}

impl NbtTag {
    pub fn tag_id(&self) -> u8 {
        match self {
            NbtTag::Byte(_) => 1,
            NbtTag::Short(_) => 2,
            NbtTag::Int(_) => 3,
            NbtTag::Long(_) => 4,
            NbtTag::Float(_) => 5,
            NbtTag::Double(_) => 6,
            NbtTag::ByteArray(_) => 7,
            NbtTag::String(_) => 8,
            NbtTag::List(_, _) => 9,
            NbtTag::Compound(_) => 10,
            NbtTag::IntArray(_) => 11,
            NbtTag::LongArray(_) => 12,
        }
    }

    pub fn compound() -> BTreeMap<String, NbtTag> {
        BTreeMap::new()
    }

    pub fn write_root(&self, name: &str) -> Vec<u8> {
        let mut buf = Vec::with_capacity(4096);
        buf.push(self.tag_id());
        write_string(&mut buf, name);
        self.write_payload(&mut buf);
        buf
    }

    pub fn write_root_gzip(&self, name: &str) -> std::io::Result<Vec<u8>> {
        let raw = self.write_root(name);
        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
        enc.write_all(&raw)?;
        enc.finish()
    }

    pub fn write_root_zlib(&self, name: &str) -> std::io::Result<Vec<u8>> {
        let raw = self.write_root(name);
        let mut enc = ZlibEncoder::new(Vec::new(), Compression::fast());
        enc.write_all(&raw)?;
        enc.finish()
    }

    fn write_payload(&self, buf: &mut Vec<u8>) {
        match self {
            NbtTag::Byte(v) => buf.push(*v as u8),
            NbtTag::Short(v) => buf.extend_from_slice(&v.to_be_bytes()),
            NbtTag::Int(v) => buf.extend_from_slice(&v.to_be_bytes()),
            NbtTag::Long(v) => buf.extend_from_slice(&v.to_be_bytes()),
            NbtTag::Float(v) => buf.extend_from_slice(&v.to_be_bytes()),
            NbtTag::Double(v) => buf.extend_from_slice(&v.to_be_bytes()),
            NbtTag::ByteArray(arr) => {
                buf.extend_from_slice(&(arr.len() as i32).to_be_bytes());
                for b in arr {
                    buf.push(*b as u8);
                }
            }
            NbtTag::String(s) => write_string(buf, s),
            NbtTag::List(elem_id, items) => {
                buf.push(*elem_id);
                buf.extend_from_slice(&(items.len() as i32).to_be_bytes());
                for item in items {
                    item.write_payload(buf);
                }
            }
            NbtTag::Compound(map) => {
                for (k, v) in map {
                    buf.push(v.tag_id());
                    write_string(buf, k);
                    v.write_payload(buf);
                }
                buf.push(0); // TAG_End
            }
            NbtTag::IntArray(arr) => {
                buf.extend_from_slice(&(arr.len() as i32).to_be_bytes());
                for v in arr {
                    buf.extend_from_slice(&v.to_be_bytes());
                }
            }
            NbtTag::LongArray(arr) => {
                buf.extend_from_slice(&(arr.len() as i32).to_be_bytes());
                for v in arr {
                    buf.extend_from_slice(&v.to_be_bytes());
                }
            }
        }
    }
}

fn write_string(buf: &mut Vec<u8>, s: &str) {
    let bytes = s.as_bytes();
    let len = bytes.len().min(u16::MAX as usize) as u16;
    buf.extend_from_slice(&len.to_be_bytes());
    buf.extend_from_slice(&bytes[..len as usize]);
}
