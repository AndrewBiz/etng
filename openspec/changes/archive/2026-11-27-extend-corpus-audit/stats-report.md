# Token cost: 2026-11-27-extend-corpus-audit

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-27-extend-corpus-audit`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-27T22:34:11+03:00 → 2026-11-27T22:34:59+03:00
- Source: `agent.log`
- Git at start: `db4ed52`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 5 150**  
uncached input: 3 241 · cache read: 2 418 816 · cache write: 0 · output: 1 909

- Raw processed tokens (включая cache read): 2 423 966
- Reasoning tokens (входит в output): 0
- API calls: 5
- Cache share of prompt: 99.9%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 2 423 966 raw tokens, 5 calls

## Artifacts

- Tasks: 7 done / 0 open
- Specs: specs/corpus-audit-rename-move/spec.md: 21 строк, 2 требований, 2 сценариев

## Git

- Range: `db4ed52..db4ed52`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
