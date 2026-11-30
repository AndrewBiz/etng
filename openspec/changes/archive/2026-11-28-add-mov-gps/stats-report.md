# Token cost: 2026-11-28-add-mov-gps

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-28-add-mov-gps`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T22:53:06+03:00 → 2026-11-28T22:55:34+03:00
- Source: `agent.log`
- Git at start: `31e6406`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 9 640**  
uncached input: 7 460 · cache read: 1 506 176 · cache write: 0 · output: 2 180

- Raw processed tokens (включая cache read): 1 515 816
- Reasoning tokens (входит в output): 0
- API calls: 8
- Cache share of prompt: 99.5%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 1 515 816 raw tokens, 8 calls

## Artifacts

- Tasks: 5 done / 0 open
- Specs: specs/mov-read/spec.md: 20 строк, 2 требований, 2 сценариев

## Git

- Range: `31e6406..a9003f0`
- 8 files changed, 27 insertions(+), 6 deletions(-)
- Files: 8

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
