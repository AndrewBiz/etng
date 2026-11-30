# mov-read Specification

## Purpose

Базовые метаданные QuickTime/MOV для задач переименования по дате.

## Requirements

### Requirement: Movie header
Система SHALL определять MOV по `ftyp` и читать `mvhd` версий 0 и 1, выводя
`QuickTime:CreateDate`, `ModifyDate` и `Duration`.

#### Scenario: MOV с mvhd v0
- **WHEN** MOV содержит `mvhd` с creation time 2017-01-06 02:04:06
- **THEN** `QuickTime:CreateDate` = `2017:01:06 02:04:06`

### Requirement: Media data
Система MUST выводить `MediaDataSize` и `MediaDataOffset` для `mdat`.

#### Scenario: mdat
- **WHEN** MOV содержит `mdat`
- **THEN** `QuickTime:MediaDataSize` равен длине payload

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

### Requirement: User-data GPS

Система SHALL читать GPS из `moov/udta/©xyz`.

#### Scenario: Samsung MP4
- **WHEN** `©xyz` содержит `+12.9408+100.8843/`
- **THEN** есть `GPSLatitude` `12 deg 56' 26.88" N`, `GPSPosition`,
  `UserData:GPSCoordinates`.
