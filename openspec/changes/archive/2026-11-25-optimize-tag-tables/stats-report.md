# Token cost: 2026-11-25-optimize-tag-tables

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-25-optimize-tag-tables`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-25T16:15:07+03:00 → 2026-11-25T16:30:21+03:00
- Source: `agent.log`
- Git at start: `164be85`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 65 985**  
uncached input: 40 237 · cache read: 9 120 512 · cache write: 0 · output: 25 748

- Raw processed tokens (включая cache read): 9 186 497
- Reasoning tokens (входит в output): 0
- API calls: 19
- Cache share of prompt: 99.6%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 9 186 497 raw tokens, 19 calls

## Artifacts

- Tasks: 11 done / 0 open
- Specs: нет delta-спек

## Git

- Range: `164be85..164be85`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
