# Proposal

## Why

etng уже собирается под `x86_64-pc-windows-gnu`, но release workflow публикует
только Linux-ассет. Пользователям Windows приходится собирать вручную.

## What Changes

- Release workflow собирает Linux musl и Windows GNU.
- Windows-ассет — ZIP с `etng.exe`, README и LICENSE.
- Оба архива получают `.sha256` и публикуются в GitHub Release.

## Capabilities

### Modified Capabilities

- `release-ci`: Windows x64 asset.

## Impact

- `.github/workflows/release.yml`, README, CHANGELOG.
