# Issue store recipes

Use an absolute `DLE_ISSUES` path shared by all agents. The shell examples use Bash. Normal commands require an existing directory. Use one invocation per guarded mutation. Pass values as parameters, especially handoff notes that contain quotes or shell syntax.

```bash
issue_query() {
  test -d "${DLE_ISSUES:?Set the shared issue store path}" || return 1
  relate query --database "$DLE_ISSUES" --mode envelope "$@"
}
```

An envelope contains `columns` and `rows`. For a single-issue mutation expect exactly one row with the intended ID. An empty result requires inspection. When showing large lists, page by stable ID. Before extending an existing schema, inspect its ontology if present, then its constraints and actual labels. In automation pass each `key=` plus its JSON-encoded value as one argument. This preserves UUIDs beginning with digits, dates, multiline text, and numeric priorities with their intended types.

## Bootstrap

Only on the designated writer host, with the agreed path set, run the following once on initial activation. This creates constraints and zero issues.

```bash
mkdir -p "${DLE_ISSUES:?Set the shared issue store path}"
issue_query 'CREATE CONSTRAINT issue_id IF NOT EXISTS FOR (i:Issue) REQUIRE i.id IS UNIQUE'
issue_query 'CREATE CONSTRAINT milestone_id IF NOT EXISTS FOR (m:Milestone) REQUIRE m.id IS UNIQUE'
issue_query --read-only 'SHOW CONSTRAINTS'
```

## Planning

Run the Cypher blocks below through `issue_query`. Bind the dollar-prefixed parameters with repeated `--param` arguments. For example, `issue_query --read-only --param "id=$issue_id" 'MATCH (i:Issue {id:$id}) RETURN i LIMIT 1'` retrieves a record. Keep parameter references inside single-quoted Cypher.

Create or look up a milestone by stable key. Inspect the returned title and exit test on a repeated import.

```cypher
MERGE (m:Milestone {id:$milestone})
ON CREATE SET m.title=$title, m.exit_test=$exit_test
RETURN m.id, m.title, m.exit_test
```

Create the draft and attach the milestone in the same statement. If a previous run used the same ID, check the stored fields before editing anything. Move an issue between milestones deliberately.

```cypher
MATCH (m:Milestone {id:$milestone})
MERGE (i:Issue {id:$id})
ON CREATE SET i.status='draft', i.title=$title, i.scope=$scope,
              i.acceptance=$acceptance, i.source=$source, i.priority=$priority
WITH i,m WHERE NOT EXISTS {
  MATCH (i)-[:IN_MILESTONE]->(other:Milestone) WHERE other.id <> m.id
}
MERGE (i)-[:IN_MILESTONE]->(m)
RETURN i.id, i.status, i.title, i.acceptance
```

Add a dependency while the dependent is draft, open, or waiting. Match both endpoints, reject self-dependency, and check for an existing path back before creating the edge. This guard and the edge write share the same writer session. To change prerequisites on active work, coordinate with the owner and release it first.

```cypher
MATCH (i:Issue {id:$id}), (p:Issue {id:$prerequisite})
WHERE i.id <> p.id AND i.status IN ['draft','open','waiting']
  AND NOT EXISTS { MATCH path = shortestPath((p)-[:DEPENDS_ON*]->(i)) }
MERGE (i)-[:DEPENDS_ON]->(p)
RETURN i.id, p.id
```

Publish each reviewed issue with the guarded transition below. An interrupted planning pass leaves the remaining issues in draft.

```cypher
MATCH (i:Issue {id:$id})-[:IN_MILESTONE]->(:Milestone)
WHERE i.status='draft'
SET i.status='open'
RETURN i.id, i.status
```

## Ready, blocked, and in progress

Run each inspection with `--read-only`. Ready work is a query over the graph. A materialized `ready` flag could go stale.

```cypher
MATCH (i:Issue) WHERE i.status='open'
  AND NOT EXISTS {
    MATCH (i)-[:DEPENDS_ON]->(p:Issue) WHERE p.status <> 'done'
  }
RETURN i.id, i.title, i.priority ORDER BY i.priority, i.id LIMIT 25
```

```cypher
MATCH (i:Issue)-[:DEPENDS_ON]->(p:Issue)
WHERE i.status IN ['open','waiting'] AND p.status <> 'done'
RETURN i.id, p.id, p.status ORDER BY i.id, p.id LIMIT 50
```

```cypher
MATCH (i:Issue) WHERE i.status IN ['in_progress','waiting']
RETURN i.id, i.status, i.owner, i.work_ref, i.note ORDER BY i.id LIMIT 50
```

## Claim and hand off

Bind `id`, `agent`, `token`, and `work_ref`. Generate the token once per new claim, for example with `python3 -c 'import uuid; print("claim-" + str(uuid.uuid4()))'`. Keep that token through retries. Compare the returned value to the one you generated.

```cypher
MATCH (i:Issue {id:$id}) WHERE i.status='open' AND i.claim IS NULL
  AND NOT EXISTS {
    MATCH (i)-[:DEPENDS_ON]->(p:Issue) WHERE p.status <> 'done'
  }
SET i.status='in_progress', i.owner=$agent, i.claim=$token, i.work_ref=$work_ref
RETURN i.id, i.owner, i.claim
```

To checkpoint active work, match the ID, status and claim as below, set only `i.note=$note`, and return the ID. For release, completion, or parking, use this guarded transition. Bind `next` to `open`, `done`, or `waiting`. The note should identify the next action, verification, or wake-up condition. For completion, `work_ref` identifies the integrated result. Keep the agent attribution in `last_owner`.

```cypher
MATCH (i:Issue {id:$id}) WHERE i.status='in_progress' AND i.claim=$token
  AND $next IN ['open','done','waiting']
SET i.status=$next, i.note=$note, i.work_ref=$work_ref, i.last_owner=i.owner
REMOVE i.claim, i.owner
RETURN i.id, i.status, i.work_ref
```

For an external unblock, match the exact waiting ID and observed `note`, then set `status='open'` and replace the note with the resolution. To cancel unclaimed work, match its ID and observed draft/open/waiting status and record `status='cancelled'` with a reason. Release an active claim first. Inspect every incoming `DEPENDS_ON` edge and explicitly remove or replace any obsolete prerequisite.

## Milestone progress

Read the milestone exit test and group its members by state. Count cancelled work separately. Evaluate the exit test itself before declaring the milestone achieved.

```cypher
MATCH (m:Milestone {id:$milestone})<-[:IN_MILESTONE]-(i:Issue)
RETURN m.exit_test, i.status, count(i) AS issues ORDER BY i.status
```
