"""Run the storage contract against an actual, disposable learner database."""
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from uuid import uuid4

QUERIES = Path(__file__).resolve().parents[1] / "queries"


def query(name):
    return (QUERIES / f"{name}.cypher").read_text().strip().rstrip(";")


def run(database, statements, params=None):
    args = ["relate", "query", "--database", str(database), "--mode", "envelope"]
    for name, value in (params or {}).items():
        args.extend(["--param", name + "=" + json.dumps(value)])
    script = "\n".join(s if s.startswith(".") else s + ";" for s in statements)
    result = subprocess.run(args, input=script + "\n", text=True, capture_output=True)
    if result.returncode:
        raise RuntimeError(result.stderr)
    return [json.loads(line)["rows"] for line in result.stdout.splitlines()]


class Contract(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.db = Path(temp.name) / "learner"
        run(self.db, [query("schema")])
        self.paper = dict(
            attempt_id=str(uuid4()), captured_at_ms=1000, lesson_id="wireframe",
            version=1, exercise_id="revision", criterion_id="weight",
            criterion_prompt="Which outline locates the main action?", skill_id="line-weight",
            mode="guided", caption='Checkout "button"', paper_page="Book 2, p. 4",
            source="self-review", outcome="observed", observation="The main action has a darker rim.",
            project_id="checkout",
        )

    def bind(self, attempt):
        p = dict(attempt)
        p.setdefault("practice_only", None)
        p.setdefault("framing", "null")
        base = f"{p['lesson_id']}/{p['version']}/"
        p["exercise_key"] = base + p["exercise_id"]
        p["criterion_key"] = base + p["criterion_id"]
        p["payload"] = json.dumps(attempt, sort_keys=True, ensure_ascii=False)
        return p

    def write(self, attempt, finish=".commit"):
        p = self.bind(attempt)
        writes = ["exercise", "create_attempt"]
        if p.get("project_id"):
            writes.append("attach_project")
        if p.get("digest"):
            writes.append("attach_media")
        return run(self.db, [".begin", *(query(name) for name in writes), finish], p)

    def save(self, attempt):
        p = self.bind(attempt)
        existing, = run(self.db, [query("find_attempt")], p)
        if existing:
            if existing[0]["payload"] != p["payload"]:
                raise ValueError("attempt identity conflict")
            return
        for rows in self.write(attempt):
            self.assertEqual(len(rows), 1)

    def test_replay_rollback_and_shared_skill_after_reopen(self):
        self.save(self.paper)
        self.save(self.paper)
        with self.assertRaisesRegex(ValueError, "identity conflict"):
            self.save(dict(self.paper, caption="different drawing"))
        map_attempt = dict(
            self.paper, attempt_id=str(uuid4()), lesson_id="walking-map", captured_at_ms=2000,
            criterion_prompt="Which line follows the main road?", caption="Street corner",
            paper_page=None, project_id="pocket-map", outcome="uncertain",
            digest="1" * 64, relative_path="media/" + "1" * 64 + ".png",
        )
        self.save(map_attempt)
        self.write(dict(self.paper, attempt_id=str(uuid4()), lesson_id="abandoned",
                        project_id="abandoned"), finish=".rollback")
        history, = run(self.db, ["""
            MATCH (a:Attempt)-[:HAS_EVIDENCE]->(j:Judgment)-[:AGAINST]->(c:CriterionVersion)
            RETURN a.id AS id, c.prompt AS prompt ORDER BY a.captured_at_ms
        """])
        self.assertEqual(history, [
            {"id": a["attempt_id"], "prompt": a["criterion_prompt"]}
            for a in [self.paper, map_attempt]
        ])
        abandoned, = run(self.db, [
            "MATCH (e:ExerciseVersion {lesson_id:'abandoned'}) RETURN count(e) AS n"
        ])
        self.assertEqual(abandoned, [{"n": 0}])
        args = {"project_id": "pocket-map", "skill_id": "line-weight", "limit": 5}
        run(self.db, [query("project_skill")], args)
        studies, = run(self.db, [query("prior_studies")], args)
        self.assertEqual([s["id"] for s in studies], [self.paper["attempt_id"]])
        self.assertEqual(studies[0]["paper_page"], self.paper["paper_page"])
        self.assertEqual(studies[0]["criterion"], self.paper["criterion_prompt"])
        media, = run(self.db, [
            "MATCH (a:Attempt)-[:SHOWS]->(m:Media) RETURN m.relative_path AS path"
        ])
        self.assertEqual(media, [{"path": map_attempt["relative_path"]}])

    def test_cursor_overwrites_without_requiring_a_drawing(self):
        initial, = run(self.db, [query("resume")])
        self.assertEqual(initial, [])
        for step in ["observe", "rotate"]:
            cursor = json.dumps(dict(lesson_id="mug", version=1, exercise_id=step))
            run(self.db, [query("checkpoint")], {"payload": cursor})
        result, = run(self.db, [query("resume")])
        self.assertEqual(result, [{"payload": cursor}])
        drawings, = run(self.db, ["MATCH (a:Attempt) RETURN count(a) AS n"])
        self.assertEqual(drawings, [{"n": 0}])

    def test_changed_prompt_cannot_replace_the_old_version(self):
        self.save(self.paper)
        changed = dict(self.paper, attempt_id=str(uuid4()), criterion_prompt="Different question?")
        # The worker requires exactly one returned row, then rolls back on an empty match.
        result = run(self.db, [".begin", query("exercise"), ".rollback"], self.bind(changed))
        self.assertEqual(result, [[]])
        self.save(dict(changed, version=2))
        rows, = run(self.db, [
            "MATCH (c:CriterionVersion) RETURN c.prompt AS prompt ORDER BY c.key"
        ])
        self.assertEqual(rows, [{"prompt": a["criterion_prompt"]} for a in [self.paper, changed]])

    def test_quick_save_is_reviewed_once_in_place(self):
        quick = dict(self.paper, outcome="unreviewed", observation="Handle too thin")
        self.save(quick)
        later = dict(self.paper, attempt_id=str(uuid4()), captured_at_ms=2000, paper_page=None)
        self.save(later)
        page, = run(self.db, [query("last_page")])
        self.assertEqual(page, [{"page": quick["paper_page"]}])
        answer = dict(quick, source="reader-test", outcome="observed", observation="Found it")
        review = dict(self.bind(answer), prior=self.bind(quick)["payload"])
        first, second = (run(self.db, [query("review_judgment")], review) for _ in range(2))
        self.assertEqual(first, [[{"id": quick["attempt_id"]}]])
        self.assertEqual(second, [[]])
        rows, = run(self.db, ["""
            MATCH (a:Attempt {id:$attempt_id})-[:HAS_EVIDENCE]->(j:Judgment)-[:AGAINST]->(c:CriterionVersion)
            RETURN j.outcome AS outcome, j.source AS source, a.payload = $payload AS current, count(*) AS n
        """], review)
        self.assertEqual(rows, [{"outcome": "observed", "source": "reader-test", "current": True, "n": 1}])


if __name__ == "__main__":
    unittest.main()
