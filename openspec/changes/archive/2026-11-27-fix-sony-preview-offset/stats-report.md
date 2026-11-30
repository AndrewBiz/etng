# Token cost: 2026-11-27-fix-sony-preview-offset

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-27-fix-sony-preview-offset`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-27T21:57:40+03:00 → 2026-11-27T21:58:09+03:00
- Source: `agent.log`
- Git at start: `6843d11`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 2 335**  
uncached input: 1 848 · cache read: 912 000 · cache write: 0 · output: 487

- Raw processed tokens (включая cache read): 914 335
- Reasoning tokens (входит в output): 0
- API calls: 2
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 914 335 raw tokens, 2 calls

## Artifacts

- Tasks: 6 done / 0 open
- Specs: specs/sony-preview-offset/spec.md: 22 строк, 2 требований, 2 сценариев

## Git

- Range: `6843d11..6843d11`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
