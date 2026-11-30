# Token cost: 2026-11-26-add-canon-color-data

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-26-add-canon-color-data`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-25T22:57:12+03:00 → 2026-11-26T09:02:16+03:00
- Source: `agent.log`
- Git at start: `5257339`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 574 357**  
uncached input: 477 480 · cache read: 39 666 816 · cache write: 0 · output: 96 877

- Raw processed tokens (включая cache read): 40 241 173
- Reasoning tokens (входит в output): 0
- API calls: 156
- Cache share of prompt: 98.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 40 241 173 raw tokens, 156 calls

## Artifacts

- Tasks: 7 done / 2 open
- Specs: specs/canon-color-data/spec.md: 30 строк, 2 требований, 3 сценариев

## Git

- Range: `5257339..5257339`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
