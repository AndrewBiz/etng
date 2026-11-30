# Token cost: 2026-11-27-fix-iptc-date-format

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-27-fix-iptc-date-format`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-27T16:14:44+03:00 → 2026-11-27T16:15:25+03:00
- Source: `agent.log`
- Git at start: `974812d`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 4 069**  
uncached input: 2 417 · cache read: 916 480 · cache write: 0 · output: 1 652

- Raw processed tokens (включая cache read): 920 549
- Reasoning tokens (входит в output): 0
- API calls: 3
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 920 549 raw tokens, 3 calls

## Artifacts

- Tasks: 6 done / 0 open
- Specs: specs/iptc-date-format/spec.md: 23 строк, 2 требований, 2 сценариев

## Git

- Range: `974812d..974812d`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
