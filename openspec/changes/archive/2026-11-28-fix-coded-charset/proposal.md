# Proposal

## Why

IPTC `CodedCharacterSet` хранится как escape-байты `\x1b%G`; etng печатал
`(Binary data 3 bytes…)`, тогда как exiftool/phtools показывают `UTF8`.
Последнее заметное расхождение аудита корпуса.

## What Changes

- Для `CodedCharacterSet` распознавать `ESC % G` и выдавать `UTF8`.
- Остальные неизвестные значения оставить binary.
- Unit-тест.

## Capabilities

### Modified Capabilities

- `array-values` / IPTC charset rendering.

## Impact

- `crates/etng-core/src/iptc.rs`, CHANGELOG.
