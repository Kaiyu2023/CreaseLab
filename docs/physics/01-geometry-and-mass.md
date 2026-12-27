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

Draw two arrows from the origin to the ends of a directed edge. Call
them $u=(u_x,u_y)$ and $v=(v_x,v_y)$. Here $u_x$ means the horizontal
component of $u$ and $u_y$ its vertical component. How much area does
the triangle enclose?

![The triangle on A4 paper has base Ou. The dashed height h from v meets the base at a right angle.](figures/triangle-height.svg)

The orange line is the height of the triangle. Why can't we just use
the $y$ coordinate of $v$? That would measure straight down.
The height must meet the chosen base at a right angle.

![The same point v is 180 mm below the horizontal axis but only 126.49 mm from the sloping base Ou.](figures/projection.svg)

**Find the direction.** Think of $u$ and $v$ as arrows from $O$.
Turn the non-zero base vector $u$ clockwise by 90° on the page.
To get this [perpendicular vector](vector-basics.md#perpendicular-vectors),
swap the coordinates and negate the new first one. Divide by its length
to get an arrow of length one, called the unit normal.

$$
u^\perp=(-u_y,u_x),\qquad
\hat n=\frac{u^\perp}{\lVert u\rVert}.
$$

**Measure the height.** Imagine travelling from $O$ along the base to
$Q$, then from $Q$ to $v$. Only the second step moves in the direction
of $\hat n$. The [dot product with a unit vector](vector-basics.md#dot-products-and-projections)
measures exactly that signed distance. Multiply matching components
and add them to get

$$
h=v\cdot\hat n
=\frac{-u_y v_x+u_x v_y}{\lVert u\rVert}.
$$

**Halve the base times the height.** The base length cancels the
denominator. Write $d$ for the difference of the two products and
$A_s$ for the signed area.

$$
A_s=\frac12\lVert u\rVert h
=\frac12 u^\perp\cdot v
=\frac{d}{2},\qquad d=u_x v_y-u_y v_x.
$$

The [determinant](vector-basics.md#the-determinant) $d$ is the
[2D cross product](vector-basics.md#cross-products-in-2d-and-3d).
Give both arrows a third coordinate of zero and their 3D cross product
is the vector $(0,0,d)$. The 2D calculation keeps just its signed
$z$ component.
With $y$ pointing down, a clockwise turn gives a positive sign.

The determinant gives zero in [two cases](vector-basics.md#when-the-area-is-zero).
Either at least one vector has zero length, or both vectors are non-zero
and parallel or antiparallel. In both cases, the triangle is degenerate
and has zero area. The determinant handles both cases directly, without
normalisation or division by zero. We call such a pair of vectors
[linearly dependent](vector-basics.md#linear-dependence).

For $u=(240,80)$ and $v=(140,180)$ in millimetres, the
[perpendicular height](vector-basics.md#measuring-the-height-of-a-triangle)
is about $126.49$ mm. Using the coordinates directly avoids rounding it.

$$
A_s=\frac{240\cdot180-80\cdot140}{2}=16000\ \mathrm{mm}^2.
$$

### Adding signed triangles

![Two triangles traverse Ov in opposite directions. After the shared edge cancels, the outline runs from O through u, v and w back to O.](figures/signed-triangles.svg)

Follow the arrows on the left. Trace the upper triangle
$O \to u \to v \to O$, then the lower triangle $O \to v \to w \to O$.
The first path ends with
$v \to O$ and the second begins with $O \to v$. These two steps
cancel, leaving the four outer edges on the right.

The same idea works for any simple polygon. Neighbouring triangles
traverse each line segment between the origin and a vertex in opposite
directions. These steps cancel, leaving the polygon boundary. Opposite
signs cancel any area counted outside the polygon, even when the outline
is concave or the origin lies outside it.

#### From one triangle to a polygon

**Number the vertices.** Walk around the boundary and store its $n$
vertices in order, starting at index zero. Write $P_i=(x_i,y_i)$ for
the vertex at index $i$. The subscript works like an array index.
For example, $x_2$ means the $x$ coordinate of the third vertex.

| Notation | Rust | Meaning |
| --- | --- | --- |
| $n$ | `vertices.len()` | Number of vertices |
| $P_i$ | `vertices[i]` | Start of edge $i$ |
| $x_i$, $y_i$ | `vertices[i].x`, `vertices[i].y` | Coordinates of that point |
| $P_{i+1}$ | `vertices[(i + 1) % n]` | End of edge $i$ |

The last edge runs from $P_{n-1}$ back to $P_0$. We write $P_n=P_0$
to close the loop. With five vertices, the last index is 4 and
`(4 + 1) % 5` gives 0. The diagram repeats the first row to show this
last step. The Rust slice stores each vertex only once.

**Calculate one number per edge.** Use the arrows from the origin to
$P_i$ and $P_{i+1}$ as $u$ and $v$ in the triangle formula above.
Call their [determinant](vector-basics.md#the-determinant) $d_i$.
The letter $d$ stands for determinant and $i$ tells us which edge we used.

$$
d_i=x_i y_{i+1}-y_i x_{i+1},\qquad A_i=\frac{d_i}{2}.
$$

So $d_i$ is **twice the signed area** of triangle $O P_i P_{i+1}$.
Here are the coordinates in millimetres of the pentagon we will trace
below. The crossing diagonals between rows look like the laces of a shoe,
giving the **shoelace formula** its name.

![The x and y columns cross between each pair of rows. The five edges OA, AB, BC, CD and DO give determinants 0, 8, 24, −12 and 0.](figures/shoelace-products.svg)

Try the edge from $P_3=C=(6,6)$ to $P_4=D=(4,2)$. Follow the solid
arrow from the x coordinate of C to the y coordinate of D, then subtract
the product along the dashed arrow. This gives $d_3=6\cdot2-6\cdot4=-12$
mm². The triangle contributes $-6$ mm².

**Add the contributions.** Read $\sum$ as ‘add these terms’. Start at
the index below the symbol and stop after the index above it. In this
example $n=5$, so the five passes through the loop give

$$
\sum_{i=0}^{4} d_i=d_0+d_1+d_2+d_3+d_4=0+8+24-12+0=20.
$$

Halve the sum to get the signed area $A_s$. Take its absolute value
once to get the area $A$. Here the result is $10$ mm². For any simple
polygon the same steps give

$$
A_s=\frac{1}{2}\sum_{i=0}^{n-1} d_i,\qquad
A=|A_s|=\frac{1}{2}\left|\sum_{i=0}^{n-1}
(x_i y_{i+1}-y_i x_{i+1})\right|.
$$

**Read the formula as Rust.** This example assumes a valid simple polygon.
The range `0..n` includes indices 0 through `n - 1`. Each `+=` adds one
term of the sum, including its sign.

```rust
use creaselab_core::Point;

fn area_mm2(vertices: &[Point]) -> f64 {
    let n = vertices.len();
    let mut twice_area = 0.0;

    for i in 0..n {
        let current = vertices[i];
        let next = vertices[(i + 1) % n];
        let d_i = current.x * next.y - current.y * next.x;
        twice_area += d_i;
    }

    twice_area.abs() / 2.0
}
```

The [core implementation](../../creaselab-core/src/geometry.rs) also
validates the polygon and calculates its centroid. It uses the first
vertex as a local origin and calls the same determinant `weight`.
[Moving the origin](#moving-the-origin) can change the individual terms
while preserving their sum.

#### A concave pentagon

Trace $O \to A \to B \to C \to D \to O$ on the left. The outline bends
inwards at $D$. In millimetres the vertices are $O=(0,0)$, $A=(4,0)$,
$B=(6,2)$, $C=(6,6)$ and $D=(4,2)$.

![The pentagon bends inwards at D. Triangles OAB and OBC cover 16 mm². The hatched triangle OCD removes 6 mm² outside the outline, leaving 10 mm².](figures/concave-pentagon.svg)

Each directed edge gives one triangle. Put $O$ first, then write the
edge's endpoints **in the order you visit them**. The first and last
edges touch $O$ and contribute zero. Three terms remain.

| Edge | Triangle | Signed area in mm² |
| --- | --- | ---: |
| $A \to B$ | $OAB$ | $(4 \cdot 2 - 0 \cdot 6)/2 = +4$ |
| $B \to C$ | $OBC$ | $(6 \cdot 6 - 2 \cdot 6)/2 = +12$ |
| $C \to D$ | $OCD$ | $(6 \cdot 2 - 6 \cdot 4)/2 = -6$ |

The middle panel shows why we need the minus sign. The first two
triangles cover $16$ mm², including the notch. The last triangle
subtracts exactly the hatched part, leaving $10$ mm².

**Why does the order in $OCD$ matter?** $OCD$ and $ODC$ describe
the same triangle, but they trace it in opposite directions.
Follow the arrows along the diagonal $OC$ in the middle and right panels.
Triangle $OBC$ ends with $C \to O$. Triangle $OCD$ starts with
$O \to C$, so the diagonal cancels. If we change just $OCD$ to $ODC$,
both triangles end with $C \to O$. We count the diagonal twice and
add the extra $6$ mm² instead of subtracting it.

**What if we reverse the entire walk?** Now we visit
$O \to D \to C \to B \to A \to O$. The edge $D \to C$ makes $ODC$
the correct choice. Its final step $C \to O$ cancels the first step
$O \to C$ of the next triangle, $OCB$.

| Walk | Non-zero triangles in order | Signed sum in mm² |
| --- | --- | ---: |
| Original | $OAB$, $OBC$, $OCD$ | $4 + 12 - 6 = 10$ |
| Only $OCD$ reversed (invalid) | $OAB$, $OBC$, $ODC$ | $4 + 12 + 6 = 22$ |
| Whole boundary reversed | $ODC$, $OCB$, $OBA$ | $6 - 12 - 4 = -10$ |

Swapping the two endpoints of an edge swaps the two products in its
[determinant](vector-basics.md#the-determinant), changing its sign.
Reversing every edge therefore negates the entire sum. Take the absolute
value **once, at the end**. Both valid walks give the same area of
$10$ mm².

#### Moving the origin

Keep a 4 mm by 3 mm rectangle fixed. Walk clockwise from $A$ through
$B$, $C$ and $D$ back to $A$. Keep the axes pointing right and down.
What changes if we measure the vertices from a different point $O$?

##### From a corner to the centre

![At corner A the signed triangle areas are 0, 6, 6 and 0. At the centre all four are 3. Both sums are 12 square millimetres.](figures/origin-inside.svg)

At $O=A$, the corners are $(0,0),(4,0),(4,3),(0,3)$ in millimetres.
The determinants are $0,12,12,0$. Halve each to get the signed triangle
areas. The edges touching $O$ contribute zero and the diagonal splits
the rectangle into two equal halves.

Move $O$ to the centre. Now $A=(-2,-1.5)$ and each determinant is $6$.
The top and left triangles each gain $3$ mm². The right and bottom
triangles each lose $3$ mm².

Why do the gains and losses match? Place $O$ anywhere inside the
rectangle, $h$ millimetres below the top edge. The top and bottom
triangles have equal bases of 4 mm. Their heights add up to 3 mm,
so their combined area in square millimetres is always

$$
\frac12\cdot4h+\frac12\cdot4(3-h)=2h+6-2h=6.
$$

The left and right triangles have bases of 3 mm and their heights add
up to 4 mm. They supply the other $6$ mm².

##### Outside the rectangle

Move $O$ to a point 2 mm to the left of the midpoint of $DA$.
The vertical dashed line in the left panel marks the edge $DA$.

![The first three triangles cover 15 square millimetres. The final triangle ODA removes the hatched 3 square millimetres to the left of the rectangle.](figures/origin-outside.svg)

The top and bottom triangles still contribute $3$ mm² each. The right
edge $BC$ is now $2+4=6$ mm from $O$, so $OBC$ contributes
$\frac12\cdot3\cdot6=9$ mm². Together they cover $15$ mm².

The last edge still runs from $D$ to $A$. From this new origin the
path $O \to D \to A \to O$ is anticlockwise. Its signed area is
$-\frac12\cdot3\cdot2=-3$ mm². That subtracts exactly the hatched
triangle, leaving $3+9+3-3=12$ mm².

##### Why it works for any closed polygon

A rectangle has equal opposite sides. A general polygon may have none.
What every closed walk shares is **zero net displacement**. Every step
to the right is balanced by travel to the left over the whole walk.
The same holds for steps up and down.

Move the origin $a$ units right and $b$ units down. A prime marks a
coordinate measured from the new origin. Each vertex stays put, so
$x'_i=x_i-a$ and $y'_i=y_i-b$. Substitute these into the determinant
for edge $i$.

$$
d'_i=(x_i-a)(y_{i+1}-b)-(y_i-b)(x_{i+1}-a).
$$

Expand both products. The two $ab$ terms cancel. Group the original
determinant $d_i$ and the remaining terms.

$$
d'_i=d_i+b(x_{i+1}-x_i)-a(y_{i+1}-y_i).
$$

Read the two differences as the horizontal and vertical steps along
this edge. Add the horizontal steps from $i=0$ to $n-1$.

$$
\sum_{i=0}^{n-1}(x_{i+1}-x_i)
=(x_1-x_0)+(x_2-x_1)+\cdots+(x_n-x_{n-1})
=x_n-x_0=0.
$$

Every intermediate coordinate appears once with each sign. The last
step returns to $P_n=P_0$, just as `(i + 1) % n` returns to index zero
in the [Rust loop](#from-one-triangle-to-a-polygon). The vertical steps
also sum to zero. Consequently,

$$
\sum_i d'_i=\sum_i d_i+b\cdot0-a\cdot0=\sum_i d_i.
$$

Halving both sides gives $A'_s=A_s$. This is **translation invariance**.
It holds for the signed sum of any closed polygon. For a simple polygon,
taking the absolute value gives the same geometric area in either frame.

##### Why Rust uses the first vertex

The proof assumes exact arithmetic. The `f64` type keeps a limited number of
significant digits. When coordinates are large, the two products in
a determinant can round before we subtract them. Their small difference
may then lose much of its accuracy.

Consider a deliberately extreme test. Place the same 4 mm by 3 mm
rectangle with its top left corner at $(L,L)$, where $L=10^9$ mm.
All four corners are exactly representable. One product for edge $BC$ is

$$
(L+4)(L+3)=L^2+7L+12.
$$

Near $10^{18}$, adjacent `f64` values are 128 apart. The product rounds
to $L^2+7L$, losing the 12. The same product occurs again for $CD$.
Together those two lost terms account for the entire doubled area.

| Rust calculation | Signed determinants in mm² | Area |
| --- | --- | ---: |
| Earlier loop with the original coordinates | $-4L$, $3L$, $4L$, $-3L$ | 0 mm² |
| Core with the first vertex as origin | 0, 12, 12, 0 | 12 mm² |

The [core](../../creaselab-core/src/geometry.rs) chooses the first vertex
because it is already available and lies on the panel. Subtracting it
before multiplying keeps each component within the panel's width or
length. Here the largest coordinate becomes just 4 mm.

```rust
let origin = at(0);
// Inside the loop, a and b are the endpoints of the current edge.
let u = a - origin;
let v = b - origin;
let weight = finite(u.cross(v))?;
twice_area += weight;
```

This local calculation can reduce rounding error. It cannot recover
detail already lost when storing the input coordinates. We still report
positions relative to the front left of the sheet.

## Where is the geometric centre?

Imagine cutting the paper into tiny pieces of equal area and marking the
centre of each piece. Average all the marks, giving each one the same
weight. As the pieces get finer, the average approaches the **centroid**
$G=(\bar x,\bar y)$ of the filled shape. For a single layer of uniform
paper, this is also where the sheet balances.

### Why can't we just average the vertices?

Try it on a 4 mm by 3 mm rectangle. Averaging the four corners gives
$(2,1.5)$ mm, exactly where the two lines of symmetry cross. Now mark
one more point $E=(1,0)$ on the top edge and include it in the list.

![The same rectangle with four and five boundary points. Adding E moves the orange vertex mean towards E while the blue centroid stays at (2, 1.5).](figures/vertex-average.svg)

The four corners had coordinate sums of 8 and 6. With the extra point
the average becomes

$$
\left(\frac{8+1}{5},\frac{6+0}{5}\right)=(1.8,1.2)\ \mathrm{mm}.
$$

We have moved the average without adding a scrap of paper. The vertex
mean tells us where five equal beads placed at the listed points would
balance. For the paper, **each equal patch of area gets equal weight**.
We can add as many points as we like along that edge and the paper
will still balance at $(2,1.5)$ mm.

### Why averaging three vertices works for a triangle

Take the top right half of the rectangle. Mark the midpoint $M$ of
side $OA$. The line segment from the opposite vertex $B$ to $M$ is
called a **median**.

![Thin strips parallel to OA have midpoints on the median BM. The three medians meet at G, twice as far from B as from M.](figures/triangle-medians.svg)

1. Imagine slicing the triangle into very thin strips parallel to $OA$.
   Each strip balances at its midpoint. The wider strips weigh more.
2. The triangle between $B$ and each slice is a scaled copy of $BOA$,
   with $B$ fixed. Its base midpoint therefore lies on $BM$. However
   much the strips weigh, all their balance points lie on that same line.
3. Repeat with strips parallel to each of the other two sides. The same
   sheet must balance on all three medians, so its centroid is where
   they meet.

**Where along the median is that point?** Try the average of the three
vertices. We add points here by adding their coordinates. Since
$M=(O+A)/2$, we can rewrite the average as

$$
\frac{O+A+B}{3}
=\frac{2M+B}{3}
=B+\frac{2}{3}(M-B).
$$

The last expression says to start at $B$ and travel two thirds of the
way to $M$. That puts the average on $BM$, with $BG:GM=2:1$. We could
have paired any two vertices to form the midpoint. The same average
therefore lies on **all three** medians, which proves it is the centroid.

For $O=(0,0)$, $A=(4,0)$ and $B=(4,3)$ we get

$$
G_{OAB}=\left(\frac{0+4+4}{3},\frac{0+0+3}{3}\right)
=\left(\frac{8}{3},1\right)\ \mathrm{mm}.
$$

Even though $O$ contributes two zeros, it still counts as one of the
three vertices. This is why a triangle with vertices $0,u,v$ has
centroid $(u+v)/3$.

### How much does each piece count?

Suppose one piece has area 10 mm² and centre at $x=2$ mm. Another has
area 30 mm² and centre at $x=10$ mm. Imagine dividing both into 1 mm²
patches. The second piece supplies three times as many patches, so its
centre counts three times as much in the average.

$$
\bar x=\frac{10\cdot 2+30\cdot 10}{10+30}=8\ \mathrm{mm}.
$$

An equal vote for each piece would give 6 mm, halfway between the two
centres. The larger piece pulls the balance point towards 10 mm.

The numerator adds up **first moments of area**. For a piece of area
$A$ with centroid $(\bar x,\bar y)$, the two moments are

$$
Q_y=A\bar x,\qquad Q_x=A\bar y.
$$

Why does $Q_y$ use $\bar x$? The subscript names the axis we measure
from. The horizontal distance from the $y$ axis is the $x$ coordinate,
with a sign to tell us which side. Similarly, $y$ measures distance from
the $x$ axis. *First* means the distance occurs to the first power.
The units are mm² times mm, or mm³, even for a flat sheet.

If piece $i$ has area $A_i$ and centroid $G_i$, we can keep both
coordinates together. Add the moments and divide by the total area.

$$
G=\frac{A_0G_0+A_1G_1+\cdots}{A_0+A_1+\cdots}
=\frac{\sum_i A_iG_i}{\sum_i A_i}.
$$

This also works with the [signed triangles](#adding-signed-triangles)
from the area calculation. A patch counted once positively and once
negatively has the same coordinates both times. Its contributions
cancel in the area **and** in both moments.

### From the shoelace sum to the centroid

Use the [same edge indices](#from-one-triangle-to-a-polygon) as before.
For each edge from $P_i=(x_i,y_i)$ to $P_{i+1}$, form a triangle with
the origin $O=(0,0)$. The last edge wraps around using $P_n=P_0$.

| Quantity | Contribution from edge $i$ |
| --- | --- |
| Determinant | $d_i=x_i y_{i+1}-y_i x_{i+1}$ |
| Signed area | $A_i=d_i/2$ |
| Triangle centre | $G_i=(P_i+P_{i+1})/3$ |
| Signed first moments | $A_iG_i=d_i(P_i+P_{i+1})/6$ |

Substitute these terms into the weighted average. The factors of
$1/2$ in the area cancel, leaving the $1/3$ from the triangle centre.

$$
G=\frac{\sum_i (d_i/2)(P_i+P_{i+1})/3}{\sum_i d_i/2}
=\frac{\sum_i d_i(P_i+P_{i+1})}{3\sum_i d_i}.
$$

Read the same calculation one coordinate at a time to get the two
numbers we need in Rust.

$$
\bar x=\frac{\sum_i (x_i+x_{i+1})d_i}{3\sum_i d_i},
\qquad
\bar y=\frac{\sum_i (y_i+y_{i+1})d_i}{3\sum_i d_i}.
$$

Keep the signs all the way through the division. Reversing the walk
negates both the numerator and denominator, leaving each coordinate
unchanged. An edge with $d_i=0$ contributes zero to every sum. Only
a zero **total** signed area makes the division undefined.

### Rectangle with two equal areas

Draw the diagonal from $O=(0,0)$ to $B=(4,3)$. The other corners
are $A=(4,0)$ and $D=(0,3)$. We already found the centre of $OAB$.
Average the three vertices of $OBD$ in the same way.

![The two triangles each cover 6 mm². The rectangle centre lies halfway along the dashed line between their centroids.](figures/rectangle-centroid.svg)

In both examples below, areas are in mm², coordinates in mm and
moments in mm³. The last two columns multiply each coordinate by
the signed area in that row.

| Triangle | $A_i$ | $G_i$ | $A_i\bar x_i$ | $A_i\bar y_i$ |
| --- | ---: | --- | ---: | ---: |
| $OAB$ | $6$ | $(8/3,1)$ | $16$ | $6$ |
| $OBD$ | $6$ | $(4/3,2)$ | $8$ | $12$ |
| Total | $12$ | | $24$ | $18$ |

$$
G=\left(\frac{24}{12},\frac{18}{12}\right)=(2,1.5)\ \mathrm{mm}.
$$

The two areas are equal, so the two triangle centres have equal weight.
Adding $E$ on $OA$ splits one zero-area term into two zero-area terms.
The sums stay exactly the same.

### Finding the centre of the concave pentagon

Return to the [concave pentagon](#a-concave-pentagon) with vertices
$O=(0,0)$, $A=(4,0)$, $B=(6,2)$, $C=(6,6)$ and $D=(4,2)$.
The first two triangles cover the notch. To remove the hatched paper,
we must subtract its area **and** its moments.

![The hatched triangle OCD has centre (10/3, 8/3). Removing it leaves the pentagon with centre G just above and to the right of D.](figures/pentagon-centroid.svg)

For example, the edge $C\to D$ gives $d_3=-12$, so $A_3=-6$.
Triangle $OCD$ has centre $((0+6+4)/3,(0+6+2)/3)=(10/3,8/3)$.
Its horizontal contribution is $-6\cdot 10/3=-20$ and its vertical
contribution is $-6\cdot 8/3=-16$.

| Triangle | $A_i$ | $G_i$ | $A_i\bar x_i$ | $A_i\bar y_i$ |
| --- | ---: | --- | ---: | ---: |
| $OAB$ | $4$ | $(10/3,2/3)$ | $40/3$ | $8/3$ |
| $OBC$ | $12$ | $(4,8/3)$ | $48$ | $32$ |
| $OCD$ | $-6$ | $(10/3,8/3)$ | $-20$ | $-16$ |
| Total | $10$ | | $124/3$ | $56/3$ |

$$
G=\left(\frac{124/3}{10},\frac{56/3}{10}\right)
=\left(\frac{62}{15},\frac{28}{15}\right)
\approx(4.133,1.867)\ \mathrm{mm}.
$$

Check the direction of the shift. Before cutting out the notch, the
first two rows give a centre at $(23/6,13/6)\approx(3.833,2.167)$.
The removed triangle's centre lies below and to the left of that point.
The remaining paper balances further right and higher up the diagram,
so $x$ increases and $y$ decreases.

### Reading the centroid calculation in Rust

[`Polygon::new`](../../creaselab-core/src/geometry.rs) validates the
outline and stores the centroid. In application code, call
`panel.centroid()` to read it. To see how the sums work, here is the
calculation on an already validated polygon.

```rust
use creaselab_core::{Point, Polygon, Vector};

fn centroid(panel: &Polygon<'_>) -> Point {
    let vertices = panel.vertices();
    let n = vertices.len();
    let origin = vertices[0];
    let mut twice_area = 0.0;
    let mut moment = Vector { x: 0.0, y: 0.0 };

    for i in 0..n {
        let u = vertices[i] - origin;
        let v = vertices[(i + 1) % n] - origin;
        let weight = u.cross(v);
        twice_area += weight;
        moment.x += (u.x + v.x) * weight;
        moment.y += (u.y + v.y) * weight;
    }

    origin + moment * (1.0 / twice_area / 3.0)
}
```

The first vertex serves as a [local origin](#moving-the-origin).
In those local coordinates, `weight` is $d_i$ and `twice_area` is
$\sum_i d_i=2A_s$. The loop saves the divisions for the end, so
`moment.x` holds six times the signed $Q_y$ and `moment.y` holds six
times the signed $Q_x$. Dividing both by $3\cdot 2A_s=6A_s$ gives
the offset from the first vertex. Adding `origin` converts it back
to a position on the sheet.

For the pentagon starting at $O$, the loop finishes with
`twice_area = 20` and `moment = (248, 112)`. Divide both components
by 60 to recover $(62/15,28/15)$ mm, just as in the table.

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
This time we [project onto the crease](vector-basics.md#dot-products-and-projections).
The number $(p-a)\cdot e$ tells us how far to travel along it.
Multiplying by $e$ gives the displacement from $a$ to the perpendicular
foot $q$, halfway between the two positions.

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

[Next chapter · From a flat pattern to a glider](02-parametric-glider.md) · [Return to the experiment](../../README.md)
