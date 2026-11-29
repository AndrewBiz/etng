# legacy-containers Specification

## Purpose

TBD - created by archiving change legacy-containers. Update Purpose after archive.

## Requirements

### Requirement: Legacy container detection

Система SHALL определять старые QuickTime, ORF и RIFF-контейнеры по сигнатурам.

#### Scenario: Old QuickTime
- **WHEN** файл начинается с `pnot`, но содержит `moov`/`mdat`
- **THEN** FileType = MOV и читаются `CreateDate`/`ModifyDate`.

#### Scenario: ORF
- **WHEN** файл начинается с `IIRO`
- **THEN** FileType = ORF и читаются EXIF/XMP-теги.

#### Scenario: RIFF
- **WHEN** файл начинается с `RIFF....WAVE` или `RIFF....AVI `
- **THEN** FileType = WAV/AVI и читается `DateTimeOriginal` из INFO/IDIT.

### Requirement: MTS GPS composite

MTS SHALL отдавать `Composite:GPSPosition` и печатную высоту с направлением.

#### Scenario: MTS altitude below sea level
- **WHEN** MDPM содержит GPS-координаты и `GPSAltitudeRef=1`
- **THEN** `GPSAltitude` печатается как `N m Below Sea Level`, `GPSPosition`
  содержит lat/lon с refs.

### Requirement: TIFF embedded XMP and IPTC

TIFF-family files, including ORF, SHALL expose XMP tag 700 and IPTC tag 33723.

#### Scenario: ORF metadata
- **WHEN** ORF содержит TIFF XMP 700 и IPTC 33723
- **THEN** отчёт содержит `Keywords`, `By-line`, `City`, `CodedCharacterSet`.
