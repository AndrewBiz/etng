# Proposal

## Why

Релизы etng собираются вручную: бинарник, архив и checksums готовятся локально,
GitHub Release создаётся командой. Это уже приводило к расхождению версии и
ассетов; нужен воспроизводимый tag-driven процесс.

## What Changes

- `.github/workflows/release.yml` по тегу `v*`.
- Проверка совпадения тега и workspace version.
- Сборка musl-бинарника, архива и `.sha256`.
- Публикация GitHub Release.

## Capabilities

### Added Capabilities

- `etng-release-ci`.

## Impact

- `.github/workflows/release.yml`, CHANGELOG, README.
