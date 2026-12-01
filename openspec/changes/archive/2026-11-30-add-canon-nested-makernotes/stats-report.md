# Token cost: 2026-11-30-add-canon-nested-makernotes

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-30-add-canon-nested-makernotes`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-25T21:00:54+03:00 → 2026-11-30T20:28:36+03:00
- Source: `agent.log`
- Git at start: `709af3b`
- Model: `deepseek-v4.1-flash` / `opencode-go`

> ⚠ **Coverage:** usage-calls начинается 2026-11-30T11:26+03:00, позже начала окна change-а; цифра ниже — whole-session `agent.log`, не точная стоимость этого change-а. Полное покрытие плагином недоступно.

## Tokens

**Cost tokens: 17 680 372**  
uncached input: 15 819 593 · cache read: 1 097 947 136 · cache write: 0 · output: 1 860 779

- Raw processed tokens (включая cache read): 1 115 627 508
- API calls: 3 384
- Cache share of prompt: 98.6%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 1 115 627 508 raw tokens, 3 384 calls

## Artifacts

- Tasks: 16 done / 0 open
- Specs: specs/canon-makernotes/spec.md: 36 строк, 3 требований, 5 сценариев; specs/cr3-read/spec.md: 14 строк, 1 требований, 2 сценариев

## Git

- Range: `709af3b..a390275`
- 407 files changed, 19503 insertions(+), 395 deletions(-)
- Files: 407

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included
- usage-calls covers only part of the window; not used

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
