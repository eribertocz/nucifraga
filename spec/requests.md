# What Nucifraga would improve in each module

## Purpose

List what is missing or could be better in each module, found while designing the connections. They
are proposals: each module decides. Each was compared with the module's current specification, so as
not to ask for what exists: repeated changes, retries of temporary failures, owner and state of a
metric, common names in Ceyx and Mergus, pieces of other modules in the
frame of Mergus (MG-REQ-1407, and Nucifraga by name in its 1.2) and all the errors at once in Menura
(E0-1) were taken off for that reason. The numbers that are missing (1.5, 2.1, 2.5, 3.4, 3.7) were withdrawn. Reviewed against the five repositories as they were on 2026-12-23. None has been sent; the maintainer approves each one first.

Kind: **N**, Nucifraga needs it for a function of its own; **P**, it improves the platform even
without Nucifraga. Without any of them, the last column is what happens.

**How they are sent.** They stay here until the specification is complete. Then the maintainer reviews
them and, once approved, one issue is opened for each in the repository of its module. None before.

## REQ-1 Mergus

| # | Proposal | Kind | Why | Without it |
|---|---|---|---|---|
| **REQ-1.1** | Bring forward the server mode with sign-in (today 1.4: people from other machines), and let it serve also a program that acts for a person | N, P | 1.1 serves only the server of Ceyx; before 1.4 its door is only of the same computer | Nucifraga diagnoses, but a person runs every command |
| **REQ-1.2** | In that server mode, apply per person what the host or the provider decides, also outside Ceyx. Mergus keeps having no users of its own (MG-REQ-1410), but this changes its MG-REQ-1410.2, which leaves restricting to the host | N, P | Outside a host, whoever enters sees and does everything | Only authors and administrators see the operation, and Nucifraga changes nothing in Mergus outside one computer |
| **REQ-1.3** | Extend its signed alert to publications and ended loads. Today it covers failures, freshness, volume, duration, the brake and what was resolved (MG-REQ-1124) | N, P | `published` exists only in its local stream. Today one looks again and again | Later warnings, more work for storage |
| **REQ-1.4** | Adopt the contract of dependencies of the model that Menura already publishes (since its 1.2.0), of which MG-REQ-1423.2 depends, and give its result also in `review --json` | P | The roadmap of Mergus still calls it "to be specified". Whoever reviews from a program or the CI sees only tables | Nucifraga joins it; the dashboards are told by Ceyx |
| **REQ-1.6** | Offer in its door the administration that today is only a command: backup, restore, migrate, upgrade, `forget`, keeping and changing secrets, and Python environment. Its door already receives one secret, that of a source being connected | N, P | Parity, and administering without a terminal | Those functions are explained and the person runs them |
| **REQ-1.7** | For code not yet reviewed, a trial that reads only what that person may read and says in its answer that it was a trial. The rest exists or is planned: Python without network or secrets (MG-REQ-0688), closed SQL (MG-REQ-0134) and an isolated branch (MG-REQ-1208) | N, P | Today it reads with the powers of Mergus, not of the person | The person sees all the code and authorizes each trial |
| **REQ-1.8** | On one computer, give its local key to another program by an act of the person, and let them withdraw it. It changes MG-REQ-1431, where only the browser that opened it enters | N | Mergus alone with Nucifraga | Nucifraga only reads its published documents |
| **REQ-1.9** | With its 1.2, which already plans Nucifraga as a guest: how the server of Mergus proves that a request is its own; how a piece asks to open the address to sign (as REQ-4.7); and a place for signals of another module beside the name of a table, load, incident and node: it asks once per screen, and draws the data it receives with its own look and the name of its author (NTE-4). Same form as REQ-4.11. MG-REQ-1425 is respected: its own explanations keep being only its own | N, P | That the person sees, in the load itself, what else it affects and what solved it before | Signals appear only in the panel of Nucifraga |
| **REQ-1.10** | Correct what its texts say of this module: its name ("Mimus"), that it uses its commands and that it only proposes (`contracts/consumers.md`, decisions 0014 and 0015). With REQ-1.1 it also runs and promotes, always with the signature of a person | N, P | Two texts of the platform disagree, and one is a decision of the maintainer | It only proposes, as they say |

## REQ-2 Menura

| # | Proposal | Kind | Why | Without it |
|---|---|---|---|---|
| **REQ-2.2** | Detect metrics that are the same or almost the same with different names | P | It is the most common cause of two figures for one thing | Nucifraga compares results, which is slower and less certain |
| **REQ-2.3** | For each metric, say whether higher is better, in the form of Apache Ossie if it offers one. Owner and state (draft, certified, deprecated) already exist | N, P | "It improved" cannot be said without knowing which way is good | The answer says "rose" or "fell", never "improved" |
| **REQ-2.4** | Give a version to the parameters of a query, which left 1.7.0 and have none, and let a metric use them | N | To simulate with the official definition | Simulations over results already obtained, simpler |
| **REQ-2.6** | An explanation of a figure fit for anyone, without technical words or hidden details; Accipiter waits for it (DIS-8.1). It fits in the review of explanations for neighbors of its 1.10.0 | N, P | Only the technical one exists | Nucifraga writes it with what the receipt allows |
| **REQ-2.7** | Subtotals (`ROLLUP`, `CUBE`, `GROUPING SETS`) also in the wide-table form, and with them how much each segment contributes to a change. In 1.8 they are only in the form of SQL | N, P | Whoever asks without writing SQL, such as Ceyx and Nucifraga, cannot use them; and one single question gives the total and its parts at the same moment | One question for each level |

## REQ-3 Accipiter

| # | Proposal | Kind | Why | Without it |
|---|---|---|---|---|
| **REQ-3.1** | A common test: a token of `ornis`'s provider that names Nucifraga (`act`, `client_id` or `azp`) is accepted and recorded. The rule exists (IDN-8.1); the proof with the real provider is missing | N | It is the base of everything | It is not known until the first installation |
| **REQ-3.2** | Serve what REQ-2.7 adds. The meaning is of Menura, because Accipiter has none of its own (PRI-5) | N, P | It is faster and more exact next to the data; Ceyx would use it too | Nucifraga does it with many questions and spends the person's quota |
| **REQ-3.3** | A stream that the client opens, with new data and new model. Not a call to an address, which its rules forbid (REC-1.6) | N, P | To stop asking whether something changed | It asks at intervals, as today |
| **REQ-3.5** | For an author, the figures before and after of a draft, with their own permissions and without registering it. Validating and comparing the draft was already asked by Ceyx (RDM-5.32) | N | To see before and after when preparing a definition | The administrator does the rehearsal, which shows differences and not values |
| **REQ-3.6** | Its administration checks the proof of approval (REQ-5.6) in its greatest acts: approve, activate, withdraw, return, and keys | N, P | Parity without depending on trust in Nucifraga | 6 functions end in its own administration |
| **REQ-3.8** | Put in the lane `agents` what comes from a program that acts for a person, by its token, although it uses the HTTP door; and correct the two texts that say that Nucifraga uses the MCP door (`doors/mcp.md`, `01-vision.md`) | N, P | Today it would go in the lane of the dashboards (LIM-2.2) and compete with them | Nucifraga limits itself (LIM-2.3) |

## REQ-4 Ceyx

| # | Proposal | Kind | Why | Without it |
|---|---|---|---|---|
| **REQ-4.1** | Tell the side panel what the person is looking at: dashboard, filters, panel. It is planned for when Nucifraga 1.0 exists, and Nucifraga needs it before: bring it forward to 0.17 or soon after | N | So that "why did this fall?" is understood. Today each side waits for the other. The maintainer already said there that the assistant is of the whole platform (platform.md 6.7) | The person has to explain it |
| **REQ-4.2** | Draw a panel of Ceyx inside an answer. Its decision D-9 already says that the charts of the assistant use its format and can be pinned; what is missing is the way for a piece to ask for it | N, P | One single way to draw figures | Answers with tables and simple figures |
| **REQ-4.3** | That the address opens also an act, such as the sheet to publish. Addresses of dashboard, tab, panel, view and version already exist | N | To hand over with one touch | The dashboard opens and the person looks for the act |
| **REQ-4.4** | **Decided by the maintainer on 2026-12-23; Ceyx has to adopt it.** Open to a program that acts for a person all that the person can do. In two steps: (a) names, tags, folders and what is done with a folder, which need only the permission to organize; (b) publish, restore, delete, recover, endorse, permissions, links, preferences, sessions and administration, always with the proof of approval of REQ-5.6. The person's own confirmation that D-9 demands is kept: it is that signature. It changes PRI-24 ("only a person publishes"), CON-5.11, CON-16.20, CON-28.2, CON-28.3, ROL-2.3, SGN-8.3, D-9 and `product/scope.md` | N, P | Parity: the person orders by conversation and authorizes | 33 functions end with a click in Ceyx |
| **REQ-4.5** | Support what `ornis` already asked (OPEN-4): lasting notices for every module, and let them include what is waiting to be approved | N, P | So that nobody checks several places | Nucifraga has its own tray |
| **REQ-4.6** | Define the text of `sub` in its statement so that issuer and subject can be read from it, or add the issuer (CON-19.5, CON-22.3) | N | To know that the person in Ceyx and in Nucifraga is the same | The person joins both once, with a code |
| **REQ-4.7** | Let a piece ask to open its own module's address, fixed in the configuration, in a new tab. The console of `ornis` inside Ceyx needs the same (ADM-1.2) | N, P | Today a piece can open no address (CON-22.9), and signing in or approving cannot happen inside a frame | The person opens the address by hand, with a code |
| **REQ-4.8** | How many times each dashboard is opened, as a total and never by person | N, P | To clean the library and improve what is used most. Today each person sees only what they opened | Nucifraga does not advise on dashboards nobody opens |
| **REQ-4.9** | In the model editor of 0.19, operations to edit a model (add a metric, change a relationship) that keep comments and order, as it has for dashboards, open to a program. Ceyx owns writing the model (PRI-26) | N, P | Rewriting a whole YAML loses what people wrote | Nucifraga changes the text with care and Menura validates it |
| **REQ-4.10** | Correct `product/platform.md` 6.7: Nucifraga uses the HTTP door of Accipiter, not its MCP door, which does not give more than 500 rows | P | Two texts of the platform disagree | — |
| **REQ-4.11** | A place for signals of a guest in the header of the panel, of the dashboard and in the items of the model explorer, with a counter in the header: a closed form of data that Ceyx draws, a time after which it is ignored, switches by level, an icon reserved for it, and the moment (filters, date, version) in the question. It needs references for a filter and for each figure of a card, which do not exist today (CON-25.4) | N, P | Useful for any module. Today a piece draws only inside its own frame (CON-20.1) | Signals appear only in the side panel |
| **REQ-4.12** | **With `ornis`.** That its installation turns on the door of Ceyx for programs (`programs.enabled`, `programs.resource`) and adds Nucifraga to `modules.manifests` when both are installed. They are not among the keys `ornis` may write | N | Without it Nucifraga cannot prepare a dashboard or appear in Ceyx, in any installation made by `ornis` | The administrator writes three keys by hand |
| **REQ-4.13** | The screens of the operation of Accipiter: requests in progress, alarms, models and approval, publications, cache, keys and audit. By PRI-25 they belong to Ceyx, and its roadmap does not have them | P | Today they can only be operated by program or command | By conversation with Nucifraga, or by command |

## REQ-5 Ornis

| # | Proposal | Kind | Why | Without it |
|---|---|---|---|---|
| **REQ-5.1** | **The first of all.** Test with Pocket ID, chosen and without a tested plan B, that Nucifraga can act for a person: a token for one chosen module, with the person's subject and that names Nucifraga; asking for more permission only when approving; and a second client for work without persons. Renewing while the person is away already passed (M10). Known limit: its token for Accipiter carries all the scopes of the role (ACS-1.8). Give the client of Nucifraga permission to renew (`offline_access`), as that of Ceyx (IDP-7.1) | N | If it fails, Nucifraga cannot start as designed | It is discovered late |
| **REQ-5.2** | In C6: every module publishes a list of its functions that a program can read | N, P | To prove parity and detect changes | The table is taken from texts, more fragile |
| **REQ-5.3** | In C6: one common name for each thing. Ceyx and Mergus use `ornis:<module>/<kind>/<id>`; Accipiter and Menura do not, and as they have no screens it is the only way to give their things a page and a signal | N, P | To follow a figure from its source to the decision | The thread is cut in some modules |
| **REQ-5.4** | One common "work number" through every module. Accipiter and Ceyx accept `traceparent`; Mergus and the relay of Ceyx to its guests do not | P | To find in minutes where something failed | One searches module by module |
| **REQ-5.5** | One switch that leaves the whole platform in only reading. Its "Pause" exists (PRC-3.1) and stops the services | P | In a serious problem, one goes on seeing the figures while nothing changes | Each module is stopped separately |
| **REQ-5.6** | A common form of "proof of approval" (FMT-2, APR-4.15), so that each module can demand and verify the person's signature before a change asked by a program, accept each call only once and never after its expiry, and obtain the public keys by the signed chain of `verify-authority`, whose first link its own administrator accepts | N, P | Then not even a compromised Nucifraga could change anything without a person | The protection depends on Nucifraga and on the scopes of its token |
| **REQ-5.7** | A door for programs that act for an administrator: state, people and roles, backups, restore, updates, pause, address, provider, growth, removal, its record, certificates, changing keys, outside copy of the seals and diagnostic report, with the proof of REQ-5.6; the same place for signals as REQ-4.11, one per section of its console, with references for its objects; it finishes the act although Nucifraga stops | N, P | Today everything is done on its console | 15 functions are explained and the person does them |
| **REQ-5.8** | In C6, state that DLV-12.1 ("no credential of a person is stored") admits the public part of a passkey used to approve, which is not a secret and does not serve to enter; and, alone on one computer, to enter | N | Without it, the strong approval contradicts the contract of the platform | Approving with a fresh sign-in only, weaker: whoever controls the provider could approve; and Nucifraga alone on one computer would not exist |
| **REQ-5.9** | Give Nucifraga what it gives Accipiter: a place outside for the seals of its record (BKP-4.1); and, after a restore, also without network, the list of removed persons that it already applies in the provider (BKP-5.6); treat its undone upgrades as those of Accipiter (UPG-1.21); use `persons remove` when a person is deleted; and, before a change that gives persons another issuer or subject, show how many persons would lose their private content because they have no passkey | N, P | So that a cut in the record or the return of a removed person is noticed | The administrator configures it by hand |
| **REQ-5.10** | Write the roles of persons also in Nucifraga (ACS-1.4 writes them in Ceyx and Accipiter), with the combined groups of auditor giving both | N | Without it nobody enters | The administrator writes them by hand |
| **REQ-5.11** | Agree what a module does after a restore. C6 asks that it answers as when the copy was made (DLV-10.2); Nucifraga starts in only reading, with approvals void, until an administrator looks at it | N, P | An approval of last week must not be executed because of a restore | It does so, and the check of `ornis` would see a difference |

## Those that matter most

- **To start:** REQ-5.1 before anything; REQ-3.1, REQ-5.8 and REQ-5.10.
- **To be in Ceyx:** REQ-4.12, without which it is not seen in any installation of `ornis`.
- **To do everything a person does:** REQ-5.6 first, then REQ-4.4, REQ-1.1 with REQ-1.6, and REQ-5.7.
- **To be comfortable:** REQ-4.7 and REQ-4.1.
