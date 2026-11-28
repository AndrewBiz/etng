# Design

## D1. Tags

MDPM entry `0xb9` — ref (`01 00 00 00` = below); entry `0xba` — rational
`num/den` (`16 dd 03 e8` = 5853/1000 = 5.853). They follow the existing
GPSLatitude/Longitude tags in MDPM.

## D2. Output

`GPSAltitudeRef` is `Value::Int` with print conversion; `GPSAltitude` is
`Value::Float`. The existing `gettags`/CLI rendering uses print conversion for
ref and float display for altitude.

## D3. Limits

The parser still does not expose GPSTimeStamp/GPSDateStamp or altitude for
files where MDPM omits `0xba`.

## Risks

- MDPM `0xb9` may use a non-zero value other than 1 for below sea level; treat
  any non-zero as Below (matches exiftool's byte semantics).
