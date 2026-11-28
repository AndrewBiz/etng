# mts-read Delta

## ADDED Requirements

### Requirement: MDPM GPS altitude

Система SHALL читать `GPSAltitudeRef` и `GPSAltitude` из MDPM-записей
`0xb9`/`0xba`.

#### Scenario: Высота
- **WHEN** MDPM содержит `b9 01 00 00 00` и `ba 16 dd 03 e8`
- **THEN** `GPS:GPSAltitudeRef` = `Below Sea Level`,
  `GPS:GPSAltitude` = `5.853`
