# Requests to Ceyx

What is said of Ceyx was checked against its specification of 2026-12-23. How to read it: `../requests.md`.
Those of the contract with guests should be decided before its 0.17.

### REQ-4.1 Tell the side panel what the person is looking at

**Kind** N, P · **Needed for** 0.14 · **Touches** CON-21.1, CON-22.7, D-9, `product/platform.md` 6.7 · **Used by** PCE-1.1, PCE-1.3, PCE-6.10

**Problem.** For "why did this fall?" one has to know what "this" is. Ceyx plans it for when Nucifraga 1.0 exists, and Nucifraga needs it before: each side waits for the other. Besides, no rule says where a side panel goes, nor what a command of a guest does.

**Proposal.** In 0.17, a message `context` on opening the panel and each time the screen settles: the `ceyx.reference` with version of what is open, also of another module; the panel in focus; and the state of the filters with their values, which the person already sees and which the piece needs to ask the same. No result of a query and no identity of whoever is looking. Write also where the panel sits, how it is on a phone, and that a command opens the panel of its module with that same context.

**Accepted when**
- On changing a filter, one message arrives, and none while typing.
- With a table of Mergus open, its reference arrives.
- No message carries a result.
- "Investigate this" on a panel opens the side panel with that panel.
- It opens and closes with the keyboard at 320 pixels.

**Without it.** The person has to explain what they are looking at.

### REQ-4.2 Draw a chart of an answer

**Kind** N, P · **Needed for** 0.14 · **Touches** D-9, CON-9.8, CON-9.10, CON-20.1, CON-20.9, PRI-4 · **Used by** PCE-3.1

**Problem.** D-9 says that the charts of the assistant use the format of Ceyx. But a guest draws only inside its frame and cannot show another inside, and Ceyx only asks for panels of a stored dashboard.

**Proposal.** **A chart of Ceyx inside the answer itself:** live, that can be touched, filtered and drilled as on a dashboard, with its receipt and with "Add to a dashboard". The guest says which `ceyx.panel`, with the publication of the answer and the place it leaves for it; Ceyx draws it, asks Accipiter with the person's identity, and the piece never receives the values. How to do it without opening the isolation of the piece is for Ceyx to decide: for example, a layer of its own placed exactly over that gap. A surface beside the piece is the least, not the goal.

**Accepted when**
- With the same publication and person, the figure is that of the answer.
- If that publication no longer exists, it says so and does not show today's.
- The piece cannot read the chart nor cover it with another thing.
- On moving the conversation, the chart moves with it, also on a phone.

**Without it.** Tables and simple figures of Nucifraga.

### REQ-4.3 An address for each place where a person finishes something

**Kind** N, P · **Needed for** 0.13 · **Touches** NAV-1.2, NAV-15, NAV-16, CON-22.9, CON-25.4 · **Used by** CEY-1.4, CAP-3.4

**Problem.** Dashboards, folders and areas of administration have an address; a dialog such as "Publish" does not, and for the editor on a draft and the history no exact one is written. And a guest can only open what has a `ceyx.reference`, whose kinds have none of these.

**Proposal.** A reference that `open` accepts for a folder and each area of administration; and address and reference for the editor on a draft, the history, and the dialogs "Publish", "Move", "Permissions" and "Create link". The dialog opens filled and never confirms by itself.

**Accepted when**
- Opening "Publish" publishes nothing.
- Without permission, it is the same screen as an address that does not exist.
- After signing in, one returns there.
- The draft that Nucifraga made opens from its panel.

**Without it.** The dashboard opens and the person looks for the act.

### REQ-4.4 Publish and administer for a person, with their signature

**Kind** N, P · **Needed for** 0.20 · **Touches** PRI-24, CON-5.11, CON-12.5, CON-16.7, CON-16.20, CON-17.10, CON-18.13, CON-28.2, CON-28.3, ROL-2.3, SGN-8.3, EDT-22.2, D-9, `platform.md` 6.2 and 6.7, `product/scope.md` · **Used by** CEY-1.4, CAP-4 · **After** FMT-6 is published (Nucifraga 0.5)

**Problem.** Ceyx says that only a person publishes. **The maintainer decided on 2026-12-23 that Nucifraga may do it for a person, always with that person's signature.** Ceyx has to adopt it.

**Proposal.** Open to a program: publish, restore, delete, recover and endorse; everything on folders, and moving something when it changes who sees it; permissions and links; ending sessions, forgetting a person and reassigning a personal folder. **Always with the proof of FMT-6 signed with the person's passkey,** whatever the risk. PRI-24 stays true in its purpose: a person decides each one.

**Accepted when**
- Without a proof, or with one that was used, expired or is of another act or person, it is refused and nothing changes.
- The record says person, program and proof.
- Publishing still demands the check of that exact draft.
- Nobody can do through a program what they cannot do on the screen.

**Without it.** Those functions end with a click of the person in Ceyx.

### REQ-4.6 Tell who the person is, without doubt

**Kind** N · **Needed for** 0.14 · **Touches** CON-19.5, CON-22.3, REL-3.1 · **Used by** IDN-1.1, IDN-2.2, IDN-2.6

**Problem.** The statement to a guest carries `sub`, "the person's stable identifier", which elsewhere is an object of two parts: issuer and subject. With several issuers, two persons may have the same subject.

**Proposal.** `sub` is the exact subject of the provider, and a new field, `sub_iss`, its exact issuer.

**Accepted when**
- Two persons with the same subject in two issuers are told apart.
- Both fields are those of that person's token.
- The kit has a good case and a refused one.

**Without it.** Each person joins their two accounts once, with a code.

### REQ-4.7 Let a guest open its own address

**Kind** N, P · **Needed for** 0.14 · **Touches** CON-20.10, CON-22.7, CON-22.9; ADM-1.2 of `ornis` · **Used by** PCE-4.3, PCE-4.5

**Problem.** Signing in and approving cannot happen inside a frame, and a guest can open no address. The console of `ornis` has the same problem.

**Proposal.** The manifest declares the address of the module and a few templates with an identifier, which the administrator accepts. A message `open_own` names a template and an identifier, **never an address**. The host opens a new tab, only after an act of the person; if the browser prevents it, it shows its own button with the name of the module.

**Accepted when**
- A declared template opens the exact page.
- Another address, or an identifier with `/` or `..`, is refused.
- Without a touch of the person nothing opens.

**Without it.** The person opens the address by hand, with a code.

### REQ-4.8 How many times each dashboard is opened

**Kind** N, P · **Needed for** 0.17 · **Touches** CON-15.1, CON-18.6, CON-19.5 · **Used by** ADV-5.1

**Problem.** To clean a library one has to know what nobody opens. Today each person sees only what they opened.

**Proposal.** A count for each dashboard and day, kept 400 days, as that of public links. No person is stored, and under 5 it says "fewer than 5", so that it does not reveal who. It is read by whoever may edit the folder and by administrators, also by program.

**Accepted when**
- Previews, thumbnails and the screen mode do not count.
- A reader does not receive it.
- Nothing stored names a person.

**Without it.** Nucifraga does not advise on dashboards that nobody opens.

### REQ-4.9 Edit the model without losing what people wrote

**Kind** N, P · **Needed for** 0.12, not urgent · **Touches** WSP-1.12, for its 0.19 · **Used by** EXP-1, BLD-2, MEN-1.2

**Problem.** The editor of the model is planned, also by program. Which operations it has is open (WSP-1.12), and it is not written that comments and order are kept.

**Proposal.** An input for that chapter: operations with meaning (add, change, rename or remove a metric, a field, a relationship) on a draft, with trial and undo, also by program; reading the whole text of the model for whoever may edit it; and that what an operation does not name stays byte for byte.

**Accepted when**
- On adding a metric to a file with comments, only its lines change.
- Undoing returns the same bytes.
- The same operation by the screen and by program gives the same text.

**Without it.** The person attaches the file, and Nucifraga returns it corrected.

### REQ-4.10 Correct two places of its texts

**Kind** P · **Needed for** — · **Touches** `product/platform.md` 6.1 and 6.7

**Problem.** The diagram and the text say that Nucifraga asks Accipiter by the door for agents (MCP).

**Proposal.** Correct both: by its HTTP door, with the person's identity.

**Accepted when** no text says that Nucifraga uses the MCP door.

**Without it.** Two texts of the platform disagree.

### REQ-4.11 A place for the signals of a guest

**Kind** N, P · **Needed for** 0.18 · **Touches** CON-20.1, CON-21.1, CON-22.8, CON-24.1, `product/platform.md` 6.3 · **Used by** NTE-1, NTE-3.5, NTE-4 · **After** REQ-4.1

**Problem.** A guest draws only inside its own frame, so it can say nothing beside a figure. And the server of Ceyx never reads data of a guest for itself; the only precedent is the search.

**Proposal.** A manifest may declare a path of signals, as it declares one for search. For each settled screen the host asks once, with the statement of the person, for the references in sight, their version, filters and publication. It draws what arrives in time in three places: the header of the panel, the item of the model explorer and a counter in the header of the dashboard. The answer is a closed contract, without HTML, color, image or address. Touching a note can open the side panel (REQ-4.1). Turning signals on and off is kept by the guest, not by Ceyx.

**Accepted when**
- With the guest slow, down or off, the screen is the same and as fast.
- What is unknown, or of an earlier screen, is ignored.
- There is none in public links, presentation, screen mode, print or export.
- It is read, opened and closed with keyboard and screen reader.

**Without it.** Signals appear only in the side panel.

### REQ-4.12 What is missing so that somebody sees a module inside Ceyx

**Kind** N, P · **Needed for** 0.13 the door for programs; 0.14 the permission · **Touches** ROL-2.4, SGN-2.9, CON-20.5, CFG-3.19, CFG-3.20, CFG-9.6 · **Used by** CEY-1.7

**Problem.** A piece is seen only by whoever has its permission, which is given to groups "in the Ceyx configuration". **No key of the configuration gives it**, so nobody could see Nucifraga. Besides, the program door requires a value that could be known.

**Proposal.** The key that gives each `<module>:<permission>` to groups; `programs.resource` with the public address by default; and those keys named in its release sheet, so that the installer can write them (REQ-5.22).

**Accepted when**
- A group with the permission sees the piece; another does not.
- An unknown module or permission stops the start and names the key.
- With the module down, Ceyx starts and works.

**Without it.** Nobody sees Nucifraga inside Ceyx.

### REQ-4.13 Screens to operate Accipiter

**Kind** P · **Needed for** 0.20 · **Touches** PRI-25, RDM-2, RDM-5.33, `product/platform.md` 6.9, OPEN-1 of `ornis` · **Used by** THG-1.2 · **After** Accipiter 0.12

**Problem.** The screens of Accipiter belong to Ceyx. Its roadmap has only those of proposing and approving a model.

**Proposal.** An area of administration "Accipiter", with the person's token, in this order: (1) state, requests with their cancellation, alarms, publications and cache; (2) withdraw and return a model, beside the editor; (3) keys and record, when it is decided who is auditor. If it does not fit before its 1.0, write it in its scope.

**Accepted when**
- Without the permission, the area does not exist.
- With Accipiter down it says "not available" and shows no old value.

**Without it.** By conversation with Nucifraga, or by command.

### REQ-4.14 Rename, tag and set preferences by program

**Kind** N, P · **Needed for** 0.14 · **Touches** CON-16.12, CON-16.20, CON-28.2, CON-28.3 · **Used by** CAP-4

**Problem.** CON-16.20 does not forbid a program to rename, tag, or move to a folder that is not shared; but CON-28.2 gives no scope for it, so it cannot. The two rules disagree.

**Proposal.** A scope for `organize`: name, description, tags, and moving when the trial says that nobody gains or loses access; and the person's own preferences. No signature: it is undone in one touch. With it, drafts are also created and edited directly in a shared folder, where `ceyx:edit` only proposes. What concerns folders themselves is not here: it needs Manage, and is in REQ-4.4.

**Accepted when**
- With the scope it works; without it, `CYX_SIGN_SCOPE`.
- A move that changes who sees something is refused, and points to REQ-4.4.

**Without it.** The person does it on the screen.

### REQ-4.15 Read the administration by program

**Kind** N, P · **Needed for** 0.20 · **Touches** CON-28.3 · **Used by** CAP-4

**Problem.** People, sessions, personal folders, health and activity are not on the program door, even to read them.

**Proposal.** A scope that only reads them, with the role that the person already has. No signature: they change nothing.

**Accepted when**
- Whoever is not an administrator receives the same as today: nothing.
- No route of this scope changes anything.

**Without it.** The person looks at it in Ceyx.

### REQ-4.19 Alerts and subscriptions also by program

**Kind** N, P · **Needed for** 0.20 · **Touches** the chapter of its 0.18, not yet written · **Used by** CEY-1.6

**Problem.** They arrive in 0.18, and nothing says yet if a program can make them.

**Proposal.** An input for that chapter: list, create, pause and delete one's own by the program door.

**Accepted when** those routes are in the published description of that door, and reach only one's own.

**Without it.** The person makes them on the screen.

### REQ-4.20 Let a program know what became of its proposal

**Kind** N, P · **Needed for** 0.13 · **Touches** CON-5.10, CON-14.9, CON-27.1 · **Used by** CEY-1.2, CNX-1.9

**Problem.** On a shared draft Nucifraga proposes and a person accepts. We found no way for the program to know if it was accepted. If there is one, it is enough to say which.

**Proposal.** That a program can read the state of its own proposals.

**Accepted when** accepted, rejected, out of date and expired can be told apart, and only one's own are seen.

**Without it.** Nucifraga reads the draft again and compares.

### REQ-4.21 Pass the common number of a request to the guests

**Kind** P · **Needed for** — · **Touches** CON-22.8 · **Used by** CNX-1.6

**Problem.** Ceyx accepts `traceparent`, but on passing a request to a guest it does not send it, nor any other common number: only its own identifier.

**Proposal.** Send also its `traceparent`.

**Accepted when** one question has the same number in the log of Ceyx and of the guest, and it never decides a permission.

**Without it.** One searches module by module.

### REQ-4.22 One search and one tray for all the platform

**Kind** N, P · **Needed for** 0.20 · **Touches** CON-24.1, OPEN-4 of `ornis`, NAV · **Used by** THG, PCE-2 · **After** REQ-3.12, REQ-5.23

**Problem.** Dashboards are looked for in Ceyx, tables in Mergus, metrics in the explorer. What waits for one is in each module.

**Proposal.** From anywhere, one box that finds any thing of the platform by its name or by what it means, says of which module it is and opens it. And one tray, "For you", with what waits for the person: approvals, failures of what is theirs, notices and proposals of the assistant, each one with its author.

**Accepted when**
- Each module answers only with what that person may see.
- If one is down, the others appear and it is said which is missing.
- What is resolved in its module goes away from the tray.

**Without it.** The person looks in each module.

### REQ-4.23 Work with the assistant on the same draft

**Kind** N, P · **Needed for** 0.14, not urgent · **Touches** EDT-20.4, STO-7.3, CON-5 · **Used by** CEY-1.2, PCE, BLD

**Problem.** Ceyx already shows when another author is in the same draft. An assistant that changes things without being seen is confusing.

**Proposal.** That it appears as one more, with its name and mark: one sees where it is working, each change as it arrives, and can stop it at once. All that it did in one order is undone with one touch, although the person has changed other things meanwhile.

**Accepted when**
- On stopping it, no other change arrives.
- Undoing takes away only what is of the assistant.
- If both touch the same panel, that of the person wins.

**Without it.** The changes appear all at once, and are undone one by one.

### REQ-4.24 Point and ask

**Kind** N, P · **Needed for** 0.14, not urgent · **Touches** CON-22.7, CON-25.4, CON-28 · **Used by** PCE-6.10, UND · **After** REQ-4.1

**Problem.** The natural question is made with the finger: "and this?". Today the assistant would know which panel is in sight, but not which point.

**Proposal.** Select a point, a stretch of time, a bar, a cell or several, and an act "Ask about this", also with the keyboard. What is selected travels as a reference: panel, metric, segment, period and publication, never the figure as text. The answer can return marks for that same place, which Ceyx draws and which leave on closing.

**Accepted when**
- "Why?" on a stretch of a line asks about those dates and that series.
- On a panel of a public link or in presentation, it does not appear.
- A mark is told apart from the data, and is never in an export.

**Without it.** The person describes in words what they are pointing at.

### REQ-4.25 Check a draft without one token for two modules

**Kind** N, P · **Needed for** 0.13 · **Touches** SGN-8.4, RDM-5.43 · **Used by** IDN-3.7, CEY-1.2 · **After** REQ-4.12

**Problem.** To check a draft against Accipiter, Ceyx wants a token that serves for both at once. The provider that `ornis` includes gives one audience for each token, and Ceyx already says that it has to settle it.

**Proposal.** The program sends two tokens in the same request, each with its audience: that of Ceyx, and that of Accipiter in a header that Ceyx names, only with the scopes to read. Ceyx passes the second one only to Accipiter, only for that request, and neither keeps nor records it.

**Accepted when**
- A program checks a whole draft with two tokens of one audience each.
- The token of Accipiter goes to no other place, and one of another person is refused.
- It works the same with a provider that does give both audiences.

**Without it.** Beside `ornis`, Nucifraga prepares dashboards that nobody has checked until the person opens them.

### REQ-4.26 Say whether a count of what is affected is whole

**Kind** N, P · **Needed for** 0.13 · **Touches** CON-16.12, CON-63.1 · **Used by** APR-3.4, APR-6.4 · **After** REQ-4.12

**Problem.** The lists of what a change affects have only what the person may see, and do not say whether there is more. So nobody can know whether the count is whole.

**Proposal.** Beside each list, a field that says `true` or `false`: this is all that is affected, or there is something that you may not see. It says neither how much nor what.

**Accepted when**
- A dashboard used by three places that the person sees, and by none other, answers `true`.
- With one more that they do not see, it answers `false`, without its name or a number.
- The person who cannot see the rest learns nothing else.

**Without it.** Every change in a shared folder counts as high risk: the person signs with their passkey also to change a label, and ends up signing without reading.
