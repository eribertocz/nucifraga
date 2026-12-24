# Watches

## Purpose

State how Nucifraga notices what matters without using AI all day and without tiring anyone.

**Depends on:** `calculation.md`, `../kernel/mandates.md`.

## WCH-1 A watch

- **WCH-1.1.** A watch is a typed condition (PLA-5.3) over a question or a module's event, a schedule, a person and an end. It is checked without a model, with that person's permissions.
- **WCH-1.2.** What Ceyx's alerts already do is done there. A watch exists for what crosses modules, or leads to an investigation.
- **WCH-1.3.** It distinguishes a fact ("it fell below 100") from an unusual one, compared with the usual variation of that day and hour (CAL-2).
- **WCH-1.4.** It checks when data changed, not by the clock, where the module tells it.
- **WCH-1.5.** Late or failed data is not an alarm of the business: it is told as what it is.

## WCH-2 Telling

- **WCH-2.1.** Before telling, it may investigate within a small budget, so that the notice arrives with its probable reason.
- **WCH-2.2.** Several signs with the same point of origin in the map (MAP-1.4), such as one late load, are one notice.
- **WCH-2.3.** At most 3 notices a day per person of Nucifraga's initiative, counting those of the advisor [Default]. The rest wait in "For you", where what was held back is always seen, and are gathered in one weekly summary.
- **WCH-2.4.** Each notice asks "was it useful?". A watch that is not useful 5 times in a row proposes its own change or end.
- **WCH-2.5.** A watch ends after 1 year or when its person leaves; that of a decision, on its date.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | One failed load moves 40 metrics | One notice, about the load | WCH-1.5, WCH-2.2 |
| 2 | Every Sunday sales are low | No notice | WCH-1.3 |
