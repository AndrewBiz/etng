# Token cost: 2026-11-26-add-write-xmp-iptc

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-26-add-write-xmp-iptc`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-26T18:33:36+03:00 → 2026-11-26T18:34:08+03:00
- Source: `agent.log`
- Git at start: `2197aeb`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 2 849**  
uncached input: 2 357 · cache read: 317 312 · cache write: 0 · output: 492

- Raw processed tokens (включая cache read): 320 161
- Reasoning tokens (входит в output): 0
- API calls: 2
- Cache share of prompt: 99.3%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 320 161 raw tokens, 2 calls

## Artifacts

- Tasks: 6 done / 3 open
- Specs: specs/date-sidecars/spec.md: 30 строк, 3 требований, 3 сценариев

## Git

- Range: `2197aeb..2197aeb`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
