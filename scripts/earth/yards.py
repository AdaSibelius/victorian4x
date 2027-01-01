"""Workers for shipyards and arsenals.

Every building at a node gets the same share of the workers of a trade that it wants. Capitals and ports had
many times more jobs for artisans than artisans, so their yards stood nearly empty, while artisans elsewhere
had no work. Workshops for everyday goods therefore move from there to other towns of the same country.
"""

from __future__ import annotations

from collections import Counter

from scripts.earth.economy_defs import METHODS

WORKFORCE = {m["key"]: dict(m["workforce"]) for m in METHODS}
WORKFORCE_SHARE = 0.12
YARDS = ("arsenal", "shipyard")
# What yards lack. There are more officers than posts for them.
SCARCE = ("artisans", "laborers")
WORKSHOPS = {
    "clothing_workshop",
    "luxury_works",
    "furniture_paper_mill",
    "tannery_soapworks",
    "textile_mill",
    "food_cannery",
    "glass_brick_kiln",
    "silk_mill",
    "vineyard_distillery",
}
# Workshops leave a town with a yard until so many of the jobs there can be filled, or none are left.
JOBS_FILLED = 0.6

Buildings = dict[tuple[str, str], tuple[str, int]]


def free_hands_for_yards(
    buildings: Buildings,
    pops: list[tuple[str, str, int, bool]],
    towns: dict[str, list[str]],
    landmarks: set[tuple[str, str]],
) -> None:
    """Move workshops, a level at a time. `buildings` maps (node, building) to (method, level), `towns` lists
    the nodes of each country, and `landmarks` are buildings that stay where they are."""
    hands: Counter[tuple[str, str]] = Counter()
    for node, trade, size, _ in pops:
        hands[node, trade] += size * WORKFORCE_SHARE
    jobs: Counter[tuple[str, str]] = Counter()
    for (node, _), (method, level) in buildings.items():
        for trade in SCARCE:
            jobs[node, trade] += WORKFORCE[method].get(trade, 0) * level
    yards = {node for node, building in buildings if building in YARDS}

    def filled(node: str, trade: str) -> float:
        return hands[node, trade] / max(jobs[node, trade], 1)

    def room(node: str, method: str) -> float:
        """Levels that could still be staffed there. Below zero if jobs are more than workers already."""
        staff = {trade: WORKFORCE[method].get(trade, 0) for trade in SCARCE}
        return min((hands[node, trade] - jobs[node, trade]) / count for trade, count in staff.items() if count)

    def change(node: str, building: str, method: str, by: int) -> None:
        method, level = buildings.get((node, building), (method, 0))
        buildings[node, building] = (method, level + by)
        if level + by == 0:
            del buildings[node, building]
        for trade in SCARCE:
            jobs[node, trade] += WORKFORCE[method].get(trade, 0) * by

    for nodes in towns.values():
        others = [node for node in nodes if node not in yards]
        if not others:
            continue
        for node in sorted(yards.intersection(nodes)):
            while True:
                lacking = min(SCARCE, key=lambda trade: filled(node, trade))
                movable = [
                    (WORKFORCE[method].get(lacking, 0), building, method)
                    for (place, building), (method, _) in buildings.items()
                    if place == node and building in WORKSHOPS and (node, building) not in landmarks
                ]
                staff, building, method = max(movable, default=(0, "", ""))
                if filled(node, lacking) >= JOBS_FILLED or staff == 0:
                    break
                change(node, building, method, -1)
                change(max(others, key=lambda other: (room(other, method), other)), building, method, 1)
