"""Synthetic checks for the saved-trace movement measurement."""
import unittest
from cadence import intervals


class CadenceTests(unittest.TestCase):
    def test_new_velocity_and_stationary_samples(self):
        rows = [(0, (0., 0., 0.), (0., 0., 0.)),
                (2, (0., 0., 0.), (12., 0., 0.)),
                (4, (.4, 0., 0.), (12., 0., 0.)),
                (6, (.9, 0., 0.), (12., 0., 0.)),
                (8, (2., 0., 0.), (12., 0., 0.))]
        moves = list(intervals(rows))
        self.assertEqual([n for _, n, _ in moves], [4, 5, 5])
        self.assertLess(moves[0][2], 1e-9)
        self.assertLess(moves[1][2], 1e-9)
        self.assertGreater(moves[2][2], .0002)

    def test_slow_motion_is_excluded(self):
        self.assertEqual(list(intervals([(0, (0, 0, 0), (1, 0, 0)),
                                         (2, (.04, 0, 0), (1, 0, 0))])), [])


if __name__ == "__main__":
    unittest.main()
