# Token cost: 2026-11-26-add-mwg-multivalue

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-26-add-mwg-multivalue`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-26T21:22:40+03:00 → 2026-11-26T21:23:24+03:00
- Source: `agent.log`
- Git at start: `6a5e28b`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 4 071**  
uncached input: 2 621 · cache read: 741 888 · cache write: 0 · output: 1 450

- Raw processed tokens (включая cache read): 745 959
- Reasoning tokens (входит в output): 0
- API calls: 3
- Cache share of prompt: 99.6%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 745 959 raw tokens, 3 calls

## Artifacts

- Tasks: 6 done / 1 open
- Specs: specs/mwg-multivalue/spec.md: 29 строк, 3 требований, 3 сценариев

## Git

- Range: `6a5e28b..6a5e28b`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
