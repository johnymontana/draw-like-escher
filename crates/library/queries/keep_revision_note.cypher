MATCH (a:Attempt {id:$earlier})-[:HAS_EVIDENCE]->(:Judgment)-[:AGAINST]->(:CriterionVersion)-[:ASSESSES]->(s:Skill {id:$skill})
MATCH (b:Attempt {id:$later})-[:HAS_EVIDENCE]->(:Judgment)-[:AGAINST]->(c:CriterionVersion {key:$key})-[:ASSESSES]->(s)
WHERE a.captured_at_ms <= b.captured_at_ms
MERGE (r:RevisionNote {id:$id}) ON CREATE SET r.payload=$payload
WITH a,b,c,r WHERE r.payload=$payload
MERGE (r)-[:EARLIER_STUDY]->(a)
MERGE (r)-[:LATER_STUDY]->(b)
MERGE (r)-[:ABOUT]->(c)
RETURN r.id
