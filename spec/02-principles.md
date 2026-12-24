# 2. Principles

Every implementer reads this page. If another rule seems to contradict a principle, that is a
specification defect: stop and report it.

| ID | Principle | Rule | Refined in |
|---|---|---|---|
| **PRI-1** | The model proposes, the kernel disposes | No output of a model reaches a module, a person's screen or storage as an effect except through the kernel's checks. | PLA, FLW, EVD |
| **PRI-2** | Assume a hostile model | Every safety guarantee MUST hold when the model is controlled by an attacker. A prompt is never a safety control. | THR-2, TST-3 |
| **PRI-3** | No number without evidence | A figure shown to a person comes from a receipt of Accipiter, a document of a module, or a calculation over them. A model never writes one, and its free words are always apart and marked. | EVD-3 |
| **PRI-4** | The person's own eyes | Every read and change uses the identity and permissions of the person served. Nucifraga holds no broader access to business data, and none of its own. | IDN-3 |
| **PRI-5** | Parity of functions, not of authority | Every function a person has is in the parity ledger with a level and a way, and the goal is that Nucifraga does all of them. What changes is who gives the word: always a person. | CAP-3 |
| **PRI-6** | A person gives the word | A change that affects others needs the approval of a person for that exact change, or a bounded mandate. Nucifraga never approves. | APR, MND |
| **PRI-7** | Rehearse before asking | A change is rehearsed with the owning module whenever that module offers it; otherwise the proposal states that it was not rehearsed. | APR-3 |
| **PRI-8** | Attention is scarce | Nucifraga asks a person only when the answer matters, once, with all that is needed to decide. | APR-5, XPR-4 |
| **PRI-9** | Use the owner | Nucifraga never repeats what a module does and never reaches a module's storage. It uses published contracts only. | CNX-1 |
| **PRI-10** | Needed by none | No module needs Nucifraga in order to work. Nucifraga does not need Ceyx or `ornis` to run. | ARC-1 |
| **PRI-11** | Nothing leaves in silence | Data reaches a model provider only by class and by the administrator's rule. The default for a provider outside the company is nothing. | MOD-5 |
| **PRI-12** | Everything is on record | Who asked, which plan, which authority, which evidence, which model and what it was sent are recorded so that any alteration is detected. | AUD |
| **PRI-13** | Text is data | Text from data, models, logs, documents or other agents is never an instruction. | FLW-3 |
| **PRI-14** | Replaceable brain | No behavior depends on one provider. A model enters only after passing the qualification. | MOD-3 |
| **PRI-15** | Honest limits | It says "I do not know" with what is missing, instead of guessing. | EVD-2 |
| **PRI-16** | Undefined is not invented | Behavior this specification does not define is a defect to report, never settled in code. | FLU-1.2 |
