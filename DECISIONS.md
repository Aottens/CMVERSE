# CMVERSE — Decision Log

Append-only. Newest at top. Each entry: date, decision, alternatives, why, reversal trigger. Long-form records live in
`specs/ADRs/`; this log is the index.

---

## 2027-01-02 — Adding a song never shows one: ⌘Return adds, ⇧⌘Return shows (SVC-02, 13, 15..17, LIV-03, owner)

**Decision:** the owner's answers: a song lands at the end unless an item of the service was clicked; the *Songs* page gets *Add to service*; ⌘Return adds,
and *Show now* moves to ⇧⌘Return. The session's own: one field behind ⌘F, the + and *Add below*; an answer of the engine for the app that asks, beside
the one `search` for all apps of 2026-12-21, which stays the *Songs* page's.
**Why:** a song added by mistake is seen and removed, one shown by mistake is seen by the room; and ProPresenter's users have ⌘Return for adding.
**Alternatives considered:** below the item the slides show, as SVC-02 and SVC-13 had it: during a song the added one would be next; ⌘Return
that shows, as FreeShow and LIV-03 until now; a menu of the library, which does not work with 1000 songs.
**Reversal trigger:** operators who look for a song that was added in the middle of a service, or who miss ⌘Return for showing.

## 2027-01-02 — The owner tests on their own Mac, with a file to install (OPR-21, owner)

**Decision:** the owner's words: a file to fetch and install on their own Mac, test there, and give the findings back. `scripts/test-copy.sh` makes it.
**Why:** other work takes the whole screen of the Mac that builds, so nobody can test there, and building waited for it.
**The session's own choices:** sent in chat and not published; an app of its own beside CMVERSE; no window of the output; not notarised, as there is no signing
identity on the building Mac; only for Macs with Apple's chip. VSA-14's DMG, a release, stays as planned.
**Alternatives considered:** a second user or a virtual display on the building Mac; a build by GitHub, which would stand in public.
**Reversal trigger:** VSA-14 makes a signed DMG that can do the same, or somebody else has to test.

## 2027-01-01 — Preparing at home in the browser is in the first release (IDEA-11, VSA-18, owner)

**Decision:** a volunteer prepares songs and a service in a web page and takes them to the Mac as one file. It is in the first public release, so in phase
1 and before VSA-15. ADR-003 had turned a web page down and `specs/PRD.md` had it under *Not now*.
**Why:** owner: "dit maakt of breekt hoe vrijwilligers ermee werken". Most of them have Windows, and nothing else in phase 1 lets them prepare at home.
**The session's own choices:** by file only in phase 1, and the shared folder later, with LIB; a trial first (SPK-06), before VSA-12 settles the file's form.
**Alternatives considered:** phase 2, as the session proposed: less to do before the release, but that release then has nothing for volunteers at home.
**And the app on Windows** (owner, the same day): not dropped, but later. Preparing on Windows moves from phase 2 to phase 4, beside the screens, for who
wants to run services there: the owner's church does not need it, a community that may grow around CMVERSE does.
**Still open:** the toolkit of the page (ADR-004), after the trial.
**Reversal trigger:** SPK-06 shows that the page cannot break the lines as the Mac does, or cannot keep an evening's work safe.
Then the owner chooses again: breaks marked *about*, as WIN-05 has them, or preparing on Windows back in phase 2.

## 2026-12-30 — After the operators, the owner tries what is in doubt (OPR-20, owner)

**Decision:** the owner's proposal: after an operator run the owner tries, by hand, only the points of which the run cannot tell whether CMVERSE or the operator's
tools were in the way.
**Why:** in the first run nobody could open the `+` or a right-click menu, so the run could not say whether a song gets into the service.
**The session's own choices:** at most five points and five minutes, goals without the way to them, and an untried point holds the tag but no build.
**Alternatives considered:** a second operator with the whole screen: slower, and it needs the owner there all the same.
**Reversal trigger:** the points are always done at once, or an untried one keeps a version waiting.

## 2026-12-30 — Who judges the seconds of an import and of an output that comes back (FIX-141, FIX-124, SNG-18, ENG-07, owner)

**Decision:** the owner, twice as advised. *SNG-18:* its times are judged on the Mac that runs the gates before every PR, not on GitHub's machines.
There the test still checks that all thousand songs come in and that Go is answered while they are being saved, and CI's log has the times.
*ENG-07:* GitHub's machines judge the 3 s as before, and may try three times; three slow starts are red. On the Mac the first one counts.
**Why:** measured on GitHub, 36 imports: each song's edit file waits until the disk confirms it. On Windows that is 94 to 99% of the saving, which took
7 to 11.5 s, and 43 s once, with nothing beside it; Go took at most 128 ms then. Its other disk took 2 to 3 s, the Mac mini takes 3 s.
An output was back within 1.08 s in 360 starts of 360 on Windows, so the 6.8 s of FIX-124 was one stall; what stalled is not known.
**What it costs:** nobody judges SNG-18's times on Windows, and a computer with a slow disk may take longer than its 10 s. Go stays free there.
**Alternatives considered:** saving faster: the thousand songs in one file take 0.01 s where a thousand files take 4 to 10 s with any number of writers.
It changes how every song is kept (LIB-03, ENG-09), so it is a build of its own. Leaving it: a red CI at random, which hides what is broken.
**Reversal trigger:** a user who waits too long for an import: then the saving itself is made faster. Three slow starts in a row in CI.

## 2026-12-30 — An import names what it passes by in a song's order (FIX-147, FIX-148, owner)

**Decision:** as advised (owner: "Akkoord, meld het voortaan bij de import"). In OpenLyrics the row names each name of the order that is passed by and
each part with words that is never sung, as OpenSong's does (FIX-147). An order that finds no words is not followed and the row says so, in both
formats by the same rule (FIX-148). The order itself stays as it is. Built in a PR of its own.
**Why:** nothing is dropped in silence (SNG-17), and naming needs no guess about what the writer meant.
**Alternatives considered:** leaving it silent, as the words are in the song.
**Reversal trigger:** real files in which so much is named that the remark is no longer read.

## 2026-12-30 — Three rare files of an import: an empty whole verse, an order without words, a title from a name (FIX-143 to FIX-145, owner)

**Decision:** the designs of the three rows, as they stood (asked whether to repair them as on the list, the owner: "Ja, repareer die drie in een
aparte PR, nieuwe sessie ook"). An OpenLyrics `v1` without words beside `v1a` and `v1b` is the whole verse in the order, unless the order also names
a half with words (FIX-143). An OpenSong order that finds no words is not followed and names nothing as left out (FIX-144). One function says
what a file's ending is, for reading a folder and for a title taken from the name (FIX-145).
**Why:** none needs a guess, and the third can no longer differ between its two places.
**The session's own choices:** a title keeps the dot of `Amen.`, as the file is called so; `St.Patrick` without a title inside is still *St*, as
`.Patrick` is an ending by that rule.
**Alternatives considered:** the dot of `Amen.` taken off, which needs a rule of its own beside the one for endings.
**Reversal trigger:** real files without a title whose names are cut short.

## 2026-12-30 — What an import does with a part left out, an empty half and a number after a dot (FIX-139, FIX-140, FIX-146, owner)

**Decision:** three answers to choices of ARV-21, all as advised (owner: "Neem de adviezen over"). A part with words that OpenSong's order leaves
out is named in the row (FIX-139). A half of an OpenLyrics verse without words in any language is no part, also in the order (FIX-146). Digits
after the last dot of a file's name are no ending, so `Psalm 119.1` is read (FIX-140).
**Why:** none needs a guess. Naming goes for every part that is left out, also one the writer left out on purpose.
**Alternatives considered:** the second of two equal tags taken for the second time the order names it, which is a guess; leaving the other two.
**Reversal trigger:** real files in which so many parts are left out on purpose that the remark is no longer read.

## 2026-12-30 — OpenSong's order goes by what a part is read as, and halves with other languages stay apart (FIX-135, FIX-136, owner)

**Decision:** two answers to a choice of ARV-21, both as advised (owner: "Akkoord"). A name in OpenSong's order is the tag typed so, else the
part that is read as that one: no number is 1, a bare number is a verse (FIX-135). OpenLyrics' `v1a` and `v1b` become one part only when they
have the same languages; otherwise each stays a part of its own, so a translation never comes under other words (FIX-136).
**Why:** neither needs a guess. The first left a chorus unsung that was in the song, the second put a translation under the wrong words.
**The session's own choices:** what a part is read as is the label it gets here, so `V2` finds the second of two `[V]`; a translation without
words is none; a half that stays apart gets the next free number, as when the order names the halves apart.
**Alternatives considered:** tags and order spelled alike before they are compared, which loses a song with both `[C]` and `[C1]`; halves
always joined, with blank lines in place of the missing translation.
**Reversal trigger:** real files in which one of the two brings a wrong order or too many parts.

## 2026-12-30 — No fix moves on to a next version (ARV-14, OPR-17, OPR-18, owner)

**Decision:** before a release or trial version: its functions are in, the operator run and the other tests are done, every open fix row is
built, also what those tests found, and then the tag. A row stays open at a tag only on the owner's word for that row. The size of a
build stays three rows at most, so there may be several builds. What shows in normal use is still repaired at once.
**Why:** the owner's word. On 2026-12-29 ARV-14 got one build of three rows per version, with the rest left for the next. CMDMX has no
such sentence, and it would let the list grow with every version.
**The session's own choices:** the repairs get a hand check and no second operator run unless the owner asks; without an order from the
owner the worst goes first.
**Alternatives considered:** the rule of 2026-12-29; a second operator run after the repairs, always.
**Reversal trigger:** a release that waits for weeks on rows nobody notices.

## 2026-12-30 — Where Go goes on after a part from beside the order, and what follows a song off the list (FIX-126, FIX-127, owner)

**Decision:** two answers to a choice of ARV-21, both as advised. A part that is shown from beside the arrangement and is then put in it:
the place moves to that part, the first time it comes after where the service was, and Go goes on after it (FIX-126). What follows a song
off the list is kept as a copy of its own (item, song and breaks), made at a live command, and made again by *Update live* only when its
words or order were edited (FIX-127). Both are built with the fixes before the release version, not at once (ARV-14).
**Why:** neither needs a guess, and neither defect shows in the room or on the stream.
**Alternatives considered:** FIX-126: the place stays beside and Go goes back to where the service was, which may bring that part twice.
FIX-127: a place converted from one way of breaking to another, which was mended once and missed the other direction.
**Reversal trigger:** an operator run or a service in which Go after such a part surprises the operator.

## 2026-12-29 — What takes a picture away is a list, and a song off the list keeps the air it came over (VSA-06a)

**Decision:** three things in the copy the screens draw from (`Air`), so that they are saved and come back with it after a crash.
*What was taken away* is one list in order (`LiveState.taken`: the start, *Black*, the slide, everything). The scene is computed from the list,
and *Restore* takes the last one off it. It has no memory of its own, so it can never bring back something else than what is away.
*The tick for Black* is an optional field of a screen in a look (`black`); without it a stage layout stays on and every other screen is covered.
*A song off the list* is a live service of one item with, beside it, the `Air` it came over: Go after its last slide is the Go of that `Air`,
so nothing about the place in the service has to be guessed, also after an edit. It never holds a second one.
The lock (OUT-09) does not come on again when *Black* or a clear goes, as neither ends a service; *Restore* after a start does close it.
**What the owner agreed to (2026-12-29):** the keys and what they do; the stage on under *Black* with Go going on; cuts for now; *Logo* later.
**Alternatives considered:** a flag per kind (then *Restore* has to guess the order); a remembered picture to restore (it would be the old text
after *Update live*, and a second truth); the song put in the service and taken out again (it would be saved, exported and in the piles).
**Reversal trigger:** VSA-06b's fades need the picture before a change: then the output keeps it, not this list.

## 2026-12-29 — An independent operator tries CMVERSE before each tag, and now on `main` (OPR, HAR-06, owner)

**Decision:** CMDMX's LD run, for presenting (`specs/modules/operator-run.md`). The owner's choices: a note tells the operator beforehand what is not
built yet; the first run does two scenarios; what holds the operator up gets a row each, all small points of a run one row together.
Two things differ from CMDMX. The operator runs in a session of its own in an empty folder, as a subagent has this repo's `CLAUDE.md`, commits and
memory in its context (tried). And the output has no window at all (`--memory`): with `--window` an output that is given a display on the
Screens page still goes full screen (`display.rs`, `resolve`).
**Why:** in CMDMX one run of two scenarios, about 10 minutes each, gave 17 findings that tests, reviews and hand checks had missed.
**Alternatives considered:** a cold start without the note, which finds again what we know; the picture in the trial window; the owner as
the only one who tries it.
**Reversal trigger:** two runs in a row that find nothing a hand check would not have found.

## 2026-12-29 — New functions before small fixes, no third patch at one place, and choices in place of specs (ARV-14, ARV-21, CHO, owner)

**Decision:** a defect is repaired at once only when it shows in normal use, blocks the version for the desk or troubles the owner; the rest waits
for one fix block per release or trial version. A second finding or fix at one place stops the patching there: the session says what the design
guesses and which design needs no guess, and the owner chooses. That goes before the second fix round of a PR (ARV-11), which is for findings at
other places. The owner answers at most three choices after a `spec-reader` read the text, and sees the result in pictures before merging.
A question can wait for days: it stands in `STATE.md`, only the part that depends on it stays, and no advice counts as an answer (CHO-12).
**Why:** about 26 of the 86 merged PRs were only repairs, while a service cannot be made in the app yet. Two chains repaired a guess with another
guess: which of two equal displays is which (#77 to #82; FIX-94, 95, 97, 98, 104) and whose a translation is under a label that comes twice
(FIX-107, 108, 110, 112, 113, 114, 118, 121, 122).
**Not taken over from CMDMX:** its `records/`, one file per task, idea and decision. It keeps builds that run side by side from writing the same
lines, and here they run one at a time.
**Alternatives considered:** a fix block whenever none is open (ARV-14 as it was); a third fix round in place of the stop.
**Reversal trigger:** an operator run or a service meets a defect that a waiting row already had. For `records/`: two builds side by side.

## 2026-12-29 — A test with a time limit runs alone and times the program only (FIX-117, FIX-105)

**Decision:** in the output's tests of the real programs, one with the limit of a criterion (ENG-06, ENG-07, LAY-08, LAY-10) takes its
turn alone; what the test itself draws is outside its clock. The limits are those of the spec, and what it measured is in CI's log. What has no
limit in the spec is waited for, with a generous end.
**Why:** a runner of GitHub has a few slow cores and no graphics card, and there the clock also counted the work of the test and its
neighbours. The program needs 0.06 s here, and about 1 s on a Mac slowed down on purpose.
**Alternatives considered:** higher limits: they then test nothing. Leaving the limits out in CI: ENG-07 would be tested nowhere by itself.
**Reversal trigger:** a limit that fails while its test runs alone: then the program or the runner is slow, and CI's log says where.

## 2026-12-29 — A translation remembers its part, and the app carries that memory (FIX-114, SNG-02)

**Decision:** each section of a language's text remembers the part it was typed for. A change of the song matches parts by their words, a change
of a language's text matches sections. The engine gives what it knows to the app in `broken` and gets it back with the next text (`known`),
in the place of `most`. It is not saved with the song: opened again, the translations are with their parts already.
**Why:** counting headings from the top was guessed anew at every key and went wrong in FIX-107, 108, 113 and 114, each repaired on its own.
**Alternatives considered:** matching only by words at each key: half-typed headings run two parts together and lose the way back. Keeping it
in the daemon: a daemon that comes back would have forgotten it, and the app sends the whole song anyway. Hidden marks in the text: the user
would copy them along.
**Reversal trigger:** an editor in which each part has a field of its own; then the app knows whose a translation is.

## 2026-12-29 — *Save* at *Quit* counts only once the library is on the disk (FIX-115, UI-14, ENG-09)

**Decision:** the owner: yes, warn. *Save* in the question of *Quit* counts only once the library has been written to the disk. When that
fails, as with a full disk, *Quit* says so in plain words and CMVERSE stays open. UI-14 gets its sentence in the build that makes it.
**Why:** now the engine answers *saved* before it is on the disk, and after 3 s it ends without it: the text would be lost while the
app said that it was saved.
**Alternatives considered:** leave it: the line in `messages` is there, but nobody reads it while quitting.
**Reversal trigger:** a disk that fails for so long that *Quit* is in the way; *Don't Save* is the way out then.

## 2026-12-29 — A slide's picture is known by its scene, and shows what a click on the slide would bring (UI-08, SNG-05)

**Decision:** the daemon tells an app which scene each slide in sight is on the leading screen; the app asks for the pictures of the scenes
it lacks, 16 at a time, and keeps up to 100 by the scene's id. The live slide's cell after an edit that waits (LIV-09) has the new words
and their picture, as its text already had; what is on stands in the previews (UI-11). While a song is typed the pictures are asked
when the keys rest for 0.3 s. A picture is at most 480 × 270.
**Why:** an equal scene is an equal picture, so an old one can never stand with other words, a chorus sung twice is drawn once, and an
engine or output that starts again costs nothing. An app that asks itself cannot be flooded.
**Alternatives considered:** the ids in every `state` (each Go would work out every slide, ENG-03); the daemon sending all pictures by
itself (a slow app is let go when its queue is full); a picture per item and number (wrong after an edit).
**Reversal trigger:** slides that move (a video in a slide, VSA-07), for which one picture per scene is not enough.

## 2026-12-22 — The output's Mac job in CI runs on an Intel Mac too, without LAY-10's time (ADR-004, HAR-04)

**Decision:** `output on macos-latest` runs on `macos-15-intel`, as the app's and the engine's jobs; the check keeps its name. There
`lay_10_…_within_200_ms` checks every picture but not its 200 ms. Everywhere else, on Windows in CI too, it does. The criterion stays.
This replaces the last sentence of the decision below on Intel Macs.
**Why:** the job was lost again on #72 five times out of six on 2026-12-22, each after 15 minutes without a machine, and the one time
it ran it failed on that time (223 ms), with output code that had passed an hour earlier.
**What it costs:** nothing in CI draws on an Apple chip any more, and the 200 ms on a Mac is only measured by the gates before a PR,
on the owner's Mac.
**Alternatives considered:** waiting for a machine; paid runners; a longer time in LAY-10, which is the operator's criterion.
**Reversal trigger:** as below; or a slow preview on a Mac that the gates let through.

## 2026-12-22 — The second of ENG-08 and OUT-13 is the daemon's own; tests on the real program wait for the disk (FIX-65)

**Decision:** That a change is written within a second is tested in `save.rs`, with a disk of the test's own that answers, is busy
or refuses. Tests that run the real program check what comes on the disk, and wait for it up to 20 s (`DISK` in
`tests/common/mod.rs`). The criteria stay as they are.
**Why:** measured on CI's Windows runner, 24 rounds: the daemon writes at once, but the shared disk stalls now and then, for up to
969 ms on one file, and two files or more go one after the other. So the tests failed at random, on `main` too.
**Alternatives considered:** fewer tests at once (one still failed with two at a time); a wider limit in each test (then nothing
tests the second any more); running a red job again (it hides what is really broken).
**Reversal trigger:** a computer of a user where saving is seen to take longer than a second: then the daemon's own writes are the subject.

## 2026-12-22 — Slide breaks: what fits the leading screen, measured by the daemon with the screens' own layout (SNG-06, LIV-09, SNG-13, VSA-04e)

**Decision:** *Marks:* a blank line always breaks; a `/` breaks only when needed, and is a mark only alone on its line (`[G/B]`
and `and/or` are text). Neither is shown. *The layout's number of lines* is how many typed lines fit its slide box at the box's own
size, both languages and the chord rows counted; it does not count for *Fill the box*. A line that wraps counts only through the
smallest size: the text shrinks to it as before (LAY-03), and under it the slide breaks. *Sharing out:* between marks as much as
fits; what does not fit goes in the fewest slides, of those the most even, the first the larger; a line of chords only stays with
the line under it; one line too long by itself breaks between words. Lines of a translation go with the sung lines from the top,
block by block when both have as many blocks. *Where:* the core decides and asks a function whether a slide fits; the daemon gives
it `cmverse-draw`'s layout, by path from the output's workspace. Only songs of the open and the live service are measured, once,
until the song, the layout or the second language changes; the breaks are never stored with the library. *Live:* the screens keep
their slide and its breaks (also when another look is chosen) until the next live command. The place is found by the last line
sung; when that line now stands before lines not sung yet, the slide is *gone* and Go brings that one, so that no line is skipped.
*Keys:* the interval is counted between the relative majors; equal keys, F# and Gb too, leave every chord as typed.

**Alternatives considered:** a number of lines typed per layout (ProPresenter's and OpenLP's setting; LAY has none, and it would
not follow the type); breaks by a letter count in the core (wrong for real type); the output measuring (the state would wait for
it, and there is not always one); breaks stored with the song (they belong to a layout); measuring all songs (10 000 for nothing).

**Known limit:** breaks count the chord rows of the song's own key; a chord name that gets longer in the item's key never makes a
new break, as the names push the text apart and the shrinking takes the rest.

**Why:** what the operator sees as slides is what the room can show, from one text layout, and an edit never moves the screens.

**Reversal trigger:** users who want a fixed number of lines per slide, or a service whose measuring is felt.

## 2026-12-22 — The harness runs on Opus 5.6 and Sonnet 5.6; its prompts stay as they are

**Decision:** As in CMDMX. The review's orchestrator runs on `claude-opus-5-6` (ARV-03), and `review.yml` pins `claude-code-action`
to the commit that ships Claude Code 2.1.354: the first version whose aliases `opus` and `sonnet`, which the review's agents
use, mean 5.6. `CLAUDE.md` keeps naming the alias (`model: sonnet`), so build subagents follow the installed Claude Code.
No prompt text is added and no effort is set: both guides
([Opus 5.6](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5-6),
[Sonnet 5.6](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-sonnet-5-6)) say to
keep the prompts that work, add text only for a behaviour one sees, and start at `medium`, the default.
**Checked, nothing to change:** a review whose structured output fails its schema already reads as not reviewed; its schema
has only standard keywords; nothing asks for reasoning written out in a reply; nothing turns thinking off.
**Watch for, with the guides' text ready:** a Sonnet subagent that changes more than its brief or leaves something out of
its report (the diff review catches both); Opus stopping for small side effects, or reading more than the task needs;
slow test runs.
**Alternatives considered:** only the new `--model`, which leaves the review's agents on 5.5; the last release of the
action (v1.0.298, Claude Code 2.1.345), which does not know 5.6; all the guides' texts at once, which they advise against.
**Reversal trigger:** reviews read as *not reviewed*, miss what 5.5 found, or take too much of the plan: go back to
`claude-opus-5-5` and v1.0.275. When the action's next release has 2.1.354 or later, pin that release.

## 2026-12-22 — CI's app and engine jobs for the Mac run on Intel Macs (ADR-004)

**Decision:** `app (Swift, macOS)` and `engine on macos-latest` run on `macos-15-intel`. The names of the checks stay, so `main`'s
ruleset does too. `output on macos-latest` stays on a Mac with an Apple chip.
**Why:** GitHub has too few Macs with an Apple chip: it cancels a job that waited 15 minutes for one, and every PR asked for three.
17 such jobs were lost in 45 runs. Jobs on Intel Macs began within 6 s while others waited; they are free for a public repo.
Measured there: every test of the app and the engine passes, once three app tests allow for a slower machine; of the output's,
LAY-10's 200 ms is not met. Without a cache the engine's job takes 13 minutes, the app's 6 to 13.
**What it costs:** CI no longer tests the app and the engine on an Apple chip. The gates before every PR do, on the owner's Mac.
**Alternatives considered:** one Mac job for all three, which needs other required checks; paid runners; a longer time in LAY-10,
which is the operator's criterion and not CI's.
**Reversal trigger:** GitHub ends its Intel Macs, they get as scarce, or a fault shows that only an Apple chip has.

## 2026-12-21 — A song as text: a name in brackets or a short label and a colon starts a part (SNG-05, SNG-02, SNG-03, VSA-04d)

**Decision:** A line starts a part when it is, trimmed, a part's name in brackets (`[Verse 1]`, `[Refrein]`, `[ chorus 2 ]`,
English or Dutch, capitals not counted, no number meaning 1) or its short label and a colon (`V1:`, `C:`). The names: Verse,
Vers, Couplet; Chorus, Refrein, Refrain; Pre-chorus, Prechorus, Voorrefrein; Bridge, Brug; Tag; Intro; Ending, Outro, Slot,
Einde; Other, Overig, Anders. A short label in brackets is a chord (`[C]`, `[E]`, SNG-13), so it never starts a part. No line
is lost: text before the first label is V1, an empty part and a label twice are kept. A song is written back with the English
names and a blank line between parts. A language's text (SNG-02) is read the same way, the n-th of a label going to the n-th
part with it; the text under a label the song lacks is named and not kept, so the editor (VSA-04f) must not throw the tab's
text away while it names one. A new song text keeps each part's translations by its label, the n-th by the n-th. The
arrangement check (SNG-03) names, once each and in the order typed, a word that is no label and a label the song lacks, then
each part the line never names; it returns warnings, so nothing refuses a save.

**Alternatives considered:** a short label in brackets (`[V1]`, OpenLP's way) or a bare name on a line (SongBeamer's): `[C]`
is a chord, and a bare *Refrein* can be a sung line; a second `V1` numbered on by itself (the user's text changes without a
word); warnings of their own type (`CoreError` already words a missing part and a word that is no label).

**Why:** the two forms SNG-05 names, without a line that could be both a chord and a part; nothing the user typed is dropped.

**Reversal trigger:** imports (SNG-10) or the owner's songs that use another form of heading often.

## 2026-12-21 — Search: an index in the core, one search for all apps, the *Songs* page's own field (SNG-04, VSA-04c)

**Decision:** The core keeps a search index in `Show` (each song's words folded once, behind an `Arc`), built at the start and
changed with a song; `Show::search` reads it, so a key costs no folding of 10 000 songs. Folding: capitals, accents (a table of
the Latin letters, no new crate) and punctuation do not count; a word with an apostrophe is found as one word and as its pieces
(`dont`, `don t`). The daemon keeps one search text, not saved, for all apps: the state is one text for every app, and a
second operator who searches at the same time is not a case of phase 1. The matches are `found`, ids beside `songs`, which
stays every song for the service's `+` (SVC-13, FIX-64). The *Songs* page has a field of its own on top of its
list, as ProPresenter's library has; the bottom bar's *Find a song or media* stays off for VSA-12's adding by typing. An empty
field lists every song; ↑ and ↓ in the field choose in the list, Esc empties it.

**Alternatives considered:** folding every song at every key (too slow at 10 000 in a debug build); a search per app (a state
per app); the bottom bar's field for this page (it is for songs and media, and for adding).

**Why:** SNG-04's 50 ms at 10 000 songs, measured on the core in the build CI runs; the contract keeps one whole state.

**Reversal trigger:** two apps that search at once in a service; a script of a language outside the Latin letters.

## 2026-12-21 — Edits as files: an outbox beside the library, a thread for the folder, the newest used (LIB-03, LIB-04, VSA-04b)

**Decision:** Each saved edit of a song, service, layout or look is a JSON file `<time>-<random>.json`: `v`, `kind`, `id`, `after`
(the edit it builds on), `time` (ms), `by` (the system's user), `computer` (its name) and `body`, the thing whole, or `gone`. The
writer writes it into `Outbox` in the data folder, synced, before the transaction that records it (`edits`, every edit the own copy
has; `heads`, the edit each thing is at); a transaction that keeps failing writes no new file. A thread of its own copies committed
edits from `Outbox` into the folder and removes them; while it cannot, one line says so and they wait. The folder is
`<data>/Library/Edits` until LIB-01 chooses one. At the start the edits the own copy lacks are taken in from `Outbox` and from the
folder, read on a thread that is waited for at most 500 ms; one edit of a thing is used when it builds on the one there or is newer.
The copy a day has a thread and a connection of its own (FIX-62); the writer waits up to 1 s for it.

**Alternatives considered:** the file written straight into the folder by the writer (a vanished cloud folder would stop the own
copy, against LIB-04); the edit kept in the transaction and written to the folder after it (a power cut between the two would lose
it from the folder); the thing's id in the file name (ids may hold any character, and a name says nothing a sync program needs);
taking in what the folder brings while running (LIB-11 and LIB-14, phase 2).

**Why:** ADR-002: the folder holds edits that never change; the own copy works without it. Written before its transaction, an edit
can only be lost from the own copy, and the next start takes it in again. The thread keeps a slow folder from the commands; 500 ms
keeps a restart within ENG-06's seconds when the folder hangs.

**Reversal trigger:** SPK-04 shows a sync program chokes on many small files or a start reads them too slowly for LIB-14, or the
owner wants edits taken in while running before phase 2.

---

## 2026-12-21 — The own copy: SQLite through `rusqlite` with SQLite built in; `--file` fills an empty library only (ENG-09, SNG-01, VSA-04a)

**Decision:** The daemon keeps the library in `library.sqlite` in the data folder through the crate `rusqlite` with its `bundled`
feature, so the same SQLite is built into the program on Mac and Windows. A table per kind (songs, services, layouts, looks) holds each
thing whole as the core's JSON under its id, `gone` the ids removed, never used again (SNG-01), and `meta` the open service. The start
reads it all; then a thread of its own writes each edit's difference in one transaction, trying again as `live.json` is. `--file` only
fills an empty library; `layouts.json` is taken in once and kept as `layouts.json.taken`. A copy a day goes to `Backups` with SQLite's
`VACUUM INTO`, 30 kept, named by the date in UTC; with `--data` the copies go to `<data>/Backups`, so a try or a test never touches
the real ones. `live.json` stays the place after a power cut (ENG-08).

**Alternatives considered:** JSON files written whole, as CMDMX keeps its shows (no SQLite in CMDMX; ADR-002 and ENG-09 name SQLite,
approved by the owner); columns per field (every new field a migration, and LIB-15 wants a newer file kept whole); the system's own
SQLite (Windows has none to link against); a copy made by copying the file (not whole while it is written); dates in local time
(needs a piece per system, for an hour or two around midnight).

**Why:** SQLite is ADR-002's and ENG-09's; built in, it is one library in Rust on both systems, a library and no platform (ADR-004).
One row per thing makes an edit a small transaction and leaves search (VSA-04c) free to add its own index.

**Reversal trigger:** 10 000 songs make an edit or a start slower than SNG-04 or LIB-14 allow, or the owner wants the copies in local
time.

---

## 2026-12-21 — The library in eleven builds; storage does not wait for SPK-04 (owner)

**Decision:** VSA-04 becomes VSA-04a..04k (`BACKLOG.md`), one M each: the own copy and edits as files first, then search, the text of a
song, breaks and keys, the editor, pictures of slides that are not on, undo, a song's history, rights and use, and last two edits of
one song with the block's hand check. SNG-02 (a tab per language in the editor), SNG-05 (the slides follow within 100 ms, their
pictures when drawn), SNG-09 (once per service), SNG-13 (moved chords spelled by the new key) and ENG-10 (one history, as CMDMX's) are
made precise. SPK-04 comes before the library is shared (phase 2), not before VSA-04.

**Alternatives considered:** SPK-04 before any of VSA-04, as `specs/PRD.md` said; the SQLite file as the truth with edit files added
later; undo per song or page; translations typed between the lines of the first language (ProPresenter's users, SongBeamer).

**Why:** the edits are files on one computer too, so only the folder's place waits for the trial; one history with named steps is what
CMDMX's operators know; a tab per language keeps each text readable (Quelea) and matches `Part.translations`. Research:
`docs/research/library-and-editor.md`. The owner approved the split and its criteria in chat on 2026-12-21.

**Reversal trigger:** SPK-04 shows a sync program cannot carry the edits as small files (then VSA-04b's folder changes), or a build of
the block turns out larger than its M.

## 2026-12-21 — The output's live tests keep what they pass by and own their ports (FIX-51, FIX-26)

**Decision:** A test of `tests/live.rs` that waits for one message keeps the pictures that come before it, and a test that needs a
port free for a while holds its listener for that whole time (closing connections it is not ready for). Where an order of
messages depends on how fast a runner draws, the test forces the slow order (`lay_10_…`: a long slide that is never shown).

**Alternatives considered:** a longer wait (the message never comes, so no wait helps); a margin on LAY-10's 200 ms (the limit was
not the problem); a port outside the ephemeral range (still shared with other programs).

**Why:** FIX-51 lost a picture that came between two states, as on the macOS runner in #55; FIX-26 freed a port that a test beside
it could take. Both were shown forced before they were fixed, and pass 30 and 20 times in a row after.

**Reversal trigger:** a contract change that sends the state and the picture as one message.

---

## 2026-12-21 — Zones in the editor: grabbed by their tag, boxes keep their place, no snapping (LAY-07, LAY-08, VSA-05o)

**Decision:** A zone is drawn dashed over the boxes, with its name in a tag at its top-left; the tag chooses and drags it, the
handles size it, the arrows move it. A box or a zone is chosen, never both. *Add zone* puts a zone a third of the width wide and
the whole height high on the first third where none starts, named *Zone n*. A box keeps its place on the canvas when it is put into
a zone, taken out, when its zone is renamed (the boxes follow the name) and when its zone is removed. A zone drags its boxes along.
A new size is refused when it leaves a zone outside the canvas, and a zone moved on a stage when its boxes would overlap. Zones do
not snap; boxes do. Typed places stay on the canvas, also for a box in a zone.

**Alternatives considered:** a zone list beside the canvas (Resolume's slices; no room at 1280); a box that keeps its place in the
zone when moved in (it would jump); removing a zone's boxes with it; clipping zones when the canvas shrinks; snapping zones.

**Why:** `docs/research/layout-editor.md`, *Zones and the size in the editor*: Figma's frames are grabbed by their name, Resolume's
slices typed and moved by the arrows; nobody documents what a region's contents do, so LAY-08's own rule holds: nothing on the
canvas moves unless the operator moved it. LAY-08 asks snapping for boxes only.

**Reversal trigger:** the owner wants zones to snap, a box to land at the zone's corner, or zones listed beside the canvas.

---

## 2026-12-21 — The type panel: under the canvas, the chords' size as a part, a colour pick one step (LAY-02, LAY-04, LAY-06, LAY-08, VSA-05n)

**Decision:** The chosen box's type is edited in a panel under the canvas, 175 points high also when no box is chosen, with tabs for
the text, the second language (the live place on an arrangement) and the chords. Missing keys show the core's defaults; an edit
writes the whole type into the box's JSON, keeping what the app does not model. The chords' size is a part of the text's on the
panel, canvas units in the core, and keeps its part when the text's size changes. A type of its own for the second starts as a copy
of the text's (yellow on an arrangement), so the picture does not change. Colour picks in a row are one undo step. Outline, shadow
and plate are checkboxes that show their fields (Keynote). A font the Mac lacks is named in one line.

**Alternatives considered:** a column right of the canvas (the canvas would be 270 points wide at 1280); a popover per box (`Desk`
cannot test it, and it hides the picture); the chords' size in canvas units (LAY-06 says a part of the text's); each colour move a
step (a drag in the colour panel would fill the 100 steps).

**Why:** `docs/research/layout-editor.md`, *The type panel*: Keynote's checkboxes that show their fields; the canvas keeps its width;
a panel that only appeared with a box moved the canvas under the mouse, so a click became a drag (seen in the tests).

**Reversal trigger:** the owner finds the canvas too low at 1280 with the panel, or misses the panel's room when no box is chosen.

---

## 2026-12-20 — Before anything is live the engine lists the screens of the look Go brings; the app's slide text has no chords (FIX-37, FIX-44, UI-05, UI-11, SNG-13)

**Decision:** Before the first live command the state's `screens` holds the screens of the look the next live command brings
(the state's `look`), each `null`, and `leading` that look's leading screen; once a slide is live, those of the live look, as
before. The app then lists each screen, black with its name and its output's state, never *No screens.* while a look has
screens. The state's slide and part texts of a song come without chord marks, as the core says the operator sees them
(`Show::shown`); the app shows them as they come.

**Alternatives considered:** the app falling back to `screen_names` (every screen of every look of the library, not those of the
look that comes, and the app choosing what to list is presentation logic); the app taking out the chords itself (a second chord
parser, in Swift).

**Why:** `look` already means "live, else the one the next live command brings"; `screens` and `leading` now follow it, as the
daemon's message to the output did already (`output.rs`). SNG-13 takes chords out everywhere but a box that asks for them.

**Reversal trigger:** a screen that should show something of its own before the first Go (a logo, VSA-06): then `null` becomes its
scene.

---

## 2026-12-20 — *Remove* asks first; *Add box* finds a spot of its own inside the safe area (FIX-32, FIX-38, FIX-42, LAY-08)

**Decision:** *Remove* on the *Layouts* page asks *Remove “name”?* with *Cancel* as the default and *Remove* in red, for a saved
layout or one with changes; a new layout never saved and not changed goes at once. There is no undo of *Remove*: it goes to the
engine and `layouts.json` at once, and undo lasts only while the page is open. *Add box* makes a box half the safe area's width and
a fifth of its height and puts it in the middle, or else in the first free place of the safe area from its top left, else half as
big. On a stage that is all (no room: the line of FIX-31). On a plain layout, where boxes may overlap, a box that finds no free place
goes on the first of those spots where no box has its top left corner, so each box keeps a corner to click.

**Alternatives considered:** undo of *Remove* by sending the layout back (it would outlive the page's undo and could come back
under a look that changed meanwhile); a question and undo both; every new box on a plain layout in the middle, a step down and right
from the last (Keynote's paste; the free place first keeps boxes apart where there is room); scanning the whole canvas on a stage
(the new box lands in the margin, FIX-42).

**Why:** OpenLP asks before a theme is deleted, Keynote on iPhone and iPad before a theme is; the Mac's guidelines ask for a question
where an action cannot be undone. Nobody documents where a new box lands; the hand checks of the page found boxes on one spot
(FIX-38) and in the margin (FIX-42).

**Reversal trigger:** builders want *Remove* undone, or new boxes elsewhere (VSA-05n and 05o may move *Add box*).

## 2026-12-20 — A new stage layout leaves a row free at the top (FIX-31, LAY-08, LAY-06)

**Decision:** *New stage layout* puts its slide box and next slide box under a free row at the top of the canvas (216 units
of 1080), so the first boxes the builder adds, the part and the arrangement, find room there. When a stage is full, *Add box*
says to make a box smaller or remove one. The boxes still do not overlap, each with 4 % of the height as smallest size.

**Alternatives considered:** *Add box* shrinking the largest box to make room (it changes a box the builder did not touch);
naming the box to shrink in the refusal (the free row makes this rare); a new box over the others, as ProPresenter (LAY-06
forbids overlap).

**Why:** the first hand check of the *Layouts* page (`tests/manual/runs/2026-12-20-VSA-05m.md`) found every kind refused on a new
stage layout. ProPresenter and FreeShow start a stage layout near empty and drop a new item in the middle; none has a full stage,
because none forbids overlap (`docs/research/layout-editor.md`).

**Reversal trigger:** builders want the row elsewhere, or want *Add box* to make room by itself.

## 2026-12-20 — The layout editor: five builds, the core's check at *Save*, the app's hand while dragging (owner, LAY-08, VSA-05f)

**Decision:** LAY-08 is made precise: the fullest slide of the service in the picture, drawn by the output; snapping to boxes,
zones, the middle and the safe area within 6 points, ⌘ to drag without it; arrow keys 1 and 10; typed places in canvas units; undo
per step, 100; *Save* first, the screens at the next live command. A layout says whether it is a stage layout (`stage`). What
*Save* refuses (a size out of 16 to 16384, zone names empty or twice, a zone outside the canvas, stage boxes that overlap) is the
core's `Layout::check`, so the daemon refuses it whatever app sends it; snapping and a stage box that stops against another are
the app's handling of a drag. Saved layouts go to `layouts.json` until the library (VSA-04). VSA-05f became five builds: VSA-05f,
05l, 05m, 05n, 05o. Editing looks is IDEA-03.

**Alternatives considered:** a stage layout known by its boxes (a stage without a next slide box would not be one); every mouse
move sent to the daemon to snap (a whole state per move); a placeholder text in the editor, as EasyWorship (hides the slide that
shrinks most); overlap allowed, as ProPresenter (the owner's rule, LAY-06).

**Why:** `docs/research/layout-editor.md`: ProPresenter and Keynote snap to the middle and to other boxes; nobody documents the
distance, undo or safe area, so those are ours.

**Reversal trigger:** the owner's run of VSA-05m finds 6 points too strong or too weak, or a stage layout that needs a box over
another.

---

## 2026-12-20 — Chords on the stage: over the letter, the text pushed apart, only where a box asks (owner, LAY-06, SNG-13, VSA-05k)

**Decision:** What stands between `[` and `]` on one line of a song's text is a chord (`[*…]` a remark). A slide or next slide box
with a chord type draws the chords on a row above their line, each with its left at the left of the letter after it; a wide chord
pushes the text apart so that two chords never touch and each stays over its letter; chords follow their letter when a line wraps,
count in the fit and shrink with the text; with two languages they stand over the first only. Every other box shows the text
without them, a doubled space made one and a line of chords only left out. Slide items, titles, free text and notes are shown as
typed. The begun stage's slide and next slide ask for chords: bold, yellow, 60 % of the text. "Never to the audience" is kept by
the layout: chords show only where a box asks, and no begun layout asks outside the stage.

**Alternatives considered:** the next chord moved right instead of the text pushed apart (FreeShow: the chord leaves its
syllable); a hyphen in a word pushed apart (ChordPro; more to draw, no one asked); a switch per screen for the audience (the core
cannot know which screen the audience sees); chords in free text and notes too (they are not a song's text).

**Why:** `docs/research/stage.md`, chords: everyone anchors the chord on the letter after it, on a row above; FreeShow's bugs
show what goes wrong when chords do not follow their letter.

**Reversal trigger:** a band on the owner's run that cannot read the chords at 60 %, or singers who find the gaps in the words
confusing.

---

## 2026-12-20 — The stage's boxes, and chords as a build of their own (owner, LAY-06, LAY-01, VSA-05d)

**Decision:** A stage layout may show, besides the slide: the next slide (what Go brings, also the first slide of the next item;
empty after the last slide of the service), the next title (empty while the next slide is in the live item), the label of the live
part, the live song's arrangement with its place marked in the box's second type (yellow without one), and the live item's note.
The stage changes with a live command only. The begun stage layout's slide boxes shrink no smaller than 4 % of the height and do not
overlap; that the editor keeps them apart is VSA-05f's. Chords on the stage are VSA-05k, a build of their own; clock, countdown,
video time and the stage's message come with VSA-06 and VSA-07.

**Alternatives considered:** the next slide empty at the end of an item, as ProPresenter (the singers lose the next song); the
arrangement as a list of boxes (more drawing for the same reading); chords in this build (two builds of size M in one).

**Why:** `docs/research/stage.md`: every program shows current and next; nobody handles the end of a song well; OpenLP's title of the
next item and order of parts are the most useful additions.

**Reversal trigger:** singers on the owner's run who find the next song's first slide confusing at the end of a song.

---

## 2026-12-19 — Two languages in one layout; the second's type is its letters only; the starters are named as an operator reads them (LAY-04, LAY-09, VSA-05j)

**Decision:** Both languages of a box are laid out as one text, the second's pieces with their own font, weight, size, spacing,
capitals and colour; outline, shadow, plate and alignment are the box's (the first's). The second's size is the first's times the
ratio of the two sizes the layout gives, so one search for the size shrinks both. A box for the second only uses the box's own type,
also when it shows the first for want of a translation. A blank translation is none. The screens of the starting looks are named
*Room*, *Stream* and *Stage*, as the operator sees them; a library's own looks keep their names, so a library with a look of its own
lists both.

**Alternatives considered:** each language in a box of its own, fitted apart (sizes differ, LAY-04 forbids); the second with its own
outline, shadow and plate (more to set, no one asked); lower-case screen names as in the test files.

**Why:** the smallest drawing that meets LAY-04 and measures right; the rest of LAY-02 for the second can follow when a layout needs it.

**Reversal trigger:** a layout that needs the second language with its own outline, plate or alignment.

---

## 2026-12-19 — Looks per kind and layer, two languages per part, and what CMVERSE begins with (owner, LAY-04, 05, 09, VSA-05c)

**Decision:** A look gives each screen a layout per kind of item, one for the rest, and the layers it shows; choosing a look is a
live command that keeps the slide and the place, and the look stays until another is chosen or another service is opened. Its fade
comes with LIV-11 (VSA-06); until then a cut. The second language is a part's translation in the language the look names, else the
part's first; a box shows the first, the second or both, line by line or under each other, the second with its own type and
shrinking with the first; a part without the translation shows the first, also in a box for the second. CMVERSE begins with five
layouts and the looks *Service* and *Two languages*, on *Room*, *Stream* and *Stage*. VSA-05c is split: looks (VSA-05c), then
languages and the starters (VSA-05j). The item's own look (SVC-04) and what comes after it are VSA-12's.

**Alternatives considered:** two languages in two boxes that fit each by itself, as ProPresenter's Bible (the sizes differ); line by
line only, as Quelea (its users ask for blocks); the language chosen per screen rather than per look; one build for all of it (two
tasks of size M, against the rule of builds).

**Why:** `docs/research/looks-and-languages.md`: nobody has two languages well; Holyrics and Quelea come closest. The owner approved
the spec and the split in the build session.

**Reversal trigger:** a bilingual church that needs a different second language on two screens at once, or a stream that needs
its own language in the *Two languages* look.

---

## 2026-12-19 — *Identify* is a word to the output, the test picture a state of the scenes; the lock refuses both ways (OUT-02, OUT-08, OUT-09, VSA-05i)

**Decision:** *Identify* goes from the app to the daemon to every output as a message of its own (`identify`, as `quit`), never kept:
the output puts the display's number, as the Screens page counts it, with name, size and rate in a window over the middle third of
that display, as `cmverse-output numbers` does, and closes it after 5 s; a second one within the 5 s counts them again. Any display
may be identified, the operator's own too; a mirror cannot, as the system gives it no place of its own, so the app has its button off.
The test picture is a set of output names in the daemon, not saved, sent in every `scenes` as `test`. The output draws it at the
output's size (declared, else its display's) with `cmverse-draw`; the line that moves is laid over it by the feed at every refresh,
from the count of refreshes, so nothing is drawn again for it. The safe area drawn is 5 %, the title-safe of broadcast and the
`safe` of the layouts. Under it the routes are followed as before and said in `on`, so Go goes on, `output.on` stays true and the
scene is there at the next refresh when it goes. *Lock screens* refuses the command `test` both ways, as OUT-08 says: a test picture
still on when a service goes live stays until the lock is opened and it is switched off.

**Alternatives considered:** *Identify* drawn into the output's own picture (no picture on a display without an output, nor on the
operator's own); the daemon timing the 5 s (a state for something that is no state); the test picture drawn in the app (it would not be
what the output does with its size and routes); the line drawn into the picture (a drawing of the whole picture at every refresh);
switching the test picture off allowed while locked (a softer lock than OUT-08 says; the owner chose to keep OUT-08 as
written, 2026-12-19).

**Why:** the smallest change of the contract that keeps both programs saying whole states, and nothing drawn per refresh but one line.

**Reversal trigger:** the owner wants the test picture to go off by itself, or to be switched off while locked, when a service goes live.

---

## 2026-12-19 — Routes are set by one command of all of them; the lock is the daemon's and comes when a slide comes on (OUT-09, OUT-13, VSA-05h)

**Decision:** The app sends every route of the computer at once (`routes`), as the daemon and the output send whole states; the daemon
writes `routes.json` with the saver of `live.json`, made for any file. *Lock screens* is a flag of the daemon's main loop, not of the
core and not saved: it comes on whenever a slide comes on while none was on, so at the first live command, at the first after a
start (black until then), and when an output still shows the saved slide after a start (ENG-06), which is a service going live
again too. The editor offers no output on the operator's own display, since the app's window is there (OUT-03), nor on a mirror
(OUT-02). The state names every screen of the library's looks (`screen_names`), so routes can be set before a look is live.

**Alternatives considered:** a command per change (add, rename, move a route: more commands and two apps that can disagree half
way); the lock in `Show` and saved in `live.json` (more code, and after a start nothing is on, so the rule gives the same);
the main display offered with a warning (ProPresenter: the operator loses the app's window on it).

**Why:** the smallest contract that holds OUT-13's whole-or-nothing, and one rule for the lock where the screens' state is known.

**Reversal trigger:** an operator who must set routes on the main display, or a Black and Logo (LIV-08, VSA-06) that make "none on"
mean something else: then the lock's rule is looked at again.

---

## 2026-12-19 — The Screens page in three builds; *Identify* goes by itself, the lock comes by itself (owner, OUT-02, 04, 08, 09, 10, 13, VSA-05b)

**Decision:** VSA-05b is three builds: the displays and the state of each output (VSA-05b), routes set in the app and *Lock screens*
(VSA-05h), *Identify* and the test picture (VSA-05i). OUT-02, 04, 08, 09 and 10 are made precise and OUT-13 is added: *Identify* shows the
number for 5 s and goes by itself; an output is *On*, *Waiting* or *Gone*, its routes kept while its display is away; the test picture is
per output and refused while locked; the lock refuses routes, layouts, the test picture and *Identify*, comes by itself when a service goes
live, and once opened stays open until it is closed or a service goes live again. The output tells its displays and the state of each
output in its answer; the daemon passes them on as `displays` and `outputs`.

**Alternatives considered:** one build for all of it (two tasks of size M, against the rule of builds); a lock by hand only, as FreeShow
and MadMapper (nothing guards the routes in the first minutes of a service); *Identify* as a switch, as Resolume (a number left on a wall);
the app listing the displays itself (two programs that may disagree on who is who, and nothing for Windows).

**Why:** `docs/research/screens-and-routes.md`: identify is common, a state per output and a lock are rare, and nobody documents displays
known again or a display that went. The owner approved the spec and the split in the build session.

**Reversal trigger:** an operator who needs to change a route in the middle of a service often enough that the lock gets in the way.

---

## 2026-12-19 — The routes are a file of the computer; the output opens a window only when told (OUT-01, VSA-05a)

**Decision:** The routes are `routes.json` in the engine's data folder, read at start, and go to the output in every `scenes` as
`outputs`. The output makes its outputs when the scenes come: a file each with `--memory`, a window each on a display, found by its
identity on the main thread. No window opens before the first scenes, so a display without a route is never touched. One feed per
output draws all its routes in one pass. `--screen`, `--display` and `--window` concern only the output of the leading screen.

**Alternatives considered:** the routes in the library (they belong to the computer, not to the songs); the output reading the file
itself (two readers that can disagree, and the engine must know them for OUT-12); the windows opened at start from a list on the
command line (a change of routes would restart the output and blink every screen).

**Why:** the Screens page (VSA-05b) will change the routes while the output runs, so the output has to make and close windows as it
is told anyway.

**Reversal trigger:** routes that change during a service often enough that reading them only at start of the engine hurts: then
the command of VSA-05b, which it needs anyway.

---

## 2026-12-19 — Routes name screens and outputs; until one is set the leading screen goes to the second display (owner, OUT-01, OUT-12, VSA-05a)

**Decision:** OUT-01 is extended and OUT-12 added. A route takes a screen, or a part of it, to a place on an output in its pixels,
and names the output, never its kind, so NDI and SDI are routed as displays are. Where no route lies an output is black; a display
without a route is not touched; the routes belong to the computer. Until a route is set, the leading screen goes whole to the one
display that is neither the main one nor a mirror: the decision of 2026-12-17 is now a criterion. *On* and *ready* count the
screens with a route, and until one is set the leading one (FIX-10). A guest source plugged into the room's picture is IDEA-02, not
a criterion yet.

**Alternatives considered:** a screen that must always be told (nothing on screen for a new user, as OpenLP's first run); counting
only the screens in the output's answer (an output that shows nothing yet would be in step, FIX-10); a pass-through from an input
straight to an output that no live command touches (the house would lose control of a guest's picture, IDEA-02).

**Why:** QLab, Resolume and ProPresenter keep content on screens and the plugs in routes, and use a splitter as places on one output
(`docs/research/screens-and-routes.md`). Nobody documents what an uncovered part shows; black is our show-proof rule.

**Reversal trigger:** a setup that needs a screen on an output by its kind, or an operator who waits for a screen that has no output.

---

## 2026-12-18 — SPK-01: the trial is built on the output itself; its run waits for a second display (SPK-01)

**Decision:** the trial measures with the output as a library (its windows, feeds, pace and present times) instead of a program of its
own, so its numbers hold for what VSA-05 builds. The second display was not at hand, so the trial ships with a checklist for the owner
(`tests/hardware/spk-01.md`) and SPK-01 stays gate 3. PRJ-08 and OUT-11 stay as they are until the run has numbers.

**Alternatives considered:** keep the branch open until the display is back (a week with one build blocked); a bare Swift program as
SPK-02's control (measures macOS, not the output's own pace).

**Why:** the owner wants one build at a time, and VSA-05 does not need the numbers to start. Every source found
(`docs/research/display-sync.md`) already says separate outputs of one Mac are not promised to be in step, which PRJ-08 allows for.

**Reversal trigger:** the run shows two displays in step; then PRJ-08 may promise more.

---

## 2026-12-18 — UI-11: a changed picture within 0.2 s, a moving one at least 5 a second (owner, VSA-03d)

**Decision:** UI-11 no longer asks for 5 pictures a second of every preview. A changed picture is in the app within 0.2 s of the screen
showing it; a moving picture comes at least 5 a second. The first part is built with VSA-03d, the second with VSA-07 (video).

**Alternatives considered:** keep *at least 5 a second* for all previews (a still slide sent again and again, with nothing new in it); only
*on each change* (says nothing about how fast, and nothing about video).

**Why:** the review of #25 found the criterion and the build apart: the output sends a picture on each change. For a still slide 0.2 s
says the same as 5 a second, without sending what did not change. The owner chose this in the planning session.

**Reversal trigger:** an operator who misses a change in the previews that the screens already show.

## 2026-12-18 — The pictures of the screens travel through the daemon; *Quit* is CMDMX's (UI-11, UI-14, UI-18, VSA-03d)

**Decision:** The output draws every screen it is told, also one without a display, a second time at 960 × 540 on a thread of its own,
and sends it as a PNG in a `picture` message on its connection with the daemon once that screen shows it, and again on every new
connection. The daemon passes it to every app as it is, keeps the last one of each screen for an app that comes later, and forgets
them with the output's connection. The app shows a screen's picture while an output is there. *Quit* in the app menu, ⌘Q and closing
the main window are one: it asks while an output is there, with *Cancel* as the default button, sends `quit` and starts no engine again.

**Alternatives considered:** a file per screen that the app reads (a second Mac, as CMDMX has, cannot read it; a disk written at every Go);
a port of the output for the app (a second server, and the app has to find it); reading the display's frame back from the GPU (work on the
thread that feeds the display); a picture in every `state` (large states after every edit); pictures several times a second whether they
changed or not. Closing the window that leaves the screens on, as until now: CMDMX asks at both, and an operator should not have to know the difference.

**Why:** nothing on the thread that feeds a display waits for the app or does more work: the preview is drawn and encoded beside it, and an
app that is slow is let go by the daemon as before (ENG-05). The painter breaks a line at the same word at every size (LAY-10), so the small
picture is the large one made smaller. A still picture changes only at a live command, so sending it on a change is faster than 5 a second.

**Reversal trigger:** a moving picture on a screen (video, VSA-07; a countdown, VSA-06), which needs a picture at least 5 times a second;
a picture over 768 KiB (photos as backgrounds), which the output does not send: then JPEG or a smaller picture.

## 2026-12-18 — Editing the service while it runs (SVC-01, 03, 13, 14, VSA-03c)

**Decision:** *Add*, *move* and *remove* are three commands of the contract; the core builds the new service from them and checks it as
before, so the live item stays, and the copy the screens draw from is not touched. A place is "after this item" or "first", and the app
chooses the id of a new item. A blank is one empty slide that shows the background alone; media and countdown items are in the list
and Go passes them by until VSA-07 and VSA-06. *Remove* is in the item's menu and asks nothing; the Delete key waits for undo (ENG-10).
Until search (VSA-04, VSA-12) the state carries the library's songs, so that one can be added.

**Alternatives considered:** the app sending the whole edited service (two apps would overwrite each other, and the app would shape the
service); places by number (an app a moment behind puts an item elsewhere); ids made by the core (the app could not point at what it
just added); the Delete key now, as every program compared has it (`docs/research/service-editing.md`).

**Why:** what the room sees must not depend on how the list is edited, and no program compared says what happens to *next*: here it
follows the live slide in the new order (SVC-03). Without undo a key pressed by mistake costs an item for good.

**Reversal trigger:** a library so large that the state is slow to send, before search is there; operators who miss the Delete key.

## 2026-12-18 — How the daemon watches the output (ENG-05, 06, 07, VSA-01g)

**Decision:** A daemon that starts again lets the output's first answer decide: when what it shows is the saved slide, or the slide of the Go
after it, that is what is on and nothing changes on screen; anything else, and an output with nothing on, leaves the screens black (ENG-08).
The daemon starts the output only when it is told the program (`--output`); it waits a second for an output that is still there to connect
first, starts one that stopped again at once, then after 1, 2, 4 … 30 s, as CMDMX restarts its media helper. *Quit* tells the output to stop,
stops the one the daemon started if it is still there after a second, and ends the daemon.

**Alternatives considered:** a pid file to find an output that runs (CMDMX's app keeps one): the second of waiting does the same without a file.
A default program beside the daemon: in tests and in a checkout it could open a window over the owner's display. Giving up after some crashes:
the screens then stay without a picture for the rest of the service.

**Why:** an output that kept the picture is the best witness of what is on, and the operator needs the next Go to follow from there. Thirty
seconds between starts costs a Mac nothing.

**Reversal trigger:** two outputs on one display in practice; then the output keeps a lock (VSA-01h). The app bundle gets the output (VSA-14),
and with it a place the daemon knows by itself.

## 2026-12-17 — The output shows the screen that leads, and the trial has a window (ENG-04, VSA-02c)

**Decision:** The daemon names the leading screen in what it tells the output, and an output that was not told another shows that one. Which screen
goes to which display is VSA-05. To try CMVERSE on one display the picture can be in a small window, plainly named a trial; it is asked for by a word.

**Alternatives considered:** the first screen by name; a screen that must always be told. Full screen on the only display: it covers the app.

**Why:** the app shows that screen largest already, so both show the same. A new key needs no new version of the contract.

**Reversal trigger:** VSA-05's routes, which then say it for every display.

## 2026-12-17 — A part's letter goes at once when no number can follow (LIV-02, VSA-03b)

**Decision:** `C` is sent the moment it is pressed when the live song has one chorus. With a second one it waits half a second for its number, and
`V` alone, which is no part, waits three seconds and then does nothing. Every part counts, also those the arrangement leaves out.

**Alternatives considered:** the part at once and the number as a correction: the room sees the first chorus for a moment. Always waiting: the key
that is used most is then always late. `C` and then Enter, as EasyWorship: one key more, and Enter is *Prepare*'s.

**Why:** what is on the screens has to be right first and quick second, and in most songs this gives both.

**Reversal trigger:** operators miss the number often, or feel the half second in songs with two choruses.

## 2026-12-17 — A click on an item looks, a click on a slide is live (UI-07, UI-08, UI-09, VSA-03b)

**Decision:** Choosing an item in the service only shows its slides in the middle; nothing goes to a screen. The middle then stays there,
also when Go moves on, until *Go to live* or until something of that item is live.

**Alternatives considered:** a click on an item that brings its first slide: one click less, and a slip of the hand is in the room.

**Why:** UI-08 speaks of *looking at another item*, and ProPresenter's playlist works the same way.

**Reversal trigger:** operators click an item and wait for it to be on the screen.

## 2026-12-17 — A video never skips to catch up, and the display's queue stays as it is (MED-06, VSA-02b)

**Decision:** When the display holds a picture a refresh too long, the video goes on with the next frame, a refresh later than before. The
pictures that wait for the display are never emptied, also not at a change of slide. After more than six refreshes without a picture,
the video goes on where it would have been.

**Alternatives considered:** the trial's way, which skips a video frame after each slip so that Go stays a refresh or two faster:
130 frames in ten minutes in a window; the same only at a change of slide.

**Why:** a hold of macOS is one small hiccup; skipping after it makes two. ENG-03 counts until the picture is handed over, and that stays
within 50 ms. Until it is seen, Go takes 45 to 70 ms, measured full screen.

**Reversal trigger:** operators feel Go as slow (VSA-02c measures it), or sound that has to stay with its picture (MED-05, VSA-07).

## 2026-12-17 — The pointer is sent back, not hidden (OUT-03, VSA-02b)

**Decision:** The output is a plain window over the whole display, above everything else of the Mac, that never takes the keyboard. A pointer that comes on
it is put back on the nearest other display. Once a second the program looks which windows lie above its own and names them.

**Alternatives considered:** hiding the pointer: the Mac lets only the program in front do that; from the background it takes a private call that can
stop working with any update. macOS's own full screen: one setting of *separate Spaces* then turns the other displays black. Taking the
display over altogether: no other program can use it, and a crash can leave it dark.

**Why:** it works the same with *separate Spaces* on and off, with public calls only. No page was found that says how ProPresenter does it (?).

**Reversal trigger:** the owner's run shows a flash of the pointer that the room can see, or a window of the Mac above the picture.

## 2026-12-17 — A display is known by maker, model and number, then by the system's own name for it (OUT-02, VSA-02b)

**Decision:** First the display that is the same in all four; then, on another cable, the one with the same maker, model and number, only when it is the only
one left over. Two of a kind without a number on other cables are not guessed: the operator chooses.

**Alternatives considered:** the system's name alone: no page says that it stays with another port. The order: it changes.

**Why:** a picture on the wrong wall is worse than a question.

**Reversal trigger:** displays that tell another number over HDMI than over DisplayPort, in the owner's run.

## 2026-12-17 — The word GO is 24 points (UI-02, owner)

**Decision:** The word GO stays 24 points, as in CMDMX. UI-02 names it beside 10, 12 and 16; nothing else in the app may have that size.

**Alternatives considered:** GO at 16, the largest of the three sizes.

**Why:** the GO block is at the same place and looks the same in both programs (UI-10); found by the review of PR 15.

**Reversal trigger:** CMDMX changes the size of its GO.

## 2026-12-17 — The app starts the daemon when nobody listens, and never stops it (VSA-03a)

**Decision:** The app connects first. Only when the connection is refused does it start the daemon from its own bundle, and again when that
one stopped. It keeps no pid file and stops nothing when it closes; *Quit* that asks and stops all three comes with VSA-03d.

**Alternatives considered:** CMDMX's way: start at launch, keep a pid file, adopt and watch a daemon that still runs, stop it on quit.

**Why:** here the daemon must outlive the app (ENG-05), so a daemon that runs already is the normal case and needs no code of its own.

**Reversal trigger:** two daemons at once in practice, or VSA-01g's watch from the output asks for a pid.

## 2026-12-17 — A line that is too wide breaks first, then the text gets smaller (LAY-03, owner)

**Decision:** The box and its font size decide. A typed line wider than its box continues on the next line at the size that was set; only
when the lines do not fit in the box does the text get smaller. There is no setting for it.

**Alternatives considered:** a typed line that stays one line and makes the whole text smaller.

**Why:** owner: "Afhankelijk van hoe het is ingesteld, wij hebben in ProPresenter bijvoorbeeld 2 regels altijd als tekst, dus hij breekt
eerst af en dan gaat hij naar de 2e regel en dan verkleint hij."

**Reversal trigger:** one word left alone on a line bothers the operators in real services.

## 2026-12-17 — The app's own font is Inter, and what goes with the letters is measured in their size (LAY-02, LAY-03)

**Decision:** Inter is in the program and replaces a font that is missing. Outline, shadow, plate margin and line and letter
spacing are parts of the text's size, so text that gets smaller keeps its look. The safe area is 5 % of the width and height at
every edge, EBU's advice for graphics (R 95), and a layout can set another. A box that lies wholly outside it is drawn where it is, and
the operator is told: text that is gone is worse.

**Alternatives considered:** Source Sans and Noto Sans, under the same licence: a file per weight, or less like the app's
own type. A font of the system: Mac and Windows would break a line elsewhere. An outline in points: it swallows small letters.
No safe area by default, as screens no longer cut off an edge: then LAY-03 would promise nothing.

**Why:** Inter comes as one file with every weight, reads well from afar and has the letters of all European languages, Greek and
Cyrillic. The SIL Open Font License 1.1 lets it be shipped with any program, paid or not, and leaves the licence of ours open.

**Reversal trigger:** users turn the safe area off nearly every time, or miss a script that a font of the system does not give.

## 2026-12-17 — The output connects to the daemon, and both always say everything (VSA-01f)

**Decision:** The output is a client on the daemon's own port, at `/output`. It speaks first and says what is on. The daemon sends all
screens, each with its scene and the one Go will bring; the output sends all that is on, ready and wrong. A scene is known by
an id made from its content.

**Alternatives considered:** a port or pipe of its own, which needs a second server and, for a pipe, a piece per system; the daemon as the
client, but it is the one that comes back (ENG-06); separate messages for a change, an acknowledgement and an error; numbers as
ids, which mean nothing to a daemon that started again.

**Why:** a connection that is new and one that was never lost are the same case, as with the app. The same scene twice has
one id, so a repeated chorus cannot flicker and a daemon that comes back can see that what is on is what it saved.

**Reversal trigger:** something that must reach the output many times a second, or scenes so large that one message is felt in ENG-03.

## 2026-12-17 — After a power cut: the place is kept, black lies over it (ENG-08, VSA-01e)

**Decision:** One file holds the open service and the copy the screens are drawn from. After a start the live slide is still the live one, with
black over every screen; any live command that works takes the black away. Go brings the next slide, as after a clear (LIV-06).
A damaged file is set aside and the service starts at its beginning.

**Alternatives considered:** Go that first brings back the slide that was on, which is what *Restore* is for; saving only the place,
but then an edit of the live song would show after a restart (ENG-02); nothing live after a start.

**Why:** Go does the same thing everywhere. Until *Restore* is built (VSA-06) a click on the live slide brings it back.

**Reversal trigger:** operators press Go after a restart and miss a slide.

## 2026-12-17 — Green PRs merge by themselves; the licence waits (ARV-16, owner)
**Context:** ARV-16 asks for five PRs in shadow and a look back after a week. Fifteen went through in two days; two were green and
nothing in those needed a repair (`tests/manual/runs/2026-12-17-HAR-02.md`).
**Decision:** `AUTOMERGE` goes on now, without the week. What counts as green stays as it is: the engine, the output and changed
criteria stay the owner's. The licence, for CMDMX and CMVERSE together, is decided before the first public release (VSA-14).
**Alternatives considered:** deciding after the week, around 24 December; leaving it off.
**Why:** a PR with only texts and tables costs the owner a question and carries little risk; what the room sees is never green.
**Reversal trigger:** a PR that merged by itself needs a repair.

## 2026-12-17 — The Mac app is SwiftUI, as CMDMX's; Windows gets its own (ADR-004, owner)

**Decision:** CMVERSE is built as close to CMDMX as possible: the same architecture, languages and tools. So the app on the Mac is
SwiftUI and Windows gets an app of its own. CMDMX still has to go to Windows too; what both use there is chosen once, before
phase 2's WIN. CMDMX's colours stay as they are, also its faintest grey; UI-15 now says what that grey may be used for.

**Alternatives considered:** one app for both systems in Tauri (SPK-05), advised because each window is made once; a lighter grey.

**Why:** owner: "Ik wil ook wat build zo dicht mogelijk in de buurt komen van CMDMX, dus apparte apps, SWIFT voor MacOS zoals we ook
in CMDMX doen, ik wil niet een nieuw platform hier opzetten. Architectuur moet op elkaar lijken."

**Reversal trigger:** CMDMX itself goes to one app for both systems.

## 2026-12-17 — Music in phase 1, from own files (IDEA-01, owner)

**Decision:** Playlists of sound files are in phase 1 (MED-09..12, VSA-16). Music that belongs to an item fades out when another item is live.

**Alternatives considered:** playing Spotify inside CMVERSE: its rules forbid it (IDEA-01). Music that plays until someone stops it:
kept as a choice, not the default.

**Why:** the owner wants music in a service, and ProPresenter does it with files.

**Reversal trigger:** operators turn on *Keep playing* nearly every time.

## 2026-12-17 — The output is written in Rust with wgpu (SPK-02, ADR-004)

**Decision:** The trial says yes, so VSA-02 is built in Rust: wgpu draws, Parley and vello_cpu make the text, AVFoundation decodes
on the Mac. wgpu is pinned to one version; a newer one is a PR of its own in which the loop and the latency are measured again.

**Alternatives considered:** Swift and Metal for the Mac (ADR-001), the way back if the trial had failed; not built, because
Rust did not fall short. cosmic-text and glyphon for text: no outline or shadow.

**Why:** measured on the owner's Mac: no frame is lost or repeated where the video starts again, the decoded picture is not
copied, and Go is handed to the display within 18 ms, 95 of 100 times, where ENG-03 allows 50. Still
open: ten minutes at 60 fps without one dropped frame (MED-06). In a window 23 of 36,000 were lost, and 130 with
the quickest Go; a bare Swift window slips too. A real display must show it. `docs/research/rust-output.md`.

**Reversal trigger:** that of ADR-004: VSA-02 cannot hold ENG-03 or MED-06 with real displays and NDI on the owner's Mac, or
two wgpu versions in a row break the video piece for more than a day's work.

## 2026-12-17 — The trial of one app is made in Tauri (SPK-05)

**Decision:** SPK-05's window is made in Tauri 2: a page in the system's web view, with Rust behind it. Only the trial: whether the app
becomes one app for both systems is the owner's choice, still open (ADR-004, point 3).

**Alternatives considered:** Electron, Slint, Qt, Flutter, egui and Iced, compared in `docs/research/app-toolkits.md`.

**Why:** Rust beside the engine, the system's own text fields and screen readers for preparing songs, and the same page can go into
Electron later. It keeps within UI-17 on the owner's Mac.

**Reversal trigger:** the owner finds the window not direct enough beside CMDMX, or the two web views ask for a page each.

## 2026-12-17 — The app gets the whole state after every change

**Decision:** The daemon sends an app one kind of message: everything it needs to draw, at once on connecting and again after
every change. What is wrong is part of it, as a list of lines that are true now. A refused command is such a line until a
command works.

**Alternatives considered:** a snapshot and then only what changed, as CMDMX does; warnings as separate messages that pass by.

**Why:** an app that comes back and one that never left are then the same case, so ENG-05 and the *until it is solved* of ENG-12
need no code of their own. CMDMX sends parts because its state changes forty times a second; here it changes with Go. A
service is some tens of kilobytes, on one computer.

**Reversal trigger:** something that changes by itself many times a second, such as a video's place or meters, or a
service so large that Go is felt to be slow in the app. Then that part gets a message of its own.

## 2026-12-16 — Text fits its box, set per box, and nothing is cut off (LAY-03, LAY-06, owner)

**Decision:** As in ProPresenter: every text box has its own font size and adapts the text to the box. Nothing is cut off or left
out, on the stage neither. The comparison is in `docs/research/presentation-apps.md`. It also settles the key for a part
that is sung more than once (LIV-02): the live one again, else the next, else the last before, as built in VSA-01b.

**Alternatives considered:** leaving out the last lines of the next slide on the stage, as LAY-11 said for an hour; a fixed size
that may overflow; FreeShow's key, which goes to the next chorus when one is live.

**Why:** owner: "je maakt een layout voor die pagina en daar kan je ook per textbox het font grootte instellen, dus 2 regels moet
altijd passen met een dynamisch font. Er wordt niks afgekapt!"

**Reversal trigger:** singers cannot read the next slide from their place in a real service.

## 2026-12-16 — One slide, a layout per screen (LAY-11, owner)

**Decision:** The stream shows the same whole slide as the room, in its own layout, with one Go. The pieces of LAY-11 are gone.

**Alternatives considered:** showing the slide in pieces on a screen with less room, with extra presses of Go.

**Why:** owner: in ProPresenter "hebben we dat gewoon met 2 verschillende looks opgelost, 1 look voor ondertiteling voor stream,
1 look voor tekst op scherm". It works and costs the operator nothing.

**Reversal trigger:** text on the stream turns out too small to read in real services.

## 2026-12-16 — All of CMVERSE on Mac and Windows, the Mac first (ADR-004, owner)

**Decision:** The whole program runs on Windows too in the end, screens included; macOS is released first. The core stays in
Rust (owner). Proposed with it: the output in Rust after SPK-02, the app chosen by the owner after SPK-05, preparing on
Windows in phase 2 and its screens in phase 4.

**Alternatives considered:** a separate Windows editor (ADR-003, replaced); an output in Swift and a second one for Windows.

**Why:** owner: "de volledige app CMVERSE moet uiteindelijke cross platform worden, maar MacOS is de eerste waar we het op
uitbrengen"; "core wil ik in Rust houden! Net als CMDMX!"

**Reversal trigger:** SPK-02 fails in Rust on the Mac.

## 2026-12-16 — The screens are computed from a copy taken at the live command

**Decision:** The core keeps two things apart: the library and service as they are being edited, and a copy of what the live item
needs (its song, the service, the look and its layouts), taken anew by every Go, Back and jump. Scenes come from the copy
alone. *Update live* (LIV-09) and choosing a look (LAY-05) will each refresh their own part of it.

**Alternatives considered:** computing from the library and blocking or tracking edits of what is live, so every new command
would have to remember to; a live state that holds ready-made scenes, which a preview or another look cannot use.

**Why:** ENG-02 then holds by construction: a command that is not live has no way to reach a screen. Saving an edited layout
also waits for the next Go, because ENG-02 names *Update live* as its only exception.

**Reversal trigger:** a layer that must follow the library at once, or a copy that is too slow for ENG-03.

## 2026-12-16 — Quit stops everything; daemon and output watch each other

**Decision:** Proposed with the split of VSA-01, approved by merging its PR. *Quit* asks and then stops the app, the daemon and
the output, as in CMDMX. A crash of any of the three changes no screen. The output starts the daemon again and the daemon the
output, so nothing has to be installed in macOS to watch them.

**Alternatives considered:** screens that stay on after *Quit* (ENG-05 said so and UI-14 the opposite); a launchd agent as the
watcher, which CMDMX did not take either.

**Why:** the two criteria contradicted each other, and an operator who quits has to be able to get the screens free.

**Reversal trigger:** both stop at once in practice; then a third watcher is needed.

## 2026-12-16 — CMVERSE is built beside CMDMX (owner)

**Decision:** The builds of phase 1 start now and do not wait for the first service on CMDMX. This replaces *Specs and trials now,
builds after CMDMX's first service* below. A trial comes before the build it decides, and holds up no other.

**Alternatives considered:** waiting for that service, as decided earlier the same day.

**Why:** owner: "Het bouwen zelf begint paralel aan CMDMX, dus niet na de eerste dienst op cmdmx".

**Reversal trigger:** the owner, the only tester of both, cannot keep up with what both projects ask to be tried.

## 2026-12-16 — Others may use it after phase 1, at their own risk (owner)

**Decision:** The first public release follows the end of phase 1 (VSA-15), before the owner's church switches. It says plainly
that it is used at one's own risk. The licence has to be chosen before it.

**Alternatives considered:** a public release only after the first service at the church.

**Why:** owner: "Tuurlijk mogen ze dat, op eigen risico". A venue with one projector and a stage screen may have enough with
phase 1, and what others find is fixed before the church switches.

**Reversal trigger:** VSA-15 shows faults that can take a picture off a screen; then the release waits for the fix.

## 2026-12-16 — Designed for everyone; the church is the first venue (owner)

**Decision:** The specs are written for any user and any venue. The owner's church is where CMVERSE is tried first. PAR-01 and
PAR-02 move from *before building* to *the switch* and hold up nothing. What the church showed so far that others need
too is in the criteria: several pictures in one output, for a splitter (OUT-01), and a correction per picture (PRJ-01).

**Alternatives considered:** writing down the whole setup of the church first and closing every gap before building.

**Why:** owner: "We moeten niet teveel in de kerk setup blijven hangen, we moeten op eigen spec ontwerpen, net zoals voor
CMDMX (...) moet natuurlijk voor iedereen zijn."

**Reversal trigger:** the check before the switch finds something large missing; then it comes earlier next time.

## 2026-12-16 — Preparing together: cloud folder, Windows, Planning Center, PowerPoint (owner)

**Decision:** The song library lives in OneDrive or Google Drive, media only on the church's Mac, Windows gets an app for
volunteers, Planning Center and PowerPoint come in. How: ADR-002 (a folder of edits) and ADR-003 (an editor on the same
core), both proposed. All of it is phase 2, so before the switch.

**Alternatives considered:** in the two ADRs. The earlier proposal, one Mac as host (LNK-08), is withdrawn.

**Why:** owner: "vrijwilligers werken eerder et windows dan met mac"; "Ik denk dat we de song database in onedrive of
googledrive ofzo moeten hebben"; "Media leeft alleen op de mac van de kerk".

**Reversal trigger:** SPK-04, or an owner who wants screens on Windows.

## 2026-12-16 — One switch, after phase 3 (owner)

**Decision:** The first real service on CMVERSE comes after phase 3. The phases stay as the order of building. What the venue
uses today is written down first (PAR-01), and the trials of edge blending and SDI come before phase 1.

**Alternatives considered:** a service after phase 1 with NDI to another app for the mixer, as first proposed; CMVERSE for
one output beside the current program during services.

**Why:** owner: "alles wat je noemt hebben wij al nodig vanaf dag 1 als we overgaan, want zo draaien we nu al met
ProPresenter. Dus we kunnen pas echt testen na fase 3." What can stop the switch must then be known early.

**Reversal trigger:** PAR-01 shows that the projectors or a splitter do the blending today; then the switch may come
before the part of phase 3 that they cover.

## 2026-12-16 — A repo of its own, public (owner)

**Decision:** CMVERSE is its own project, `Aottens/CMVERSE`, apart from CMDMX, with one folder beside it on the owner's disk.
The repo is public.

**Alternatives considered:** a subproject of CMDMX, as CMDMXVIZ is; a private repo.

**Why:** owner: "deze wil ik los van CMDMX"; and public because otherwise CI does not run. The owner wants a program that can
be adopted without the rest of the family.

**Reversal trigger:** the same fix has to be made in both repos again and again; then shared code gets a repo of its own.

## 2026-12-16 — The harness of CMDMX (owner)

**Decision:** The working rules, tracking check, risk gate, review and dashboard are ported from CMDMX. `AUTOMERGE` starts off.

**Alternatives considered:** none asked for.

**Why:** owner: "engineeringsharnas wat we hier gebruiken is goed". It is tested and its scripts need only Python.

**Reversal trigger:** the two copies drift apart and a fix is missed in one; then the harness gets one home.

## 2026-12-16 — The working name is CMVERSE

**Decision:** CMVERSE, until the owner says otherwise. The owner asked for a good name and left the choice open.

**Alternatives considered:** CMCUE (a cue is already something else in CMDMX), Beamuh (in the manner of Kikkuh), and CMSCREEN or
CMSLIDE (read as "CMS").

**Why:** a verse is the heart of a song, and the word is in *universe*. No known product was found under it in a quick search
on GitHub, in the App Store and on the web; that is not a trademark search. cmverse.com and cmverse.nl belong to others.

**Reversal trigger:** the owner prefers another name, or a trademark turns up. Before the first release it costs an hour.

## 2026-12-16 — Specs and trials now, builds after CMDMX's first service

**Decision:** The specs and the three trials go ahead. The builds of phase 1 wait for the first service on CMDMX.

**Alternatives considered:** building both at once.

**Why:** the owner put this app after that service (CMDMX, IDEA-87) and is the only tester of both. The trials decide what
the specs can promise and take little of the owner's time.

**Reversal trigger:** the owner wants to build sooner.

## 2026-12-20 — A screen is drawn sharp up to 8K's pixels

**Decision:** A screen is drawn at its layout's size, one canvas unit a pixel, up to 7680 × 4320 pixels in all and the card's largest
side; a larger canvas is drawn smaller in its own shape, with one line for the operator (LAY-07, owner 2026-12-20).

**Alternatives considered:** QLab's 16384 × 16384 drawn as it is; a fixed 1920 × 1080 for every screen, as before.

**Why:** a 16384 × 16384 picture is 1 GiB, and the output holds several per screen (now and next); at 1920 × 1080 a wide room is
blurred in each third. 8K covers a triple-wide room and the usual LED walls (`docs/research/wide-pictures.md`).

**Reversal trigger:** a venue needs a sharp canvas over 8K's pixels, or the measured time per picture (VSA-05g) is too long.

## 2026-12-20 — The editor's picture: the fullest slide by its characters, drawn inside 1920 × 1080

**Decision:** The slide of the open service with the most characters (LAY-08) counts the characters of its first language as the room
shows it: a song's chord marks do not count, a translation does not count, the first of equal slides wins, a slide without characters
is never the fullest. A slide the builder chose that the service no longer has gives the fullest. The output draws the picture at the
layout's proportion, as large as fits in 1920 × 1080, on a thread of its own, the newest of several asked; it is passed to every app
and not kept. Drawing it is allowed while *Lock screens* is on: it reaches no screen.

**Alternatives considered:** counting the translation as well (a two-language box shrinks on both); drawing at the layout's own size,
up to 16384 wide; refusing the picture while locked.

**Why:** the first language is in every layout and is what shrinks first; a picture larger than the app's canvas costs time within the
0.5 s and goes over the 768 KiB a picture may be; the builder may design while a service runs, only *Save* waits for the lock.

**Reversal trigger:** the builder misses the slide that shrinks most in a two-language layout, or the picture is too coarse to place
boxes by.

## 2026-12-20 — The Layouts page: what the app does, and what it leaves to the core

**Decision:** The page edits a copy of the layout in the app (`LayoutDraft`) and sends it whole, by `draw_layout` after every change and by
`layout` on *Save*; what *Save* refuses is the core's `Layout::check`. Places are whole canvas units, typed and shown on the canvas (a box
in a zone counted with the zone's corner). The boxes the editor adds are the kinds the core draws today; LAY-01's image, clock, countdown
and rights come with the builds that draw them. With a box chosen on the page the arrow keys move it and are not Go or Back; Space stays
Go. A dragged stage box clamps across and down, both ways round, and keeps the one nearest the pointer. A new layout has one slide box
over the safe area; a new stage layout a slide box and a next slide box, each with 4 % of the height as smallest size.

**Alternatives considered:** checking the layout in the app before *Save*; fractional places; the arrows staying Go everywhere.

**Why:** the app holds no presentation logic (`ARCHITECTURE.md`); whole units come back from the engine's `f32` as they were sent, so a
saved layout is not seen as changed; Keynote's arrows move the chosen object (`docs/research/layout-editor.md`).

**Reversal trigger:** the owner wants an image or clock box before its drawing exists, or misses Go on the arrows while on the page.

## 2026-12-20 — GPL-3.0-or-later, with an additional permission for NDI and Blackmagic (owner)

**Decision:** CMVERSE's software is licensed under GPL-3.0-or-later (`LICENSE`) with an additional permission under GPL-3.0 section 7
(`LICENSE-EXCEPTION.md`): it may be linked or combined with the NDI SDK/runtime by Vizrt NDI AB (`libndi`) and the Blackmagic Desktop
Video/DeckLink SDK by Blackmagic Design, and their future versions, and the result conveyed, as long as the GPL is followed for CMVERSE's
own code. CMDMX gets the same licence with the same wording. The Inter font stays under the SIL OFL 1.1. This is not legal advice; the
owner may have the wording checked before the first public release (VSA-14).

**Alternatives considered:** MIT; GPL-3.0 without the exception; source-available.

**Why:** it stays open source, and nobody can sell a closed fork. Colourmotion, as the copyright holder, may still sell paid builds (the
family's paid model is still open: CMDMX's IDEA-21). NDI is closed, and whether a GPL program may load it is unclear without the
permission; the same goes for the DeckLink SDK. The permission makes it clear for the user who installs those libraries.

**What follows:** code from others can only go into a paid build if Colourmotion holds the right to license it, so outside contributions
need a contributor agreement before code from others is accepted. Which agreement is an open owner question (`STATE.md`).

**Reversal trigger:** a lawyer finds the exception does not do what it says, or a published version is never relicensed: a licence cannot
be taken back for a version already published, so any change counts for later versions only.

## 2026-12-20 — Claude drives the hand checks, as in CMDMX

**Decision:** every build checks by hand what its tests cannot (mouse, menus, keys, windows, how it feels) before its PR,
with Claude driving the app through a checklist in `tests/manual/` and a run file in `tests/manual/runs/`. The last
build of a block checks the whole block. Only a second display, projectors, SDI or a venue is left to the owner (gate 3).

**Alternatives considered:** checklists for the owner to run (as the VSA-05 builds did until now); a test stop only at the
end of each block.

**Why:** the owner's question (2026-12-20): CMDMX's hand checks are driven by Claude ("Claude drives every step"), and
CMVERSE's builds had left theirs to the owner, so they piled up unrun.

**Reversal trigger:** a hand check that computer use cannot do reliably, or one that takes the screen from the owner too
often.

## 2026-12-21 — A save that is refused is tried again every 50 ms for a second (FIX-53, ENG-08, OUT-13)
**Decision:** the saver of `live.json`, `routes.json` and `layouts.json` tries a refused write again every 50 ms until a
second has passed since it began to fail, then every second; it was ten tries at 50 ms. The file stays the old one or the
new one, whole: a temporary file, synced, then renamed over it.

**Measured** on the Windows runner (a test of its own, not kept): a reader as the tests read (std's `File::open`, every
5 ms) never refused the rename, 0 of 300; a save took 7 ms, 37 ms at most, 145 ms with eight at once. A program that holds
the file without letting it be deleted (`FILE_SHARE_READ` only, as a backup or a sync may) refuses it, error 5, for as
long as it holds it. The two late saves on CI said no line of a refused save: the runner was slow that moment.

**Alternatives considered:** writing the file in place when the rename is refused (not whole after a power cut);
`ReplaceFileW` (refused by the same holder); a longer limit in the tests (the criterion's second is the limit).

**Why:** a holder that lets go within the second now costs nothing, on Windows and elsewhere; one that holds longer gives
the operator's line, as before, until it lets go.

**Reversal trigger:** a holder seen at a venue that keeps the file for seconds at a time.

## 2026-12-29 — *Quit* asks about what is not saved (FIX-109, UI-14, UI-18)

**Decision:** *Quit*, ⌘Q and closing the main window ask when a song or a layout has changes that are not saved: *Save*, *Don't Save*,
*Cancel*, in the one question that also says that the screens go dark. *Cancel* is the default. *Save* quits only once the engine has said
that it is saved.

**Alternatives considered:** leave it (the text is lost without a word); keep a draft and open it again at the next start.

**Why:** the owner's word. A page asks when it is left, so *Quit* did what no other way out does. A draft that comes back by itself is
more to build and to explain, and it would stand beside a library that may have changed.

**Reversal trigger:** drafts that are kept by themselves (a song typed on after a crash).

## 2026-12-29 — A label means the first part with it; the editor names a later one with other words (FIX-110, SNG-03)

**Decision:** in an order that is not empty `C` is the first `[Chorus]`, every time. When a later `[Chorus]` has other words, the editor
says that it is not sung and gives it a free label, such as `Chorus 2`. It renames nothing and stops no save.

**Alternatives considered:** the n-th `C` sings the n-th `[Chorus]`; renaming the second by itself when it is typed.

**Why:** the owner's word, after a comparison. In ProPresenter groups of one name are apart and its guide advises to rename the second;
OpenLP has one part per tag. With the n-th rule a chorus sung three times would change its words by the order alone, and nobody would see
from the line which one is meant.

**Reversal trigger:** an import (SNG-10) that brings many songs with two parts of one label: then the import names them apart.

## 2026-12-29 — An import lists first, keeps yours, and sits in the middle of the window (VSA-11a, SNG-10, SNG-16 to 19)

**Decision:** the open formats come first (text, ChordPro, OpenLyrics, OpenSong), ProPresenter's files after them. Nothing is saved before
*Import* is pressed in the list. A song that differs from yours stays yours, or its file's version comes beside it. *Take theirs*, which writes
over yours, is not built before there is a way back. The list takes the middle of the window and is no modal sheet.

**Alternatives considered:** saving at once with a report afterwards; the file's version wins; *Take theirs* now with only the daily copy to go
back to; a modal sheet.

**Why:** the formats, the list and that yours stays are the owner's word (2026-12-29); the rest is the session's. A library of years is worth more
than a quick import, and a daily copy brings back a whole day, not one song. A modal sheet would take GO and the keys away during a service.

**Reversal trigger:** undo (ENG-10) or earlier versions of a song (SNG-12): then *Take theirs* can be built (VSA-11d).

## 2026-12-29 — An import names two parts of one label apart (SNG-17, after FIX-110)

**Decision:** two parts of one label with other words get the next free number (`Chorus`, `Chorus 2`), and the row says so. The same part written
out twice is kept once, and the order sings it twice. In the editor nothing is renamed; that stays as FIX-110 decided.

**Why:** FIX-110 named this import as its reversal trigger: with many songs at once nobody reads every one, and a second chorus that is
silently not sung would show up in the service.

## 2026-12-29 — `roxmltree` reads the XML of an import (SNG-17)

**Decision:** `cmverse-import` uses `roxmltree` (MIT or Apache-2.0), with document types refused.

**Alternatives considered:** a parser of our own; `quick-xml`, which gives events and leaves the tree to us.

**Why:** a song file is small and is read as a tree. The crate has no unsafe code and no I/O, and without document types a file cannot make it
fetch or unfold anything.
