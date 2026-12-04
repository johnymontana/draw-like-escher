MATCH (e:ExerciseVersion {key:$exercise_key})-[:CHECKS]->(c:CriterionVersion {key:$criterion_key})
CREATE (a:Attempt {id:$attempt_id, captured_at_ms:$captured_at_ms, caption:$caption,
                   paper_page:$paper_page, mode:$mode, practice_only:$practice_only, payload:$payload})
CREATE (a)-[:TRIED]->(e)
CREATE (j:Judgment {id:$attempt_id, source:$source, outcome:$outcome, observation:$observation})
CREATE (a)-[:HAS_EVIDENCE]->(j)
CREATE (j)-[:AGAINST]->(c)
RETURN a.id AS id
