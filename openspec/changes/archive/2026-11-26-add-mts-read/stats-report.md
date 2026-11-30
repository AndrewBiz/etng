# Token cost: 2026-11-26-add-mts-read

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-26-add-mts-read`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-26T10:52:48+03:00 → 2026-11-26T13:00:50+03:00
- Source: `agent.log`
- Git at start: `2f12b82`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 458 805**  
uncached input: 437 759 · cache read: 11 200 768 · cache write: 0 · output: 21 046

- Raw processed tokens (включая cache read): 11 659 573
- Reasoning tokens (входит в output): 0
- API calls: 28
- Cache share of prompt: 96.2%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 11 659 573 raw tokens, 28 calls

## Artifacts

- Tasks: 7 done / 2 open
- Specs: specs/mts-read/spec.md: 32 строк, 3 требований, 3 сценариев

## Git

- Range: `2f12b82..2f12b82`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
