# Token cost: 2026-11-26-add-write-mwg-tags

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-26-add-write-mwg-tags`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-26T19:40:04+03:00 → 2026-11-26T19:40:52+03:00
- Source: `agent.log`
- Git at start: `e03face`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 5 262**  
uncached input: 3 194 · cache read: 696 192 · cache write: 0 · output: 2 068

- Raw processed tokens (включая cache read): 701 454
- Reasoning tokens (входит в output): 0
- API calls: 3
- Cache share of prompt: 99.5%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 701 454 raw tokens, 3 calls

## Artifacts

- Tasks: 6 done / 2 open
- Specs: specs/mwg-text-write/spec.md: 32 строк, 3 требований, 3 сценариев

## Git

- Range: `e03face..e03face`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
