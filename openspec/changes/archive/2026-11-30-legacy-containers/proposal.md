# Proposal

## Why

Расширенный корпус выявил 9 файлов, которые `ftng ls` считает
поддерживаемыми, но `gettags`/`fixdto` отвергают как `Unknown file type`:
старые QuickTime без `ftyp`, MP4 с brand `MSNV`/`avc1`, ORF (`IIRO`),
RIFF/AVI и RIFF/WAV.

## What Changes

- Детект QuickTime по верхнеуровневым `moov`/`mdat`; новые MP4-бренды.
- ORF: разбор EXIF/XMP через TIFF-парсер с заменой заголовка `IIRO`.
- RIFF/AVI и RIFF/WAV: читать `IDIT`, `ICRD`, `TimeCreated`/`etim`.
- MTS: `Composite:GPSPosition` и печатная высота с направлением.
- Повторяемый `CodedCharacterSet` остаётся scalar.

## Capabilities

### Added Capabilities

- `legacy-containers`.

### Modified Capabilities

- `mts-read`, `array-values`.

## Impact

- `sniff.rs`, `read.rs`, `riff.rs`, `mov.rs`, `mts.rs`, `iptc.rs`, README.
