MATCH (m:Media {digest:$digest})
WHERE m.relative_path=$relative_path AND m.straightened IS NOT NULL
RETURN m.straightened AS straightened
