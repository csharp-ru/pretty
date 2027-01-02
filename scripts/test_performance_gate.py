import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from performance_gate import publish, report, stats


class PerformanceGate(unittest.TestCase):
    def test_nearest_rank_and_outlier(self):
        self.assertEqual(stats(range(1, 12)), {"p50": 6, "p95": 11})
        self.assertEqual(report([(1, 1)] * 10 + [(1, 4)])["result"], "pass")

    def test_boundaries(self):
        self.assertEqual(report([(1, 1.2)] * 11)["result"], "pass")
        self.assertEqual(report([(1, 1.4)] * 8 + [(1, 1)] * 3)["result"], "pass")

    def test_failure_keeps_evidence(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "performance.json"
            summary = Path(directory) / "summary.md"
            with patch.dict(os.environ, GITHUB_STEP_SUMMARY=str(summary)):
                with self.assertRaises(SystemExit):
                    publish([(1, 1.4)] * 9 + [(1, 1)] * 2, output)
            self.assertIn("**fail**", summary.read_text())
            data = json.loads(output.read_text())
            self.assertEqual(data["result"], "fail")
            self.assertEqual(len(data["base_candidate_seconds"]), 11)


if __name__ == "__main__":
    unittest.main()
