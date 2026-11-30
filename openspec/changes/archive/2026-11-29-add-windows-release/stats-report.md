# Token cost: 2026-11-29-add-windows-release

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-29-add-windows-release`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-29T21:50:49+03:00 → 2026-11-29T21:52:44+03:00
- Source: `agent.log`
- Git at start: `4cedced`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 7 568**  
uncached input: 5 696 · cache read: 1 851 008 · cache write: 0 · output: 1 872

- Raw processed tokens (включая cache read): 1 858 576
- Reasoning tokens (входит в output): 0
- API calls: 7
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 1 858 576 raw tokens, 7 calls

## Artifacts

- Tasks: 5 done / 0 open
- Specs: specs/release-ci/spec.md: 12 строк, 1 требований, 1 сценариев

## Git

- Range: `4cedced..5e47fc4`
- 6 files changed, 10 insertions(+), 1 deletion(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
