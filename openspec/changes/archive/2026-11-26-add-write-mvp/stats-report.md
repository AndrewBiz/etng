# Token cost: 2026-11-26-add-write-mvp

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-26-add-write-mvp`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-26T13:55:20+03:00 → 2026-11-26T13:56:46+03:00
- Source: `agent.log`
- Git at start: `6fd10d4`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 12 560**  
uncached input: 9 697 · cache read: 4 843 520 · cache write: 0 · output: 2 863

- Raw processed tokens (включая cache read): 4 856 080
- Reasoning tokens (входит в output): 0
- API calls: 11
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 4 856 080 raw tokens, 11 calls

## Artifacts

- Tasks: 6 done / 3 open
- Specs: specs/date-writing/spec.md: 42 строк, 4 требований, 5 сценариев

## Git

- Range: `6fd10d4..6fd10d4`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
