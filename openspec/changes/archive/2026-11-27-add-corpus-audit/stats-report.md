# Token cost: 2026-11-27-add-corpus-audit

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-27-add-corpus-audit`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-27T21:44:22+03:00 → 2026-11-27T21:45:10+03:00
- Source: `agent.log`
- Git at start: `d0bc64c`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 4 877**  
uncached input: 2 906 · cache read: 1 541 120 · cache write: 0 · output: 1 971

- Raw processed tokens (включая cache read): 1 545 997
- Reasoning tokens (входит в output): 0
- API calls: 4
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 1 545 997 raw tokens, 4 calls

## Artifacts

- Tasks: 6 done / 0 open
- Specs: specs/corpus-audit/spec.md: 29 строк, 3 требований, 3 сценариев

## Git

- Range: `d0bc64c..d0bc64c`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
