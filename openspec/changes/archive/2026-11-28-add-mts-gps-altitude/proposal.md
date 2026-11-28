# Proposal

## Why

`ftng gettags` и `etng` на MTS не показывали `GPSAltitude`/`GPSAltitudeRef`,
хотя MDPM содержит теги `0xb9`/`0xba`. Это единственный заметный GPS-разрыв
MTS после аудита корпуса.

## What Changes

- MTS MDPM парсер читает `0xb9` (GPSAltitudeRef) и `0xba` (GPSAltitude).
- `GPSAltitudeRef` получает print `Above Sea Level`/`Below Sea Level`.
- `GPSAltitude` выводится как float (например `5.853`).
- Unit-тест на синтетический MDPM.

## Capabilities

### Modified Capabilities

- `mts-read`: MDPM GPS включает высоту.

## Impact

- `crates/etng-core/src/mts.rs`
- CHANGELOG, specs.
