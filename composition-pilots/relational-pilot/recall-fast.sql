WITH RECURSIVE
edges1 AS MATERIALIZED (
    SELECT child, parent FROM history x
    WHERE kind = 0 AND stamp = (
            SELECT MAX(h.stamp) FROM history h
            WHERE h.kind = x.kind AND h.child = x.child
        )
),
hit1(node) AS MATERIALIZED (
    SELECT node FROM marks WHERE flag = 0
    UNION
    SELECT e.child FROM edges1 e JOIN hit1 h ON h.node = e.parent
),
edges2 AS MATERIALIZED (
    SELECT child, parent FROM history x
    WHERE kind = 1 AND stamp = (
            SELECT MAX(h.stamp) FROM history h
            WHERE h.kind = x.kind AND h.child = x.child
        )
),
hit2(node) AS MATERIALIZED (
    SELECT node FROM marks WHERE flag = 1
    UNION
    SELECT e.child FROM edges2 e JOIN hit2 h ON h.node = e.parent
)
SELECT id FROM parcels
WHERE (NOT (has_2) AND (id IN (SELECT node FROM hit1)))
   OR (NOT (has_2) AND (id IN (SELECT node FROM hit2)))
ORDER BY id;
