# Things: modules without screens

## Purpose

State how a person sees and operates, through Nucifraga, what belongs to a module that has no screens:
Menura, a library, and Accipiter, a service. The same serves for any future module without them.

**Depends on:** `signals.md`, `pieces.md`, `../mind/map.md`, `../kernel/capabilities.md`.

## THG-1 The principle

- **THG-1.1.** **A signal belongs to a thing, not to a screen.** A metric, a table or a model is one thing with one reference. Its signal appears wherever that thing is shown, in any module. What a person saw, hid or answered in one place is so for them in all. Keys, persons and audit records are things without signals (NTE-4.2).
- **THG-1.2.** **The screens of Menura and Accipiter are of Ceyx** (PRI-25 of Ceyx): the model explorer, the model editor and, when Ceyx makes it (REQ-4.13), the operation of Accipiter. Nucifraga makes no second one.
- **THG-1.3.** Nucifraga adds three things to them: signals; the page of a thing, with what crosses modules; and doing it by conversation.

## THG-2 Where the things of each one are seen

| Module | Its things | Seen in | What Nucifraga adds |
|---|---|---|---|
| Menura | Metrics, fields, relationships, models | Ceyx: explorer, editor, and each panel that uses them | Signals: equal metric, without owner, what breaks. Page of each one. Writing definitions |
| Accipiter, the figures | Results and receipts | Ceyx: every figure and its receipt | "See why", and its proof in plain words |
| Accipiter, its operation | Requests, alarms, models in force, publications, cache, keys, audit | Nowhere today; in Ceyx with REQ-4.13 | Asking and acting by conversation, with its sheet |
| Command line of any module | What it prints | The terminal | Nothing. It never writes in the output of others. "Explain this message", on writing its code or pasting its text (PLA-1.6) |

- **THG-2.1.** When a figure cannot be shown in Ceyx because of Accipiter or Menura (a limit, a definition with an error), the signal goes on that panel's header once Ceyx shows its own message, and says why and who can solve it. It is the only signal on a panel that failed.
- **THG-2.2.** Whoever works in a code editor is served by the agents' door (MCP), if the administrator registered that program (FLW-2.7): the same answers and the same limits, with approval always on the own address.

## THG-3 The page of a thing

- **THG-3.1.** One single design for everything on the platform, with these parts in order: **what it is**, in one sentence; **how it is**, with its state and signals; **where it comes from and who uses it** (MAP-1.4); **what happened**, its last changes; **what can be done**; and "Ask about this". It does not edit: that is done in the module, or by asking.
- **THG-3.2.** It is a piece of Nucifraga inside its host, built from what the module publishes: its contract, its references and the ledger of functions. A new kind of thing needs its row and its texts, not a new screen.
- **THG-3.3.** "What can be done" lists the functions of the ledger that this person may use, in their words. Each opens the place of its module or the usual path here: exact act, effect, approval (CAP-4). What the module does not open yet says so.
- **THG-3.4.** It states of whom each datum is ("According to Accipiter, 2 minutes ago"). It does not keep values: it reads them on opening, with the person's permission.
- **THG-3.5.** What a person may not see does not exist on the page, nor its number, unless its module itself says that there is more (MAP-1.3).
- **THG-3.6.** It is reached from any signal, answer, search or the place "Platform", and has a fixed address that can be shared; whoever opens it sees it with their own permissions.

## THG-4 The place "Platform"

- **THG-4.1.** One list, not another console: each module with its state in words, what needs attention first, and the search of any thing. Choosing a module opens its own screens. For Accipiter, while it has none, it shows what needs attention and offers to ask for it.
- **THG-4.2.** Everything the administration of Accipiter publishes to a program can be asked for by conversation: requests in progress and cancelling one, alarms, models and their approval, publications, cache, keys and audit. Each function appears when its version of Accipiter has it.
- **THG-4.3.** If Nucifraga is down, Accipiter and Menura keep working and are operated as today, by their door and their commands. Nothing depends on this page.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | An equal metric, used in a panel and in the model explorer | The same signal in both; a person who hides it in one does not see it in the other, and the rest do | THG-1.1 |
| 2 | A reader looks for the operation of Accipiter | It does not exist for them | THG-3.5 |
| 3 | "Cancel that slow question", an administrator | Sheet with whose it is and its effect; approved, it is cancelled and read again | THG-4.2 |
| 4 | A thing of a kind that Nucifraga does not know | Its name, its module and "I do not know this kind yet"; nothing invented | THG-3.2 |
| 5 | Ceyx releases the screens of Accipiter's operation | "Platform" opens them | THG-4.1 |
| 6 | Accipiter does not answer | The page says so and since when, without old values as current | THG-3.4 |
