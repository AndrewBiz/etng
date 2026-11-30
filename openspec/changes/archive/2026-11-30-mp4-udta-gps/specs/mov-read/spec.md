# mov-read Delta

## ADDED Requirements

### Requirement: User-data GPS

Система SHALL читать GPS из `moov/udta/©xyz`.

#### Scenario: Samsung MP4
- **WHEN** `©xyz` содержит `+12.9408+100.8843/`
- **THEN** есть `GPSLatitude` `12 deg 56' 26.88" N`, `GPSPosition`,
  `UserData:GPSCoordinates`.
