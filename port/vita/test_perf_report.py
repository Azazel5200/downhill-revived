#!/usr/bin/env python3
"""Regression tests for the Vita log parser, including VIF block telemetry."""

from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

from perf_report import read_block_samples, read_samples, summary  # noqa: E402


LOG = """vita time: 30.0 fps, ms a picture: whole 33.3, game 10.0, vu 8.0, gs 4.0, gl draw 3.0 (gather 1.0, vertices 1.0, GL 1.0), present 2.0, swap 1.0; draws 100; MiB in use: heap 20, GL 80 of 153; MHz 444 222 222 222
vita cpu: ms a picture: game 10.0 (c0), vu 8.0 (c1), gs 4.0 (c2), native 3.0 (c2), sound 2.0 (c3)
vita blocks: 4 a picture sent whole, 120 of 200 words; 5 made after all; 1 changed, 0 wrong; 300 words by address, 2 changed there; 7 words looked at in vain, 8 not looked at
"""


class PerfReportTests(unittest.TestCase):
    def test_block_counters_are_reported(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "dhd.log"
            path.write_text(LOG)
            times, cpus = read_samples(path)
            blocks = read_block_samples(path)
            result = summary(times, cpus, blocks)

        self.assertEqual(result["muestras"], 1)
        self.assertEqual(result["bloques_muestras"], 1)
        self.assertEqual(result["bloques_por_foto_promedio"]["changed"], 1.0)
        self.assertEqual(result["bloques_por_foto_promedio"]["wrong"], 0.0)
        self.assertEqual(result["bloques_por_foto_promedio"]["not_looked"], 8.0)

    def test_old_log_without_block_line_still_works(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "dhd.log"
            path.write_text(LOG.split("vita blocks:")[0])
            times, cpus = read_samples(path)
            result = summary(times, cpus, read_block_samples(path))

        self.assertEqual(result["bloques_muestras"], 0)
        self.assertNotIn("bloques_por_foto_promedio", result)


if __name__ == "__main__":
    unittest.main()
