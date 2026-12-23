# 0011 Requests that can be answered

**State:** proposed. **Rules:** REQ, FMT-6, ADM-1.6.

The maintainer asked, before sending anything: is something missing, too much, ambiguous or unclear? Three
new readers compared the 44 requests with the present text of the five modules. **They were not ready.**

- **Unclear.** Almost none said how to know that it was done. Now each one is a sheet with that.
- **Joined.** Several asked for three or four things at once, and one of them alone could stop the rest.
- **Wrong.** For example, tagging and moving folders do not need the same permission in Ceyx; and Menura
  publishes its dependencies since 0.8.0, not since 1.2.0.
- **Too much.** Ten were withdrawn, joined or passed to another module (`../requests.md`).
- **Missing, and serious.** In an installation of `ornis`: no way out to an AI model, no way to add
  Nucifraga to a company that already has the platform, no client for work without persons, and no key in
  Ceyx to let anyone see it.

And five faults of our own were found:

| Fault | Correction |
|---|---|
| Every module had to check a proof that nobody had described | FMT-6 |
| "Always with the person's signature" in Ceyx, but medium risk asked for none | FMT-6.7 |
| Private files of Mergus were read on a server, where they cannot be | MER-1.1 to MER-1.3 |
| The keys had a form that `ornis` does not make, and the roles too | FMT-5.5, CFG-2 |
| Connecting an AI model needed a terminal | ADM-1.6 |

The maintainer then ordered not to take what each module offers today as the limit. 18 sheets were added and
four that had been cut down were raised again.

A draft of the model shown to its author could have revealed rows that they may not see: REQ-3.5 now
demands the access rules in force.

A fourth reader took the sheets as whoever receives them would, and found 19 defects more, corrected here. The
worst were in FMT-6: a module could not know whose key it was, and a repeat after the end was refused. Mandates were left
out of it, because a mandate has limits and not exact calls.

**Not checked:** the issues already open in the five repositories could not be read from here. Before
opening each one, it is looked for there.
