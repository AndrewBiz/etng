# cli-version Delta

## ADDED Requirements

### Requirement: Tool version

CLI SHALL печатать версию etng по `-V`/`--version`.

#### Scenario: Short flag
- **WHEN** запущен `etng -V`
- **THEN** stdout содержит `etng <version>`, exit 0.

#### Scenario: ExifTool compatibility unchanged
- **WHEN** запущен `etng -ver`
- **THEN** stdout содержит `13.55`.
