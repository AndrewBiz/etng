# mov-read Delta

## ADDED Requirements

### Requirement: GPS coordinate components

Для MOV с Apple ISO 6709 система SHALL выдавать отдельные GPS-теги.

#### Scenario: MOV with location
- **WHEN** `com.apple.quicktime.location.ISO6709` = `+55.9657+037.3984+189.216/`
- **THEN** есть `GPSLatitude` `55 deg 57' 53.64" N`, `GPSLongitude`
  `37 deg 23' 54.24" E`, `GPSAltitude` 189.216 m и `GPSPosition`.

### Requirement: Compatible brands array

`QuickTime:CompatibleBrands` SHALL быть массивом при нескольких брендах.

#### Scenario: Multiple brands
- **WHEN** файл содержит бренды `qt` и `mp42`
- **THEN** JSON содержит `"CompatibleBrands": ["qt","mp42"]`
