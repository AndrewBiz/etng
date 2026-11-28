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
