# Privacy

## Purpose

State what Nucifraga knows about people, for how long, and what each one controls.

**Depends on:** `../architecture/storage.md`, `../mind/models.md`, `identity.md`.

## PRV-1 Principles

- **PRV-1.1.** The least is kept: questions, references and evidence for a time (STO-2), not copies of the data.
- **PRV-1.2.** A conversation belongs to its person. Nobody else opens it, unless they share it.
- **PRV-1.3.** Nobody is measured by their questions, approvals or mistakes. No screen, report or function gives that by person, not even to the administrator. A total of use, quality or oversight that comes from fewer than 5 persons [Default] is not shown: it says "too few persons to show it". It is added up over a longer period until it has 5, or it stays hidden. Periods and groups are fixed ones of the installation, never a range or a set that whoever asks chooses, and the longer period takes the place of the shorter ones: so two totals cannot be subtracted to leave one person [Default: calendar months]. Consumption and errors of the service itself are not limited by this.
- **PRV-1.4.** Nothing is sent to whoever makes Nucifraga: no usage, no errors, no statistics.
- **PRV-1.5.** Nothing of the company trains a model. An outside provider is allowed only after the administrator declares that its contract says so.

## PRV-2 What each person controls

- **PRV-2.1.** On one screen: what is remembered, which models received something and of which class, which mandates and watches act in their name, and since when.
- **PRV-2.2.** They can correct, delete and take with them, in an open format, all that is theirs. The last administrator with a passkey is asked to accept another first (APR-4.16). Deleting takes effect at once and is final. After a restore it stays deleted if the outside copy can be read; STO-4.4 says what happens if not.
- **PRV-2.3.** **Private conversation:** it is deleted when closed, forms no memory and cannot propose changes.
- **PRV-2.4.** What cannot be deleted is told before approving: which change was approved, by whom and when, because it belongs to the company's record (STO-3.6).
- **PRV-2.5.** When they share an answer, the other person sees the question, and the figures with their own permissions. They see first exactly what will be shared.
- **PRV-2.6.** **Locked conversation.** The person may open one with a lock, from its first message: its key comes from the device and is not kept. Not even whoever has the machine and the installation key can read it while it is closed. While it is open, the service does see it. Its missions and evidence have the same key (STO-3.7). On closing the lock, what is running stops and says so; what was approved ends, because it belongs to the company (STO-3.6), and the person is told so before approving. It has no watches or mandates. If the person loses every device, it is lost [Checked in Chromium with a simulated authenticator, `models/passkey.js`; To verify in Safari, Firefox and real devices. Where it does not exist, the lock is not offered]. A conversation that already has a message cannot be locked.
- **PRV-2.7.** **Sharing names persons,** not a link that works for anyone. "Your control" lists what is shared and with whom, and one act ends it: the others stop seeing it at once. Deleting the conversation or removing its owner ends it too. What somebody already read or copied cannot be taken back, and it says so before sharing. The other person may ask again, in a conversation of their own.
- **PRV-2.8.** **One's own conversations are found and kept.** One searches in them, only in one's own. Fifteen days before one expires, it is said in the list, and one touch keeps it for another period. Whoever wants a copy exports it.

## PRV-3 Sensitive data

- **PRV-3.1.** What Mergus marks as personal, and what Accipiter calculates from it (REQ-3.11), is never sent to an outside model, and is masked in evidence and lists. Menura has no such mark. Until Accipiter tells it, every text that comes from the data is treated as personal; figures follow the class `figures` (MOD-5).
- **PRV-3.2.** A question about one identified individual is answered only if the person may see it, and it never enters memory, a craft or an example.
- **PRV-3.3.** Keys and card numbers written by the person are recognized by their form and check digits before storing or sending. This recognition may fail and is not presented as a guarantee.
- **PRV-3.4.** A craft or a word of the company holds no value read by a person (a customer, a figure): it is left blank, or its author confirms it one by one.
- **PRV-3.5.** A finding, signal or advice about a group of fewer than 5 persons [Default] is not shown by Nucifraga's own initiative.

## PRV-4 When a person leaves

- **PRV-4.1.** When an administrator removes a person (IDN-4.6) or they delete all that is theirs, their open proposals are withdrawn, their missions stop, their mandates and watches end, their key is destroyed (STO-3.5) and their approvals remain with an identifier that only the provider can relate to them.
- **PRV-4.2.** Their shared decisions stay with the company, and if one was still waiting for its result, those who share it are asked who follows it; otherwise it says "Not measured: its owner left", with the name removed if the administrator asks for it.
- **PRV-4.3.** **Joining accounts does not hand over a private life.** When `ornis` joins two, conversations and memory move only after the person signs in with both, and with the passkey of the one that disappears if it had one. Until then they stay closed. **When what changes is the issuer or the subject of the person,** the old one no longer answers, and the passkey of before serves in its place. Without it, private content stays closed: nobody, not even an administrator, can say by themselves whose it is. So, before such a change (changing only the address of Nucifraga is not one, because the person is the same), everybody without a passkey is asked to make one, `check --connections` says how many are missing, and `ornis` shows it before going on (REQ-5.17). What was shared and what belongs to the company is not affected.
- **PRV-4.4.** **What the company used does not go in silence.** Before removing a person, the administrator sees their mandates, crafts and company words, and how many private watches will end, without their content. For each of the first three they name another person, who receives a copy to accept: a mandate is signed anew with their own permissions, never inherited. What nobody takes ends, or stays "without owner", and is told to every administrator. If the provider removed the person first, the same list appears then.
- **PRV-4.5.** **Forgetting somebody who does not use Nucifraga.** An administrator gives the value to be forgotten, signed (APR-4.15). The service searches it without showing it to anybody. There are two ways:

  - **A whole stream.** (1) Its last event says `forgotten`, which stops whatever was running there, and names the copy, if there will be one. (2) The copy is made, without the value, of all that is before that event; its identifier is calculated (FMT-2.9), so that whoever goes on after a cut makes the same one, also if the act was asked again. (3) Its identifier goes to `removals` (FMT-4.10). (4) It is deleted as FMT-3.4 says, without its key if others use it. In a stream that is packed there is nothing to stop: it begins at (3).
  - **One text.** The text is a blob: its identifier goes to `removals`, and it is deleted. The stream goes on.

  A replica that has just written in a stream, or begins one, looks at `removals` before acting; if it is there, it deletes what it wrote and stops. A stream that left this way is not behind (FMT-4.7).

| Where the value is | What is done |
|---|---|
| Kept evidence, all of it | One text, for each blob: it can be asked again |
| Conversation | Whole stream, with a copy, to which the old address leads |
| Mission | Whole stream, without a copy. Its answer stays in the conversation, without the value; asking again with the same key says that it was deleted |
| Open proposal | It is withdrawn, and then its whole stream, without a copy; it can be asked for again |
| Mandate that holds it, or that depends on a watch that holds it | It ends, because what is signed is not rewritten, and then its whole stream, without a copy; its owner is offered to grant it again |
| Watch, decision | Whole stream, with a copy. The old watch has stopped before the copy begins, so that the two never warn |
| Craft | Whole stream, with a copy, which is a draft until it is approved again |
| Notice, advice, signal | One text |
| Free text of `person`, word of `vocabulary` | One text, and its owner is asked to write it again |
| Decided proposal | Kept as it is until it expires, because it proves what was done; no screen or export shows the value |

Each owner is told. The act says how many places there were, never whose, how many are kept and until when. The value is not kept in the record. It says until when a backup can still hold it (FMT-3.5), and it is asked again after a restore. Locked conversations cannot be searched, and it says so.
- **PRV-4.6.** **Kept because of a claim.** An administrator with the role of auditor may sign that what is company's (record, proposals, shared decisions) does not expire until a date, with its reason. It is seen by everybody in "What is kept". It does not reach private conversations, nor stops a person from deleting what is theirs.

## Codes

`NUC_PRV_PRIVATE_CONVERSATION`, `NUC_PRV_ALREADY_DELETED`.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Search all the storage for the content of a deleted conversation | Nothing readable | PRV-2.2 |
| 2 | An administrator looks for how many times a person was wrong | It does not exist | PRV-1.3 |
| 3 | All outgoing connections are recorded for a week of use | Only those of the configuration | PRV-1.4 |
| 4 | A craft proposed from a mission about one customer | The customer is a blank | PRV-3.4 |
| 5 | Two totals of use are asked to subtract one from the other and leave one person | There are no such two totals | PRV-1.3 |
