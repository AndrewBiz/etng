# Token cost: 2026-11-28-add-etng-release-ci

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-28-add-etng-release-ci`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T23:01:02+03:00 → 2026-11-28T23:02:34+03:00
- Source: `agent.log`
- Git at start: `5ad0e15`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 8 080**  
uncached input: 4 902 · cache read: 1 495 296 · cache write: 0 · output: 3 178

- Raw processed tokens (включая cache read): 1 503 376
- Reasoning tokens (входит в output): 0
- API calls: 7
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 1 503 376 raw tokens, 7 calls

## Artifacts

- Tasks: 5 done / 0 open
- Specs: specs/release-ci/spec.md: 16 строк, 1 требований, 2 сценариев

## Git

- Range: `5ad0e15..96e123e`
- 6 files changed, 21 insertions(+), 1 deletion(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
