# Design

## D1. QuickTime

`looks_like_quicktime` walks top-level boxes up to 64 and accepts
`moov`/`mdat`/`wide`. This catches old `pnot`-first files without accepting
arbitrary binaries.

## D2. ORF

ORF starts with `IIRO`/`MMOR`; the first IFD offset is at byte 4, same as TIFF.
For EXIF parsing the first four bytes are replaced with `II*\0` on an owned
copy; offsets stay unchanged. MakerNotes may warn (Olympus not implemented).

## D3. RIFF

WAV `LIST/INFO/ICRD` + `LIST/exif/etim`; AVI `LIST/hdrl/IDIT`. Dates are
normalized to ExifTool-style `YYYY:MM:DD HH:MM:SS`.

## D4. MTS/IPTC

MTS compounds GPSPosition from DMS and refs, and prints altitude with
Above/Below Sea Level. IPTC duplicate handling only arrays `Keywords` and
`By-line`; `CodedCharacterSet` keeps the first scalar.

## Risks

- ORF/AVI/WAV are read-only; writing dates for these formats remains
  unsupported and is reported as such.
