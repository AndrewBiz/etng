# Token cost: 2026-11-27-add-gps-write

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-27-add-gps-write`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-27T08:35:09+03:00 → 2026-11-27T08:45:36+03:00
- Source: `agent.log`
- Git at start: `e481a78`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 81 918**  
uncached input: 50 073 · cache read: 19 905 024 · cache write: 0 · output: 31 845

- Raw processed tokens (включая cache read): 19 986 942
- Reasoning tokens (входит в output): 0
- API calls: 53
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 19 986 942 raw tokens, 53 calls

## Artifacts

- Tasks: 6 done / 0 open
- Specs: specs/gps-write/spec.md: 30 строк, 3 требований, 3 сценариев

## Git

- Range: `e481a78..e481a78`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
