MATCH (d:PendingDrawing {key:'desk',attempt_id:$attempt_id})
WITH d,d.attempt_id AS id DELETE d RETURN id
