import sys
import unittest
from itertools import combinations
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples/python"))
from code_duality import dual_weights, oracle


class CodeDuality(unittest.TestCase):
    def test_finite_exhaustive(self):
        total = 0
        for n in range(1, 7):
            for a, b in combinations(range(1, 1 << n), 2):
                result = dual_weights(n, [a, b])
                self.assertEqual(result, oracle(n, [a, b]))
                self.assertEqual(sum(result), 1 << (n - 2))
                total += 1
        self.assertEqual(total, 2547)

    def test_edges_and_basis_changes(self):
        self.assertEqual(dual_weights(0, []), [1])
        self.assertEqual(dual_weights(7, [127]), [1, 0, 21, 0, 35, 0, 7, 0])
        self.assertEqual(dual_weights(4, [3, 12]), dual_weights(4, [3, 15]))
        for n, rows in [(4, [3, 12, 15]), (3, [8]), (13, []), (-1, []), (2, [-1])]:
            with self.assertRaises(ValueError):
                dual_weights(n, rows)
