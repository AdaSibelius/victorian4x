#!/usr/bin/env python3
"""What every state takes in and regularly spends in a week of 1836, in pounds of the game (ADR-094).

`budgets_1836.csv` holds the means of seeds 0 to 2, without the first week, in which nobody earns anything yet.
The `stability` tests compare them with what comes in and goes out. When the balance has moved too far, measure
again and repeat it once, since what a state believes to earn also moves its taxes:

  cargo test --profile qa -p sim --test stability earth_seed_0 -- --nocapture | python3 scripts/earth/budgets.py
  python3 scripts/generate_earth.py
"""

from __future__ import annotations

import csv
import pathlib
import re
import statistics
import sys
from collections import defaultdict

TABLE = pathlib.Path(__file__).with_name("budgets_1836.csv")
# As `crates/sim/tests/stability/earth_budgets.rs` prints it.
LINE = re.compile(r"^seed (\d+) (\w+) *: takes in (\d+) a week and spends (\d+)$")
SEEDS = {"0", "1", "2"}


def weekly_budgets() -> dict[str, tuple[float, float]]:
    """Revenue and regular spending by country."""
    with TABLE.open(encoding="utf-8", newline="") as table:
        rows = csv.DictReader(table)
        return {row["country"]: (float(row["revenue"]), float(row["regular_spending"])) for row in rows}


def main() -> None:
    measured: dict[str, list[tuple[int, int]]] = defaultdict(list)
    seeds = set()
    for line in sys.stdin:
        if found := LINE.match(line):
            seed, country, revenue, spending = found.groups()
            seeds.add(seed)
            measured[country].append((int(revenue), int(spending)))
    if seeds != SEEDS or any(len(each) != len(SEEDS) for each in measured.values()):
        sys.exit(f"budgets: wanted one line a country for seeds {sorted(SEEDS)}, found seeds {sorted(seeds)}")
    with TABLE.open("w", encoding="utf-8", newline="") as table:
        rows = csv.writer(table, lineterminator="\n")
        rows.writerow(["country", "revenue", "regular_spending"])
        for country, each in measured.items():
            # Three digits say as much as three seeds can.
            means = [float(f"{statistics.fmean(pounds):.3g}") for pounds in zip(*each)]
            rows.writerow([country, *(f"{pounds:.0f}" for pounds in means)])
    print(f"{len(measured)} countries in {TABLE}")


if __name__ == "__main__":
    main()
