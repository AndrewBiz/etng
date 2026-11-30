# Token cost: 2026-11-28-add-composite-optics

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-28-add-composite-optics`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T00:22:11+03:00 → 2026-11-28T00:22:48+03:00
- Source: `agent.log`
- Git at start: `c8331f4`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 6 305**  
uncached input: 4 720 · cache read: 1 219 712 · cache write: 0 · output: 1 585

- Raw processed tokens (включая cache read): 1 226 017
- Reasoning tokens (входит в output): 0
- API calls: 5
- Cache share of prompt: 99.6%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 1 226 017 raw tokens, 5 calls

## Artifacts

- Tasks: 7 done / 0 open
- Specs: specs/composite-optics/spec.md: 29 строк, 3 требований, 3 сценариев

## Git

- Range: `c8331f4..c8331f4`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
