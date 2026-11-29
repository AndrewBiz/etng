# release-ci Delta

## ADDED Requirements

### Requirement: Windows x64 release asset

Пуш тега `v*` SHALL публиковать Windows x64 ZIP вместе с Linux-ассетом.

#### Scenario: Windows asset on release
- **WHEN** тег `v0.34.0` совпадает с `Cargo.toml`
- **THEN** workflow собирает `etng.exe`, упаковывает ZIP с README/LICENSE,
  пишет `.sha256` и прикладывает оба архива к GitHub Release.
