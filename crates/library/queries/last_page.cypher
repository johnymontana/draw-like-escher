MATCH (a:Attempt) WHERE a.paper_page IS NOT NULL
RETURN a.paper_page AS page ORDER BY a.captured_at_ms DESC, a.id LIMIT 1
