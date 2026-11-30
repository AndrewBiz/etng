# Token cost: 2026-11-26-add-mts-read

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-26-add-mts-read`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-26T13:00:11+03:00 → 2026-11-26T13:00:50+03:00
- Source: `agent.log`
- Git at start: `2f12b82`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 3 660**  
uncached input: 2 849 · cache read: 822 016 · cache write: 0 · output: 811

- Raw processed tokens (включая cache read): 825 676
- Reasoning tokens (входит в output): 0
- API calls: 2
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 825 676 raw tokens, 2 calls

## Artifacts

- Tasks: 7 done / 2 open
- Specs: specs/mts-read/spec.md: 32 строк, 3 требований, 3 сценариев

## Git

- Range: `2f12b82..2f12b82`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
