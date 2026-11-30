# Token cost: 2026-11-28-add-array-values

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-28-add-array-values`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T22:20:04+03:00 → 2026-11-28T22:27:36+03:00
- Source: `agent.log`
- Git at start: `7f0e0a4`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 88 640**  
uncached input: 65 532 · cache read: 19 468 800 · cache write: 0 · output: 23 108

- Raw processed tokens (включая cache read): 19 557 440
- Reasoning tokens (входит в output): 0
- API calls: 45
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 19 557 440 raw tokens, 45 calls

## Artifacts

- Tasks: 2 done / 5 open
- Specs: specs/array-values/spec.md: 41 строк, 4 требований, 4 сценариев

## Git

- Range: `7f0e0a4..b430bc7`
- 6 files changed, 43 insertions(+), 2 deletions(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
