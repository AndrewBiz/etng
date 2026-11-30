# Proposal

## Why

MP4 с Android/Samsung-метаданными хранит GPS в `moov/udta/©xyz`, а не в
`com.apple.quicktime.location.ISO6709`. На корпусе это
`20260215-183629_ANB 20260215_183602.mp4`: phtools/exiftool видят
`12 deg 56' 26.88" N, 100 deg 53' 3.48" E`, ftng — NIL.

## What Changes

- Разбирать `©xyz` в `moov/udta`.
- Выдавать `UserData:GPSCoordinates`, `GPS:GPSLatitude/Longitude`,
  `Composite:GPSPosition`.
- Регрессионный тест.

## Capabilities

### Modified Capabilities

- `mov-read`: user-data GPS.

## Impact

- `crates/etng-core/src/mov.rs`, CHANGELOG, README.
