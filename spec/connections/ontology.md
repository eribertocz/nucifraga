# Ontology (Apache Ossie)

## Purpose

Reserve the place for the ontology so that adding it later changes nothing that works.

**Depends on:** `accipiter.md`, `menura.md`.

## ONT-1 Who does what

- **ONT-1.1.** Menura compiles the ontology and Accipiter serves and executes it. Nucifraga uses it; it keeps no copy, engine or graph of its own.
- **ONT-1.2.** It is one more optional connection. Without it everything works; with it, understanding improves.

## ONT-2 What it will give

- **ONT-2.1.** Concepts and relations become candidates of a reading (UND-1.3), before the catalog: "customers with late orders" is resolved by relations and not by guessing.
- **ONT-2.2.** The sentences of the ontology are used to explain a reading to the person.
- **ONT-2.3.** Relations suggest where to look for a cause. A relation between concepts is never evidence of a cause.
- **ONT-2.4.** The map (MAP-1.1) and the vocabulary keep a place for a concept from the first version.
- **ONT-2.5.** It is added only when Accipiter serves it in a released version. The format is not fixed before Ossie releases it.

## ONT-3 Actions on the business

- **ONT-3.1.** Writing into other systems of the company, such as approving an order in an ERP, is outside this specification. It would need a module that owns that work, with its permissions and its record, and a decision of the maintainer.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The ontology is disabled | Every mission works as before | ONT-1.2 |
| 2 | Permission is lost on a field that a concept needs | The concept disappears for that person | ONT-1.1 |
