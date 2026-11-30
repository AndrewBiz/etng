# Token cost: 2026-11-27-add-phtools-shim

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-27-add-phtools-shim`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-27T12:49:15+03:00 → 2026-11-27T12:49:58+03:00
- Source: `agent.log`
- Git at start: `d8f14c7`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 4 412**  
uncached input: 2 637 · cache read: 1 373 824 · cache write: 0 · output: 1 775

- Raw processed tokens (включая cache read): 1 378 236
- Reasoning tokens (входит в output): 0
- API calls: 3
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 1 378 236 raw tokens, 3 calls

## Artifacts

- Tasks: 6 done / 0 open
- Specs: specs/phtools-integration/spec.md: 29 строк, 3 требований, 3 сценариев

## Git

- Range: `d8f14c7..d8f14c7`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
