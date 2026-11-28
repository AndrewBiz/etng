# Proposal

## Why

etng отдаёт для MOV только `GPSCoordinates` строкой; потребители (ftng
`gettags`) вынуждены сами разбирать ISO 6709, чтобы получить широту, долготу и
высоту. `CompatibleBrands` также теряет cardinality.

## What Changes

- Разбирать `com.apple.quicktime.location.ISO6709`.
- Выдавать `GPS:GPSLatitude`, `GPSLongitude`, refs, `GPSAltitude`,
  `GPSAltitudeRef` и composite `GPSPosition`.
- `CompatibleBrands` — массив при нескольких брендах, scalar при одном.

## Capabilities

### Modified Capabilities

- `mts-read`/MOV: нативные GPS-теги.
- `array-values`: `CompatibleBrands`.

## Impact

- `crates/etng-core/src/mov.rs`, CHANGELOG, ftng fallback можно упростить.
