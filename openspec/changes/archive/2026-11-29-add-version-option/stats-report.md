# Token cost: 2026-11-29-add-version-option

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-29-add-version-option`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-29T21:07:47+03:00 → 2026-11-29T21:10:17+03:00
- Source: `agent.log`
- Git at start: `d56859f`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 10 629**  
uncached input: 6 967 · cache read: 2 514 816 · cache write: 0 · output: 3 662

- Raw processed tokens (включая cache read): 2 525 445
- Reasoning tokens (входит в output): 0
- API calls: 10
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 2 525 445 raw tokens, 10 calls

## Artifacts

- Tasks: 5 done / 0 open
- Specs: specs/cli-version/spec.md: 15 строк, 1 требований, 2 сценариев

## Git

- Range: `d56859f..044ba02`
- 6 files changed, 20 insertions(+), 1 deletion(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
