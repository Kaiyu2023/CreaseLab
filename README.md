# CreaseLab

**Design a paper aircraft by hand, let an AI agent try variations, then test the best ideas with a real flight.**

*Design proposal · The software is still at the design stage. You can try the paper experiment below today.*

## Would you cut the corners or fold them?

Take two sheets of A4 paper. At each rear corner, mark 70 mm along both edges and draw a line between the marks. Cut along the lines on one sheet. Fold the corners flat along the lines on the other. Seen from above, the two wings can have the same outline.

On 80 g/m² paper, the folded version keeps **0.392 g** of material that the cut version loses. That material now sits somewhere else on the wing. Where will the aircraft balance? Which one will stay in the air longer? A drawing of the outline alone cannot tell us.

CreaseLab starts with how the aircraft is made. The same instructions drive the drawing, the mass calculation and the printable pattern. Flight tests tell us which predictions we can trust.

**Try it on paper.** If you halve both 70 mm lengths, how much mass will cutting remove? Make a prediction before you check the answer.

<details>
<summary>Check the calculation</summary>

The two triangles together have the area of one square. With 35 mm sides, the mass removed is 0.035 m × 0.035 m × 80 g/m² = **0.098 g**. Halving both lengths leaves one quarter of the area, so you remove one quarter of the mass.

</details>

## A design session

Drag a wingtip in the browser, pick a colour and lock the features you want to keep. Give an agent a brief like this one.

> Keep my 244 mm wingspan, sweep and colours. Use a single A4 sheet. Try different root and tip chords. I want a glider that still travels far when I throw it a little slower. Show me the trade-offs.

The agent proposes changes through a command line. Each candidate faces the same nine combinations of launch speed and wind. The editor overlays the shapes and trajectories, points out failed checks and lets you accept, undo or edit a suggestion. If the model cannot tell two designs apart, the report explains what to measure next.

Print the selected pattern at actual size, check the 50 mm scale and follow the numbered folds. Record a few throws from the side. Compare the predicted path with the one you measured.

## What comes first

The first release targets a single adjustable, symmetric cut-and-fold glider. A Rust core will run natively for batch experiments and as WebAssembly in the browser. The editor and simulation will run on an ordinary computer without a paid API, a dedicated GPU or a hosted backend. An optional AI agent can work through files and the CLI.

The first flight model will screen designs under a fixed angle of attack. Moving ballast becomes a flight experiment once the model can predict pitch. Fold-only designs, glued assemblies, automatic tracking and a virtual wind tunnel are later milestones.

[Read the engineering design](DESIGN.md) · [Explore the roadmap and experiments](ROADMAP.md)
