MERGE (e:ExerciseVersion {key:$exercise_key})
ON CREATE SET e.lesson_id=$lesson_id, e.version=$version, e.exercise_id=$exercise_id
MERGE (s:Skill {id:$skill_id})
MERGE (c:CriterionVersion {key:$criterion_key})
ON CREATE SET c.prompt=$criterion_prompt, c.skill_id=$skill_id, c.criterion_id=$criterion_id
WITH e,c,s WHERE c.prompt=$criterion_prompt AND c.skill_id=$skill_id
MERGE (e)-[:CHECKS]->(c)
MERGE (c)-[:ASSESSES]->(s)
RETURN e.key AS exercise_key
