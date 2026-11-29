# craft-iwork

Reads the container that Pages, Keynote and Numbers documents share (`.pages`, `.key`, `.numbers`): the parts every app's reader needs before it can read what the objects mean.

- `Package` opens the ZIP package (or the folder form zipped whole, with its parts in `Index.zip`), decodes every `Index/*.iwa` part from its Snappy-compressed chunks (with `craft-snappy`), splits it into records, and gives each object by its ID, with its type and its payload as a schema-less Protocol Buffers message (`craft-protobuf`, re-exported as `wire`).
- `Reference` reads a reference to another object, an embedded message whose field 1 is its ID.
- `DataFiles` reads the files in a package's `Data/` folder, found by data ID through the package metadata. A stored name with a folder in it is refused.
- Password-protected documents are refused with `Error::PasswordProtected`, which carries the stored hint; they aren't decrypted yet.

What the objects mean, such as a Pages body, Keynote slides or Numbers sheets, is for the readers built on this crate.

## Source

Written from the open iwork-format specification, built from black-box experiments: <https://alehel.github.io/iwork-format/>, source <https://github.com/alehel/iwork-format> at commit `57b31c5` (CC-BY-4.0). The sections implemented are listed in the crate documentation. No other implementation's code or schemas were read.

## Limits

Every file is treated as hostile. `Limits` caps the ZIP entries, the bytes read and decoded (each chunk's declared length is checked before anything is allocated) and the records; nothing panics. A part that is damaged partway keeps the records before the damage, and `Package::damage` lists it. The tests' hostile-input sweep feeds arbitrary bytes, arbitrary parts and damaged records and chunks to the reader, and follows every reference and data file it finds.

## Tests

The tests write their own documents: records with Protocol Buffers headers, cut into chunks of Snappy literal runs and stored in a ZIP archive, as the specification describes. No file saved by the apps is committed.

Pages, Keynote and Numbers are trademarks of Apple Inc. This crate isn't affiliated with or endorsed by Apple.
