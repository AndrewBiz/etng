# Token cost: 2026-11-25-add-binary-extraction

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-25-add-binary-extraction`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-25T16:14:25+03:00 → 2026-11-25T17:52:43+03:00
- Source: `agent.log`
- Git at start: `10b9f13`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 1 187 706**  
uncached input: 1 106 827 · cache read: 17 402 624 · cache write: 0 · output: 80 879

- Raw processed tokens (включая cache read): 18 590 330
- Reasoning tokens (входит в output): 0
- API calls: 75
- Cache share of prompt: 94.0%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 18 590 330 raw tokens, 75 calls

## Artifacts

- Tasks: 13 done / 0 open
- Specs: specs/binary-output/spec.md: 70 строк, 5 требований, 12 сценариев; specs/metadata-read/spec.md: 18 строк, 1 требований, 3 сценариев

## Git

- Range: `10b9f13..10b9f13`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
