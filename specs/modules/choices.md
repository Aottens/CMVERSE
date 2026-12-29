# Module spec: choices (CHO)

Owner: the spec step of `CLAUDE.md` (loop step 1), `.claude/agents/spec-reader.md`, `scripts/check-tracking.py` (CHO-10, CHO-11).
Tests: `scripts/test_tracking.py`. Ported from CMDMX's `choices.md` and shortened, 2026-12-29.
Status: asked for by the owner 2026-12-29, as in CMDMX; text checked by the spec reader.

Gate 1 asked the owner to approve whole specs. That is more than one person can check by reading, and it hides the few points
where the owner's word counts. So the owner answers the choices only the owner can make, in plain words; the text is checked by a
reader that did not write it; and what was built is shown, not described.

## When the owner gets a card
- **CHO-01** The session gives every criterion it adds, removes or changes a level, and the PR the highest of them. In doubt the higher counts.
  - *none*: an operator notices nothing: a fix that brings back what the criterion meant, a clarification, a rule for tests or for the session alone.
  - *card*: an operator notices it, or the owner does in how we work together.
  - *card with a warning*: a screen can go dark or show something wrong in a service, songs or services are changed or lost, or it
    is hard to undo (a release, money, a licence).
- **CHO-02** With level *none* no question goes to the owner; the PR says why there was nothing to choose (CHO-10).

## The spec reader
- **CHO-03** Before a card goes out, and at every level, a fresh `spec-reader` agent reads the changed criteria. It did not write them, gets
  no summary or defence from the writer, and changes nothing. What it looks for is in its own file.
- **CHO-04** The writer mends what the reader found; what needs a choice goes on the card. A finding the writer does not follow is named in
  the PR with the reason. One reader and one round per PR; more needs the owner's yes. What the writer adds after the reading, beyond mending,
  is named in the PR as not read.

## The card
- **CHO-05** A card is Dutch, stands in chat and reads on a phone without opening a file. It has at most three questions, tappable when the
  session has a tool for that. Each gives a situation at the desk or in the room in one or two sentences, two or three answers that say
  what the operator then sees, and one answer marked as advice with its reason and, when it has one, its cost. It names no criterion
  id, file, code word or test. A card with a warning says first, in one sentence, what can go wrong during a service.
- **CHO-06** Under *Zelf gekozen* it lists, in at most five plain lines, what the session settled itself and an operator could notice.
  More than three questions or five lines means that the spec is too large for one card and is split.
- **CHO-07** Only the owner's own answer in chat counts. No answer is no choice: that part stays unbuilt. An answer that fits none of the
  options goes in the spec as it was meant, and is read back in one sentence.
- **CHO-08** The spec's status line then says `choices by the owner <date>, text checked by the spec reader`. It says *approved by the
  owner* only when the owner said to have read it. Lines written before 2026-12-29 stay as they are.

  An example: *"Je zet tijdens het lied een andere opmaak aan. Wat ziet de zaal? A. De nieuwe opmaak staat er meteen (advies: je ziet
  direct of het klopt). B. De nieuwe opmaak komt pas bij de volgende dia."*

- **CHO-12** **A question can wait,** for hours or days, with nobody at the computer. The session then writes it under *Owner to decide* in
  `STATE.md`, with its advice named as advice, and in the row of the task that depends on it. It leaves only the part that depends on the
  answer, and never takes its advice, silence or an earlier answer for a yes. What may go on meanwhile: the rest of the same build; research,
  the text of a spec and its card, a hand check that needs no new permission; and, when no PR is open, the next task of *Next* that does not touch
  the question or build on one of its answers. What may not: a second build beside an open PR, merging a red PR, or anything that asks for the owner
  in person (a permission, a full screen).

## The result
- **CHO-09** The build that carries out a card shows the owner each situation of the card as it now works, in chat, with the question it
  answers, before the merge: one to three pictures of the app or of the screens as the output drew them, or a
  recording of at most a minute. What only projectors, SDI or the venue can show stays in `tests/hardware/` (gate 3), and the message
  says so. The songs in the pictures are made up. The PR stays a draft until the owner has said that it is right, so it cannot merge by
  itself before that (one that is red by its paths need not be a draft); a fix from the review that changes what was shown is shown again. A choice about how we work has no picture: a
  line that says what is different now is enough.

## The check
- **CHO-10** A PR that adds, removes or changes a criterion line, and every PR whose title starts with `specs:`, has a `## Choices` section
  in its description: either `none needed: <why>`, or one line per question, at most three:
  `- <question> → <answer> (owner, <YYYY-MM-DD>)`, and any number of lines `- settled: <what>` (CHO-06).
- **CHO-11** With `PR_TITLE` set, `scripts/check-tracking.py` fails when that section is missing, holds neither form, more than three
  questions, or a line that is neither answered nor `settled:`; what follows a `---` line or the 🤖 line is a footer. What counts
  as a changed criterion is the risk gate's rule (ARV-05).

## Not checked by CI
CHO-01..09 and CHO-12 are rules for the session. The check sees that a line says *owner* with a date, not that the owner said it; the owner can hold
the lines against the chat. A changed criterion stays red in the risk gate (ARV-05): the owner merges it.
