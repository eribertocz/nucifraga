# Screens

## Purpose

State the screens of Nucifraga, where they live and how they behave.

**Depends on:** `experience.md`, `api.md`, `../connections/ceyx.md`.

## PCE-1 The three pieces in Ceyx

- **PCE-1.1.** **Side panel**, beside any dashboard: ask about what is being looked at.
- **PCE-1.2.** **Section "Nucifraga"**, a whole screen, with the six places of PCE-2.
- **PCE-1.3.** **Commands** in the palette: ask, investigate this, see what awaits me, stop everything.
- **PCE-1.4.** They use Ceyx's design tokens, themes, densities and icons, and bring no look of their own, except the logo (PCE-7.3). In its own frame and on the pages of the own address, those of PCE-1.6.
- **PCE-1.5.** They follow the limits of the host: at most 300 kB compressed, first draw in 1 second on the reference machine, and ready in 5. The target is 150 kB [Target].
- **PCE-1.6.** **The same look, also without Ceyx.** The frame gives the values, always with the names of `ceyx.design_tokens`:

| Frame | Values |
|---|---|
| Ceyx | Those that it sends for that person: theme, density, palette and brand of the company |
| Mergus without Ceyx | Those that Mergus sends, whose colours of state and palettes are those of Ceyx |
| Its own frame, and the pages of the own address in every case | The document that Ceyx publishes, copied unchanged with its version and its hash, with its palette `ceyx`, its typefaces and its four themes. The person chooses theme, density and language there; at first, those of their system |

  Nucifraga defines no colour, typeface or size of its own, except those of its logo (PCE-7.2). The CI fails if a piece or a page has one written by hand, if the copy differs from its hash, or if a name that is used is not in it. The copy is renewed when the supported version of Ceyx goes up, and Nucifraga does not need Ceyx to be installed for it.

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

An N of a single stroke, whose tip holds a seed: what the nutcracker looks for, finds and keeps. Its files are in
[`logo/`](logo/). The letters of the name are its own, drawn with the same curves, so no typeface travels with them.

| Where | File |
|---|---|
| The page of the project, documents | `logo.svg`, or `logo-line.svg` in one line |
| The head of the own pages, from 40 pixels wide | `mark.svg` |
| Less than 40 pixels wide | `mark-small.svg`, with a thicker N and the seed without lines |
| Beside a conversation, and as an installed application | `icon.svg` |
| The tab of the browser, and any icon of less than 32 pixels | `icon-tiny.svg`, drawn as the small one |
| One ink: a menu, print, high contrast | `mark-ink-small.svg`; from 80 pixels wide, `mark-ink.svg` |

- **PCE-7.1.** **One logo.** It is used from those files as they are: nobody redraws it, turns it or gives it other colours. On a dark ground, the file of the same name with `-dark` is used. The icons bring their own ground and the files of one ink take the colour of the text, so both serve on any ground.
- **PCE-7.2.** Its colours are the only ones that Nucifraga brings: they live in those files and nowhere else, and the check of PCE-1.6 leaves out those files and nothing more. No button, state or chart takes a colour from the logo.
- **PCE-7.3.** **Inside a host**, the menu shows it in one ink, with the colour that the host gives to its icons. The side panel shows `icon.svg` in its own colours, to say who answers. If the company has put its own brand in the host, the panel uses one ink too.
- **PCE-7.4.** The name is always beside it as text or, where it does not fit, is its accessible name: "Nucifraga". Beside the name, a screen reader does not read it twice. In forced colours, one ink is used.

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
| 8 | The own address without Ceyx installed, in the four themes | The colours and typefaces of Ceyx, and no value written by hand | PCE-1.6 |
| 9 | The own address, light and dark, and with forced colours | `mark.svg`, `mark-dark.svg` and one ink; the name is read once | PCE-7.1, PCE-7.4 |
| 10 | A button with the amber of the seed | The CI fails | PCE-7.2 |
| 11 | Ceyx with its brand, and with that of a company | In the menu, the colour of its icons in both; in the panel, its own colours and one ink | PCE-7.3 |
