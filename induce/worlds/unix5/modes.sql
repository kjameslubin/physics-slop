-- Run from the induce directory after grading. Use the current, unchanged exam.
.headers on
.mode column
WITH latest AS (
  SELECT run, (SELECT max(id) FROM grades WHERE grades.run = commands.run) AS grade
  FROM commands
  WHERE json_extract(spec, '$.folder') = 'worlds/unix5'
  ORDER BY run DESC LIMIT 1
), inputs AS (
  SELECT key + 1 AS case_no, json_extract(value, '$.argv') AS argv
  FROM json_each(CAST(readfile('worlds/unix5/exam.json') AS TEXT))
  WHERE json_extract(value, '$.argv[0]') = 'uniq'
)
SELECT latest.run, json_extract(argv, '$[0]') ||
       coalesce(' ' || json_extract(argv, '$[1]'), '') AS mode,
       sum(seen = 0 AND mismatch = '') AS exact, sum(seen = 0) AS unseen,
       sum(seen) AS seen
FROM latest JOIN steps USING (grade) JOIN inputs USING (case_no)
GROUP BY latest.run, argv ORDER BY min(case_no);
