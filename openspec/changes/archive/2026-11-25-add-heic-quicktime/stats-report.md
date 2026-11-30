# Token cost: 2026-11-25-add-heic-quicktime

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-25-add-heic-quicktime`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-25T23:07:50+03:00 → 2026-11-25T23:09:27+03:00
- Source: `agent.log`
- Git at start: `380cded`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 9 786**  
uncached input: 5 644 · cache read: 2 897 152 · cache write: 0 · output: 4 142

- Raw processed tokens (включая cache read): 2 906 938
- Reasoning tokens (входит в output): 0
- API calls: 6
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 2 906 938 raw tokens, 6 calls

## Artifacts

- Tasks: 8 done / 0 open
- Specs: specs/heic-quicktime/spec.md: 39 строк, 4 требований, 5 сценариев

## Git

- Range: `380cded..380cded`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
