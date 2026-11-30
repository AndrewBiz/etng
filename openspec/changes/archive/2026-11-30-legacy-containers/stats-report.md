# Token cost: 2026-11-30-legacy-containers

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-30-legacy-containers`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-30T00:45:13+03:00 → 2026-11-30T01:06:31+03:00
- Source: `agent.log`
- Git at start: `ac22eda`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 40 882**  
uncached input: 28 888 · cache read: 9 942 528 · cache write: 0 · output: 11 994

- Raw processed tokens (включая cache read): 9 983 410
- Reasoning tokens (входит в output): 0
- API calls: 27
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 9 983 410 raw tokens, 27 calls

## Artifacts

- Tasks: 8 done / 0 open
- Specs: specs/legacy-containers/spec.md: 28 строк, 2 требований, 4 сценариев

## Git

- Range: `ac22eda..a0c1b65`
- 6 files changed, 33 insertions(+), 1 deletion(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
