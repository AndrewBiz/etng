# Token cost: 2026-11-27-write-mov-apple-date

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-27-write-mov-apple-date`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-27T18:50:45+03:00 → 2026-11-27T18:51:33+03:00
- Source: `agent.log`
- Git at start: `ff0c8fc`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 4 968**  
uncached input: 2 930 · cache read: 1 394 944 · cache write: 0 · output: 2 038

- Raw processed tokens (включая cache read): 1 399 912
- Reasoning tokens (входит в output): 0
- API calls: 4
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 1 399 912 raw tokens, 4 calls

## Artifacts

- Tasks: 5 done / 0 open
- Specs: specs/mov-apple-date-write/spec.md: 30 строк, 3 требований, 3 сценариев

## Git

- Range: `ff0c8fc..ff0c8fc`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
