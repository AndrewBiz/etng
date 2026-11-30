# Token cost: 2026-11-27-add-phtools-ci

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-27-add-phtools-ci`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-27T14:20:47+03:00 → 2026-11-27T14:21:34+03:00
- Source: `agent.log`
- Git at start: `58e9a31`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 9 050**  
uncached input: 6 565 · cache read: 1 116 160 · cache write: 0 · output: 2 485

- Raw processed tokens (включая cache read): 1 125 210
- Reasoning tokens (входит в output): 0
- API calls: 7
- Cache share of prompt: 99.4%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 1 125 210 raw tokens, 7 calls

## Artifacts

- Tasks: 6 done / 0 open
- Specs: specs/phtools-ci/spec.md: 21 строк, 2 требований, 2 сценариев

## Git

- Range: `58e9a31..58e9a31`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
