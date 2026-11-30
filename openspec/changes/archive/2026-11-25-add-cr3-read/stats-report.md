# Token cost: 2026-11-25-add-cr3-read

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-25-add-cr3-read`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-25T18:55:25+03:00 → 2026-11-25T19:06:01+03:00
- Source: `agent.log`
- Git at start: `b97136b`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 105 405**  
uncached input: 64 741 · cache read: 14 688 768 · cache write: 0 · output: 40 664

- Raw processed tokens (включая cache read): 14 794 173
- Reasoning tokens (входит в output): 0
- API calls: 43
- Cache share of prompt: 99.6%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 14 794 173 raw tokens, 43 calls

## Artifacts

- Tasks: 16 done / 0 open
- Specs: specs/cr3-read/spec.md: 50 строк, 5 требований, 7 сценариев; specs/metadata-read/spec.md: 10 строк, 1 требований, 1 сценариев

## Git

- Range: `b97136b..b97136b`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
