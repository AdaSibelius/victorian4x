"""Fleets and armies of 1836, by where they lay.

`sources/forces_1836.csv` has what the sources say, in men and ships. Here they become the two kinds of
army and the one kind of ship that the game starts with, and get a place. At the scale of the population an
army with a battery stands for 56,000 historical soldiers, one of foot alone for 50,000, and a frigate for
some three ships of the line that were fit for sea. Irregulars and militias are left to the militia of each
node.
"""

from __future__ import annotations

import csv
import pathlib
from collections import defaultdict
from typing import NamedTuple

from scripts.earth.countries import POP_SCALE

RAW = pathlib.Path(__file__).with_name("sources") / "forces_1836.csv"

LINE = [("line_infantry", 1), ("field_battery", 1)]
# For armies without a modern train of field guns. They have three tenths of the fighting power.
FOOT = [("line_infantry", 1)]
SAIL_FRIGATE = [("wooden_frigate_hull", 1), ("full_sail_rig", 1), ("oak_bulwarks", 1), ("long_32_pounder", 20)]

LINE_MEN = 1120 * POP_SCALE
FOOT_MEN = 1000 * POP_SCALE
# Ships that sail together. Each army marches on its own.
SQUADRON = 4


class Places(NamedTuple):
    """How many of each lie at a node."""

    line: dict[str, int] = {}
    foot: dict[str, int] = {}
    ships: dict[str, int] = {}


# Portsmouth, Plymouth, and Brest have no sea lane on this map, so their fleets lie at London, Bristol, and
# Quimper.
FORCES: dict[str, Places] = {
    "britain": Places(
        line={"london": 2, "dublin": 1, "calcutta": 2, "madras": 1, "bombay": 1},
        ships={"london": 12, "bristol": 8, "bombay": 4},
    ),
    "france": Places(
        line={"paris": 1, "lille": 1, "strasbourg": 1, "lyon": 1, "algiers": 1},
        ships={"quimper": 6, "toulon": 6},
    ),
    "prussia": Places(line={"berlin": 2, "cologne": 1, "konigsberg": 1, "breslau": 1}),
    "austria": Places(line={"vienna": 1, "milan": 2, "budapest": 1, "lemberg": 1}, ships={"trieste": 1}),
    "russia": Places(
        line={"st_petersburg": 3, "warsaw": 3, "moscow": 2, "kiev": 2, "odessa": 1, "tiflis": 2},
        ships={"st_petersburg": 6, "odessa": 5},
    ),
    "ottoman_empire": Places(line={"constantinople": 1, "baghdad": 1}, ships={"constantinople": 4}),
    "united_states": Places(foot={"washington_dc": 1}, ships={"new_york": 3}),
    "qing_china": Places(
        foot={"beijing": 3, "xian": 3, "nanjing": 2, "canton": 2, "chengdu": 1, "mukden": 1},
    ),
    "spain": Places(line={"madrid": 1, "barcelona": 1}, ships={"cadiz": 1}),
    "portugal": Places(line={"lisbon": 1}, ships={"lisbon": 1}),
    "netherlands": Places(line={"amsterdam": 1}, foot={"batavia": 1}, ships={"amsterdam": 3}),
    "belgium": Places(line={"brussels": 1}),
    "piedmont_sardinia": Places(line={"turin": 1}, ships={"genoa": 1}),
    "two_sicilies": Places(line={"naples": 1}, ships={"naples": 1}),
    "bavaria": Places(line={"munich": 1}),
    "denmark": Places(line={"copenhagen": 1}, ships={"copenhagen": 1}),
    "sweden_norway": Places(line={"stockholm": 1}, ships={"stockholm": 2}),
    "egypt": Places(line={"cairo": 1, "alexandria": 1, "damascus": 1}, ships={"alexandria": 3}),
    "persia": Places(foot={"tehran": 1}),
    "morocco": Places(foot={"fez": 1}),
    "oman": Places(ships={"muscat": 1}),
    "afghanistan": Places(foot={"kabul": 1}),
    "bukhara": Places(foot={"bukhara_city": 1}),
    "sikh_empire": Places(line={"lahore": 1}, foot={"lahore": 1}),
    "burma": Places(foot={"ava": 1}),
    "nepal": Places(foot={"kathmandu": 1}),
    "korea": Places(foot={"hanseong": 1}),
    "japan": Places(foot={"edo": 1}),
    "siam": Places(foot={"bangkok": 1}),
    "dai_nam": Places(foot={"hue": 1}),
    "mexico": Places(foot={"mexico_city": 1}),
    "brazil": Places(foot={"rio_de_janeiro": 1}, ships={"rio_de_janeiro": 1}),
    "peru_bolivia": Places(foot={"lima": 1}),
    "ethiopia": Places(foot={"gondar": 1}),
    "sokoto": Places(foot={"sokoto_city": 1}),
}

# The army of the East Indies, which the table has no figure for.
NOT_IN_TABLE = {("netherlands", "batavia")}
# Real armies far smaller than one of the game, which they get all the same, so that they can defend themselves.
ROUNDED_UP = {"united_states", "brazil"}


def historical_men() -> dict[str, float]:
    """Soldiers that count, by country: the mean over the years of each kind, and the sum of the kinds."""
    years: dict[tuple[str, str], list[int]] = defaultdict(list)
    with RAW.open(encoding="utf-8", newline="") as table:
        for row in csv.DictReader(table):
            if row["use"] == "yes":
                years[(row["country"], row["kind"])].append(int(row["count"]))
    men: dict[str, float] = defaultdict(float)
    for (country, _), counts in years.items():
        men[country] += sum(counts) / len(counts)
    return dict(men)


def check_armies() -> None:
    """Armies stand for the men in the table, to within half an army."""
    for country, men in historical_men().items():
        places = FORCES.get(country, Places())
        stand_for = sum(
            count * size
            for nodes, size in ((places.line, LINE_MEN), (places.foot, FOOT_MEN))
            for node, count in nodes.items()
            if (country, node) not in NOT_IN_TABLE
        )
        off = stand_for - men
        is_one_rounded_up = country in ROUNDED_UP and stand_for <= LINE_MEN and off > 0
        if abs(off) > LINE_MEN / 2 and not is_one_rounded_up:
            raise ValueError(f"{country}: armies stand for {stand_for:,.0f} men, not for the {men:,.0f} in {RAW.name}")


def render_forces_ron(owners: dict[str, str | None]) -> list[str]:
    """The `forces` of the scenario. `owners` maps every node to the country that controls it."""
    check_armies()
    lines = ["    forces: ["]
    for country, places in FORCES.items():
        for parts, most, nodes in ((LINE, 1, places.line), (FOOT, 1, places.foot), (SAIL_FRIGATE, SQUADRON, places.ships)):
            listed = ", ".join(f'("{key}", {count})' for key, count in parts)
            for node, count in nodes.items():
                if owners.get(node) != country:
                    raise ValueError(f"{node} is not under {country}, but {owners.get(node)}")
                while count > 0:
                    lines.append(f'        (node: "{node}", parts: [{listed}], count: {min(count, most)}),')
                    count -= most
    lines.append("    ],")
    return lines
