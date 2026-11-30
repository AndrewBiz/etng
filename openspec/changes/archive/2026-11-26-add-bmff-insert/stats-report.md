# Token cost: 2026-11-26-add-bmff-insert

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-26-add-bmff-insert`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-26T21:58:10+03:00 → 2026-11-26T22:00:06+03:00
- Source: `agent.log`
- Git at start: `caad19c`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 12 674**  
uncached input: 8 665 · cache read: 3 446 912 · cache write: 0 · output: 4 009

- Raw processed tokens (включая cache read): 3 459 586
- Reasoning tokens (входит в output): 0
- API calls: 10
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 3 459 586 raw tokens, 10 calls

## Artifacts

- Tasks: 6 done / 1 open
- Specs: specs/bmff-date-insert/spec.md: 30 строк, 3 требований, 3 сценариев

## Git

- Range: `caad19c..caad19c`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
