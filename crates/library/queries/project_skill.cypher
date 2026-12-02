MERGE (p:Project {id:$project_id})
MERGE (s:Skill {id:$skill_id})
MERGE (p)-[:USES]->(s)
RETURN p.id AS project_id
