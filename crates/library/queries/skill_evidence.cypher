MATCH (a:Attempt)-[:HAS_EVIDENCE]->(j:Judgment)-[:AGAINST]->(c:CriterionVersion)-[:ASSESSES]->(s:Skill),
      (a)-[:TRIED]->(e:ExerciseVersion)-[:CHECKS]->(c)
RETURN a.payload AS payload
ORDER BY s.id, a.captured_at_ms DESC, a.id
