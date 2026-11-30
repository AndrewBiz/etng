# Token cost: 2026-11-26-add-arw-subifd-preview

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-26-add-arw-subifd-preview`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-26T09:06:44+03:00 → 2026-11-26T09:07:22+03:00
- Source: `agent.log`
- Git at start: `9ef126b`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 3 689**  
uncached input: 2 811 · cache read: 398 720 · cache write: 0 · output: 878

- Raw processed tokens (включая cache read): 402 409
- Reasoning tokens (входит в output): 0
- API calls: 2
- Cache share of prompt: 99.3%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 402 409 raw tokens, 2 calls

## Artifacts

- Tasks: 6 done / 2 open
- Specs: specs/arw-subifd/spec.md: 28 строк, 2 требований, 3 сценариев

## Git

- Range: `9ef126b..9ef126b`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
