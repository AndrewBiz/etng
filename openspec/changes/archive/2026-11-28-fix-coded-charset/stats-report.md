# Token cost: 2026-11-28-fix-coded-charset

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-28-fix-coded-charset`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T22:47:14+03:00 → 2026-11-28T22:49:18+03:00
- Source: `agent.log`
- Git at start: `d2d5cf0`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 12 411**  
uncached input: 9 244 · cache read: 4 338 432 · cache write: 0 · output: 3 167

- Raw processed tokens (включая cache read): 4 350 843
- Reasoning tokens (входит в output): 0
- API calls: 9
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 4 350 843 raw tokens, 9 calls

## Artifacts

- Tasks: 4 done / 0 open
- Specs: specs/iptc-charset/spec.md: 11 строк, 1 требований, 1 сценариев

## Git

- Range: `d2d5cf0..62114ef`
- 6 files changed, 16 insertions(+), 1 deletion(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
