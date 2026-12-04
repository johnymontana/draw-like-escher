MATCH (a:Attempt {id:$attempt_id})-[:HAS_EVIDENCE]->(j:Judgment {id:$attempt_id})
WHERE j.outcome IN ['unreviewed','uncertain'] AND a.payload=$prior
SET j.source=$source, j.outcome=$outcome, j.observation=$observation, a.payload=$payload
RETURN a.id AS id
