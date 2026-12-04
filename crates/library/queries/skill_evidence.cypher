WITH split($excluded, ' ') AS excluded
MATCH (a:Attempt)-[:HAS_EVIDENCE]->(j:Judgment)-[:AGAINST]->(c:CriterionVersion)-[:ASSESSES]->(s:Skill),
      (a)-[:TRIED]->(e:ExerciseVersion)-[:CHECKS]->(c)
WHERE NOT coalesce(a.practice_only, e.key IN excluded
       OR (e.lesson_id + '/' + e.exercise_id) IN excluded)
RETURN a.payload AS payload
ORDER BY s.id, a.captured_at_ms DESC, a.id
