# Token cost: 2026-11-30-mp4-udta-gps

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-30-mp4-udta-gps`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-30T09:00:24+03:00 → 2026-11-30T09:02:17+03:00
- Source: `agent.log`
- Git at start: `26afd05`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 6 253**  
uncached input: 4 914 · cache read: 2 752 256 · cache write: 0 · output: 1 339

- Raw processed tokens (включая cache read): 2 758 509
- Reasoning tokens (входит в output): 0
- API calls: 6
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 2 758 509 raw tokens, 6 calls

## Artifacts

- Tasks: 5 done / 0 open
- Specs: specs/mov-read/spec.md: 12 строк, 1 требований, 1 сценариев

## Git

- Range: `26afd05..bc4c858`
- 6 files changed, 10 insertions(+), 1 deletion(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
