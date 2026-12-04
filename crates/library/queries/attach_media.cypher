MATCH (a:Attempt {id:$attempt_id})
MERGE (m:Media {digest:$digest})
ON CREATE SET m.relative_path=$relative_path
WITH a,m WHERE m.relative_path=$relative_path
MERGE (a)-[r:SHOWS]->(m)
ON CREATE SET r.framing=$framing
RETURN a.id AS id
