# iptc-charset Specification

## Purpose

TBD - created by archiving change fix-coded-charset. Update Purpose after archive.

## Requirements

### Requirement: CodedCharacterSet print

Система SHALL печатать `CodedCharacterSet` как `UTF8` для `ESC % G`.

#### Scenario: UTF-8 marker
- **WHEN** IPTC 1:90 содержит `1b 25 47`
- **THEN** значение тега — `UTF8`, не binary
