# Token cost: 2026-11-26-add-read-parity

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-26-add-read-parity`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-26T10:42:48+03:00 → 2026-11-26T10:43:23+03:00
- Source: `agent.log`
- Git at start: `6a08e1e`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 3 976**  
uncached input: 3 349 · cache read: 777 600 · cache write: 0 · output: 627

- Raw processed tokens (включая cache read): 781 576
- Reasoning tokens (входит в output): 0
- API calls: 2
- Cache share of prompt: 99.6%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 781 576 raw tokens, 2 calls

## Artifacts

- Tasks: 6 done / 2 open
- Specs: specs/metadata-read/spec.md: 24 строк, 2 требований, 3 сценариев; specs/mov-read/spec.md: 22 строк, 2 требований, 2 сценариев; specs/png-read/spec.md: 26 строк, 2 требований, 2 сценариев

## Git

- Range: `6a08e1e..6a08e1e`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
