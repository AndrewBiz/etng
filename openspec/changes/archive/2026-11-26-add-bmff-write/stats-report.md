# Token cost: 2026-11-26-add-bmff-write

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-26-add-bmff-write`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-26T21:47:25+03:00 → 2026-11-26T21:48:11+03:00
- Source: `agent.log`
- Git at start: `8fda500`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 4 584**  
uncached input: 2 903 · cache read: 931 712 · cache write: 0 · output: 1 681

- Raw processed tokens (включая cache read): 936 296
- Reasoning tokens (входит в output): 0
- API calls: 3
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 936 296 raw tokens, 3 calls

## Artifacts

- Tasks: 6 done / 2 open
- Specs: specs/bmff-date-write/spec.md: 28 строк, 3 требований, 3 сценариев

## Git

- Range: `8fda500..8fda500`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
