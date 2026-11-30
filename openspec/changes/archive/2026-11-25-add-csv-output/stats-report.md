# Token cost: 2026-11-25-add-csv-output

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-25-add-csv-output`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-25T18:05:26+03:00 → 2026-11-25T18:13:48+03:00
- Source: `agent.log`
- Git at start: `ce4132e`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 103 755**  
uncached input: 67 826 · cache read: 7 982 464 · cache write: 0 · output: 35 929

- Raw processed tokens (включая cache read): 8 086 219
- Reasoning tokens (входит в output): 0
- API calls: 35
- Cache share of prompt: 99.2%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 8 086 219 raw tokens, 35 calls

## Artifacts

- Tasks: 13 done / 0 open
- Specs: specs/cli/spec.md: 26 строк, 1 требований, 5 сценариев; specs/tabular-output/spec.md: 66 строк, 5 требований, 11 сценариев

## Git

- Range: `ce4132e..ce4132e`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
