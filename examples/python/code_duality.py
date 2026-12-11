"""Small-code laboratory: predict dual weights without enumerating the dual."""


def span(basis: list[int]) -> list[int]:
    words = [0]
    for row in basis:
        if row in words:
            raise ValueError("generator rows must be independent")
        words += [w ^ row for w in words]
    return words


def dual_weights(n: int, basis: list[int]) -> list[int]:
    if not 0 <= n <= 12 or any(not 0 <= w < 1 << n for w in basis):
        raise ValueError("use 0..12 coordinates with fitting nonnegative rows")
    words = span(basis)
    totals = [0] * (n + 1)
    for w in words:
        # The coefficient of z^k in (1+z)^(n-wt) (1-z)^wt.
        p = [1] + [0] * n
        weight = w.bit_count()
        for i in range(n):
            sign = -1 if i < weight else 1
            for k in range(i + 1, 0, -1):
                p[k] += sign * p[k - 1]
        totals = [a + b for a, b in zip(totals, p)]
    if any(t < 0 or t % len(words) for t in totals):
        raise AssertionError("untransformed totals must be nonnegative multiples")
    return [t // len(words) for t in totals]


def oracle(n: int, basis: list[int]) -> list[int]:
    counts = [0] * (n + 1)
    for x in range(1 << n):
        if all((x & b).bit_count() % 2 == 0 for b in basis):
            counts[x.bit_count()] += 1
    return counts


if __name__ == "__main__":
    print("Dual of length-7 repetition:", dual_weights(7, [127]))
    print("Dual of disjoint parity pairs:", dual_weights(4, [3, 12]))
