//! Documents written by the tests from their own inputs, laid out as container.md describes:
//! records with Protocol Buffers headers, joined, cut into chunks of raw Snappy blocks made only
//! of literal runs (which the format allows and Pages accepts, container.md "Chunks"), stored in
//! a ZIP archive under `Index/`.

use craft_zip::{Compression, Writer};

/// A Protocol Buffers message, built field by field.
#[derive(Clone, Debug, Default)]
pub struct Msg(pub Vec<u8>);

fn put_varint(out: &mut Vec<u8>, mut v: u64) {
    loop {
        let b = (v & 0x7F) as u8;
        v >>= 7;
        if v == 0 {
            out.push(b);
            return;
        }
        out.push(b | 0x80);
    }
}

impl Msg {
    pub fn new() -> Self {
        Msg::default()
    }

    fn tag(&mut self, field: u32, wire: u8) {
        put_varint(&mut self.0, u64::from(field) << 3 | u64::from(wire));
    }

    pub fn varint(mut self, field: u32, v: u64) -> Self {
        self.tag(field, 0);
        put_varint(&mut self.0, v);
        self
    }

    pub fn float(mut self, field: u32, v: f32) -> Self {
        self.tag(field, 5);
        self.0.extend_from_slice(&v.to_le_bytes());
        self
    }

    pub fn bytes(mut self, field: u32, b: &[u8]) -> Self {
        self.tag(field, 2);
        put_varint(&mut self.0, b.len() as u64);
        self.0.extend_from_slice(b);
        self
    }

    pub fn text(self, field: u32, s: &str) -> Self {
        self.bytes(field, s.as_bytes())
    }

    pub fn msg(self, field: u32, m: Msg) -> Self {
        self.bytes(field, &m.0)
    }

    /// A reference: a message whose field 1 is the object's ID.
    pub fn reference(self, field: u32, id: u64) -> Self {
        self.msg(field, Msg::new().varint(1, id))
    }
}

/// One record: an object ID, its type and its payload.
pub struct Record {
    pub id: u64,
    pub kind: u32,
    pub payload: Msg,
}

pub fn record(id: u64, kind: u32, payload: Msg) -> Record {
    Record { id, kind, payload }
}

/// The records of a part, joined as they are once decoded.
pub fn decoded(records: &[Record]) -> Vec<u8> {
    let mut out = Vec::new();
    for r in records {
        let info = Msg::new().varint(1, u64::from(r.kind)).bytes(2, &[1, 0, 5]).varint(3, r.payload.0.len() as u64);
        let header = Msg::new().varint(1, r.id).msg(2, info);
        put_varint(&mut out, header.0.len() as u64);
        out.extend_from_slice(&header.0);
        out.extend_from_slice(&r.payload.0);
    }
    out
}

/// A raw Snappy block holding `data` as literal runs.
pub fn snappy_literals(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    put_varint(&mut out, data.len() as u64);
    for piece in data.chunks(65_536) {
        // Tag 61: the length minus one follows in two bytes.
        out.push(61 << 2);
        out.extend_from_slice(&((piece.len() - 1) as u16).to_le_bytes());
        out.extend_from_slice(piece);
    }
    out
}

/// A part's stored bytes: `data` cut into chunks of at most `chunk` decoded bytes.
pub fn chunks(data: &[u8], chunk: usize) -> Vec<u8> {
    let mut out = Vec::new();
    for piece in data.chunks(chunk) {
        let block = snappy_literals(piece);
        out.push(0);
        out.extend_from_slice(&(block.len() as u32).to_le_bytes()[..3]);
        out.extend_from_slice(&block);
    }
    out
}

/// A ZIP archive of `(name, bytes)` entries, stored.
pub fn zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut w = Writer::new();
    for (name, bytes) in entries {
        w.add(name, bytes, Compression::Stored).unwrap();
    }
    w.finish().unwrap()
}

/// A package with one part, `Index/Document.iwa`, holding `records`.
pub fn package(records: &[Record]) -> Vec<u8> {
    zip(&[("Index/Document.iwa", &chunks(&decoded(records), 65_536))])
}
