# 0010 What the end-to-end reading changed

**State:** proposed. **Programs:** `models/signed_authority.py`, `models/what_must_fall.py`, `models/formats_write.py` and
`models/formats_read.js`.

After writing the specification in the repository, the maintainer asked to read it from end to end. Three
new readers did it: one walked twelve complete journeys, from installing to undoing; another read every
file in full; the third attacked the newest rules and tried to build versions 0.1 to 0.3 with them. They
gave 80 observations, some repeated. The first one was found by the three. A fourth read only these
corrections and found 20 more, several made by them; they are corrected too, with 7 more of a last pass.

| Fault | Correction |
|---|---|
| The first administrator was refused for ever if there was an outside copy | APR-4.11 |
| Every restore without an outside copy cost 72 hours; alone on one computer, all was lost | STO-4.4, APR-4.18 |
| Two versions later, passkeys and record could not be read | STO-4.5 |
| Changing the installation key lost all persons | FMT-3.1, FMT-5 |
| A false checkpoint, or waiting for the next seal, hid that a mandate had been stopped | STO-1.7, FMT-4.3 |
| The provider could take away who had to cancel | APR-4.18 |
| The brake was shown in force and something could still start | RUN-6.1 |
| Changing the place of the outside copy lowered a protection without a signature | CFG-1.4 |
| An act with a long first call was left half done | APR-4.15 |
| `unknown`, the handoff and the act of two persons had no way to follow | APR-1.3, APR-2.8 |
| Nothing removed a person, and a temporary block could have destroyed their content | IDN-4.2, IDN-4.6 |
| After a change of provider, nobody could open their conversations | PRV-4.3 |
| A dictated code joined two different persons | IDN-2.6 |
| Two teams would have written different bytes | FMT-2.6, FMT-3, FMT-5, CFG-3 |
| Withdrawing the stolen passkey of one administrator took away the other | APR-4.11 |
| An administrator could have assigned to themselves the conversations of another person | PRV-4.3 |
| 13 acts that the rules promise had no address | API-2 |
| `ornis` changed that day: a backup may not talk to the service, and an undone upgrade looked like an attack | STO-4.1, STO-4.8 |

To know that the formats no longer leave anything to guess, one program in Python writes a small storage and
another in JavaScript, which shares nothing with it, opens it, follows its chains and checks its seal.

The table of THR-8 was written by hand and disagreed with its program. Now the program writes it. It is
less flattering: whoever controls the service while a person signs can obtain lasting power, and it says so.
