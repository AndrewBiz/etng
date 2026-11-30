# Token cost: 2026-11-25-add-read-cli

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-25-add-read-cli`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-25T10:54:26+03:00 → 2026-11-25T13:14:06+03:00
- Source: `agent.log`
- Git at start: `56f430b`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 1 421 972**  
uncached input: 1 143 277 · cache read: 56 445 696 · cache write: 0 · output: 278 695

- Raw processed tokens (включая cache read): 57 867 668
- Reasoning tokens (входит в output): 0
- API calls: 228
- Cache share of prompt: 98.0%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 57 867 668 raw tokens, 228 calls

## Artifacts

- Tasks: 58 done / 0 open
- Specs: specs/cli/spec.md: 91 строк, 8 требований, 15 сценариев; specs/exiftool-fallback/spec.md: 57 строк, 6 требований, 8 сценариев; specs/json-output/spec.md: 86 строк, 9 требований, 13 сценариев; specs/metadata-read/spec.md: 87 строк, 8 требований, 14 сценариев

## Git

- Range: `56f430b..ef88482`
- 27 files changed, 567 insertions(+), 27 deletions(-)
- Files: 27

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
