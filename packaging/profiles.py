"""Assemble the authored lessons selected for each release candidate."""
import json
from pathlib import Path
import shutil

FOUNDATIONS = ("mug", "materials", "hold-and-move", "marks", "gesture", "measure", "angles", "values", "sphere-light", "hatching", "ellipses", "space", "texture", "edges", "compose")
WORKSHOPS = (
    ("escher-edge", "escher-tile", "escher-pivot", "escher-stairs", "escher-project"),
    ("ui-alternatives", "ui-hierarchy", "ui-flow", "ui-reader", "ui-project"),
    ("maps-landmarks", "maps-scale", "maps-contours", "maps-legend", "maps-project"),
    ("nature-observe", "nature-inset", "nature-specimens", "nature-return", "nature-project"),
)
PILOT = ("mug", "materials", "marks", "measure", "angles") + tuple(units[0] for units in WORKSHOPS)
CORE = FOUNDATIONS + tuple(unit for workshop in WORKSHOPS for unit in workshop)
# Demonstration authoring sources (a stroke plan and the vector lines it times) stay in the
# repository: a package carries only the built .demo.json the lesson declares.
AUTHORING_SOURCES = shutil.ignore_patterns("*.strokes.json", "*.strokes.svg")


def check_core_routes(catalog: dict) -> None:
    """The core release has 15 foundations, four independent projects and 16 practice lessons."""
    if len(FOUNDATIONS) != 15 or len(WORKSHOPS) != 4 or len(set(CORE)) != 35:
        raise ValueError("Core must contain 35 distinct lessons in the published release inventory")
    for workshop in WORKSHOPS:
        if len(workshop) != 5:
            raise ValueError(f"Expected four workshop lessons before project {workshop[-1]}")
        *lessons, project_id = workshop
        project = catalog[project_id][1]
        missing = set(lessons) - set(project["prerequisites"])
        if missing:
            raise ValueError(f"{project_id} has no practice route to {sorted(missing)}")
        if any(catalog[lesson][1]["topic"] != project["topic"] for lesson in lessons):
            raise ValueError(f"{project_id} has lessons outside its workshop topic")


def install_curriculum(source: Path, destination: Path, profile: str) -> None:
    if profile == "studio":
        shutil.copytree(source, destination, ignore=AUTHORING_SOURCES)
        return

    lessons = {"pilot": PILOT, "core": CORE}[profile]
    pack = json.loads((source / "pack.json").read_text())
    catalog = {}
    for entry in pack["lessons"]:
        data = json.loads((source / entry).read_text())
        if data["id"] in catalog:
            raise ValueError(f"Duplicate lesson {data['id']} in source pack")
        catalog[data["id"]] = (Path(entry), data)
    if profile == "core":
        missing = set(CORE) - catalog.keys()
        if missing:
            raise ValueError(f"Missing core lessons {sorted(missing)}")
        check_core_routes(catalog)
    selected_skills = set()
    selected_topics = set()
    selected_files = []
    destination.mkdir(parents=True)
    for lesson_id in lessons:
        if lesson_id not in catalog:
            raise ValueError(f"Missing {profile} lesson {lesson_id}")
        entry, data = catalog[lesson_id]
        missing = set(data["prerequisites"]) - set(lessons)
        if missing:
            raise ValueError(f"{lesson_id} has unbundled prerequisites {sorted(missing)}")
        selected_skills.update(data["skills"])
        selected_topics.add(data.get("topic"))
        selected_files.append(str(entry.as_posix()))
        # Printable briefs and editable source diagrams live alongside the lesson.
        target = destination / entry.parent
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copytree(source / entry.parent, target, ignore=AUTHORING_SOURCES)
    known = {skill["id"] for skill in pack["skills"]}
    if selected_skills - known:
        raise ValueError(f"Unknown skills in {profile} candidate")
    pack["skills"] = [skill for skill in pack["skills"] if skill["id"] in selected_skills]
    if "topics" in pack:
        # Format 2: keep the topic order, without topics this selection has no lessons for.
        pack["topics"] = [topic for topic in pack["topics"] if topic["id"] in selected_topics]
    pack["lessons"] = selected_files
    (destination / "pack.json").write_text(json.dumps(pack, ensure_ascii=False, indent=2) + "\n")


def limit_linux_playback(destination: Path) -> None:
    """Ship the captioned storyboard while Linux playback qualification is pending."""
    index = json.loads((destination / "pack.json").read_text())
    for entry in index["lessons"]:
        path = destination / entry
        lesson = json.loads(path.read_text())
        if lesson.get("demos"):
            for demo in lesson["demos"]:
                demo["stills_only"] = True
            path.write_text(json.dumps(lesson, ensure_ascii=False, indent=2) + "\n")
