# Token cost: 2026-11-26-add-icc-profiles

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-26-add-icc-profiles`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-26T09:23:09+03:00 → 2026-11-26T09:23:41+03:00
- Source: `agent.log`
- Git at start: `6ebe372`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 3 025**  
uncached input: 2 546 · cache read: 477 696 · cache write: 0 · output: 479

- Raw processed tokens (включая cache read): 480 721
- Reasoning tokens (входит в output): 0
- API calls: 2
- Cache share of prompt: 99.5%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 480 721 raw tokens, 2 calls

## Artifacts

- Tasks: 8 done / 0 open
- Specs: specs/icc-profiles/spec.md: 40 строк, 3 требований, 5 сценариев

## Git

- Range: `6ebe372..6ebe372`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
