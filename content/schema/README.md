# Author a studio lesson

A pack is a directory distributed with the app. Its UTF-8 JSON index, `pack.json`, lists a shared skill vocabulary and the lesson files in display order. The [paper strip fixture](fixtures/valid/strip/lesson.json) is a complete paper-only lesson. Copy its structure to author another study. The [fixture index](fixtures/valid/pack.json) shows how to register it.

## Pack format 1

| Index field | Meaning |
| --- | --- |
| `format_version` | Integer `1`. A format change that older readers cannot interpret requires a new format version. |
| `skills` | Nonempty array of objects with unique `id` and human-readable `title`. |
| `lessons` | Nonempty array of paths to lesson JSON files, relative to the pack root. |

| Lesson field | Meaning |
| --- | --- |
| `id`, `version`, `title` | Stable lesson ID, positive 32-bit unsigned revision, and display title. Publish one revision per lesson ID in a pack. |
| `skills`, `prerequisites` | Arrays of unique skill IDs taught and lesson IDs that prepare for this unit. Require at least one skill. Use an empty list for an entry lesson. Prerequisites form an acyclic graph. |
| `assets` | An array of local references. An empty array is valid for a text-only paper exercise. |
| `criteria` | Nonempty array of records with `id`, `skill` and `prompt`. The skill must be taught by this lesson. Write an observable check the learner can perform. |
| `steps` | Nonempty ordered array of records with `id`, `kind` and `prompt`. Add `asset` to show a local asset or `criterion` to identify a local check. |
| `transfer` | An independent exercise with its own `id`, a `prompt` and a local `criterion` ID. Learners can try it before the demonstration. |

Use step kinds `example`, `practice`, `error`, `revision`, `self_check` and `reflection`. Several consecutive example steps can show stages. Keep the prompts usable with paper, including a spoken or written way to do each check. The independent exercise should change the subject while retaining the same observable decision.

An asset has `id`, `path`, `creator`, `source`, `rights`, `attribution` and `description`. Use the description to explain the marks, arrangement, or comparison the learner needs to perceive. State the creator and terms permitting redistribution, including the attribution that accompanies the work. `source` is provenance text. The runtime loads only the bundled file at `path`. Lesson media paths are relative to the containing lesson file. Use slash-separated relative paths without empty, dot or parent components, drive prefixes or backslashes. Files and symlinks must resolve inside their respective root.

Use IDs matching `[a-z][a-z0-9]*(-[a-z0-9]+)*`. Skill and lesson IDs are unique within their respective pack-wide namespaces. Asset and criterion IDs each have a lesson-local namespace. Steps and the transfer exercise share a lesson-local namespace so recorded exercise IDs stay unambiguous. All fields listed are required unless marked optional. Text is nonblank. Unrecognized object fields are errors.

Keep IDs when rewording text. Increase the lesson version when changing a prompt, criterion, sequence or teaching image in a released lesson. A learner's attempt identifies the stored lesson ID, version and exercise ID, and the criterion ID, skill and prompt it was judged by. A new version can reuse an ID for the same exercise. Allocate a new exercise ID when its meaning changes.

## Saved work across versions

The version records what the learner saw. It does not decide whether saved work still belongs to the lesson. A picture-only or wording-only change keeps a learner's drawings and resume point with the lesson. Only a change to the lesson's steps or self-check criteria breaks the link.

- **Drawings.** A saved drawing belongs to the installed lesson with its lesson ID while that lesson still has its exercise ID, as a step or the independent exercise, and still defines its criterion ID with the same skill and prompt. The sketchbook, comparison, lesson close, portfolio and kept reviews then treat it as a drawing of the current lesson, whatever version it was saved under.
- **Resume point.** The studio resumes at the saved exercise ID in the lesson with the saved lesson ID.
- **Steps.** Keep a step's ID when you reword it, illustrate it or move it. Give it a new ID when its task changes. Drawings of the old task then show as drawings from an earlier version of the lesson, and a resume point at the old step no longer resumes.
- **Checks.** A criterion whose prompt or skill changes is a different check, even with the same ID. Drawings judged by the old check keep the check they were judged by and stay in the sketchbook, but no longer count as the current lesson's. Give a check that asks something new a new ID. The learner library refuses a second prompt for the same lesson version and criterion ID, so a changed check always needs a new version.

## Validation fixtures

| Directory | Expected result |
| --- | --- |
| [valid](fixtures/valid/) | The worked example, deliberate error, revision, self-check and unseen exercise run on paper. |
| [missing-asset](fixtures/missing-asset/) | An asset declaration refers to an absent image. |
| [broken-reference](fixtures/broken-reference/) | A step refers to a criterion that the lesson does not define. |
| [cycle](fixtures/cycle/) | Two lessons require each other. |
