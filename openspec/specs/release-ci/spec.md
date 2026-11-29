# release-ci Specification

## Purpose

TBD - created by archiving change add-etng-release-ci. Update Purpose after archive.

## Requirements

### Requirement: Tag-driven release

Пуш тега `v*` SHALL собирать и публиковать Linux-ассет etng.

#### Scenario: Matching tag
- **WHEN** тег `v0.32.0` совпадает с `Cargo.toml`
- **THEN** workflow собирает musl-бинарник, tar.gz и checksum и создаёт
  GitHub Release.

#### Scenario: Version mismatch
- **WHEN** тег не совпадает с версией workspace
- **THEN** workflow завершается ошибкой до сборки.

### Requirement: Windows x64 release asset

Пуш тега `v*` SHALL публиковать Windows x64 ZIP вместе с Linux-ассетом.

#### Scenario: Windows asset on release
- **WHEN** тег `v0.34.0` совпадает с `Cargo.toml`
- **THEN** workflow собирает `etng.exe`, упаковывает ZIP с README/LICENSE,
  пишет `.sha256` и прикладывает оба архива к GitHub Release.
