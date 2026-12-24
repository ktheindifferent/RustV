# SPDX-License-Identifier: GPL-3.0-only
"""Compare paired samples, ranks, quantiles and fitted lines with Python."""
from bisect import bisect_left, bisect_right
from fractions import Fraction
import math
import struct
import statistics as st
import tempfile
from pathlib import Path

from library_reference import run_reference
from module_examples import ROOT, STAGES, run


def ranks(data):
    ordered = sorted(data)
    return [(bisect_left(ordered, v) + 1 + bisect_right(ordered, v)) / 2 for v in data]


def check_cancellation(work):
    def read_bits(word):
        value, = struct.unpack(">d", int(word).to_bytes(8, "big"))
        assert math.isfinite(value), word
        return value

    rows = run(work, ROOT / "tests/programs/math/stats_sum_cases.rv").splitlines()
    assert len(rows) == 320
    checks = 0
    for seed, row in enumerate(rows):
        size, width, *fields = row.split()
        n, w = int(size), int(width)
        assert 1 <= w <= n and len(fields) == 2 * n + 4 + (n - w + 1)
        # Exact dyadic rationals retain the least subnormal even when
        # the intermediate magnitude is larger than any finite double.
        values = [Fraction.from_float(read_bits(word)) for word in fields[:n]]
        weights = [Fraction.from_float(read_bits(word)) for word in fields[n:2 * n]]
        assert weights[0] == 1 and min(weights) >= 0
        total = sum(values)
        weighted = sum(x * w for x, w in zip(values, weights, strict=True)) / sum(weights)
        expected = [total, total / n, total / n, weighted]
        expected.extend(sum(values[i:i + w]) / w for i in range(n - w + 1))
        for index, (word, value) in enumerate(zip(fields[2 * n:], expected, strict=True)):
            checks += 1
            try:
                want = float(value)
            except OverflowError:
                assert index == 0 and word == "e", (seed, index, word)
                continue
            got = read_bits(word)
            assert got.hex() == want.hex(), (seed, index, got, want)
    return checks


def check_samples(work):
    results = run(work, ROOT / "tests/programs/math/stats_cases.rv").splitlines()
    assert len(results) == 128, len(results)
    for seed, result in enumerate(results, 1):
        n = 8 + seed % 17
        x = [(seed + 3 * i * i + 5 * i) % 17 - 9 for i in range(n)]
        y = [(seed * i + i * i + 2) % 19 - 8 for i in range(n)]
        w = [(i + seed) % 5 for i in range(n)]
        q = st.quantiles(x, n=10, method="inclusive")
        slope, intercept = st.linear_regression(x, y)
        rmse = math.sqrt(st.fmean((b - slope * a - intercept) ** 2 for a, b in zip(x, y)))
        expected = [
            st.mean(x), sum(a * b for a, b in zip(x, w)) / sum(w), q[1], q[4], q[8],
            st.variance(x), st.stdev(y), st.covariance(x, y), st.correlation(x, y),
            st.correlation(ranks(x), ranks(y)), intercept, slope, rmse, st.mean(x[-5:]),
            (y[1] - st.mean(y)) / st.stdev(y),
        ]
        for i, (got, want) in enumerate(zip(map(float, result.split()), expected, strict=True)):
            assert math.isclose(got, want, rel_tol=1e-12, abs_tol=1e-12), (seed, i, got, want)


with tempfile.TemporaryDirectory(prefix="RustV statistics ") as tmp:
    work = Path(tmp)
    for driver in STAGES:
        result = run(work, ROOT / "tests/programs/math/stats_numeric.rv", driver)
        assert result == "line 9 -2 sample 2\n", (driver, result)
    check_samples(work)
    exact = check_cancellation(work)
    run_reference(STAGES[-1], work, "stats", {
        "Choose a typical value": "sum 40 mean 8 trimmed 3 weighted 2\n",
        "Describe a distribution": "p90 19.6 median 3 iqr 2 mad 1\nrank 2.5 counts 2 2 1\n",
        "Scale and compare samples": "variance 1 spread 2 z 1\ncovariance -2 r -1 ranks -1\n",
        "Fit a trend line": "slope -2 predicted 1 error 0\n",
        "Track a changing signal": "window 6.5 smoothed 6\n",
    })
print(f"Sample statistics, 1,920 distribution checks, {exact} exact reference checks and examples passed")
