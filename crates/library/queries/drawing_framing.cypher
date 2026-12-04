MATCH (:Attempt {id:$id})-[r:SHOWS]->(m:Media {digest:$digest})
WHERE m.relative_path=$path
RETURN coalesce(r.framing,m.straightened,'null') AS framing
