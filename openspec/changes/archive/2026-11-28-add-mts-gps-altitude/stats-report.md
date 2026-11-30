# Token cost: 2026-11-28-add-mts-gps-altitude

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-28-add-mts-gps-altitude`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T21:54:56+03:00 → 2026-11-28T21:57:07+03:00
- Source: `agent.log`
- Git at start: `be06af5`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 14 154**  
uncached input: 11 202 · cache read: 4 356 992 · cache write: 0 · output: 2 952

- Raw processed tokens (включая cache read): 4 371 146
- Reasoning tokens (входит в output): 0
- API calls: 12
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 4 371 146 raw tokens, 12 calls

## Artifacts

- Tasks: 5 done / 0 open
- Specs: specs/mts-read/spec.md: 13 строк, 1 требований, 1 сценариев

## Git

- Range: `be06af5..2d88df5`
- 6 files changed, 12 insertions(+), 2 deletions(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
