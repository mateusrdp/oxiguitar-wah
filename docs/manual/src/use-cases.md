# How to use it

## Write a wah mark

1. Click the beat where the pedal should move, or select several beats.
2. In the palette on the left, under **Effects**, click **Open Wah-Wah** (the "o") or **Closed Wah-Wah** (the "+"):

![The end of the palette's Effects section: the Open Wah-Wah tool (o) and the Closed one (+) on its last row](images/wah-palette.png)

3. The wah-wah editor opens:

![The wah-wah editor: the mark list on Open, the Q list on Q 4 (Cry Baby), and the pedal's curve from heel to toe across the beat](images/wah-editor.png)

   - The first list is the mark: Off, Open or Close.
   - The second is the pedal's Q: 4 is a Cry Baby's, higher is more nasal and vocal, lower is gentler.
   - **The curve** is the pedal across the beat: left to right is time, bottom to top is heel to toe. Drag the points to shape it. An open mark starts with the pedal going from heel to toe over the first half of the beat.

4. Click **OK**. The mark appears over the beat, and one **Undo** takes it all back.

![The score with an open wah mark, a small "o", above the first beat](images/wah-mark.png)

To change a mark later, select its beat and click either wah tool again.

## Hear it

Press Play. An open mark takes the pedal from heel to toe, a closed mark takes it back, and marks that alternate rock it back and forth. On beats with no mark the pedal is off. It works on any track, and sits before the amp and the equalizer, like a pedal in front of an amplifier.

## Change a mark from the Track tab

On the **Track** tab, the **Wah-wah** section is the same editor, on the beat the caret is on (or the selected beats). Every change goes straight into the score, one Undo step at a time. Pick a mark on a beat that has none to add one. The red X removes the mark.

## Tune the pedal

**Plugins > Wah-Wah Pedal…** sets up the pedal every track plays:

- **Heel**: where the sweep starts, 200 to 800 Hz.
- **Sweep**: how far the toe takes it, 1 to 3.5 octaves.
- **Cry Baby** puts both back to a Cry Baby's (450 Hz, 2.3 octaves).

![The Wah-Wah Pedal window: the Heel and Sweep sliders and the pedal it sounds like](images/pedal-window.png)

OK keeps them for every song; Cancel forgets them. A song that is playing keeps the pedal it started with.

## Let another plugin write the marks

Other plugins, such as the AI assistant, can write and remove wah marks and set the pedal for you, through this plugin's tools: "an open wah on every beat of bar 5 of the lead guitar", "take the wahs off the solo", "a narrower pedal". They write exactly what the window would, and Edit, Undo takes each change back.

## Good to know

- The open and closed marks are part of the score. Guitar Pro files keep them, and anyone opening the file sees them.
- Your curves and Q values are kept in the song's `.oxg` file beside it, since no score format has room for them. Share that file along with the song to keep them.
- They follow the beat when you copy or move it.
