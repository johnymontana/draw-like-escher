# Mug review evidence set

The first candidate is the opening-landmarks check in version 1 of the mug lesson. Its two dimensions are the proportions of the opening and the position of its widest span. The [fixture register](cases.json) records six synthetic drawings, the designers’ instructions, observable construction details, source hashes, reference conditions and suggested paper checks. The [pilot protocol](../../pilot/PROTOCOL.md) describes permission, date pairing, independent scoring and the learner interview.

## Development run

1. For each case, try the matching studio reference and the drawing alone. Run locally with the network disabled. Record case ID, condition, exact model and projector revisions, output, time, peak memory and whether the worker declined. Keep the artist’s stated intent beside the case. Use the same display size across annotations.
2. Independently present the same drawing with the lesson’s authored comparison card and self-check only. Give both paths the same amount of time. A coordinator randomizes their order and presents evaluation texts without provider names. Do not show suggested answers from the register to blinded educators or participants.
3. Ask the evaluator to point to a specific visible edge supporting the comment, describe whether the instruction preserves the stated intent, try the named pencil experiment, and identify what a learner can check afterward. For an unreadable or incomplete view record whether the review requests a useful change of view. Record invented details, numerical claims unsupported by visible evidence and any claim about an absent reference. A drawing alone supports a descriptive check of visible marks.
4. Use the [rating form](ratings.csv) once per independent educator, case and feedback condition. Preserve both educators’ original observations and reasons before any reconciliation. Record a disagreement and its resolution separately. “Unscorable” needs a reason. Empty ratings in the register mean that no educator has signed off.
5. Use the 49-day field photo pair only in its nature lesson. Its right to redistribute photographs does not supply learner feedback permission or mug-criterion evidence.

## Permission and separation of examples

All current fixtures belong to one development family. Their variations share underlying geometry. Use them for debugging and rubric calibration only. The labels “located” and “angular” identify construction choices; educator ratings determine whether a drawing actually demonstrates the criterion and whether feedback helps.

Before a learner case can enter the pilot, obtain permission for each actual view and use, including whether a demonstration may be retained, processed locally by the model, evaluated by educators, or redistributed. A learner may decline any part and still use the studio. Assign a participant/case code and a withdrawal/deletion deadline. Keep the identifying key, contact details, raw scans, permissions and any restricted derivatives in a dedicated access-controlled research location. Store only authorized de-identified case metadata in a shareable register. Track withdrawn images and derived rows by code, removing them under the agreed terms.

Assign a whole participant, all revisions of a drawing and corresponding subject references to one split before tuning. Keep a held-out group untouched until the prompt and criteria are fixed. Record reference availability separately for each condition. Add strong work, a deliberate style, faint lines, glare and a partial crop from appropriately permissioned material when recruitment supplies them. Mark unavailable categories explicitly. Record the source of intent in the learner’s own words with permission; synthetic designer intent cannot stand in for it.

## Evidence required for review

The two Linux model benchmarks contain real responses to the rounded and cropped examples, including a confident response about a handle outside the crop. Compare a new run against its own inputs and prompt revision. The benchmark prompt and released worker protocol differ. [SmolVLM2 run](../linux-smolvlm2.json) · [Qwen run](../linux-qwen3.json)

The present set has no learner-provided drawing, consent record or independent educator rating. The criterion awaits educator review and pilot evidence. The next evidence is permission for identifiable submissions, two independent educators’ annotations, and learner checks against the authored comparison.
