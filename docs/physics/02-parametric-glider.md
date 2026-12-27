# 2 · From a flat pattern to a glider

[Chapter 1 · Where does a sheet balance?](01-geometry-and-mass.md) · [Run the comparison](../../README.md#compare-two-gliders)

Imagine two paper gliders on the table. Both span 244 mm. You measured
the same width of paper from front to back at each wingtip and at the
middle. On the second glider the tips sit 95 mm further back.

**Predict before calculating.** Which glider uses more paper? Will the
balance point move by zero, by 95 mm or by some distance in between?
Write down a reason. We will check it two ways, first by balancing
triangles and then by following just the paper that changes position.

You will need the triangle area, triangle centroid and weighted average
from [Chapter 1](01-geometry-and-mass.md#where-is-the-geometric-centre).
A strip of scrap paper will help with the folds. All diagrams here are
teaching drawings. Their scale on a screen or printout can vary.

## Read the aircraft from above

Put the nose at the top. The **leading edge** is the front edge of the
wing. The **trailing edge** is the rear edge. The **root** is the inner
end of a wing where it meets the body. The **tip** is the outer end.
The body here is a **keel**, a vertical fin of doubled paper below the wings.

Take a ruler and measure parallel to the centreline from leading edge
to trailing edge. This front-to-back distance is a **chord**. Move the
ruler sideways and the chord can change. The root and tip chords are
parallel, and straight lines connect their ends. This makes each wing
a trapezoid. A shorter tip chord gives a wing that **tapers**.

In the drawing, $A$ and $D$ mark the front and rear of the root.
$B$ and $C$ mark the front and rear of the tip. The arrow $x$ points
right and $y$ points aft.

![Dimensions of the right wing. The root and tip are parallel, separated by 122 mm, and the tip starts 95 mm behind the leading root.](figures/glider-wing.svg)

The **span** runs straight across both wings. Measuring along the sloping
leading edge would give a longer distance. **Sweep offset** measures how
far the leading tip lies behind the leading root. It is a distance in
millimetres. Zero sweep makes the leading edge straight across even
when the trailing edge slopes.

### Four inputs and a fixed fold

A parameter is a value we can change before repeating a calculation.
Think of the outline as the return value of a function. Moving one tip
by hand would leave us to repair the other wing. Using the same parameters
for both sides preserves symmetry automatically.

We will use the following letters for lengths in millimetres. A pair of
letters next to each other in an equation means multiplication.

| Meaning | Symbol | Rust field or constant | Example |
| --- | --- | --- | ---: |
| Finished span | $b$ | `span_mm` | 244 |
| Root chord | $r$ | `root_chord_mm` | 160 |
| Tip chord | $t$ | `tip_chord_mm` | 52 |
| Leading-edge sweep offset | $s$ | `sweep_mm` | 95 |
| Width of one keel layer | $k$ | `KEEL` | 12 |

Call the distance from the centreline to one tip the **half-span** $h$.
There are two equal halves, so $2h=b$. Dividing by two gives
$h=b/2=244/2=122$ mm.

### Locate the four corners

Start in the finished aircraft. Put the origin at the leading root, where
the two wings meet at the front. The lateral coordinate $x$ increases
to the right on the plan view. The longitudinal coordinate $y$ increases
aft, towards the rear. Each ordered pair lists $x$ first and $y$ second.

Trace the letters in the diagram above. All four corners lie in the
same horizontal plane.

| Point | How to reach it from the origin | General pair | Example in mm |
| --- | --- | --- | --- |
| $A$ | Stay at the origin | $(0,0)$ | $(0,0)$ |
| $B$ | Go right one half-span and aft by the sweep | $(h,s)$ | $(122,95)$ |
| $C$ | Start at $B$ and go aft one tip chord | $(h,s+t)$ | $(122,95+52)=(122,147)$ |
| $D$ | Go aft one root chord | $(0,r)$ | $(0,160)$ |

On the left, replace each $x$ by $-x$, keeping $y$ unchanged. Both roots
still lie at $x=0$. The left trailing tip is at $(-122,147)$ mm.

**Check the shape.** The trailing tip is 13 mm *forward* of the trailing
root because $160-147=13$. A swept leading edge says nothing by itself
about which end of the trailing edge lies further back.

## Unfold the keel before sizing the cut

Imagine pulling the wing roots sideways until the two sides of the keel
lie flat. The roots are now 24 mm apart. Each strip runs the entire root
chord. If we started with a cutout just 244 mm wide, the wings would span
only $244-12-12=220$ mm after folding.

Call the width of the flat pattern $W$ and its front-to-back extent $L$.
Walking from one tip to the other crosses a wing, two strips and a wing.
For length, compare the rear of the root with the rear of the tip. The
function $\max$ picks the larger of its arguments. Each edge is straight,
so neither end can be exceeded partway along it.

$$
W=h+k+k+h=2h+2k=b+2k=244+24=268\ \mathrm{mm}.
$$

$$
L=\max(r,s+t)=\max(160,95+52)=\max(160,147)=160\ \mathrm{mm}.
$$

Both fit inside 297 by 210 mm. The proposed dimensions work unchanged.
The construction needs **three creases**. The middle crease joins the
bottom edges of the two layers. Each outer crease joins one layer to
its wing. Without the centre crease a continuous 24 mm band could not
double back on itself to make a 12 mm keel.

![Centred cut boundary on A4. Three dashed creases lie inside the solid cut. The example leaves 14.5 mm each side and 25 mm front and back.](figures/glider-flat.svg)

### Put the cut on the sheet

We now need a second frame of reference. A frame tells us where to
start measuring and which directions count as positive. Use upper-case
$X$ and $Y$ for the sheet coordinates from Chapter 1. The origin is the
front left corner of the uncut stock. Right and aft are still positive.

Centre the bounding rectangle on the sheet. Call the sheet centreline's
horizontal coordinate $c$, the side gap $g$ and the front gap $f$.
The two side gaps share the unused width equally. The front and back
gaps share the unused length equally.

$$
c=297/2=148.5,\qquad
g=(297-W)/2=(297-268)/2=29/2=14.5.
$$

$$
f=(210-L)/2=(210-160)/2=50/2=25.
$$

The root creases are one strip width either side of the middle. Move
outwards another half-span to reach each tip. The following table gives
the five segments used by [`Design::build`](../../creaselab-core/src/glider.rs).
The columns give millimetres in the **sheet** frame.

| Segment | $X$ | Front $Y$ | Rear $Y$ |
| --- | --- | --- | --- |
| Left tip | $c-k-h=148.5-12-122=14.5$ | $f+s=120$ | $f+s+t=172$ |
| Left root | $c-k=136.5$ | $f=25$ | $f+r=185$ |
| Centre | $c=148.5$ | $25$ | $185$ |
| Right root | $c+k=160.5$ | $25$ | $185$ |
| Right tip | $c+k+h=148.5+12+122=282.5$ | $120$ | $172$ |

Follow the front endpoints from left to right. Come back along the rear
endpoints. The centre endpoints lie on straight runs, so we can skip
them on the boundary. That gives the eight points in `retained`. Cut
once around this path. Everything outside it is waste. The **flat
pattern** adds the three internal fold lines to this boundary.

![The four panels separated for inspection. Each coloured strip shares a full 160 mm edge with its wing and another with the other strip.](figures/glider-panels.svg)

Each adjacent pair of segments bounds one **panel**, a piece that stays
flat while its neighbours rotate. The gaps in the picture help you see
each piece. Leave the shared edges attached. For every panel, visit the
front of the left segment, front of the right, rear of the right and rear
of the left. Thus vertex 1 of the left wing and vertex 0 of the left
strip refer to the same paper point. As in Rust, counting starts at zero.

## Three folds and a change of view

Take a long narrow piece of scrap paper across the page. Mark three
creases across its short dimension, 12 mm apart. Label the ends left
and right. Imagine looking along the creases from the front towards the
rear, with positive $x$ going right. You are looking at a cross-section,
the shape made by slicing across the model at one longitudinal position.

![Front view of the fold sequence. The right half swings over the left, the two wings open away from the stack, and the model turns upright.](figures/glider-folds.svg)

1. **Centre.** Hold the left strip still and swing the entire right half
   up and over it through 180°. The two top faces touch. The right root
   lands on the left root because both are 12 mm from the middle.
2. **Left root.** Hold both strips together. Turn just the lower wing
   (the original left wing) down through 90° about its root.
3. **Right root.** Turn just the upper wing up through 90° about its
   root. The wings now extend in opposite directions.
4. Turn the whole model a quarter turn clockwise in this front view.
   The wings are horizontal and the doubled strip points down.
   This last turn adds no crease.

The `Fold` variants identify the moving layers and angles in this fixed
order. Their endpoints always refer to the original flat sheet, even
when two lines occupy the same place during folding.

### Why reflection alone fails

Put a dot 4 mm from a crease. A 180° fold takes it 4 mm to the other
side in the same plane. This is the [reflection from Chapter 1](01-geometry-and-mass.md#folding-as-reflection).
Stop halfway at 90° instead. The dot is now 4 mm out of the plane,
directly above or below the crease. From overhead its sideways distance
from the crease has vanished. The paper distance remains 4 mm.

Introduce a third coordinate $z$ for depth measured **down** from the
wings. This agrees with the [right-handed axes](vector-basics.md#cross-products-in-2d-and-3d)
of Chapter 1. A triple $(x,y,z)$ gives lateral position, distance aft
and depth, in that order. Each wing root has depth zero and the bottom
crease has depth 12 mm.

![Oblique view of the assembled glider from below, and a front section through the root. Two vertical layers coincide beneath horizontal wings.](figures/glider-finished.svg)

### Transform a point by hand

For the panel containing a marked dot, call the sheet coordinate of its
root crease $X_R$. Use $c-k$ for either left panel and $c+k$ for either
right panel. Let $u$ be the signed lateral offset from that crease.
Subtracting the leading root coordinates gives

$$
u=X-X_R,\qquad y=Y-f.
$$

All three hinges run front to back. Rotation about one cannot change
distance along it. That is why a single subtraction handles $y$ on
every panel. The other two coordinates depend on the panel.

| Panel | Where the sideways offset ends up | Finished $(x,y,z)$ |
| --- | --- | --- |
| Either wing | Remains horizontal | $(u,Y-f,0)$ |
| Left strip | Points down as $X$ increases towards the middle | $(0,Y-f,u)$ |
| Right strip | Points down as $X$ decreases towards the middle | $(0,Y-f,-u)$ |

On the left strip $u$ is non-negative. On the right strip it is
non-positive. The absolute value $|u|$ handles both cases for depth.

* **Right trailing tip.** Start at $(282.5,172)$. Subtract the right
  root position to get $u=282.5-160.5=122$ and $y=172-25=147$.
  The result is $(122,147,0)$ mm.
* **Front of the centre fold.** Start at $(148.5,25)$. From the left,
  $u=148.5-136.5=12$. From the right, $u=148.5-160.5=-12$.
  Both calculations give $(0,0,12)$ mm. The seam closes.
* **Centre of the right strip.** Halfway across and halfway back gives
  $(160.5-6,25+80)=(154.5,105)$. Now $u=154.5-160.5=-6$.
  This dot ends at $(0,80,6)$ mm.

The `place` calculation in `Panel::new` applies this table to each vertex
and to the flat centroid. Why can we move just one dot for the centroid?
Imagine averaging all the equal-area patches from Chapter 1. Subtracting
the same origin from each coordinate subtracts it once from their
average. Negating every offset negates the average. Within one strip
the sign is fixed, so these operations cover the absolute value too.
The same shortcut would fail for one panel that bent across a crease.

### What disappears from above?

An **orthogonal projection** sends every point along a line perpendicular
to the receiving plane. Picture parallel rays straight down. On the
horizontal plane we keep the pair $(x,y)$ and drop $z$. In Rust this
pair is `Position::horizontal`. For example, both $(0,80,0)$ and
$(0,80,6)$ project to $(0,80)$.

Look at the front view again. Every point on the keel projects to
$x=0$. Seen from above, its entire shadow is a line of length 160 mm
and width zero. A line has zero area. Giving that shadow to
`Polygon::new` would correctly report a degenerate polygon. The **paper**
itself is two perfectly good rectangles, each 12 mm wide.

## Count area, then weigh the paper

### Split one wing into two triangles

Draw a diagonal from the trailing root $D$ to the leading tip $B$.
Call the area of triangle $ABD$ (base at the root) $A_1$ and that of
triangle $BCD$ (base at the tip) $A_2$. The subscripts count the
triangles. Both heights are the **perpendicular** distance between
the chord lines, which is $h$. For a sloping edge the foot of this
perpendicular may fall on an extension of the base.

![Two right wings split along the same choice of diagonal. The vertical bases and the horizontal distance between them stay fixed as sweep increases.](figures/glider-triangles.svg)

Use half the base times the height. All areas in this calculation
are in square millimetres.

$$
A_1=\frac{rh}{2}=\frac{160\cdot122}{2}=9760,\qquad
A_2=\frac{th}{2}=\frac{52\cdot122}{2}=3172.
$$

Call the area of one wing $A_w$. Add the two triangles and factor out
their common height divided by two.

$$
A_w=A_1+A_2=\frac{rh}{2}+\frac{th}{2}
=\frac{h(r+t)}{2}=9760+3172=12932.
$$

The wings are horizontal and share only a line. The projected area
$A_p$ therefore contains two wing areas and zero from the keel.

$$
A_p=2A_w=2\frac{h(r+t)}{2}=h(r+t)
=\frac{b(r+t)}{2}=122(160+52)=25864.
$$

This also explains the mean geometric chord in the
[engineering design](../../DESIGN.md#a-scale-check-before-importing-coefficients).
Imagine a rectangle of equal area with the same span. Its front-to-back
length is $A_p/b=25864/244=106$ mm, halfway between 160 and 52.

**Where did sweep go?** Slide the tip chord backwards on its own line.
Neither vertical base changes length. Neither horizontal height changes.
Both triangles keep their areas. Their centres, however, move with
their vertices. We will follow them shortly.

### Include both layers and account for the scraps

Let $A_k$ be the area of **one** strip and $A_m$ the total material area.
Count each strip once, even when they occupy identical positions.

$$
A_k=kr=12\cdot160=1920,\qquad
A_m=A_p+2A_k=25864+3840=29704\ \mathrm{mm}^2.
$$

Let $A_0$ denote the original sheet area and $A_d$ the discarded area.
The utilisation $U$ is the fraction we keep. Multiply it by 100 to
express the fraction as a percentage.

$$
A_0=297\cdot210=62370,\qquad A_d=A_0-A_m=62370-29704=32666.
$$

$$
U=\frac{A_m}{A_0}=\frac{29704}{62370}\approx0.476255,
\qquad 100U\approx47.63.
$$

From [Chapter 1](01-geometry-and-mass.md#from-paper-area-to-mass),
each square metre contains one million square millimetres. The mass
per square millimetre, which we will call $q$, is
$80/1000000=0.00008$ g/mm². Multiply each area by this same factor.

| Paper | Area in mm² | Mass in g |
| --- | ---: | ---: |
| One wing | 12,932 | $12932\cdot0.00008=1.03456$ |
| One strip | 1,920 | $1920\cdot0.00008=0.15360$ |
| Aircraft | 29,704 | $2(1.03456+0.15360)=2.37632$ |
| Waste | 32,666 | $32666\cdot0.00008=2.61328$ |
| Original | 62,370 | $2.37632+2.61328=4.98960$ |

A useful check is to weigh the cut piece before folding. In this model
it weighs exactly as much afterwards. Using only the shadow would lose
$2\cdot0.15360=0.30720$ g. Counting the doubled keel as one rectangle
would lose half that amount.

## Where will it balance?

### Balance each triangle

Call the triangle centroids $G_1$ and $G_2$. As in Chapter 1 we can
average three vertices **for a triangle**. Do this separately for the
lateral and longitudinal coordinates. Start with $A$, $B$ and $D$.

$$
G_1=\left(\frac{0+h+0}{3},\frac{0+s+r}{3}\right)
=\left(\frac{h}{3},\frac{s+r}{3}\right).
$$

For the second triangle use $B$, $C$ and $D$. Both tip vertices now
contribute to the sum.

$$
G_2=\left(\frac{h+h+0}{3},\frac{s+(s+t)+r}{3}\right)
=\left(\frac{2h}{3},\frac{2s+t+r}{3}\right).
$$

For 95 mm sweep the first centre has coordinates
$(122/3,(95+160)/3)=(122/3,85)$ mm. The second is at
$(244/3,(190+52+160)/3)=(244/3,134)$ mm.

### Balance one wing

Write $x_w$ and $y_w$ for the right wing centroid coordinates.
Write $x_1,y_1$ for the coordinates of $G_1$ and $x_2,y_2$ for those
of $G_2$. The larger triangle gets more weight. Multiplying area
by a coordinate gives a [first moment of area](01-geometry-and-mass.md#how-much-does-each-piece-count)
in mm³. Dividing by the area restores millimetres.

$$
x_w=\frac{A_1x_1+A_2x_2}{A_w}
=\frac{9760(122/3)+3172(244/3)}{12932}
=\frac{654896}{12932}\approx50.6415.
$$

$$
y_w=\frac{A_1y_1+A_2y_2}{A_w}
=\frac{9760\cdot85+3172\cdot134}{12932}
=\frac{829600+425048}{12932}
=\frac{1254648}{12932}\approx97.0189.
$$

The lateral distance is less than half of 122 mm. More of the paper
sits near the wide root. The longitudinal result lies between 85 and
134 mm and is closer to 85, as the larger triangle demands.

### Balance all four panels

Let $M$ be the aircraft mass and $G=(x_G,y_G)$ its horizontal centre
of mass. For a panel indexed by $i$, use $m_i$ for its mass, $A_i$ for
its material area and $y_i$ for its finished longitudinal coordinate.
The index now runs over the four panels. A **composite** centre of mass
is their mass-weighted average. Because $m_i=qA_i$ for the same positive
$q$ in every panel, the factor cancels.

$$
y_G=\frac{\sum_i m_i y_i}{M}
=\frac{\sum_i q A_i y_i}{\sum_i q A_i}
=\frac{q\sum_i A_i y_i}{q\sum_i A_i}
=\frac{\sum_i A_i y_i}{A_m}.
$$

This cancellation would need revisiting if we added a metal clip.
Use the actual mass of the clip in the first fraction.

For $x_G$, the two wings have equal area and opposite lateral
coordinates. Both strips have lateral coordinate zero. Consequently

$$
x_G=\frac{-A_w x_w+A_w x_w+A_k\cdot0+A_k\cdot0}{A_m}
=\frac{0}{A_m}=0.
$$

Each strip runs from zero to $r$ along the aircraft. Its centre lies
at $r/2=80$ mm. The two sets of longitudinal moments add rather than
cancel. Use the unrounded wing moment from above.

$$
y_G=\frac{2A_w y_w+2A_k(r/2)}{A_m}
=\frac{2\cdot1254648+2\cdot1920\cdot80}{29704}.
$$

$$
y_G=\frac{2509296+307200}{29704}
=\frac{2816496}{29704}\approx94.8187\ \mathrm{mm}.
$$

Check the direction. Adding the strips at 80 mm pulls the balance
forward from the wing centre at 97.0189 mm. Forgetting the keel would
give the wrong answer even with a perfectly traced wing outline.

### Now set sweep to zero

Keep all other dimensions fixed. The triangle areas stay at 9760 and
3172 mm². Only the longitudinal coordinates change. They become
$y_1=(0+160)/3=160/3$ and $y_2=(0+52+160)/3=212/3$ mm.

$$
A_w y_w=9760\frac{160}{3}+3172\frac{212}{3}
=\frac{1561600+672464}{3}=744688\ \mathrm{mm}^3.
$$

$$
y_G=\frac{2\cdot744688+307200}{29704}
=\frac{1489376+307200}{29704}
=\frac{1796576}{29704}\approx60.4826\ \mathrm{mm}.
$$

![At the same scale the balance point moves aft from 60.48 to 94.82 mm. The keel centre stays 80 mm from the leading root.](figures/glider-balance.svg)

This time the wing centre lies at $744688/12932\approx57.5849$ mm.
The same keel pulls the centre **backwards**. For the difference between
the full aircraft, subtract the two unrounded numerators first.

$$
\frac{2816496-1796576}{29704}
=\frac{1019920}{29704}\approx34.3361\ \mathrm{mm}.
$$

## Follow just the moving mass

There is a shortcut when total mass stays constant. Imagine one piece
with mass $m$ whose centroid starts at $Q$ and ends at $P$. Use the
same coordinate frame throughout. Call the whole object's centres
before and after $G_{\mathrm{old}}$ and $G_{\mathrm{new}}$.
Let $F$ stand for the sum of the mass moments of everything that
stays put. It is a pair of numbers, each in gram millimetres. Multiplying
a point by a mass multiplies both coordinates.

Write the two weighted averages, using the same total mass $M$.

$$
G_{\mathrm{old}}=\frac{F+mQ}{M},\qquad
G_{\mathrm{new}}=\frac{F+mP}{M}.
$$

Subtract the old average from the new one. Because the denominators
match, we can subtract just the numerators.

$$
G_{\mathrm{new}}-G_{\mathrm{old}}
=\frac{(F+mP)-(F+mQ)}{M}
=\frac{F+mP-F-mQ}{M}.
$$

The fixed moments disappear. Factor out the moving mass.

$$
G_{\mathrm{new}}-G_{\mathrm{old}}
=\frac{mP-mQ}{M}
=\frac{m(P-Q)}{M}
=\frac{m}{M}(P-Q).
$$

Add the old centre to both sides. The **displacement identity** is

$$
G_{\mathrm{new}}=G_{\mathrm{old}}+\frac{m}{M}(P-Q).
$$

The difference $P-Q$ is an arrow from the old position to the new one.
The mass fraction shortens that arrow without changing its direction.
If one tenth of the mass moves 20 mm, the centre moves 2 mm. Cutting
material away changes the denominator, so this shortcut no longer
applies directly.

### Check one folded corner independently

Return to the uncut A4 sheet and its front-left origin. Fold **only**
the left rear corner from Chapter 1. Folding along the diagonal swaps
the two halves of a 70 mm square. We can predict both coordinates
without calculating any reflection or the shape of the remaining sheet.

![The lower left triangle moves to the opposite half of a square. The small centre shift on the whole sheet points right and forwards.](figures/glider-corner.svg)

Measure rightwards from the left and **forwards from the rear** for
a moment. The original triangle has distances $0,0,70$ from each
of those edges, in some order. The other triangle has $0,70,70$.
The averages are $70/3$ and $140/3$. Convert the forward distances
back to sheet coordinates by subtracting them from 210.

$$
Q=(70/3,210-70/3),\qquad P=(140/3,210-140/3).
$$

$$
P-Q=\left(\frac{140-70}{3},210-\frac{140}{3}-210+\frac{70}{3}\right)
=(70/3,-70/3)\ \mathrm{mm}.
$$

The mass fraction equals the area fraction. The folded triangle covers
$70\cdot70/2=2450$ mm². Thus $m/M=2450/62370$. Call the magnitude
of **each coordinate change** $d$.

$$
d=\frac{2450}{62370}\cdot\frac{70}{3}
=\frac{171500}{187110}\approx0.916573\ \mathrm{mm}.
$$

$$
G_{\mathrm{new}}=(148.5+d,105-d)
\approx(149.416573,104.083427)\ \mathrm{mm}.
$$

One corner reveals both signs. Folding both corners hides a lateral
mistake if the two errors cancel. The [single-corner regression](../../creaselab-core/tests/physics.rs)
compares this prediction with the actual reflected flap combined with
the stationary pentagon.

### Predict the effect of any change in sweep

For two designs use the same leading-root origin. The symbol $\Delta$
means **new value minus old value**. In particular $\Delta s$ is the
change in sweep and $\Delta y_G$ the change in longitudinal balance.

We are comparing two cutouts. We can pair their equal-mass triangles
even though we cannot reshape a physical wing by sliding its tip without
deforming the paper. The first triangle has just one tip vertex. The
second has two. In the triangle averages, replace $s$ by $s+\Delta s$
and subtract the old coordinate.

$$
\Delta y_1=\frac{s+\Delta s+r}{3}-\frac{s+r}{3}
=\frac{s+\Delta s+r-s-r}{3}=\frac{\Delta s}{3}.
$$

$$
\Delta y_2=\frac{2(s+\Delta s)+t+r}{3}-\frac{2s+t+r}{3}
=\frac{2s+2\Delta s+t+r-2s-t-r}{3}=\frac{2\Delta s}{3}.
$$

Apply the displacement identity to each pair of triangles, one pair
at a time. Both strips stay fixed. The two copies of the first triangle
have mass fraction $2A_1/A_m$. For the second pair it is $2A_2/A_m$.
Add their contributions and collect the common factors.

$$
\Delta y_G
=\frac{2A_1}{A_m}\frac{\Delta s}{3}
+\frac{2A_2}{A_m}\frac{2\Delta s}{3}
=\frac{2(A_1+2A_2)}{3A_m}\Delta s.
$$

$$
\Delta y_G
=\frac{2(9760+2\cdot3172)}{3\cdot29704}\cdot95
=\frac{2\cdot16104\cdot95}{89112}
=\frac{3059760}{89112}\approx34.3361\ \mathrm{mm}.
$$

That agrees with subtracting the two complete calculations. The change
is positive because both tip vertices move aft. It is less than 95 mm
because even the faster-moving triangle centre travels only two thirds
of that distance and the strips stay put.

## Read the recipe in Rust

The analytical split above gives us an independent way to check the
[implementation](../../creaselab-core/src/glider.rs). Rust uses Chapter 1's
polygon sums so that area, paper mass and the coordinates for a future
drawing all come from the same panel vertices.

```rust
use creaselab_core::{Error, glider::Design};

fn main() -> Result<(), Error> {
    let design = Design { sweep_mm: 0.0, ..Design::default() };
    let glider = design.build()?;
    for panel in &glider.panels {
        println!("{:?} weighs {:.5} g", panel.part, panel.mass.grams());
    }
    println!("Balance at {:.4} mm aft", glider.mass.centre().y);
    Ok(())
}
```

The two dots in `..Design::default()` fill the remaining fields with
the worked example's dimensions. The question mark after `build()`
returns an error to the caller if the recipe cannot be evaluated.

| Question | Where to look |
| --- | --- |
| What did we start with? | `sheet.outline()` gives the original rectangle. |
| Which paper survives? | `retained` traces the cut. `folds` names the three hinges in order. |
| Where did a vertex go? | Read the same index in `panel.flat` and `panel.finished`. |
| Where did the centroid go? | Compare `flat_centroid` with `finished_centroid`, including depth. |
| How much does the panel weigh? | [`Grammage::properties`](../../creaselab-core/src/paper.rs) uses the flat polygon. |
| Which centres are combined? | [`MassProperties::combine`](../../creaselab-core/src/mass.rs) uses the finished horizontal coordinates of all four masses. |
| What is visible from above? | Read each finished point's `horizontal` pair. `projected_mm2` counts the two wings. |

### Constraints and invariants

A **constraint** is a condition an input must satisfy. This template
accepts finite lengths, positive span and chords, non-negative sweep
and a tip chord no larger than the root. Forward sweep and reverse
taper are outside this first template. These are modelling choices.
They are separate from the space available on a sheet.

For the centred, unrotated pattern the width condition is
$b+24\le297$. Subtract 24 from both sides to obtain $b\le273$.
For the length, $\max(r,s+t)\le210$ requires **both** $r\le210$
and $s+t\le210$. Subtracting $t$ gives $s\le210-t$. With our
52 mm tip that allows up to $210-52=158$ mm sweep. A tip can end
behind the root and still fit.

| Try this input | Expected result |
| --- | --- |
| A non-finite value such as infinity | `NonFinite` |
| Zero tip chord | `InvalidGliderDimension("tip chord")` |
| Sweep of −1 mm or a tip longer than the root | `ForwardSweep` or `ReverseTaper` |
| Span of 274 mm | `PatternTooWide` |
| Sweep of 159 mm with a 52 mm tip | `PatternTooLong` |
| A positive span so tiny that adding half of it leaves the same stored coordinate | `DegeneratePolygon` |

An **invariant** is a quantity or relationship preserved during a
specified change. Use these checks when editing the recipe.

* Folding preserves each panel's material area and mass. The projected
  area can change. The two panels on a hinge still share its endpoints.
* Changing only sweep preserves the triangle areas, wing mass and
  lateral symmetry. The longitudinal moment changes.
* Translating the pattern on the stock changes sheet coordinates.
  Subtracting the translated root removes this change in the aircraft
  frame. This matters when the swept tip sets the front gap.

The [glider tests](../../creaselab-core/tests/glider.rs) check these
relationships against hand calculations. The idealisation assumes
negligible thickness, straight creases, no lost paper along the cut,
no ballast, tape or glue, and a fixed final shape. Edge contact counts
as geometric fit. A printer may need margins. Real folds have radius,
and the doubled keel may spring open or the wings sag. Building the
shape, measuring it and testing whether it flies stably remain separate
experiments. Balance alone cannot answer the flight question.

## Try it before opening the solutions

1. Set both chords to 210 mm, sweep to zero and span to 273 mm.
   How much paper remains on the table as waste? Where is the balance
   point? Would a printer with a 5 mm margin cover the whole pattern?
2. Leave the default dimensions except for sweep. Increase it from
   95 to 105 mm. Estimate the shift without recomputing either centre.
3. Keep the original 52 mm tip and use 158 mm sweep. Where are the
   leading root and trailing right tip on the sheet? What would go
   wrong if we compared raw sheet centroids with the default example?
4. Fold the right rear corner alone in the A4 experiment. Then fold
   the other one. Predict both final coordinates after each step.

<details>
<summary>Work through the four predictions</summary>

**1 · Full sheet.** The flat width is $273+24=297$ mm and the length
is $\max(210,0+210)=210$ mm. Equal chords and zero sweep make a
rectangle, so the entire sheet survives. Its mass is 4.9896 g.
The wings cover $273\cdot210=57330$ mm². The missing shadow is the
$24\cdot210=5040$ mm² of keel. All panels balance halfway back at
$210/2=105$ mm. Symmetry gives $(0,105)$ mm. The printable rectangle
would be only $297-10=287$ by $210-10=200$ mm.

**2 · Another 10 mm.** The mass fractions are unchanged. From the
displacement formula the shift is
$2\cdot16104\cdot10/89112=322080/89112\approx3.6143$ mm aft.

**3 · Touching the rear edge.** The length becomes
$\max(160,158+52)=210$ mm. The front gap is $(210-210)/2=0$.
The leading roots lie at $(136.5,0)$ and $(160.5,0)$ mm. The right
trailing tip is at $(282.5,210)$ mm. The root moved forward by 25 mm
on the stock. The true aft shift relative to the root is
$2\cdot16104\cdot(158-95)/89112\approx22.77$ mm. In sheet
coordinates the change is about $22.77-25=-2.23$ mm. The wrong
origin would even reverse our conclusion.

**4 · Two corners.** Mirror the lateral change and keep the forward
change. After the right corner the centre is
$(148.5-d,105-d)\approx(147.583427,104.083427)$ mm.
The left fold adds $(d,-d)$, giving
$(148.5,105-2d)\approx(148.5,103.166854)$ mm, the result from
[Chapter 1](01-geometry-and-mass.md#a4-by-hand).

</details>

[Run the Rust example](../../README.md#compare-two-gliders) · [Return to Chapter 1](01-geometry-and-mass.md)
