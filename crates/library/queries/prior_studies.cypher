MATCH (p:Project {id:$project_id})-[:USES]->(s:Skill)<-[:ASSESSES]-(c:CriterionVersion)
      <-[:AGAINST]-(j:Judgment)<-[:HAS_EVIDENCE]-(a:Attempt)-[:TRIED]->(e:ExerciseVersion)
WHERE j.outcome='observed' AND NOT coalesce(a.practice_only, false) AND NOT EXISTS { MATCH (a)-[:IN_PROJECT]->(p) }
RETURN a.payload AS payload, a.id AS id, a.captured_at_ms AS captured_at_ms, e.lesson_id AS lesson_id,
       e.version AS version, e.exercise_id AS exercise_id, s.id AS skill_id,
       c.prompt AS criterion, j.source AS source, j.observation AS observation,
       a.caption AS caption, a.paper_page AS paper_page
ORDER BY captured_at_ms DESC, id LIMIT $limit
