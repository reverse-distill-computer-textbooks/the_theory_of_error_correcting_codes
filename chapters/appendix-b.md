# Appendix B. Working with finite geometries

Finite projective and affine spaces are structured sources of incidence matrices. Their geometry constrains intersections and repetitions before a parity-check code is even defined.

## §B.1 Why coordinates become incidence constraints

Treat points as columns and selected flats as rows, with each entry indicating containment. An incidence matrix supplies both a combinatorial object and, after choosing a field and which side is the message space, a linear map. Its rank over GF(2) need not be its rank over GF(3). For instance, using three points and the three two-point subsets produces rows whose sum is zero mod 2, but the matrix has determinant (-2) or (2) depending on order, so it is invertible mod 3.

## §B.2 Defining the projective and Euclidean spaces

In (PG(m,q)), a point is a one-dimensional subspace of GF(q)^(m+1): nonzero representatives (v) and `λv` denote one point when `λ ≠ 0`. A projective (r)-flat comes from an ((r+1))-dimensional vector subspace. The book's (EG(m,q)) is the (m)-dimensional affine space over GF(q): its points are the vectors and its (r)-flats are translates of (r)-dimensional subspaces. In affine coordinates, translations can move the origin; in projective coordinates, the zero vector is not a point at all.

## §B.3 Counting points and flats by their representations

The projective space has ((q^{m+1}-1)/(q-1)) points; the affine space has (q^m). A projective (r)-flat likewise has ((q^{r+1}-1)/(q-1)) points, while an affine (r)-flat has (q^r). To count (r)-dimensional vector subspaces of a space of dimension (m), count ordered independent (r)-tuples and divide by the number of ordered bases of one subspace. This yields the Gaussian binomial `∏_{i=0}^{r−1} (q^m−q^i)/(q^r−q^i)`. It counts directions, not positions: each affine direction of dimension (r) has (q^{m-r}) translates.

## §B.4 What changes in dimension two

In (PG(2,3)), there are 13 points and 13 lines, each line containing four points. Distinct lines meet exactly once. Removing one line and its points leaves (EG(2,3)), with nine points and twelve lines of three points each; the missing line's four points correspond to four parallel classes. This is why affine disjointness and projective intersection can be two views of the same construction. Avoid assuming every abstract finite plane is a field-coordinatized one: these formulae describe the (PG)/(EG) models defined here.

### Historical orientation

The appendix supplies the finite incidence vocabulary used throughout the monograph. Its geometric construction is useful beyond coding: knowing exactly how many check rows contain a point or a pair of points gives predictable overlap properties when designing families of checks.

### Review Q&A

- **How many points lie on a (PG(3,2)) line?** A line comes from a dimension-two vector subspace, giving ((2^2-1)/(2-1)=3).
- **How many lines are parallel to a given direction in (EG(3,2))?** Four lines, one for each coset of a dimension-one subspace in a dimension-three vector space.
- **Can changing the arithmetic field change the dimension of a code defined by the same 0/1 incidence matrix?** Yes. The rank, and hence nullity, can depend on the characteristic.
