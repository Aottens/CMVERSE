# Checklist: slides, their breaks, chords and pictures by hand (SNG-06, LIV-02, LIV-09, SNG-13, UI-08)

What the tests cannot: how the slides of a long part look and read, Go and Back over them, and the chords on the stage beside the
room. On one display: `scripts/try.sh window`. The try's *The Long Way Home* has the long parts, the marks and a bridge beside its
arrangement; *Morning Over Water* comes twice, at the end in B♭ in place of G.

## 1. The slides
- [ ] Click *The Long Way Home*: V1 (twelve lines) is two slides of six; C, with `/` in the middle, is one slide of four without
      the `/`; V2 (two blocks with a blank line between) is two slides; V3 (seven lines, `/`, five) breaks at the `/`.
- [ ] No slide has one line alone, and each keeps the label of its part.

## 2. Go and Back
- [ ] Click V1's first slide, then GO through the song: each press the next slide, the room as large as before, no line twice or
      left out. *Next* in the GO block is each time what comes.
- [ ] Back over two parts: the same slides the other way.
- [ ] On V1's second slide press `V` `1`: V1 from its first slide.
- [ ] Press `B` (beside the arrangement, two slides): its first slide; GO its second; GO goes on in the arrangement where it was.
- [ ] The stage: the arrangement names each part once, the live one marked; under it the next slide of the same part.

## 3. A new break waits
- [ ] With V1's first slide live: unlock, *Layouts* (⌘4), *Full text*, make its box half as high (486), *Save*. The room does not
      change, and V1 is three slides of four lines now. One line says that the slide that is on is not in the song any more, none is
      marked *LIVE*, and *NEXT* is the slide with the first line not sung yet.
- [ ] GO: that slide, two lines of it sung before, none left out; the line goes.
- [ ] Make the box high again (972) and *Save*: the same the other way, and the room again keeps its slide until GO.
- [ ] The box one line high (100), the third slide of the first C live, then two lines high (200) and *Save*: `C` goes to the first
      slide of that same chorus, not to the next chorus.
- [ ] The box 800 wide, 100 high, smallest size 80: lines break between their words. V1's first slide live, then 1728 wide again and
      *Save*: the slide is said to be gone, and GO brings the whole line, not the one after it.

## 4. Chords in the item's key
- [ ] The first *Morning Over Water* (G): the stage shows `G C Em D`, as typed.
- [ ] The last one (B♭): the stage shows `Bb Eb Gm F`, over the same letters, `D/F#` as `F/A`; the room shows no chords.

## 5. The pictures in the cells
- [ ] After the start each cell gets the picture of its slide, the ones in sight first, and looks as the room does when it is clicked. The number,
      label, key and edges stay readable; what is past is darker.
- [ ] Another item, and scrolling a long one: words first, then the pictures, without a hitch. Back: the pictures are there at once.
- [ ] GO, GO, GO while the pictures of a long song come in: the room follows as fast as before.
- [ ] Another look: the pictures change to it, never one of the old look beside one of the new for longer than a blink.
- [ ] An edit of the live slide: its cell has the new words, the room and its preview the old ones until GO.
- [ ] *Lock screens* on: the pictures still come.
- [ ] The output stopped by its process id: the pictures stay and the ones that lack come when it is back, without a line about them.
- [ ] VoiceOver, or the names it gets: each cell its number, label and words.

## 6. Done
- [ ] `scripts/try.sh stop`.
