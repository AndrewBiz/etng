# Design

## D1. Artifact layout

- `etng-<version>-x86_64-unknown-linux-musl.tar.gz` — как раньше.
- `etng-<version>-x86_64-pc-windows-gnu.zip` — папка с `etng.exe`,
  `README.md`, `LICENSE`.

## D2. Toolchain

Ubuntu runner: `mingw-w64` + `zip`; rust target `x86_64-pc-windows-gnu`.
Windows binary strip через `x86_64-w64-mingw32-strip`.

## Risks

- Windows-сборка может отставать от Linux по системным полям; CI уже проверяет
  target-check, релиз дополнительно проверяется через Wine.
