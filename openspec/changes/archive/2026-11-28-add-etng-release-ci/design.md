# Design

## D1. Trigger

Только `push` тега `v*`; tag guard сравнивает `GITHUB_REF_NAME` с версией из
корневого `Cargo.toml`. Несовпадение — fail до сборки.

## D2. Artifact

Linux x86-64 musl, `strip`, tar.gz с `etng`, README и LICENSE; checksum рядом.
Windows-ассет пока не публикуется.

## D3. Publish

`gh release create` или `gh release upload --clobber`, токен `github.token`.
Повторный пуш/пересоздание тега обновляет ассеты.
