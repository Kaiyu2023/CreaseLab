# CreaseLab roadmap

[Project overview](README.md) · [Engineering design](DESIGN.md)

**First release goal.** Edit one glider, lock what matters, let an agent try alternatives under fixed conditions, inspect the trade-offs, then print and build the chosen revision.

The milestones describe planned work. Each one ends with a demonstration and evidence that a second person can reproduce. Where a physical test is pending, continue independent engineering work and leave that claim open.

## Learn by testing a prediction

Each exercise pairs a calculation you can do by hand with a check for the software. Record the prediction, the result and one reason they could differ. Paper, a ruler and a pencil are enough to begin.

| Topic | Question to try | Check |
| --- | --- | --- |
| Geometry and units | How much lighter is a sheet after you cut off two right triangles with 70 mm legs? | At 80 g/m² the difference is 0.392 g. [Try a smaller cut](README.md#would-you-cut-the-corners-or-fold-them). |
| Vectors | A horizontal throw travels at 3.5 m/s over the ground into a 1 m/s headwind. What speed does the wing see at release? | Subtract the wind velocity. The airspeed is 3.5 − (−1) = 4.5 m/s. |
| Force balance | How far does a steady glide with a lift-to-drag ratio of 10 travel while losing 1.5 m of height in still air? | Resolving weight along and across the flight path gives distance divided by height loss equal to lift divided by drag. The distance is 15 m. |
| Numerical methods | Does halving the time step twice change which design wins? | Record the result at 4, 2 and 1 ms. Report a ranking change even if the distances look close. |
| Measurement | How does pitch differ from the flight path angle? | In two side-on frames, measure the angle of the tail-to-nose line against the horizontal. Compare it with the angle of the line connecting the two positions of the centre of mass. |

### A balance experiment

Slide a 0.7 g mass 40 mm towards the tail of a 5.0 g glider. The total already includes the movable mass. Predict how far the balance point moves before trying it.

<details>
<summary>Work through the centre of mass</summary>

Measure positions from the nose towards the tail. The centre of mass is the sum of each mass times its position, divided by the total mass. Only the movable mass changes position, so the shift is

$$
\Delta x_{\mathrm{cm}} = \frac{m}{M} \Delta x = \frac{0.7}{5.0} \times 40\,\mathrm{mm} = 5.6\,\mathrm{mm}.
$$

Balance the glider across the edge of a ruler before and after the move. The new balance point should sit **5.6 mm closer to the tail** if the airframe keeps its shape. Try your own masses and distances. Can this calculation alone tell you whether the glider will travel farther?

</details>

## 0 · Agree on the design

- Review the proposed Rust core, browser interface, file handoff and experimental boundaries.
- Select a project licence before inviting code reuse.
- Record the scope of the first template and the outputs that the initial flight model can rank.

**Review question.** Can someone trace a proposed edit all the way from a recipe to a printout, a predicted result and an independent observation?

## 1 · Turn paper into a design

Start with a symmetric A4 glider with adjustable span, sweep, root chord and tip chord. Introduce a versioned JSON representation, a Rust library and a native CLI. Generate full-size SVG patterns with a scale bar, labelled cuts, numbered mountain and valley folds, nose direction and attachment marks where applicable.

**Acceptance tests**

- Reopen a design with its units, locks, appearance and parent intact. Reject invalid dimensions, unknown operations and stale changes with specific errors.
- Compare panel area, mass and centroid with hand calculations. Use the [cut-or-fold example](DESIGN.md) as a material accounting fixture before exposing general corner edits.
- Check print margins and confirm a 50 mm bar at actual size. Have someone build one aircraft from the instructions and record ambiguous steps.

## 2 · Make an experiment repeatable

Use the fixed-angle baseline to compare eligible shape changes. Freeze the experiment and include the original design. Return the full case matrix and an explanation for each exclusion.

**Acceptance tests**

- In a synthetic, steady, still-air glide with balanced forces and a lift-to-drag ratio of 10, an initial height of 1.5 m gives 15 m horizontal travel. Start at the equilibrium velocity. Target an error below 1 mm for this solver fixture.
- At equal air-relative launch velocity in uniform wind, a change in wind adds the wind-speed difference times flight duration to the landing distance.
- For an unsteady case, halve a 4 ms step twice. Compare range, time, landing event and validity. If classification changes, refine within budget or mark the result numerically uncertain. A close distance alone cannot clear the flag.
- Keep a regression example near the screening boundary. Use 244 mm span, 85 mm root chord, 20 mm tip chord, 95 mm sweep, 80 g/m² stock and 0.7 g ballast at 5% of the root chord. Launch horizontally at 3.9 m/s from 1.5 m into a 1 m/s headwind with 5° fixed angle of attack. For this legacy fixture use two 12 mm fuselage strips, air density 1.225 kg/m³, gravity 9.81 m/s², efficiency factor 0.74 and zero-lift drag coefficient 0.045. Record the integrator and screening rule with the result. The original steep-path warning is a numerical diagnostic. It provides no evidence of a physical stall.
- Show an explicit unsupported result when asked to rank equal-mass ballast positions for pitch stability.

### Performance experiment

Measure the same workload on each target before changing algorithms. Use a Cartesian grid of 10 spans (160 to 250 mm by 10), 10 root chords (85 to 175 mm by 10) and 10 tip chords (20 to 65 mm by 5). Hold sweep at 95 mm and use the other baseline parameters above. Test ground speeds of 3, 3.5 and 4 m/s against winds of −1, 0 and 1 m/s. That gives 1,000 designs and 9,000 initial trajectories.

Report cold start, seven warm runs after a warm-up, median time, cases per second, peak memory and flag counts. Compare single-threaded native and browser builds first. Measure parallel scheduling separately. Include transfer and rendering in a separate browser interaction test. The proposed target for a warm single-design preview is under 100 ms at the 95th percentile on a named reference device. Record the device, build mode, model version and tolerances with every result.

## 3 · Put the designer and agent in the same experiment

Deliver the browser editor and WebAssembly worker. Allow wingtip dragging, numeric edits, colours, locks, undo, import, export and side-by-side comparison. The agent uses the CLI against the same experiment.

**Acceptance tests**

- Lock the span, sweep and colours. Try changing a locked field directly and indirectly. Reject both edits. Reject a proposed change to launch speed or scoring.
- Evaluate permitted changes to the two chord lengths. Show up to three distinct candidates and the original. Annotate changes in shape, mass, worst-case range and time aloft.
- Reopen a CLI candidate in the editor. Require matching case identities, events and validity. Compare numerical outputs within published tolerances. Retain unresolved discrepancies.
- Accept one revision, undo it and reproduce the original pattern. Check the workflow on desktop and a narrow touch display. Confirm that the editor remains usable without an agent.

**First release demonstration.** Publish a replayable example after review. Include a small case that runs on a laptop CPU without an API key. Label every unmeasured result as a prediction. Include one rejected candidate and explain its failure.

## 4 · Predict pitch and put the model at risk

Implement longitudinal rigid-body motion with a replaceable aerodynamic model. Add pitch rate, inertia, moment reference and damping. Compare against analytic cases before fitting any coefficients.

- With no net torque, pitch rate stays constant for fixed inertia. Moving the centre of mass 10 mm aft under an unchanged 0.05 N upward force at a fixed point increases the nose-up moment by 0.0005 N·m for a horizontal aircraft.
- Check the sign of the torque and the sensitivity to angle of attack. Test both a trimmed state and the response to a small disturbance.
- Use separately installed analysis tools only for cases with compatible assumptions. Document differences in reference area, chord, axes and moment origin.

## 5 · Learn from physical flights

Collect observations as soon as a pattern can be built. Start with manual video measurements and add tracking only after the measurements are repeatable.

**First pilot experiment.** Move one removable mass between two positions on the same aircraft. Measure both balance points. Run five pairs of indoor throws, varying the order within each pair. Keep the camera fixed beside the flight path. Put two markers a metre apart in the flight plane and mark two points on the body to estimate pitch.

For each throw record the actual release height, speed, velocity direction, pitch and estimated pitch rate. Retain frame timestamps and flag out-of-plane motion, occlusion or impact. Choose an early time window before looking at the outcome. Compare pitch change, time aloft and range, with their spread. Treat the ten throws as a pilot.

**Validation decision.** Reserve a fresh session or aircraft before fitting. Replay both models with the same measured initial conditions. For example, require lower median absolute range error on paired held-out cases with no reduction in valid coverage. Report uncertainty and timing errors alongside the decision. If plausible launch or tracking error changes the conclusion, report it as inconclusive. Test pitch only against measured pitch or a baseline that predicts it.

Keep raw recordings private by default. Synthetic examples, measurements and fitted results should be identifiable independently.

## 6 · Expand only where evidence supports it

| Extension | Evidence that makes it useful |
| --- | --- |
| Fold-only and glued constructions | Layer and joint masses agree with measured builds. Unsupported sequences produce actionable errors. |
| Virtual wind tunnel | A user can inspect relative flow, force and moment vectors, and coefficient curves over their valid ranges. Any displayed local flow field has a documented solver. |
| Multiple objectives and next-experiment suggestions | Candidates reveal real trade-offs. Two competing predictions suggest a feasible test with a measurable difference. |
| FOLD interchange and a 3D view | Supported geometry survives a round trip. Any lost material or assembly information is surfaced before export. |
| MCP and automated tracking | MCP replays the same CLI experiment. Tracking errors are quantified against manually labelled video. |

For each release, review shipped dependencies and notices, rerun the examples, and publish limitations beside the results.
