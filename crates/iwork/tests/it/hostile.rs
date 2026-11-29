//! The hostile-input sweep: arbitrary bytes, and damaged documents, never panic.

use craft_iwork::{DataFiles, Limits, Package, Reference};
use proptest::prelude::*;

use crate::build::{Msg, chunks, decoded, record, zip};

/// Open `bytes` and read everything the container gives: every object's fields, the objects its
/// fields refer to, and every data file.
fn read(bytes: &[u8]) {
    let Ok(pkg) = Package::open(bytes) else { return };
    for o in pkg.objects() {
        for field in o.payload.fields() {
            if let Some(id) = o.payload.reference(field.number) {
                let _ = pkg.object(id).map(|t| t.payload.fields().count());
            }
        }
    }
    let mut data = DataFiles::new(&pkg, bytes, &Limits::default());
    for id in 0..16 {
        let _ = data.read(id);
    }
}

/// The decoded records of a small document to damage: references (one to itself), text, floats,
/// packed varints, and the package metadata naming a data file.
fn sample() -> Vec<u8> {
    let run = Msg::new().msg(1, Msg::new().varint(1, 0).reference(2, 200));
    decoded(&[
        record(1, 10000, Msg::new().reference(4, 100).float(30, 595.0).msg(15, Msg::new().text(1, "en_GB"))),
        record(100, 2001, Msg::new().varint(1, 0).text(3, "one\ntwo \u{FFFC}").msg(5, run)),
        record(200, 2022, Msg::new().msg(1, Msg::new().reference(3, 200)).bytes(9, &[1, 0x80, 0x01, 7])),
        record(2, 11006, Msg::new().msg(4, Msg::new().varint(1, 7).text(4, "p-7.png"))),
    ])
}

/// A package whose `Index/Document.iwa` is `stored`, with the data file the sample names.
fn package_of(stored: &[u8]) -> Vec<u8> {
    zip(&[("Index/Document.iwa", stored), ("Data/p-7.png", b"\x89PNG\r\n\x1a\npixels")])
}

proptest! {
    #[test]
    fn arbitrary_bytes_never_panic(bytes in proptest::collection::vec(any::<u8>(), 0..2048)) {
        read(&bytes);
    }

    #[test]
    fn arbitrary_parts_never_panic(part in proptest::collection::vec(any::<u8>(), 0..2048)) {
        read(&zip(&[("Index/Document.iwa", &part)]));
    }

    #[test]
    fn damaged_records_never_panic(at in 0usize..4096, byte in any::<u8>()) {
        let mut data = sample();
        let i = at % data.len();
        data[i] = byte;
        read(&package_of(&chunks(&data, 64)));
    }

    #[test]
    fn damaged_chunks_never_panic(at in 0usize..4096, byte in any::<u8>()) {
        let mut stored = chunks(&sample(), 64);
        let i = at % stored.len();
        stored[i] = byte;
        read(&package_of(&stored));
    }
}
