# Token cost: 2026-11-26-improve-cr3-track4

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-26-improve-cr3-track4`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-26T09:40:52+03:00 → 2026-11-26T09:41:27+03:00
- Source: `agent.log`
- Git at start: `2c3a884`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 4 092**  
uncached input: 3 214 · cache read: 588 416 · cache write: 0 · output: 878

- Raw processed tokens (включая cache read): 592 508
- Reasoning tokens (входит в output): 0
- API calls: 2
- Cache share of prompt: 99.5%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 592 508 raw tokens, 2 calls

## Artifacts

- Tasks: 9 done / 3 open
- Specs: specs/cr3-track4-metadata/spec.md: 39 строк, 3 требований, 4 сценариев

## Git

- Range: `2c3a884..2c3a884`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
