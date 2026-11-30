# Token cost: 2026-11-26-add-write-insert

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-26-add-write-insert`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-26T15:29:41+03:00 → 2026-11-26T15:30:33+03:00
- Source: `agent.log`
- Git at start: `8399ded`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 5 251**  
uncached input: 3 171 · cache read: 1 473 536 · cache write: 0 · output: 2 080

- Raw processed tokens (включая cache read): 1 478 787
- Reasoning tokens (входит в output): 0
- API calls: 3
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 1 478 787 raw tokens, 3 calls

## Artifacts

- Tasks: 6 done / 3 open
- Specs: specs/date-insertion/spec.md: 35 строк, 3 требований, 4 сценариев

## Git

- Range: `8399ded..8399ded`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
