# Token cost: 2026-11-27-add-mov-apple-keys

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-27-add-mov-apple-keys`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-27T17:55:13+03:00 → 2026-11-27T17:55:43+03:00
- Source: `agent.log`
- Git at start: `6c7e77e`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 2 785**  
uncached input: 2 242 · cache read: 586 752 · cache write: 0 · output: 543

- Raw processed tokens (включая cache read): 589 537
- Reasoning tokens (входит в output): 0
- API calls: 2
- Cache share of prompt: 99.6%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 589 537 raw tokens, 2 calls

## Artifacts

- Tasks: 7 done / 0 open
- Specs: specs/mov-apple-keys/spec.md: 31 строк, 3 требований, 3 сценариев

## Git

- Range: `6c7e77e..6c7e77e`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
