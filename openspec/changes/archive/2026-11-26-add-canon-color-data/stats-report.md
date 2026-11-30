# Token cost: 2026-11-26-add-canon-color-data

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-26-add-canon-color-data`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-26T09:01:00+03:00 → 2026-11-26T09:02:16+03:00
- Source: `agent.log`
- Git at start: `5257339`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 6 913**  
uncached input: 5 010 · cache read: 1 034 624 · cache write: 0 · output: 1 903

- Raw processed tokens (включая cache read): 1 041 537
- Reasoning tokens (входит в output): 0
- API calls: 6
- Cache share of prompt: 99.5%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 1 041 537 raw tokens, 6 calls

## Artifacts

- Tasks: 7 done / 2 open
- Specs: specs/canon-color-data/spec.md: 30 строк, 2 требований, 3 сценариев

## Git

- Range: `5257339..5257339`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
