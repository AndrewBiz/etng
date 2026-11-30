# Token cost: 2026-11-28-document-known-gaps

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-28-document-known-gaps`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T08:49:58+03:00 → 2026-11-28T08:50:09+03:00
- Source: `agent.log`
- Git at start: `67f06bf`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 2 378**  
uncached input: 1 873 · cache read: 850 816 · cache write: 0 · output: 505

- Raw processed tokens (включая cache read): 853 194
- Reasoning tokens (входит в output): 0
- API calls: 3
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 853 194 raw tokens, 3 calls

## Artifacts

- Tasks: 6 done / 0 open
- Specs: specs/known-limitations/spec.md: 22 строк, 2 требований, 2 сценариев

## Git

- Range: `67f06bf..67f06bf`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
