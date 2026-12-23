# 0005 Owner of its screens, guest of a frame

**State:** approved with the part it belongs to (`approvals.md`), 2026-12-23. **Rules:** PCE-4, PCE-6. **Program:** `models/guest_frame.js`.

Nucifraga owns its screens and is a guest of the first frame that exists: Ceyx, Mergus, its own.
Discarded: screens written inside Ceyx (two owners, and none without Ceyx), and a complete own
application (a second host beside Ceyx).

**What the frame does not allow.** In a real browser, with the exact sandbox of Ceyx (its CON-20.10), a guest
cannot open another address, move the page or sign with a passkey. Ceyx also refuses an address in
its message `open` (its CON-22.9). The first design, which signed in a new tab opened by the piece, could not
work. It became REQ-4.7 with a way without it, and the rule that a host never approves.
