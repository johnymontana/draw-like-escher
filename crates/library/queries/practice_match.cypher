WITH split($excluded, ' ') AS excluded
MATCH (p:Project {id:$project})-[:REQUIRES_UNIT]->(u:PracticeUnit {id:$lesson})-[:TEACHES]->(s:Skill {id:$skill}),
      (p)-[:USES]->(s),
      (a:Attempt)-[:HAS_EVIDENCE]->(j:Judgment)-[:AGAINST]->(c:CriterionVersion)-[:ASSESSES]->(s),
      (a)-[:TRIED]->(e:ExerciseVersion)-[:CHECKS]->(c)
WHERE j.outcome='observed' AND e.lesson_id <> u.id
  AND NOT coalesce(a.practice_only, e.key IN excluded
       OR (e.lesson_id + '/' + e.exercise_id) IN excluded)
  AND NOT EXISTS { MATCH (a)-[:IN_PROJECT]->(p) }
RETURN a.payload AS payload
ORDER BY a.captured_at_ms DESC, a.id
LIMIT 1
