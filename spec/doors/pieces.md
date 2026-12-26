# Screens

## Purpose

State the screens of Nucifraga, where they live and how they behave.

**Depends on:** `experience.md`, `api.md`, `../connections/ceyx.md`.

## PCE-1 The three pieces in Ceyx

- **PCE-1.1.** **Side panel**, beside any dashboard: ask about what is being looked at.
- **PCE-1.2.** **Section "Nucifraga"**, a whole screen, with the six places of PCE-2.
- **PCE-1.3.** **Commands** in the palette: ask, investigate this, see what awaits me, stop everything.
- **PCE-1.4.** They use Ceyx's design tokens, themes, densities and icons, and bring no look of their own, except the logo (PCE-7.3). Only in its own frame and on the pages of the own address do they have the colours of Nucifraga (PCE-1.6).
- **PCE-1.5.** They follow the limits of the host: at most 300 kB compressed, first draw in 1 second on the reference machine, and ready in 5. The target is 150 kB [Target].
- **PCE-1.6.** **The frame gives the look.** Its values always have the names of `ceyx.design_tokens`, so the same piece serves in every frame:

| Frame | Values |
|---|---|
| Ceyx | Those that it sends for that person: theme, density, palette and brand of the company |
| Mergus without Ceyx | Those that Mergus sends, whose colours of state and palettes are those of Ceyx |
| Its own frame, and the pages of the own address in every case | The colours of PCE-8. The rest, which PCE-8 does not have (typefaces, sizes, densities, movement and the palettes of the charts), from the document that Ceyx publishes, copied unchanged with its version and its hash. The person chooses theme, density and language there; at first, those of their system |

  Nucifraga defines no typeface or size of its own, and no colour but those of PCE-8 and of the files of its logo. The CI fails if a piece or a page has one written by hand, if a colour of PCE-8 reaches a piece inside a host, if the copy differs from its hash, or if a name that is used is not in it. The copy is renewed when the supported version of Ceyx goes up, and Nucifraga does not need Ceyx to be installed for it.

## PCE-2 The six places

| Place | What is there |
|---|---|
| Ask | Conversations and missions |
| For you | What awaits your decision, notices and what was held back, in one list |
| Routines | Watches and mandates, what each did, and stop |
| Platform | Every module with its state, and the search of any thing (`things.md`) |
| Memory | Decisions with their result, your words, crafts |
| Your control | What it knows of you, what left, permissions given, delete and take away |

- **PCE-2.1.** The administrator also has "Administration" (ADM), and the auditor "Record" (AUD-3). Nobody sees a place that they cannot use.

## PCE-3 Drawing

- **PCE-3.1.** Figures are drawn by Ceyx when it offers it (REQ-4.2). Until then, tables, bars and lines of the piece, simple and with their proof.
- **PCE-3.2.** The piece never computes: it shows what the service sends, already verified.
- **PCE-3.3.** Every text of others is drawn as text (THR-4.4).

## PCE-4 What a piece cannot do

- **PCE-4.1.** **Whoever hosts never approves.** Everything that gives power happens on Nucifraga's own address, never in a host: signing in, giving a permission, approving or rejecting a change, creating a mandate, exporting or deleting what is mine, and administering. In the host, a person asks, prepares, sees the proposal, cancels it and stops.
- **PCE-4.2.** The service enforces it: those routes accept only a session of the own address. A statement of the host is refused there with `NUC_PCE_OWN_ADDRESS`, although it is authentic.
- **PCE-4.3.** **Going and coming.** The piece asks the host to open the own address (REQ-4.7) at that proposal. It shows one sheet and nothing else. For low and medium risk, one act is enough while the session with the provider is alive, and what the provider asks for the scope to change (IDN-3.6); for high risk, also the passkey registered in Nucifraga. The piece learns the outcome by its stream and continues where it was.
- **PCE-4.4.** The address opened carries only the identifier of the proposal, which gives no access: the person's own session does. Both sides show the same short code (APR-4.12). Only the person who asked, or one to whom it was sent (APR-2.4), sees something; anybody else, nothing.
- **PCE-4.5.** Until the host offers REQ-4.7, the piece shows the own address as text with the code, and the sheet waits first in "For you" of the own address. It is worse, and works.

## PCE-5 The own host

- **PCE-5.1.** The same screens work at Nucifraga's address without Ceyx, with a minimal frame. It is not another application: it is the same pieces.
- **PCE-5.2.** It serves the brake and the approvals when Ceyx is down.

## PCE-6 Where they are shown

| Installed | The person sees Nucifraga in | What it can do |
|---|---|---|
| The platform, with Ceyx | Ceyx | Everything, except what PCE-4.1 leaves for the own address |
| Mergus without Ceyx | The frame of Mergus (`mergus ui`), from Mergus 1.2, which plans it: the pieces inside its frame, their requests from its server to that of Nucifraga, and signing always outside; until then, its own address | Loads, tests, origin of the data and transformations. No business figures: they need Accipiter |
| Neither | Its own address | What the connected modules allow |

- **PCE-6.1.** The screens belong to Nucifraga and are made once. The host gives the frame, the look and the navigation; no host copies or rewrites them.
- **PCE-6.2.** With several hosts, Ceyx is the one offered. The own address is never the main door while a host exists: it stays for signing, giving permissions and emergencies (PCE-4.1, PCE-5.2), and for whoever has no access to the host, such as an auditor (ACS-1.7 of `ornis`).
- **PCE-6.3.** The pieces ask for the capabilities (`GET /v1/capabilities`) and do not show what the installation cannot do.
- **PCE-6.4.** The frame of Mergus alone tells who enters by a local key, not by person. There each session of the frame is joined as IDN-2.6 says. How the server of Mergus proves to that of Nucifraga that a request is its own is fixed with REQ-1.9; until then the frame is not used. On a single computer without a provider, it is the mode of IDN-5.
- **PCE-6.5.** **One owner, one host at a time.** Nucifraga owns the content of its screens: code, texts, behavior, tests and versions, in its repository. The host owns the frame: menu, theme, language, density and who is signed in. Changing one never requires changing the other while the contract between them is the same.
- **PCE-6.6.** The host is the first that exists of: Ceyx, Mergus, the own frame. Nucifraga is always a guest, also in its own frame, which follows the same contract as Ceyx.
- **PCE-6.7.** Nucifraga hosts no other module: its own frame shows only its own pieces. The host of the platform is Ceyx.
- **PCE-6.8.** Every piece is tested in the frames of PCE-6.6 with the same tests, and with the test kit of Ceyx's contract.
- **PCE-6.9.** **One conversation, any frame.** A mission belongs to the person, not to the frame: it begins in Ceyx and continues on the own address or on the phone, at the same event.
- **PCE-6.10.** **It knows what is being looked at, on any screen.** The host passes the reference of what is open (REQ-4.1), of any module: a dashboard of Ceyx or a table of Mergus shown inside Ceyx. The reference is a hint: Nucifraga reads the object again with the person's permissions.
- **PCE-6.11.** **A frame older or newer.** The piece declares the lowest version of the contract with which it is useful, because Ceyx refuses a whole manifest that asks for a version it does not have (CON-21.2 of Ceyx). What a newer frame adds is discovered when running; what is missing is hidden and said once.
- **PCE-6.12.** **Changing the frame does not change the answer.** Text, figures, grades and order are the same in every frame; only look and what the installation can do vary.
- **PCE-6.13.** The sheets of PCE-4.1 are pages of the own address, not pieces, in every case: also in the own frame.

## PCE-7 The logo

- **The bubble:** a person asks in simple words.
- **The core, the only part with colour:** the truth that was proved.
- **The room between them:** the AI proposes and the kernel, without AI, proves; they never mix.
- **The bird:** the nutcracker breaks the shell to reach the seed. It also looks like an attentive eye.
- **Plum:** thought and judgement. It is not the plumage of the bird, which is brown or grey.

Its files are in [`logo/`](logo/), as the maintainer gave them on 2026-12-26. The letters of the name are outlines (Space
Grotesk 600), so no typeface travels with them.

| Part | On a light ground | On a dark ground |
|---|---|---|
| Bubble and name | `#201822` | `#F6F2F6` |
| Core | `#B830B8` | `#E983E7` |
| Ground of the icon | `#4D134D` | `#4D134D` |

| Where | File |
|---|---|
| The page of the project, documents | `nucifraga-logo.svg`, or `nucifraga-logo-line.svg` in one line |
| The head of the own pages, from 40 pixels | `nucifraga-mark.svg` |
| Less than 40 pixels | `nucifraga-mark-small.svg`, drawn on a grid of 16 |
| Beside a conversation, and as an application | `nucifraga-icon.svg`; `nucifraga-icon-square.svg` where the system cuts the corners |
| The tab of the browser | `nucifraga-favicon.svg`, which changes by itself between light and dark |
| The installed web application | `nucifraga-icon-512.png`, `nucifraga-icon-192.png`; on Android, `nucifraga-icon-maskable-512.png`; on iPhone and iPad, `nucifraga-apple-touch-icon.png` |
| The picture of the project in other sites | `nucifraga-avatar-1024.png` |
| One ink: a menu, print, high contrast | `nucifraga-mark-ink.svg`; less than 40 pixels, `nucifraga-mark-ink-small.svg` |
| Where there is nothing to show yet | `nucifraga-mark-moving.svg` |

- **PCE-7.1.** **One logo.** It is used from those files as they are: nobody redraws it, turns it, or gives it a gradient, a shadow, an outline or other colours. On a dark ground, the file of the same name with `-dark` is used. On a ground of colour or a photograph, the icon or one ink. Around it stays free at least the diameter of its core. In the icon the drawing is two units off the centre, so that it looks centred: nobody corrects it.
- **PCE-7.2.** **The colour of the logo and that of the pages are of one family, with different uses.** Plum is for the logo, buttons, links and focus, and only in the frame of PCE-8. It never says a state, and no chart takes it. The tone of the core is not used for small text on a light ground: `action` is.
- **PCE-7.3.** **Inside a host**, the menu shows it in one ink, with the colour that the host gives to its icons. The side panel shows `nucifraga-icon.svg` in its own colours, to say who answers. If the company has put its own brand in the host, the panel uses one ink too.
- **PCE-7.4.** The name is always beside it as text or, where it does not fit, is its accessible name: "Nucifraga". Beside the name, a screen reader does not read it twice. In high contrast and forced colours, one ink is used. The files of one ink take the colour of the text only when they are inside the page, not in an `<img>`.
- **PCE-7.5.** **It moves only where there is nothing to show yet**, never beside an answer nor as an ornament. In 3.6 seconds the bubble appears, the core looks to both sides without colour, returns to the centre and takes the plum. For whoever asked for less movement it is still: inside the page, the file does it by itself; in an `<img>`, the page chooses `nucifraga-mark.svg` with `prefers-reduced-motion`.

## PCE-8 The colours of the own pages

- **PCE-8.1.** **Its own frame and the pages of the own address have these colours, and nowhere else.** They follow the theme and the contrast of the system, or what the person chose:

| Name | Light | Dark | Light, high contrast | Dark, high contrast | Use |
|---|---|---|---|---|---|
| `surface-dimmed`, `surface-sunken` | `#FBF9FC` | `#120C13` | `#FFFFFF` | `#000000` | The ground of the page |
| `surface`, `surface-raised-1`, `surface-raised-2` | `#FFFFFF` | `#201822` | `#FFFFFF` | `#000000` | Panels |
| `text` | `#201822` | `#F6F2F6` | `#120C13` | `#FFFFFF` | Text |
| `text-dimmed`, `text-muted` | `#645967` | `#AAA1AD` | `#3E3440` | `#CFC8D1` | Second text |
| `border`, `grid-line` | `#E6E1E8` | `#3E3440` | `#201822` | `#E6E1E8` | Lines that only divide |
| `border-control` | `#877C89` | `#877C89` | `#201822` | `#E6E1E8` | Edge of a field |
| `action` | `#9A289A` | `#E983E7` | `#782078` | `#F2ABEF` | Links and buttons |
| `action-hover` | `#782078` | `#F2ABEF` | `#571A56` | `#F7CAF4` | A button under the pointer |
| `text-on-action` | `#FFFFFF` | `#361136` | `#FFFFFF` | `#000000` | Text of a button |
| `focus` | `#9A289A` | `#E983E7` | `#782078` | `#F2ABEF` | Focus of the keyboard |
| `selection` | `#FDF3FC` | `#361136` | `#FAE3F8` | `#361136` | Soft ground of what is chosen |
| `positive` | `#15803D` | `#4ADE80` | `#0B5A2A` | `#86EFAC` | Right |
| `warning` | `#B45309` | `#FBBF24` | `#7A3605` | `#FDE68A` | Warning |
| `negative` | `#C62828` | `#F87171` | `#8E1616` | `#FCA5A5` | Error |
| `information` | `#0369A1` | `#38BDF8` | `#02476E` | `#7DD3FC` | Information |
| `logo-bubble` | `#201822` | `#F6F2F6` | `#120C13` | `#FFFFFF` | The bubble of the logo and its name |
| `logo-core` | `#B830B8` | `#E983E7` | `#120C13` | `#FFFFFF` | The core of the logo |

- **PCE-8.2.** **The two scales** from which another tone is taken when one is missing, never from another hue:
  - Plum: 50 `#FDF3FC` 100 `#FAE3F8` 200 `#F7CAF4` 300 `#F2ABEF` 400 `#E983E7` 500 `#D455D3` 600 `#B830B8` 700 `#9A289A` 800 `#782078` 900 `#571A56` 950 `#361136`.
  - Grey: 0 `#FBF9FC` 100 `#F6F2F6` 200 `#E6E1E8` 300 `#CFC8D1` 400 `#AAA1AD` 500 `#877C89` 600 `#645967` 700 `#3E3440` 800 `#2C232E` 900 `#201822` 950 `#120C13`.

  `action-hover`, `information`, `logo-bubble` and `logo-core` are not names of Ceyx: only the own frame uses them, and no piece asks for them. A piece that asks for a name of Ceyx of a colour that is not in the table gets the one that this rule gives, written in the table first.
- **PCE-8.3.** **Contrast.** Each pair that is drawn together has at least 4.5 in text and 3 in what is not text; in high contrast, text and actions have 7. A check computes it (WCAG 2.2). A state always has its icon and its word too. In the normal themes:

  | Pair | Light | Dark | At least |
  |---|---|---|---|
  | Core / ground | 4.83 | 8.15 | 3 |
  | Core / panel | 5.06 | 7.30 | 3 |
  | Bubble / ground of the icon | 12.50 | 12.50 | 4.5 |
  | Core / ground of the icon | 5.85 | 5.85 | 3 |
  | Text / ground | 16.51 | 17.42 | 4.5 |
  | Second text / panel | 6.63 | 6.92 | 4.5 |
  | Link / ground | 6.38 | 8.15 | 4.5 |
  | Link / panel | 6.68 | 7.30 | 4.5 |
  | Text of a button / button | 6.68 | 6.87 | 4.5 |
  | Text of a button / button under the pointer | 9.22 | 9.18 | 4.5 |
  | Link / selection | 6.17 | 6.87 | 4.5 |
  | Edge of a field / panel | 3.98 | 4.34 | 3 |
  | Right / panel | 5.02 | 9.92 | 4.5 |
  | Warning / panel | 5.02 | 10.35 | 4.5 |
  | Error / panel | 5.62 | 6.25 | 4.5 |
  | Information / panel | 5.93 | 8.07 | 4.5 |

## Codes

`NUC_PCE_OWN_ADDRESS`.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The same mission in Ceyx and on the own host | The same, piece by piece | PCE-5.1 |
| 2 | High risk from the side panel | Opens the own address, signs, returns | PCE-4.3 |
| 3 | A reader looks for "Administration" | It does not exist for them | PCE-2.1 |
| 4 | A malicious host sends an authentic statement to approve a proposal | `NUC_PCE_OWN_ADDRESS` | PCE-4.2 |
| 5 | Somebody else opens the address of the proposal | Nothing shown | PCE-4.4 |
| 6 | A mission begun in Ceyx is opened on a phone | Same event, same answer | PCE-6.9 |
| 7 | A frame without REQ-4.7 | The address and the code as text; the approval can be completed | PCE-4.5 |
| 8 | The own address without Ceyx installed, in the four themes | The colours of PCE-8, the typefaces and sizes of Ceyx, and no value written by hand | PCE-1.6, PCE-8.1 |
| 9 | The own address, light and dark, and with forced colours | `nucifraga-mark.svg`, `nucifraga-mark-dark.svg` and one ink; the name is read once | PCE-7.1, PCE-7.4 |
| 10 | A state or a chart with plum; a piece inside Ceyx with plum in a button | The CI fails | PCE-7.2, PCE-1.6 |
| 11 | Ceyx with its brand, and with that of a company | In the menu, the colour of its icons in both; in the panel, its own colours and one ink | PCE-7.3 |
| 12 | One byte changed in a file of the logo | The CI fails | PCE-7.1 |
| 13 | The first screen before there is an answer, and the same with less movement asked | The logo moves; still | PCE-7.5 |
| 14 | Each pair of the table of PCE-8.1 that is drawn together, in the four columns | 4.5, 3 or 7, as it corresponds | PCE-8.3 |
