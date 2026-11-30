# Token cost: 2026-11-26-update-rust-toolchain

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-26-update-rust-toolchain`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-26T21:37:12+03:00 → 2026-11-26T21:37:47+03:00
- Source: `agent.log`
- Git at start: `33414fd`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 2 907**  
uncached input: 1 732 · cache read: 792 320 · cache write: 0 · output: 1 175

- Raw processed tokens (включая cache read): 795 227
- Reasoning tokens (входит в output): 0
- API calls: 3
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 795 227 raw tokens, 3 calls

## Artifacts

- Tasks: 6 done / 0 open
- Specs: specs/rust-toolchain/spec.md: 21 строк, 2 требований, 2 сценариев

## Git

- Range: `33414fd..33414fd`
- no changes
- Files: 0

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.
