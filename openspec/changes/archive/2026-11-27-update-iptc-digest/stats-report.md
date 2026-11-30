# Token cost: 2026-11-27-update-iptc-digest

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-27-update-iptc-digest`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-27T08:12:40+03:00 → 2026-11-27T08:13:50+03:00
- Source: `agent.log`
- Git at start: `94fd1ca`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 5 302**  
uncached input: 3 352 · cache read: 1 717 504 · cache write: 0 · output: 1 950

- Raw processed tokens (включая cache read): 1 722 806
- Reasoning tokens (входит в output): 0
- API calls: 5
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 1 722 806 raw tokens, 5 calls

## Artifacts

- Tasks: 5 done / 0 open
- Specs: specs/iptc-digest/spec.md: 22 строк, 2 требований, 2 сценариев

## Git

- Range: `94fd1ca..94fd1ca`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
