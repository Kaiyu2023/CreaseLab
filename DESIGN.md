# CreaseLab engineering design

[Project overview](README.md) · [Delivery and acceptance tests](ROADMAP.md)

*Design proposal · The interfaces, performance budgets and tests below are planned.*

## 1. The design is a recipe

A wing outline can hide a folded layer, a cut or a repair. A design revision records the stock, ordered operations, attachment locations and appearance. A template expands a small set of editable dimensions into these operations. Both editors and agents submit edits to the same model.

For the first glider, each operation names a sheet or part, the affected region and the frame in which the operation is defined. A fold also records the moving side, angle and affected layers. A cut identifies the retained piece. A later assembly operation must name both attachment surfaces and any added material. Record a piece of tape once, even when it serves as both a joint and ballast.

From one revision the core derives a flat pattern, the finished panels, mass distribution and aerodynamic reference geometry. Recompute these after an edit. Any cached result must identify its input revision and model version.

**A test with an exact answer.** Two single-layer right triangles with 70 mm legs occupy 0.0049 m² in total. At 80 g/m², cutting them off removes 0.392 g. Folding keeps their mass and moves their centroids. The resulting paper masses for a full A4 sheet are 4.5976 g and 4.9896 g respectively. These are ideal values before printing, glue or moisture. The exercise tests material accounting independently of aerodynamics.

Limit the initial geometry engine to operations supported by one template. Report four distinct facts about each revision.

- **Pattern checked** means the dimensions fit the sheet, printable region and supported operation order.
- **Built** requires a recorded physical example.
- **Flown** requires an observed flight.
- **Prediction evaluated** links to a comparison on identified trials.

An unsupported fold sequence remains unresolved. The initial engine makes no general claim about folding an arbitrary silhouette.

### What belongs to a template?

The first A4 glider is one parametric template. Its wing roots coincide after folding, its two keel strips hang vertically and its hinge angles are fixed. The template can place those panels directly. Keep assumptions about panel count, symmetry, coincident roots and fold angles inside the template. A future 20 mm wide fuselage could put the roots at $x=-10$ mm and $x=10$ mm. An inclined side panel could also contribute to the horizontal projection.

Each design declares an aircraft origin, axes and units. The first glider measures from the leading root, with $x$ right, $y$ aft and $z$ down. Keep sheet coordinates separate. Shared geometry works with points, polygons and transforms in named frames. Mass accounting uses the assembled pieces and attachments, regardless of their role in the aircraft.

For later layouts, give each rigid panel a flat shape in local coordinates and a pose in the aircraft frame. Embed a local point as $p=(u,v,0)$ and place it at $Rp+t$. For a fold, express the point $p$ and a point $q$ on the crease in the same frame. Rotate the offset and restore the pivot with $p'=q+R(p-q)$. Choose the rotation axis along the crease and specify which side moves. A point on the crease must stay fixed.

The same placement maps a panel's mass centre. Split at each hinge, transform each centre separately, then take the mass-weighted mean in the common frame. Count every retained layer once, even when two layers coincide. The first template can use its fixed poses until another layout needs general 3D transforms. Arbitrary fold sequences remain a separate problem.

## 2. One core, two hosts

```mermaid
flowchart TD
    Human["Browser editor"] --> Worker["Worker with WebAssembly"]
    Agent["AI agent"] --> CLI["Native CLI"]
    Worker --> Core["Shared Rust core"]
    CLI --> Core
    Core --> Build["Panels and mass properties"]
    Build --> Pattern["Pattern and instructions"]
    Build --> Flight["Flight dynamics"]
    Cases["Frozen experiment"] --> Flight
    Flight --> Check["Validity and convergence"]
    Check --> Results["Comparison report"]
    Pattern --> Trials["Build and fly"]
    Trials --> Evidence["Independent measurements"]
    Results --> Review["Compare with observations"]
    Evidence --> Review
```

Rust gives the native batch runner and browser a single, typed implementation of the numerical methods. The cost is a second build toolchain and a data boundary in the browser. The [performance experiment](ROADMAP.md#performance-experiment) will measure those costs.

The proposed Rust library owns geometry, units, dynamics, scoring and constraint checks. It accepts data and returns values or structured errors. Host adapters own file access, threading, rendering and cancellation. Use double precision for the initial solver. Record units explicitly and convert fabrication millimetres and grams to SI at the boundary.

- **Native CLI.** Read versioned JSON, parallelise independent candidates in a bounded pool and collect results in stable order. Write machine-readable results to standard output and diagnostics to standard error. Return individual errors in a batch without discarding valid cases.
- **Browser.** Run the same library compiled for [WebAssembly](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html) in a [Web Worker](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Using_web_workers). Keep TypeScript in the editor and transport layer. Send a candidate batch per call, return summaries first and request sampled paths only for selected designs. Ignore stale responses after an edit.
- **AI access.** The CLI is the first integration point. A later MCP adapter can expose the same operations. Generating suggestions is optional. Opening, editing, simulating and exporting a design must work without a model service.

### Numerical precision and tolerances

Accept decimal dimensions in millimetres. Use Rust `f64` for geometry, rotations, mass properties, aerodynamic calculations and integration on both hosts. An integer micrometre grid can represent specified input steps, but even a triangle centroid can fall between grid points. Keep intermediate positions at full precision across folds. Round copies for display or fabrication export at the requested resolution.

| Decision | Rule |
| --- | --- |
| Numerical accuracy | Reject non-finite inputs and check the constructed geometry. A positive width can disappear when added to a larger coordinate. Use quantity-specific absolute and relative tolerances for approximate test comparisons. |
| Geometric validity | Check for collapsed edges and self-intersections. Specify any snapping distance in model units. For ambiguous orientation or intersection decisions, use robust predicates or report uncertainty. Machine epsilon alone supplies no physical distance threshold. |
| Fabrication limits | Check printer margins, cut spacing and fold clearance against the chosen process. Report a manufacturing constraint separately from a numerical failure. |

Keep polygon and mass calculations independent of the template. Test them against hand-derived triangle or trapezoid moments and exact integer or rational examples where possible. For the first glider, a 160 mm root, 52 mm tip and 54 mm sweep align the chord midpoints at 80 mm. With uniform stock and no attachments, symmetry places the balance there. This checks the result independently of the polygon algorithm.

### Compute budget

Keep the first release practical on a laptop CPU. A static browser build handles interactive work. The native CLI runs the same experiments locally or in a cloud development workspace. Start with explicit file export and import so the designer controls what leaves the browser.

An agent can propose a batch of edits and inspect one summary. The deterministic solver runs all the flight cases without making any model calls. This keeps the number of agent interactions independent of the number of integration steps. A small manual run should exercise the entire workflow without paid services.

The first release estimates forces and integrates the aircraft's motion. Resolving the surrounding flow with a Navier–Stokes solver falls outside its scope.

## 3. Agent proposals and fixed experiments

| Record | Essential fields | Ownership |
| --- | --- | --- |
| Design | Revision, parent, recipe, parameters, appearance, locks | The user selects the active revision. |
| Experiment | Base revision, permitted edits, conditions, objectives, budget, model and solver settings | The evaluator freezes these before search. |
| Proposal | Base revision, parameter changes, rationale, generator version and seed if relevant | The agent can submit a patch. |
| Prediction | Revision, experiment, case, versioned coefficients, metrics, event and validity | The evaluator computes and retains all outcomes. |
| Observation | Build ID, measured mass and balance, launch state, recording scale, timestamps and uncertainty | Keep raw observations separate from fitted parameters. |

Check the patch against the original locks, then check the derived geometry. Editing an upstream parameter that moves a locked wingtip must fail. Reject stale parents and attempts to change the scoring rules. The agent receives the offending field, reason and permissible range. Only explicit acceptance advances the active revision.

### Example experiment

This illustrative record allows up to 1,000 candidate evaluations, each with nine flight cases. The solver budget includes the original design and any refinement runs. For a quick comparison, evaluate the original and one candidate across all nine conditions. That takes 18 runs before refinement.

```json
{
  "schemaVersion": 1,
  "baseRevision": "glider-01",
  "editable": ["rootChordMm", "tipChordMm"],
  "limits": { "sheets": 1, "paper": "A4", "gsm": 80, "glueAllowed": false },
  "launch": { "heightM": 1.5, "groundSpeedMps": [3, 3.5, 4], "pathAngleDeg": 0 },
  "windMps": [-1, 0, 1],
  "model": { "id": "fixed-alpha-v1", "alphaDeg": 5, "stepMs": 4 },
  "objective": "maximiseMinimumRangeM",
  "maxCandidates": 1000,
  "maxSolverRuns": 12000
}
```

Positive wind is a tailwind. All unlisted design fields are fixed. Score only complete, comparable candidates with nine valid cases. Stop when the budget is exhausted or the search space is exhausted. Report incomplete, unsupported and numerically uncertain cases separately. Never drop a failed wind case to improve a score. Preserve ties when the difference is below numerical resolution.

The proposed CLI operations are `validate`, `simulate`, `test`, `compare` and `export`. Every comparison should include the baseline, changes, per-case results, failure reasons, versions, budget consumed and a replay command. A later multi-objective mode can show trade-offs among distance, time aloft and construction effort.

## 4. Physics we can derive and quantities we must measure

**Mass and motion.** Integrate the mass of each retained panel and attachment. Calculate the centre of mass and pitch inertia in the finished configuration. For longitudinal motion, integrate horizontal and vertical velocity under gravity and aerodynamic forces, then pitch rate under the total moment about the centre of mass. Keep position, pitch and velocity direction distinct.

**Aerodynamic inputs.** Compute relative velocity from ground velocity minus wind. Use air density and relative speed to compute dynamic pressure. For the pitch model, derive angle of attack from body attitude and the air-relative flight path. A replaceable coefficient model supplies lift, drag and pitching moment with an explicit reference area, chord, moment origin and validity range. Translate the moment to the centre of mass once. A pressure-centre model and a reference moment must never count the same torque twice.

**Capability limits.** A fixed-angle baseline can screen changes in wing area, span and mass. It cannot rank ballast positions for stability. It may also be insensitive to sweep at fixed area and span. The evaluator must describe those limits. The next model adds pitch, pitch damping and a bounded dependence on angle of attack. Its initial state includes attitude and angular rate. Exclude large departures from the flight plane from planar accuracy claims.

### Which area does a calculation use?

- **Material area** counts every retained layer. Use it with the stock's grammage to calculate paper mass.
- **Projected union area** measures the footprint on a specified plane. A flat panel of area $S$ with unit normal $n$ projects to $S|n \cdot k|$ on a plane with unit normal $k$. Count overlapping footprints once. The first glider's two wing areas add directly because their interiors do not overlap and the vertical keel projects to a line.
- **Aerodynamic reference area** follows the convention of the coefficient model. Record that convention with its chord and moment origin. Two stacked wings can share a footprint while both carry aerodynamic loads.

### A scale check before importing coefficients

Consider an example with 244 mm span and 25,864 mm² projected area. Its mean geometric chord is 106 mm. At 3.5 m/s in still air, assuming [kinematic viscosity](https://biomet.ucdavis.edu/doc/SensibleHeatFlux.pdf#page=4) of 0.000015 m²/s, the [Reynolds number](https://www.grc.nasa.gov/www/k-12/airplane/reynolds.html) is about 24,700. This is a scale estimate using area divided by span.

[Li et al. (2022)](https://doi.org/10.1017/jfm.2022.89) link mass distribution and flight modes to measured plate aerodynamics. [Pomerenk and Ristroph (2025), section 4](https://doi.org/10.1017/jfm.2025.10275) discuss angle-dependent loads and a reported experimental range of roughly 100 to 10,000 for the cited plate coefficients. The example lies beyond that range and has a different planform. Use these papers to form hypotheses, record extrapolation and validate against new flights before ranking designs on that basis.

### How a new model earns its place

Before tuning, select held-out aircraft or sessions and record the evaluation rules. Use the same measured launch states for competing models. Compare distance and time errors, coverage, the direction of the early pitch change where supported, and which design wins each paired trial. Compare the fixed-angle baseline only on outputs it predicts. Declare a result inconclusive if uncertainty dominates. A new model should improve the preselected primary metric on independent data at comparable coverage. Record counterexamples.

An optional [AeroSandbox vortex-lattice calculation](https://aerosandbox.readthedocs.io/en/develop/autoapi/aerosandbox/aerodynamics/aero_3D/vortex_lattice_method/index.html) can check small-angle trends after matching axes, references and geometry. Agreement is a consistency check. Measured flights remain the test of predictive value.

## 5. Reuse and release boundaries

The initial proposal ships neither AeroSandbox nor the FOLD library. CreaseLab's own licence remains an owner decision.

| Resource | Proposed use | Release check |
| --- | --- | --- |
| [AeroSandbox](https://github.com/peterdsharpe/AeroSandbox/blob/main/LICENSE.txt) · MIT | Optional, separately installed Python tool for comparisons | Record the version, reference geometry and inputs. Review the full dependency set if a Python environment is ever shipped. |
| [FOLD](https://github.com/edemaine/fold/blob/main/LICENSE) · MIT | Independently implement a documented subset of the [version 1.2 draft](https://github.com/edemaine/fold/blob/main/doc/spec.md) when needed | Report unsupported data on import or export. A join edge merges faces for modelling. Physical adhesive needs its own mass, area and location. |

When copying or distributing either project or substantial portions, preserve its copyright and permission notices. Include the complete upstream licence with applicable source, binary and browser distributions. Apply the same review to direct ports and copied documentation. Cite scientific work and check separate terms for reused data, figures, models and examples.

AeroSandbox's [dependency list](https://github.com/peterdsharpe/AeroSandbox/blob/main/pyproject.toml) includes [CasADi](https://pypi.org/project/casadi/), which identifies its licence as LGPLv3 or later. Review the [actual distribution terms](https://github.com/casadi/casadi/blob/main/LICENSE.txt) for the selected version and packaging before distributing it. Maintain a release inventory covering pinned versions, source links, modifications, recipients and required notices for every shipped component.
