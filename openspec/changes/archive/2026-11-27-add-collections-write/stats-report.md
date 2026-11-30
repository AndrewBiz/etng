# Token cost: 2026-11-27-add-collections-write

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-27-add-collections-write`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-27T11:42:46+03:00 → 2026-11-27T11:43:17+03:00
- Source: `agent.log`
- Git at start: `2f0c3fe`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 2 397**  
uncached input: 1 899 · cache read: 867 072 · cache write: 0 · output: 498

- Raw processed tokens (включая cache read): 869 469
- Reasoning tokens (входит в output): 0
- API calls: 2
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 869 469 raw tokens, 2 calls

## Artifacts

- Tasks: 6 done / 0 open
- Specs: specs/collections-write/spec.md: 29 строк, 3 требований, 3 сценариев

## Git

- Range: `2f0c3fe..2f0c3fe`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
