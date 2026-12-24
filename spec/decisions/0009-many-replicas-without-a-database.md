# 0009 Many replicas without a database

**Rules:** STO-1.11 to STO-1.13, STO-2.4, FMT-3.8, FMT-4.3, FMT-4.10, LIM-2.6, IDN-3.7, RUN-1.8, ARC-2.7.

**When:** after 1.0 (ARC-3.2). The maintainer decided it on 2026-12-24: one replica covers the reference load, and this is the part where
an error is most likely and hardest to see. What is stored is already the same, so nothing has to be converted.

Several equal replicas share an object store. It has no queries, no locks and no notice of changes. With the
reference load, 180 days are 360,000 missions; without help, each start would read all of them.

| Need | Chosen | Refused, and why |
|---|---|---|
| List what is of a person | A catalog by person and month | One index of everything in memory: 10 GB at 100 times the load |
| Know what the others do | One feed for each replica, which only it writes | A database or a queue: one more server to install, copy and protect |
| Not keep millions of files | What ended is packed in one object | An embedded database: it would not work on an object store |
| Let what is old expire | Streams divided by month or day | Checkpoints in every stream: a false one changes the past |
| Spend no more than the limit | Slices reserved beforehand | An approximate limit: here it is money |
| Renew a token once | A claim written before calling | A lock with a clock: a slow replica would still call |
| Not begin a thing twice | Its identifier is calculated from what made it due | A table of keys: one more thing to expire |

`models/pack_and_renewal.py` explores every order of the pack and of the renewal. It found that a slow replica
whose token another one renewed would have taken its person for removed: that is why whoever is refused reads
the stream again before concluding. `models/replicas.py` does the same with the
feeds, the slices and the clock. It found that work must be announced before it is born, that an old feed is marked last, and that
what a slow replica reserved cannot be given back: the first design lost missions and passed the limit.

The load of one replica is tried in 0.2 (TST-2.4) and 0.4 (TST-2.5), before the rest is built on it; that of several, before they are offered.
