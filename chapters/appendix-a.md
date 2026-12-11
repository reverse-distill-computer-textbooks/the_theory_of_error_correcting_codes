# Appendix A. Reading the historical code tables

The tables record what was known for selected parameters in the book's period. Their lower and upper entries answer different questions. A construction certifies at least some number of codewords; a bound forbids exceeding a number. A gap means neither number should be presented as the optimum.

## §A.1 Parameters, bounds, and exact answers

Let (A(n,d)) denote the maximum cardinality of a binary length-(n) code with minimum distance at least (d), and (A(n,d,w)) the analogue restricted to weight (w). For a linear binary ([n,k,d]) example, cardinality is (2^k), but the unrestricted optimum need not be a power of two. Before comparing a reported number with a table, check the alphabet, linearity, and weight assumptions.

## §A.2 Figure 1: Small unrestricted binary cases

Use the compact table to sanity-check bounds. For our worked example, `A(5,3) ≥ 4` by the span of (11100) and (10011): its three nonzero weights are (3,3,4). Appending overall parity to any length-five distance-three binary code gives a length-six code of distance at least four. The binary Plotkin bound at ((6,4)) gives at most `⌊2d/(2d−n)⌋ = 4`, so the lower and upper bounds meet. The proof shows why a pair of bounds, not just a found code, establishes exactness.

## §A.3 Figure 2: The larger compilation

Longer tables are useful as a lookup for the best available construction and a baseline for comparing a general family against exceptional lengths. Read the legend before interpreting any entry as a proof. If a row concerns linear codes and gives an attainable dimension (k), that is a lower bound of (2^k) on the unrestricted cardinality, not necessarily the maximum. Later bounds or constructions can change the interval; attach the historical printing date when citing an entry.

## §A.4 Figure 3: The constant-weight table

For incidence vectors of weight (w), distances are even, and distance at least (d) is equivalent to intersections of size at most `w − ⌈d/2⌉`. For instance, (A(6,4,2)=3): the only way two weight-two supports have distance at least four is to be disjoint, and three disjoint pairs exhaust the coordinates. This table is handy for design and set-packing problems; it is not a substitute for the unrestricted table when codewords of different weights are allowed.

### Review Q&A

- **Are upper bound 23 and known construction size 20 contradictory?** No. Together they give an unresolved interval ([20,23]).
- **Can a constant-weight binary code have true minimum distance 5?** No. All pair distances are even, so a threshold of 5 is equivalent to a threshold of 6.
