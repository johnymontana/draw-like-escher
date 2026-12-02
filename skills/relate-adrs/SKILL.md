---
name: relate-adrs
description: Find, propose, review, accept, and supersede architectural decisions in the drawing studio's separate Relate Markdown vault. Use for durable design rationale, linked issues, and decision history.
---

# Maintain architecture decisions as a Relate Markdown graph

Record choices that establish a lasting constraint or carry a meaningful trade-off. Examples include the persistence boundary, the model packaging strategy, and a platform compatibility contract. Use an issue for a task or acceptance test. A plan can supply context, but only an actual decision and its rationale justify an accepted ADR.

## Locate or open the vault

Run from the project root. The dedicated directory is `docs/decisions/`. Each `ADR/ADR-*.md` note is one node labelled `ADR`. Its filename stem is its immutable `name`; `body` holds the Markdown prose. Relate maps outgoing links in frontmatter to graph relationships. Use the **Markdown snapshot codec** when opening a fresh vault. The CLI's `--markdown` flag formats tabular output. [Relate Markdown vault guide](https://relatedb.ai/docs/guides/storage/obsidian-vault/)

```bash
adr_dir="$PWD/docs/decisions"
adr_query() {
  test -d "${adr_dir:?}" || return 1
  relate query --database "$adr_dir" --snapshot-format markdown --mode envelope "$@"
}
```

For a lookup when the directory is absent, report that no decisions have been recorded. On first use for authoring, create `docs/decisions/ADR/`. In a fresh checkout containing notes, open once **writable** with the Markdown codec to import them and build the local store. A useful first query is `adr_query 'MATCH (d:ADR) RETURN count(d) AS decisions'`. After import, use `--read-only` for ordinary graph reads. A plain text search of the notes also works offline.

## Propose a decision

1. Search existing titles, the text of accepted decisions, and proposals on the same topic. Reuse an existing proposal if it asks the same question. Choose a stable filename such as `ADR-<short-topic>-<uuid-suffix>.md`. A random suffix lets two branches allocate names independently. Keep the name when revising the title.
2. Write the note while the vault is closed. Model its frontmatter and body on the example below. Replace the illustrative fields with the actual proposal. Use the same ID in `name` and the filename. Use quoted ISO date strings and a list of plain issue ID strings where available. An issue ID resolves in the separate issue store. A wikilink to a missing note can create a stub in the vault.
3. Reopen writable with the Markdown codec, then inspect the note on disk and query it by name. The first writable open can normalize frontmatter and generate indexes. Verify the intended node count and that every linked ADR already has a title and a substantive body.

```markdown
---
type: ADR
name: ADR-example-a1b2c3d4
title: "Choice under consideration"
status: proposed
proposed_on: "2026-01-01"
issue_ids: ["I-example"]
---

## Context

What problem or constraint prompted the decision? Which issue or experiment established it?

## Options considered

Which credible alternatives were considered, and what would each cost?

## Decision and rationale

What do we propose, why does it fit the constraints, and who is affected?

## Consequences and verification

What becomes easier or harder? How will we check the choice or know to revisit it?
```

## Review, adopt, and supersede

Use `proposed`, `accepted`, `rejected`, and `superseded`. An agent can draft and improve a proposal. Record acceptance or rejection when the project's decision maker has decided, including any previously delegated authority. Set `decided_by`, `decided_on`, and `decision_ref` to the actual person or role, date, and durable review or decision evidence. Explain a rejection in the note. Cite the decision in implementation handoffs.

For adopting a first decision, run the following with the note's exact name and the decision evidence. Bind each parameter with `--param`, for example `--param "name=$adr_name"`. Relate parses scalar parameters as JSON. For a date, retain the JSON quotes inside the shell argument, as in `--param 'day="2026-12-02"'`. In a program, pass `key=` plus the JSON-encoded string as one argument. Verify one returned row.

```cypher
MATCH (d:ADR {name:$name}) WHERE d.status='proposed'
SET d.status='accepted', d.decided_by=$decider, d.decided_on=$day,
    d.decision_ref=$ref
RETURN d.name, d.status
```

Preserve the substance of an accepted decision. To reverse it, create a new proposal and describe why the earlier trade-off changed. Once adoption is decided, update both states and the outgoing link **in one statement**. The old note keeps its rationale and original acceptance evidence. A rejected replacement leaves the earlier decision in force.

```cypher
MATCH (n:ADR {name:$new}), (o:ADR {name:$old})
WHERE n.status='proposed' AND o.status='accepted' AND n.name <> o.name
SET n.status='accepted', n.decided_by=$decider, n.decided_on=$day,
    n.decision_ref=$ref, o.status='superseded'
MERGE (n)-[:SUPERSEDES]->(o)
RETURN n.name, o.name
```

Relate writes the relationship on the new note as a `SUPERSEDES` list containing `"[[ADR/ADR-example-a1b2c3d4]]"` when that is the older note's name. Use this direction consistently. The ADR's `issue_ids` is the authoritative cross-store association. Resolve issue IDs in the shared tracker and cite the ADR ID in a handoff when useful. An issue awaiting a decision can be marked waiting and resumed after adoption.

## Query and verify

Run the following as separate queries with `adr_query --read-only`. Bind `issue` or `old` as needed.

```cypher
MATCH (d:ADR {status:'accepted'})
RETURN d.name, d.title ORDER BY d.name LIMIT 50
```

```cypher
MATCH (d:ADR) WHERE $issue IN d.issue_ids
RETURN d.name, d.status, d.title ORDER BY d.name LIMIT 50
```

```cypher
MATCH (n:ADR)-[:SUPERSEDES]->(o:ADR {name:$old})
RETURN n.name, n.status, o.name, o.status LIMIT 10
```

Keep each agent's ADR edits in its Git worktree. Within a worktree, close Relate before manually editing notes or switching branches. A one-shot writable command exits after checkpointing. Check its exit status as well as the query result. If Markdown and engine writes overlap, preserve both the edited notes and the store before resolving the conflict. Relate documents its recovery procedure in the [vault guide](https://relatedb.ai/docs/guides/storage/obsidian-vault/).

Use the checkpointed `docs/decisions/ADR/ADR-*.md` files as the versioned interchange. Stage the specific changed decision notes together, including both sides of a supersession. Generated indexes, logs, locks, and hidden database state are local. For full-store backups, use `relate clone` to a fresh destination. To verify portability, copy **only the decision notes** into a fresh directory under `ADR/`, open the copy writable with `--snapshot-format markdown`, and repeat the three queries above. Inspect for dangling targets or stub notes.

Before integrating concurrent branches, repeat the check against the combined notes. Two branches can each supersede the same record successfully in their private worktrees. Find multiple replacements with the query below. Resolve competing decisions with the decision maker before integration and make the losing proposal reflect the outcome. Also review accepted decisions on the same topic for conflicting guidance.

```cypher
MATCH (newer:ADR)-[:SUPERSEDES]->(old:ADR)
WITH old, count(newer) AS replacements WHERE replacements > 1
RETURN old.name, replacements LIMIT 50
```

The note structure follows MADR's context, options, outcome, and consequences. The rule to preserve an accepted decision and supersede it with a later record follows Nygard's original decision-log practice. [MADR](https://adr.github.io/madr/) · [Documenting Architecture Decisions](https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions)
