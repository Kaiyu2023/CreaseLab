# CreaseLab

**Design a paper aircraft by hand, let an AI agent try variations, then test the best ideas with a real flight.**

*Phase 1.2 · Calculate area, mass and balance for a parametric A4 glider and the corner experiment. The editor and flight models remain planned.*

## Would you cut the corners or fold them?

Take two sheets of A4 paper. At each rear corner, mark 70 mm along both edges and draw a line between the marks. Cut along the lines on one sheet. Fold the corners flat along the lines on the other. Seen from above, the two wings can have the same outline.

On 80 g/m² paper, the folded version keeps **0.392 g** of material that the cut version loses. That material now sits somewhere else on the wing. Where will the aircraft balance? Which one will stay in the air longer? A drawing of the outline alone cannot tell us.

CreaseLab starts with how the aircraft is made. The same instructions define the geometry and mass calculation. Future drawing and print tools can reuse them. Flight tests will tell us which predictions we can trust.

**Try it on paper.** If you halve both 70 mm lengths, how much mass will cutting remove? Make a prediction before you check the answer.

<details>
<summary>Check the calculation</summary>

The two triangles together have the area of one square. With 35 mm sides, the mass removed is 0.035 m × 0.035 m × 80 g/m² = **0.098 g**. Halving both lengths leaves one quarter of the area, so you remove one quarter of the mass.

</details>

## Run the experiment

Install [rustup](https://rustup.rs/) and run these commands from the repository root.
The toolchain file selects Rust 1.101.0, rustfmt, Clippy and the WebAssembly target.

~~~sh
cargo build --workspace --release
cargo run --release -p creaselab-cli
~~~

The CLI takes no arguments. It compares an intact landscape A4 sheet with the cut and folded versions. Measure the centre of mass from the front left, with x increasing to the right and y towards the rear. Both modified sheets cover 57,470 mm². The folded sheet balances about 5.13 mm further back than the cut sheet.

[Work through the geometry and mass calculations](docs/physics/01-geometry-and-mass.md)

## Compare two gliders

How far will the balance point move if you sweep the tips back by 95 mm while keeping the same chords and span?

~~~sh
cargo run --release -p creaselab-core --example glider
~~~

Both designs span 244 mm and have 160 mm root and 52 mm tip chords. Each uses 29,704 mm² of 80 g/m² paper (2.37632 g), including the two 12 mm strips that form the vertical keel. The wings cover 25,864 mm² from above. The centre of mass moves from 60.48 to 94.82 mm aft of the leading edge at the root. Lateral position is zero on the aircraft centreline.

![Top views at zero and 95 mm sweep, with the two balance points marked.](docs/physics/figures/glider-balance.svg)

Change the four fields of [`glider::Design`](creaselab-core/src/glider.rs) in the [Rust example](creaselab-core/examples/glider.rs) and call `build()` again. The result links the sheet, cut boundary, creases and four flat panels to their folded positions, projected coordinates, mass properties and waste.

This template supports unswept or rearward-swept wings with a tip chord no greater than the root chord. Sheet fit allows edge contact. Printer margins, the ability to hold the folds, stability and flight performance remain untested.

[Chapter 2 · From a flat pattern to a glider](docs/physics/02-parametric-glider.md)

## Check the implementation

The platform-independent library uses the Rust standard library and double precision. It checks simple polygons without holes. The edge checks use floating-point arithmetic and can lose precision for nearly collinear vertices or extreme coordinates.

To check the workspace and compile the library for WebAssembly, run

~~~sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build -p creaselab-core --target wasm32-unknown-unknown
~~~

## A future design session

Drag a wingtip in the browser, pick a colour and lock the features you want to keep. Give an agent a brief like this one.

> Keep my 244 mm wingspan, sweep and colours. Use a single A4 sheet. Try different root and tip chords. I want a glider that still travels far when I throw it a little slower. Show me the trade-offs.

The agent proposes changes through a command line. Each candidate faces the same nine combinations of launch speed and wind. The editor overlays the shapes and trajectories, points out failed checks and lets you accept, undo or edit a suggestion. If the model cannot tell two designs apart, the report explains what to measure next.

Print the selected pattern at actual size, check the 50 mm scale and follow the numbered folds. Record a few throws from the side. Compare the predicted path with the one you measured.

## What comes first

The first release targets a single adjustable, symmetric cut-and-fold glider. A Rust core will run natively for batch experiments and as WebAssembly in the browser. The editor and simulation will run on an ordinary computer without a paid API, a dedicated GPU or a hosted backend. An optional AI agent can work through files and the CLI.

The first flight model will screen designs under a fixed angle of attack. Moving ballast becomes a flight experiment once the model can predict pitch. Fold-only designs, glued assemblies, automatic tracking and a virtual wind tunnel are later milestones.

[Read the engineering design](DESIGN.md) · [Explore the roadmap and experiments](ROADMAP.md)
