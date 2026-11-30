# Token cost: 2026-11-27-add-png-date-write

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-27-add-png-date-write`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-27T23:15:37+03:00 → 2026-11-27T23:16:34+03:00
- Source: `agent.log`
- Git at start: `e0a976d`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 10 845**  
uncached input: 7 069 · cache read: 1 350 784 · cache write: 0 · output: 3 776

- Raw processed tokens (включая cache read): 1 361 629
- Reasoning tokens (входит в output): 0
- API calls: 7
- Cache share of prompt: 99.5%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 1 361 629 raw tokens, 7 calls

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
