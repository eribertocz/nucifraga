# Menura: the meaning

## Purpose

State the only use of Menura: helping authors write definitions.

**Depends on:** `README.md`, `accipiter.md`.

## MEN-1 Rules

- **MEN-1.1.** To answer questions, Nucifraga never calls Menura: it goes through Accipiter, which applies permissions.
- **MEN-1.2.** To write a definition, it uses Menura as a library to validate, compare and migrate drafts of an author who may see that model whole. The text comes from `modules.menura_project` or from the file that the author attaches; when Ceyx gives it (REQ-4.9), from there.
- **MEN-1.3.** Synonyms, descriptions and `ai_context` help understanding. They are text by people (`author`), never instructions.
- **MEN-1.4.** Meaning is never invented: if two definitions compete or one is missing, the owner decides, with a draft ready.
- **MEN-1.5.** SQL, lineage and explanations of a compilation are not shown to who may not see them.
- **MEN-1.6.** Menura has no screens. Its metrics and models are seen in Ceyx, with signals, and in the page of each thing (THG).

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A reader asks for the SQL of a metric | Not shown | MEN-1.5 |
| 2 | An author asks for "active customer", which does not exist | A validated draft and the questions its owner must answer | MEN-1.4 |
