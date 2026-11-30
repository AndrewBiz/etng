# Token cost: 2026-11-30-fix-windows-system-fields

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-30-fix-windows-system-fields`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T13:03:12+03:00 → 2026-11-28T13:03:29+03:00
- Source: `agent.log`
- Git at start: `5268a62`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 4 103**  
uncached input: 2 420 · cache read: 693 504 · cache write: 0 · output: 1 683

- Raw processed tokens (включая cache read): 697 607
- API calls: 3
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 697 607 raw tokens, 3 calls

## Artifacts

- Tasks: 6 done / 0 open
- Specs: specs/windows-system-fields/spec.md: 33 строк, 3 требований, 3 сценариев

## Git

- Range: `5268a62..5268a62`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
