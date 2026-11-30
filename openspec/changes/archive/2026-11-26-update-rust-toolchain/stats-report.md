# Token cost: 2026-11-26-update-rust-toolchain

- Repo: `/home/anb/work/etng`
- Change: `openspec/changes/archive/2026-11-26-update-rust-toolchain`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-26T21:37:19+03:00 → 2026-11-26T21:37:47+03:00
- Source: `agent.log`
- Git at start: `33414fd`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 1 998**  
uncached input: 1 519 · cache read: 528 640 · cache write: 0 · output: 479

- Raw processed tokens (включая cache read): 530 638
- Reasoning tokens (входит в output): 0
- API calls: 2
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 530 638 raw tokens, 2 calls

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
