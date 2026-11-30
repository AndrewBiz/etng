# Token cost: 2026-11-30-fix-orf-xmp-iptc

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-30-fix-orf-xmp-iptc`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-30T01:10:02+03:00 → 2026-11-30T01:11:48+03:00
- Source: `agent.log`
- Git at start: `3847502`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 6 318**  
uncached input: 5 031 · cache read: 1 969 920 · cache write: 0 · output: 1 287

- Raw processed tokens (включая cache read): 1 976 238
- Reasoning tokens (входит в output): 0
- API calls: 5
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 1 976 238 raw tokens, 5 calls

## Artifacts

- Tasks: 5 done / 0 open
- Specs: specs/legacy-containers/spec.md: 11 строк, 1 требований, 1 сценариев

## Git

- Range: `3847502..efce583`
- 6 files changed, 9 insertions(+), 1 deletion(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
