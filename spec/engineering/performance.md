# Performance

## Purpose

State how fast it must be, for how many, and how it is measured.

**Depends on:** `../architecture/runtime.md`, `../kernel/limits.md`.

## PRF-1 Targets

All are [Target] until the version that brings each one measures it, except PRF-1.6. Reference computer: 4 processors, 8 GB. "95 %" means 95 of each 100.

| What | Target (95 %) |
|---|---|
| Nucifraga shows that it began | 1 s |
| Watch or reflex, without AI | 300 ms, without the time of the modules |
| Signals of a screen, already calculated | 200 ms |
| Quick answer | 6 s |
| Investigation | 90 s, showing findings since second 10 |
| Checking a plan in the kernel | 5 ms |
| Own time added to each call | 10 ms |
| Memory at rest; by open mission | 150 MB; 5 MB |
| Start | 2 s |
| Persons with a mission at once, by replica | 50 |

- **PRF-1.1.** The time of the AI and of the modules is measured and shown apart: what is ours cannot hide behind them.
- **PRF-1.2.** More speed comes from: sending in parallel what does not depend on each other, keeping the fixed part of the prompt in the provider's cache, a small model where its exam allows it, and not asking the same thing twice in a mission.
- **PRF-1.3.** No improvement of speed removes a check.
- **PRF-1.4.** A change that makes a measure 10 % worse stops until someone explains it. The main branch and the change are measured in the same run, in turns, at least 10 times each. It fails only if the median is 10 % worse and the best of the change is worse than the median of the main branch. Where instructions can be counted, they are compared and not time.
- **PRF-1.5.** With too much load, it queues with a stated turn and rejects early; watches wait before persons do.
- **PRF-1.6.** Measured on 2026-12-23 with `models/foundations.rs`, on the virtual computer of the specification, one writer, local disk: an encrypted event of 2 KB written for certain, 1.2 ms (95 %); checking a chain of 500 events, 0.8 ms. An approved change writes three events: they fit in the 10 ms. An object store was not measured.
- **PRF-1.7.** The base of the screens (Svelte, dialogs, tabs, menus, tooltips, long lists) weighs 77 kB compressed, half of the 150 kB of PCE-1.5.
- **PRF-1.8.** **Of the storage,** in a directory: a seal, 100 ms; expiry of a day, 10 minutes; backup of 10 GB, 30 minutes [Target]. **The last one, and the restore of OPS-3.2, are ruled by the disk,** because each file is flushed: they are for one that flushes a small file in 0.6 ms or less (median), and are decided there. On a slower one they are as safe and take longer, and the time is published. The guide says so, with the time measured on each kind of disk and how to measure one's own.
- **PRF-1.9.** **On an object store, after 1.0,** the targets are other ones: watch or reflex, 600 ms; own time of a read, 50 ms; of a change, 1 s, and 2 s with a high risk; start, 10 s; a seal, 1 s [Target].
