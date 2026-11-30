# Token cost: 2026-11-25-add-jpeg-mpf-preview

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-25-add-jpeg-mpf-preview`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-25T23:02:24+03:00 → 2026-11-25T23:04:48+03:00
- Source: `agent.log`
- Git at start: `2c3d22b`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 17 608**  
uncached input: 11 051 · cache read: 4 097 920 · cache write: 0 · output: 6 557

- Raw processed tokens (включая cache read): 4 115 528
- Reasoning tokens (входит в output): 0
- API calls: 9
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 4 115 528 raw tokens, 9 calls

## Artifacts

- Tasks: 6 done / 0 open
- Specs: specs/metadata-read/spec.md: 21 строк, 2 требований, 3 сценариев

## Git

- Range: `2c3d22b..2c3d22b`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
