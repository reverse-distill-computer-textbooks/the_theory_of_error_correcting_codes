"""Toy RS(6,3) over F7. None denotes known missing data, not corruption."""
P = 7
N, K = 6, 3


def encode(coeffs):
    if len(coeffs) != K or any(not 0 <= a < P for a in coeffs):
        raise ValueError("need three field coefficients")
    return [sum(a * pow(x, i, P) for i, a in enumerate(coeffs)) % P
            for x in range(N)]


def recover(frame):
    if len(frame) != N or any(y is not None and not 0 <= y < P for y in frame):
        raise ValueError("need six field symbols or erasures")
    points = [(x, y) for x, y in enumerate(frame) if y is not None]
    if len(points) < K:
        raise ValueError("not enough observations for unique recovery")
    chosen = points[:K]
    out = []
    for x in range(N):
        value = 0
        for j, (xj, yj) in enumerate(chosen):
            product = yj
            for i, (xi, _) in enumerate(chosen):
                if i != j:
                    product = product * (x - xi) * pow((xj - xi) % P, -1, P) % P
            value += product
        out.append(value % P)
    if any(out[x] != y for x, y in points):
        raise ValueError("observations disagree with interpolated word")
    return out


if __name__ == "__main__":
    print("Encoded:", encode([3, 1, 2]))
    print("Recovered:", recover([3, None, 6, None, None, 2]))
