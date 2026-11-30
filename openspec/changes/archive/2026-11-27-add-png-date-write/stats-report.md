# Token cost: 2026-11-27-add-png-date-write

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-27-add-png-date-write`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-27T23:15:47+03:00 → 2026-11-27T23:16:34+03:00
- Source: `agent.log`
- Git at start: `e0a976d`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 9 460**  
uncached input: 6 769 · cache read: 1 160 832 · cache write: 0 · output: 2 691

- Raw processed tokens (включая cache read): 1 170 292
- Reasoning tokens (входит в output): 0
- API calls: 6
- Cache share of prompt: 99.4%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 1 170 292 raw tokens, 6 calls

## Artifacts

- Tasks: 7 done / 0 open
- Specs: specs/png-date-write/spec.md: 26 строк, 2 требований, 3 сценариев

## Git

- Range: `e0a976d..e0a976d`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
