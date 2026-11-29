# Proposal

## Why

`etng -ver` намеренно повторяет exiftool и печатает `13.55`; собственной
версии у CLI нет. Для диагностики и скриптов нужен отдельный `--version`.

## What Changes

- `-V`/`--version` печатает `etng <workspace version>`.
- `-ver` остаётся совместимым с exiftool (`13.55`).
- Справка и тесты.

## Capabilities

### Added Capabilities

- `cli-version`.

## Impact

- `crates/etng-cli/src/{args,main}.rs`, tests, README, CHANGELOG.
