MATCH (:Attempt {id:$id})-[r:SHOWS]->(:Media {digest:$digest})
WHERE r.framing IS NULL OR r.framing=$framing
SET r.framing=$framing
RETURN r.framing AS framing
