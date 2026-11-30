# Token cost: 2026-11-27-add-collections-write

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-27-add-collections-write`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-27T08:35:09+03:00 → 2026-11-27T11:43:17+03:00
- Source: `agent.log`
- Git at start: `2f0c3fe`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 1 403 599**  
uncached input: 1 344 572 · cache read: 41 586 688 · cache write: 0 · output: 59 027

- Raw processed tokens (включая cache read): 42 990 287
- Reasoning tokens (входит в output): 0
- API calls: 108
- Cache share of prompt: 96.9%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 42 990 287 raw tokens, 108 calls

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
