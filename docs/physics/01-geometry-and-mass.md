# 1 · Where does a sheet balance?

Look down on landscape A4 with the front edge at the top. Put the origin at
the front left. Measure $x$ to the right and $y$ towards the rear, both in
millimetres. A smaller $y$ means a balance point nearer the front.

We will calculate two areas. **Projected area** measures the footprint,
counting each covered spot once. **Material area** counts every layer at
that spot. To see the difference, fold a sheet exactly in half. Its
footprint halves while the amount of paper stays the same.

![Three A4 sheets with the same rear corners marked, cut away or folded inward. Hatching shows the two overlapping layers.](figures/paper-layers.svg)

Trace the outlines of B and C with your finger. They match. Now count
the layers in each hatched triangle on C. How will that extra paper
affect the balance point?

## From a triangle to the shoelace formula

Keep the origin $O=(0,0)$ at the front left of the A4 sheet. The $x$ axis
points right and the $y$ axis points down the page towards the rear.
Every point on the sheet satisfies $0 \le x \le 297$ and
$0 \le y \le 210$ in millimetres.

Take a directed edge from $u=(x_i,y_i)$ to $v=(x_{i+1},y_{i+1})$ and
join both ends to the origin. How much area does this triangle enclose?

![With O at the top left, u, v and w lie inside the sheet. The left diagram shows the height from v to Ou. The right shows opposite directions along Ov.](figures/shoelace.svg)

On the left, take the segment from the origin $O$ to $u$ as the base.
The dashed line shows the perpendicular height $h$ from $v$.
A perpendicular to $u$ is $(-y_i,x_i)$. Divide it by the length of $u$
to obtain a unit normal. The dot product of $v$ with that normal gives
the signed height. Multiplying by half the base length cancels the divisor.

$$
A_i = \frac{1}{2}\lVert u\rVert
\frac{-y_i x_{i+1}+x_i y_{i+1}}{\lVert u\rVert}
= \frac{d_i}{2}, \qquad d_i=x_i y_{i+1}-x_{i+1}y_i.
$$

The determinant on the right also works when one endpoint is the origin.
In our downward $y$ convention a clockwise walk on the page is positive.

In the left diagram, $u=(240,80)$ and $v=(140,180)$ in millimetres.
The signed area is $(240\cdot180-80\cdot140)/2=16000$ mm².

On the right, trace $O \to u \to v \to O$, then $O \to v \to w \to O$.
The first triangle ends with $v \to O$ and the second starts with
$O \to v$. Only the four outer edges remain when these cancel.

The same idea works for any simple polygon. Walk around its boundary,
wrapping the final index back to zero.
Each spoke between the origin and a vertex appears in opposite directions
in neighbouring triangles. These internal edges cancel, leaving exactly
the polygon boundary. The signs subtract excess coverage even for a
concave outline or an origin outside it. This gives the **shoelace formula**,
named for the diagonal products between successive rows of coordinates.

$$
A_s=\frac{1}{2}\sum_i d_i,\qquad A=|A_s|.
$$

For example, the corners $(0,0),(4,0),(4,3),(0,3)$ give determinants
$0,12,12,0$ and area $12$ mm². Taking absolute values inside the sum
would break cancellation on more complicated shapes.

**What if we move the origin?** Measure the same rectangle from its
centre, keeping the axes parallel. The top left corner now has coordinates
$(-2,-1.5)$ mm. Each edge gives a determinant of $6$, so the total
area is still $4\cdot6/2=12$ mm². Moving the origin changes the individual
triangle contributions, but the changes cancel around the closed boundary.
We keep the front left corner of the sheet as our reference for fabrication.

## Where is the geometric centre?

The centroid is the average position of all equal-sized pieces of area.
For a triangle, slices parallel to one side balance at their midpoints.
All these midpoints lie along a median, so the centroid lies on every
median. The average of the three vertices lies two thirds of the way
from each vertex towards the opposite midpoint. That identifies their
intersection. Our triangle therefore balances at $(u+v)/3$.

The **first moment** of area is area times average position. Add the
signed triangle moments and divide by signed area to get the polygon centre.

$$
C=\frac{\sum_i A_i (p_i+p_{i+1})/3}{A_s}
=\frac{\sum_i d_i(p_i+p_{i+1})}{3\sum_i d_i}.
$$

![A diagonal splits a 4 by 3 mm rectangle into two equal triangles. Their centroids lie on opposite sides of the diagonal.](figures/rectangle-centroid.svg)

Each triangle contributes half the area, so the rectangle's centroid
lies halfway between the two triangle centroids. For example, averaging
their $x$ coordinates gives $(8/3+4/3)/2=2$ mm. Averaging their $y$
coordinates gives $(1+2)/2=1.5$ mm.

Reversing the walk negates both sums and leaves $C$ unchanged.
Zero area makes the division undefined.
The core uses the first vertex as a local origin and adds it back to the
centroid. This reduces cancellation when a small panel is far from zero.

## From paper area to mass

Grammage $\sigma$ measures mass per unit area. A metre contains 1,000
millimetres, so a square metre contains $1000^2$ square millimetres.
For a 70 mm by 70 mm square the units cancel as follows.

$$
m=\sigma A
=80\,\frac{\mathrm{g}}{\mathrm{m}^2}
\cdot4900\,\mathrm{mm}^2
\cdot\frac{1\,\mathrm{m}^2}{10^6\,\mathrm{mm}^2}
=0.3920\,\mathrm{g}.
$$

Keep fabrication quantities in mm, mm², g and g/m². At the future flight
dynamics boundary, multiply lengths by $10^{-3}$ for m, areas by $10^{-6}$
for m², masses by $10^{-3}$ for kg and grammage by $10^{-3}$ for kg/m².
Convert once before using SI equations.

Uniform paper gives each equal area the same mass, so its centre of mass
equals its centroid. For several parts, balance about a point $R$ requires
the signed mass moments on either side to cancel along each axis.

$$
\sum_j m_j(C_j-R)=0
\quad\Longrightarrow\quad
R=\frac{\sum_j m_j C_j}{\sum_j m_j}.
$$

For example, 1 g at 10 mm and 3 g at 50 mm balance at
$(1\cdot10+3\cdot50)/4=40$ mm. If all parts share one grammage, the
common density cancels and we can use area as the weight.

## Folding as reflection

A flat 180° fold holds the crease fixed. A moving point keeps its distance
along the crease and switches sides at the same perpendicular distance.
For crease endpoints $a,b$, form the unit direction $e=(b-a)/\lVert b-a\rVert$.
The dot product measures how far along the line to travel from $a$ to
the perpendicular foot $q$. That foot is halfway between the two positions.

$$
q=a+((p-a)\cdot e)e,\qquad p'=q+(q-p).
$$

![The left rear corner p reflects across the crease from a to b. The perpendicular from p meets the crease at q, halfway to the folded corner.](figures/corner-reflection.svg)

A second reflection reverses the perpendicular component again. Both
lengths and unsigned areas survive reflection. In the left rear corner
the crease joins $(0,140)$ to $(70,210)$. The foot of $(0,210)$ is
$(35,175)$, so the corner lands at $(70,140)$. The folded triangle covers
the other half of the same square. Both layers contribute to mass.

## A4 by hand

We can check the polygon code using only rectangles, right triangles and
first moments. Assume uniform 80 g/m² stock, zero thickness, exact folds
and no glue, ink or material lost at a crease. Symmetry fixes every
lateral centre at $297/2=148.5$ mm.

**A · Original.** The rectangle has area $A=297\cdot210=62370$ mm²,
mass $4.9896$ g and longitudinal centre $105$ mm.

**B · Cut.** The two triangles together occupy $T=2(70^2/2)=4900$ mm²
and weigh $0.3920$ g. Each has two vertices on the rear edge and one
70 mm forward, so its centroid is at $y_t=210-70/3$. Subtract their
first moment from that of the full rectangle.

$$
y_B=\frac{62370\cdot105-4900(210-70/3)}{57470}
\approx98.036947\,\mathrm{mm}.
$$

Both areas are now $57470$ mm² and the mass is $4.5976$ g.

**C · Folded.** Each reflected triangle has two vertices at 140 mm and
one at 210 mm. Its centroid is at $210-140/3$, a forward shift of $70/3$
mm. Only the fraction $T/A$ of the sheet moves. The whole sheet shifts by
that fraction of the triangle displacement.

$$
y_C=105-\frac{4900}{62370}\frac{70}{3}
\approx103.166854\,\mathrm{mm}.
$$

The flaps lie inside the cut footprint of $57470$ mm². Material area
returns to $62370$ mm² and mass to $4.9896$ g. The flaps still sit behind
the cut sheet's centre, so restoring them moves the balance rearwards
relative to B. Predicting flight duration requires more information.

![On a magnified scale, B balances 98.04 mm from the front, C at 103.17 mm and A at 105.00 mm.](figures/balance-points.svg)

The plot enlarges the 97–106 mm section of each sheet's centreline.
The dashed horizontal line marks the original balance point. Cutting
moves it forwards by 6.96 mm, while folding moves it forwards by 1.83 mm.

## Try it

1. Halve both legs. What happens to the removed mass and to the forward
   shift of the folded sheet? Explain why their scale factors differ.
2. Repeat the calculation with 100 g/m² stock. Which results change?
3. Cut only the left corner. Use its lateral centroid of $70/3$ mm to
   predict which way the balance moves and by how much.

<details>
<summary>Check your reasoning</summary>

1. Area scales with the square of leg length. Removed mass falls to
   0.098 g. The reflected centroid also travels half as far, so the shift
   falls to one eighth, about 0.229 mm.
2. Masses increase by 25%. Areas and balance points stay fixed.
3. Removing material to the left moves the balance to the right by
   $2450(148.5-70/3)/(62370-2450)$ mm, about 5.12 mm.

</details>

[Return to the experiment](../../README.md)
