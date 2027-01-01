"""Debts of 1836, by the country of those who lent.

`sources/debts_1836.csv` has what the source says, in its own units. A country starts with a tenth of its
historical debt, in years of its revenue (ADR-092): with all of it, Spain goes bankrupt within a year, and
interest takes everything that Britain earns. Owners at home hold what the source does not say was raised
abroad.
"""

from __future__ import annotations

import csv
import pathlib
from collections import defaultdict

RAW = pathlib.Path(__file__).with_name("sources") / "debts_1836.csv"

SHARE = 0.1

# Pounds that each state takes in during 1836 in the game, without loans: the mean of seeds 0 to 2, measured
# before there were any debts. The starting treasury would suggest about twice as much. The `stability` tests
# compare them with what comes in, and print it:
# cargo test --profile qa -p sim --test stability earth_seed_0 -- --nocapture
REVENUE: dict[str, float] = {
    "britain": 1_091_000.0,
    "france": 272_000.0,
    "prussia": 92_800.0,
    "austria": 163_000.0,
    "russia": 214_000.0,
    "spain": 127_000.0,
    "portugal": 45_400.0,
    "netherlands": 116_000.0,
    "two_sicilies": 63_000.0,
    "denmark": 18_500.0,
    "mexico": 44_300.0,
    "brazil": 36_100.0,
    "peru_bolivia": 10_300.0,
    "chile": 6_830.0,
}


def starting_debts() -> dict[str, list[tuple[str, float]]]:
    """Pounds of the game that each country owes, by lender: those at home first, then the others by name."""
    single: dict[tuple[str, str], float] = {}
    abroad: dict[str, dict[str, float]] = defaultdict(lambda: defaultdict(float))
    units: dict[str, set[str]] = defaultdict(set)
    with RAW.open(encoding="utf-8", newline="") as table:
        for row in csv.DictReader(table):
            if row["use"] != "yes":
                continue
            country, kind, amount = row["country"], row["kind"], float(row["amount"])
            units[country].add(row["unit"])
            if kind == "loan":
                abroad[country][row["lender"]] += amount
            elif (country, kind) in single:
                raise ValueError(f"{country}: two rows for its {kind} in {RAW.name}")
            else:
                single[country, kind] = amount
    if set(units) != set(REVENUE):
        raise ValueError(f"{RAW.name} and REVENUE differ in {sorted(set(units) ^ set(REVENUE))}")
    debts = {}
    for country, revenue in REVENUE.items():
        if len(units[country]) != 1:
            raise ValueError(f"{country}: {RAW.name} mixes {sorted(units[country])}")
        debt, yearly = single[country, "debt"], single[country, "revenue"]
        loans = abroad[country]
        home = debt - sum(loans.values())
        if home < 0:
            raise ValueError(f"{country}: more was lent from abroad than it owes")
        lenders = [(country, home), *sorted(loans.items())]
        pounds = SHARE * revenue / yearly
        debts[country] = [(lender, round(amount * pounds, -1)) for lender, amount in lenders]
    return debts
