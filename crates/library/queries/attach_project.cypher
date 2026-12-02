MATCH (a:Attempt {id:$attempt_id})
MERGE (p:Project {id:$project_id})
MERGE (a)-[:IN_PROJECT]->(p)
RETURN a.id AS id
