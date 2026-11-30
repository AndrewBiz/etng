# Token cost: 2026-11-26-add-write-modifydate

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-26-add-write-modifydate`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-26T16:51:47+03:00 → 2026-11-26T16:52:32+03:00
- Source: `agent.log`
- Git at start: `fa9f684`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 4 388**  
uncached input: 2 767 · cache read: 353 664 · cache write: 0 · output: 1 621

- Raw processed tokens (включая cache read): 358 052
- Reasoning tokens (входит в output): 0
- API calls: 3
- Cache share of prompt: 99.2%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 358 052 raw tokens, 3 calls

## Artifacts

- Tasks: 6 done / 3 open
- Specs: specs/modifydate-insertion/spec.md: 27 строк, 2 требований, 3 сценариев

## Git

- Range: `fa9f684..fa9f684`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
