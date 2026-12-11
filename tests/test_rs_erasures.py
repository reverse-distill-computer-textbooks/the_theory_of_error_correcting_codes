import sys
import unittest
from itertools import product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples/python"))
from rs_erasures import encode, recover


class RSErasures(unittest.TestCase):
    def test_all_messages_and_erasure_masks(self):
        seen = set()
        count = 0
        for a in product(range(7), repeat=3):
            word = encode(a)
            self.assertNotIn(tuple(word), seen)
            seen.add(tuple(word))
            for mask in range(64):
                frame = [y if mask >> i & 1 else None for i, y in enumerate(word)]
                if mask.bit_count() >= 3:
                    self.assertEqual(recover(frame), word)
                    count += 1
                else:
                    with self.assertRaises(ValueError):
                        recover(frame)
        self.assertEqual(count, 14406)
        self.assertEqual(min(sum(y != 0 for y in w) for w in seen if any(w)), 4)

    def test_wrong_observation_and_limit(self):
        self.assertNotEqual(recover([1, 0, 0, None, None, None]), [0] * 6)
        for frame in [[1, 0, 0, 0, None, None], [7]*6, [0]*5]:
            with self.assertRaises(ValueError):
                recover(frame)
