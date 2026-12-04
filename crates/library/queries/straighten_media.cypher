MATCH (m:Media {digest:$digest})
WHERE m.relative_path=$relative_path
SET m.straightened=$straightened
RETURN m.digest AS digest
