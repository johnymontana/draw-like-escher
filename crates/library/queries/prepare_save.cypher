MERGE (d:PendingDrawing {key:'desk'})
ON CREATE SET d.attempt_id=$attempt_id, d.payload=$payload
WITH d WHERE d.attempt_id=$attempt_id AND d.payload=$payload
RETURN d.attempt_id AS id
