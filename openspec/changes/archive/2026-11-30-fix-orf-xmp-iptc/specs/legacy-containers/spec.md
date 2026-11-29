# legacy-containers Delta

## ADDED Requirements

### Requirement: TIFF embedded XMP and IPTC

TIFF-family files, including ORF, SHALL expose XMP tag 700 and IPTC tag 33723.

#### Scenario: ORF metadata
- **WHEN** ORF содержит TIFF XMP 700 и IPTC 33723
- **THEN** отчёт содержит `Keywords`, `By-line`, `City`, `CodedCharacterSet`.
