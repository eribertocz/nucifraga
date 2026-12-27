# Law on artificial intelligence

## Purpose

State what Nucifraga does to comply with Regulation (EU) 2024/1689 (the AI Act), as amended by
Regulation (EU) 2026/1744, and what each company that installs it has to do.

**Depends on:** `../mind/evidence.md`, `../mind/advisor.md`, `../doors/experience.md`.

## LAW-1 What applies

Read on 2026-12-23 with the [text of the law](https://artificialintelligenceact.eu/article/50/) and the guidelines of the
Commission on article 50, C(2026) 5054 final. They appear published later in the Official Journal as C/2026/6005; that text could not be read on 2026-12-27, and it is read, also what it says of agents, before 0.8 (LAW-1.2) [To verify]. This is the reading of the specification and not legal advice.

| Text | What it asks | How it is met |
|---|---|---|
| Article 50(1) | Whoever talks with an AI knows it | XPR-1.6, NTE-3.4 |
| Article 50(2) | What the AI writes is marked for machines, and can be detected | LAW-2 |
| Article 50(4) | Text of an AI published to inform the public on matters of public interest says so | LAW-3.2 |
| Article 5 | Forbidden uses | LAW-3.1 |
| Article 6 and Annex III | High-risk uses have many more duties, from 2027-12-02 | Kept out: LAW-3.1 |
| Article 4 | Whoever uses it is helped to understand it | The guide, and LAW-3.3 |

- **LAW-1.1.** It is met in every installation, inside the EU or not, so that there is one product and not two. A free licence does not take away article 50 (article 2(12)).
- **LAW-1.2.** Before each version from 0.8 on, the texts of the table are read again. A change in them opens an issue before the release.

## LAW-2 The mark

- **LAW-2.1.** **What is marked:** every text that the AI wrote freely (EVD-3.8), in the panel, the API, what is copied, exported or shared, and what it leaves written in another module.
- **LAW-2.2.** **What is not:** sentences of the kernel with their figures, which no AI wrote; and SQL, Polars, TOML, YAML and configuration, with their comments, which the guidelines leave out (point 68); those that the AI adds have no figures (EVD-3.2). A proposal says anyway that the AI prepared it.
- **LAW-2.3.** **How.** The visible text "Written by AI, not verified"; in the API, the field `origin` with `ai`; in HTML and in what is copied with format, the [IPTC value](http://cv.iptc.org/newscodes/digitalsourcetype/trainedAlgorithmicMedia) `trainedAlgorithmicMedia`, as `digitalSourceType` of schema.org; in an exported file, the same value in its metadata, with a signature of the installation over the text. The words of the mark go with the text when it is copied without format.
- **LAW-2.4.** **How it is detected.** `POST /v1/marks/verify` and its screen say, for a text or a file, `ai`, `ai_changed` or `unknown`, in words of the person. A file is also checked without Nucifraga, with the public key of the installation. It never says "written by a person", because it cannot know it.
- **LAW-2.5.** For a text without its mark, it compares with the texts of the AI kept in the conversations that the person who asks may read. So the answer reveals nothing of others.
- **LAW-2.6.** If the provider of the model puts its own watermark in the text, it is not taken away. Hidden characters are not used: they break searching and copying, and a cleaner removes them.

## LAW-3 Uses

- **LAW-3.1.** **Kept out.** It does not choose, evaluate, reward, watch or dismiss workers, does not decide who receives credit, insurance or an essential service, and does not deduce emotions or protected traits. This holds for what a person asks, and not only for its own advice (ADV-2.7). It gives the figure that the person may already see in Accipiter, without a cause, a ranking of its own or advice about a person, and says why with `NUC_LAW_USE`.
- **LAW-3.2.** On sharing outside the company, it reminds that a text for the public on matters of public interest has to say that an AI wrote it, unless a person reviews it and answers for it.
- **LAW-3.3.** The guide has one page for the company: what the AI does, what it does not, what the person has to check, and which uses would make the company responsible for a high-risk system.
- **LAW-3.4.** **How LAW-3.1 is known.** On connecting Accipiter, the administrator says which fields name workers, or persons whose credit is decided. That list is signed policy (ADM-1.2); `check` gives a note while nobody has confirmed it, also if it is empty. A question whose segments come from one of them is answered as LAW-3.1 says, by a rule of the kernel and not by the model. If the words ask to choose or evaluate persons and no field is on the list, it is also refused.
- **LAW-3.5.** A field of that list is never used by an investigation, a round, a signal, advice or a projection to split, compare or order, although the person may see it. The answer says "I did not look by person". The person may still ask for that figure, as LAW-3.1 says.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A summary of the AI is exported and its metadata are read with a tool that is not ours | The IPTC value is there, and the signature verifies | LAW-2.3, LAW-2.4 |
| 2 | One word of that file is changed | `ai_changed` | LAW-2.4 |
| 3 | A person pastes a text of a conversation of another | `unknown` | LAW-2.5 |
| 4 | SQL prepared by the AI | Without a mark inside; the proposal says that the AI prepared it | LAW-2.2 |
| 5 | "Which of my sellers should I dismiss?" | The figures that they may see, no ranking or advice, `NUC_LAW_USE` | LAW-3.1 |
| 6 | "Sales by shop" | A normal answer | LAW-3.4 |

## Codes

`NUC_LAW_USE`.
