# Token cost: 2026-11-27-add-text-system-tags

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-27-add-text-system-tags`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-27T14:05:05+03:00 → 2026-11-27T14:05:31+03:00
- Source: `agent.log`
- Git at start: `9403261`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 2 874**  
uncached input: 1 681 · cache read: 281 856 · cache write: 0 · output: 1 193

- Raw processed tokens (включая cache read): 284 730
- Reasoning tokens (входит в output): 0
- API calls: 2
- Cache share of prompt: 99.4%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 284 730 raw tokens, 2 calls

## Artifacts

- Tasks: 4 done / 0 open
- Specs: specs/text-system-tags/spec.md: 21 строк, 2 требований, 2 сценариев

## Git

- Range: `9403261..9403261`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
