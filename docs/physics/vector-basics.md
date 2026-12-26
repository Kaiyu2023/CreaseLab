# Vectors for paper geometry

[Back to the shoelace formula](01-geometry-and-mass.md#from-a-triangle-to-the-shoelace-formula)

If you can count squares on graph paper, you can start here. We will use
three questions to work out the area of a triangle with a sloping base.

1. [How do I find a perpendicular direction?](#perpendicular-vectors)
2. [How far does an arrow go in that direction?](#dot-products-and-projections)
3. [Why does the code return one number for a cross product?](#cross-products-in-2d-and-3d)

## Perpendicular vectors

A **point** tells you where you are. A **vector** tells you how to move.
On our sheet, positive $x$ runs right and positive $y$ runs down the page.
Starting at any point $P$, the arrow $u=(3,1)$ means three squares right
and one down. Moving the arrow to a different starting point leaves its
direction and length unchanged.

![On a grid, two arrows start at P. The first goes three right and one down. The second goes one left and three down. A square marks their right angle.](figures/perpendicular.svg)

Turn the arrow a quarter turn clockwise. The three steps right become
three steps down. The one step down becomes one step left. The result
is $n=(-1,3)$. In general, swap the components and negate the new first
component.

$$
u=(x,y) \quad\longrightarrow\quad u^\perp=(-y,x).
$$

The superscript $\perp$ means perpendicular. Turning the other way gives
$(y,-x)$, which points along the same line in the opposite direction.
We consistently choose the clockwise turn on the page to keep track of signs.

**How long is the arrow?** Pythagoras gives
$\lVert u\rVert=\sqrt{3^2+1^2}=\sqrt{10}$ squares. The turned arrow has
length $\sqrt{(-1)^2+3^2}=\sqrt{10}$ too. A perpendicular vector is
also called a **normal**. When we only need its direction, divide each
component by the length to get a **unit normal**.

$$
\hat n=\frac{n}{\lVert n\rVert}
=\left(\frac{-1}{\sqrt{10}},\frac{3}{\sqrt{10}}\right).
$$

The hat means the arrow has length one. Its squared length is
$1/10+9/10=1$. The zero vector has no direction and cannot be normalised.

## Dot products and projections

Imagine a ruler pointing along a unit vector $e$. Put its zero at the
tail of a second arrow $v$. From the tip of $v$, drop a perpendicular
to the ruler. The reading is the **scalar projection** of $v$ onto $e$.
It is positive ahead of zero, negative behind zero and zero for a
perpendicular arrow.

For example, a ruler pointing right reads $3$ for $(3,4)$ and $-3$ for
$(-3,4)$. The vertical step has no effect on either reading.

### Why the dot product works

The **dot product** multiplies matching components and adds the results.
It returns a single number, called a *scalar*. For two non-zero arrows,
the same number can also be written using the angle $\theta$ between them.

$$
a\cdot b=a_x b_x+a_y b_y
=\lVert a\rVert\lVert b\rVert\cos\theta.
$$

As a quick check, perpendicular arrows have $\cos 90^\circ=0$. Our grid
example gives $(3,1)\cdot(-1,3)=3(-1)+1(3)=0$. The same cancellation
works for any $u=(x,y)$ because $x(-y)+yx=0$.

Now let $\theta$ be the angle between $v$ and the ruler. In a right
triangle, cosine is the adjacent side divided by the hypotenuse.
The hypotenuse has length $\lVert v\rVert$, so the ruler reads
$\lVert v\rVert\cos\theta$. For angles greater than 90° the cosine
automatically supplies the minus sign. Since $\lVert e\rVert=1$,

$$
\underbrace{v\cdot e}_{\text{ruler reading}}
=\lVert v\rVert\cdot 1\cdot\cos\theta.
$$

For example, $(3,4)\cdot(2,0)=6$ even though the arrow only goes three
squares right. Dividing $(2,0)$ by its length gives the unit direction
$(1,0)$ and restores the correct reading.

**Number or arrow?** The signed reading $s=v\cdot e$ tells us how far
to travel. Multiply by the direction to get the **vector projection**
$s e$. For instance, projecting $(3,4)$ onto $(1,0)$ gives the number
$3$ and the arrow $(3,0)$. In [a paper fold](01-geometry-and-mass.md#folding-as-reflection)
we add that arrow to a point on the crease to locate the perpendicular foot.

### Measuring the height of a triangle

![The same point is 180 mm below a horizontal base and 126.49 mm from the sloping base measured at right angles.](figures/projection.svg)

For the A4 example, $u=(240,80)$ and $v=(140,180)$ in millimetres.
A ruler pointing straight down gives $v\cdot(0,1)=180$ mm. For the
sloping base, turn the ruler so it points **perpendicular to the base**.
Since $(240,80)=80(3,1)$, the base points in the same direction as the
grid arrow. We can reuse its unit normal.

$$
h=v\cdot\hat n
=\frac{140(-1)+180(3)}{\sqrt{10}}
=\frac{400}{\sqrt{10}}\ \mathrm{mm}
\approx126.49\ \mathrm{mm}.
$$

Why does this give the orange segment from $Q$ to $v$? Imagine reaching
$v$ in two steps. First travel along the base to $Q=(180,60)$. That
step contributes zero along the normal. Then travel $(-40,120)$ mm
along the normal to $v$. This second step accounts for the entire reading.
You can check its length with Pythagoras.

## Cross products in 2D and 3D

The usual **3D cross product** produces a vector perpendicular to both
input arrows when they are non-parallel. Its length is the area of the
parallelogram they span. For parallel arrows the result is the zero vector.

Lay both arrows on the paper by setting their third components to zero.
In a right-handed coordinate system with $x$ right and $y$ down,
positive $z$ points **into the page**. Curl the fingers of your right
hand from the first arrow towards the second through the smaller angle.
Your thumb points along their cross product.

$$
(u_x,u_y,0)\times(v_x,v_y,0)
=(0,0,u_xv_y-u_yv_x).
$$

Only the last component can be non-zero. In 2D we keep that signed number.
It is the determinant of the two vectors. This is the quantity returned by
[Vector::cross](../../creaselab-core/src/geometry.rs) in CreaseLab.

![The same parallelogram with opposite vector order. A circled cross points into the page and a circled dot points out.](figures/cross-product.svg)

Try $u=(3,1)$ and $v=(1,2)$ on the grid. The dashed edges complete the
parallelogram. The circled cross represents the tail of an arrow going
away from you. The circled dot represents its tip coming towards you.

- Clockwise from $u$ to $v$ gives $3(2)-1(1)=5$ square units.
- Reversing the order gives $1(1)-2(3)=-5$ square units.

The parallelogram has an area of five square units either way. Its diagonal splits
it into two triangles of area $2.5$ each.

### Connecting the two calculations

Turn the **first** vector clockwise by 90° and take the dot product with
the second. Expanding the components gives exactly the same number.

$$
u^\perp\cdot v=(-u_y,u_x)\cdot(v_x,v_y)
=u_xv_y-u_yv_x=\operatorname{cross}_{2D}(u,v).
$$

The turned vector still has the length of the base. Its dot product
therefore gives **base times signed height** in one step. Halve it for
a triangle. When adding triangles around a polygon, keep the signs until
the end so that overlapping contributions can cancel.

**Try it.** Keep $u=(3,1)$ and move $v$ to $(6,2)$. Can you predict the
area before doing the arithmetic?

<details>
<summary>Check the result</summary>

The second arrow is twice the first and lies on the same line. The height
is zero. Both the determinant $3(2)-1(6)$ and the dot product
$(-1,3)\cdot(6,2)$ give zero.

</details>

[Continue with the shoelace formula](01-geometry-and-mass.md#from-a-triangle-to-the-shoelace-formula)
