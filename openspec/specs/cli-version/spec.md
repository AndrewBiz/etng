# cli-version Specification

## Purpose

TBD - created by archiving change add-version-option. Update Purpose after archive.

## Requirements

### Requirement: Tool version

CLI SHALL печатать версию etng по `-V`/`--version`.

#### Scenario: Short flag
- **WHEN** запущен `etng -V`
- **THEN** stdout содержит `etng <version>`, exit 0.

#### Scenario: ExifTool compatibility unchanged
- **WHEN** запущен `etng -ver`
- **THEN** stdout содержит `13.55`.
