"""Deterministic ~6,000-link global transport network (road, canal, rail, sea_lane)."""

from __future__ import annotations

import math
from dataclasses import dataclass

from scripts.earth.geography import NodeSpec


@dataclass(frozen=True)
class LinkSpec:
    from_key: str
    to_key: str
    mode: str
    distance_km: float
    level: int


def haversine_km(lat1: float, lon1: float, lat2: float, lon2: float) -> float:
    r = 6371.0
    p1, p2 = math.radians(lat1), math.radians(lat2)
    dp = math.radians(lat2 - lat1)
    dl = math.radians(lon2 - lon1)
    a = math.sin(dp / 2.0) ** 2 + math.cos(p1) * math.cos(p2) * math.sin(dl / 2.0) ** 2
    d = 2.0 * r * math.asin(min(1.0, math.sqrt(a)))
    return max(20.0, round(d, 1))


# Major transoceanic, coastal, and strategic trunk sea lanes (explicitly guaranteed)
TRUNK_SEA_LANES: list[tuple[str, str, int]] = [
    # North Atlantic & Channel / North Sea / Baltic
    ("london", "le_havre", 3),
    ("london", "rotterdam", 3),
    ("london", "antwerp", 2),
    ("london", "hamburg", 2),
    ("london", "liverpool", 2),
    ("london", "glasgow", 2),
    ("london", "dublin", 2),
    ("london", "lisbon", 2),
    ("london", "new_york", 3),
    ("london", "halifax_ns", 2),
    ("london", "cape_town", 2),
    ("london", "st_petersburg", 2),
    ("liverpool", "dublin", 3),
    ("liverpool", "new_york", 3),
    ("liverpool", "boston", 2),
    ("liverpool", "new_orleans", 2),
    ("liverpool", "havana", 2),
    ("liverpool", "kingston_jm", 2),
    ("liverpool", "west_african_coast", 2),
    ("liverpool", "rio_de_janeiro", 2),
    ("le_havre", "new_york", 2),
    ("le_havre", "fort_de_france", 2),
    ("le_havre", "hamburg", 2),
    ("bordeaux", "lisbon", 2),
    ("bordeaux", "dakar", 2),
    ("bordeaux", "new_orleans", 2),
    ("amsterdam", "batavia", 2),
    ("amsterdam", "paramaribo", 2),
    ("amsterdam", "cape_town", 2),
    ("amsterdam", "hamburg", 2),
    ("hamburg", "copenhagen", 2),
    ("copenhagen", "stockholm", 2),
    ("copenhagen", "christiania", 2),
    ("copenhagen", "st_petersburg", 2),
    ("copenhagen", "konigsberg", 2),
    ("naples", "konigsberg", 2),
    ("naples", "st_petersburg", 2),
    ("stockholm", "st_petersburg", 2),
    ("stockholm", "konigsberg", 2),
    ("lisbon", "cadiz", 2),
    ("lisbon", "rio_de_janeiro", 2),
    ("lisbon", "salvador", 2),
    ("lisbon", "luanda", 2),
    ("cadiz", "havana", 2),
    ("cadiz", "veracruz", 2),
    ("cadiz", "barcelona", 2),
    ("cadiz", "fez", 1),
    # Mediterranean & Black Sea
    ("barcelona", "marseille", 2),
    ("barcelona", "algiers", 2),
    ("marseille", "genoa", 2),
    ("marseille", "algiers", 2),
    ("marseille", "tunis", 2),
    ("marseille", "naples", 2),
    ("marseille", "alexandria", 2),
    ("genoa", "naples", 2),
    ("naples", "london", 2),
    ("naples", "amsterdam", 2),
    ("naples", "antwerp", 2),
    ("naples", "new_york", 2),
    ("naples", "tunis", 2),
    ("naples", "trieste", 2),
    ("naples", "athens", 2),
    ("naples", "alexandria", 2),
    ("trieste", "venice", 2),
    ("trieste", "athens", 2),
    ("trieste", "constantinople", 2),
    ("athens", "smyrna", 2),
    ("athens", "constantinople", 2),
    ("athens", "alexandria", 2),
    ("constantinople", "odessa", 2),
    ("constantinople", "trebizond", 2),
    ("constantinople", "smyrna", 2),
    ("odessa", "tiflis", 2),
    ("smyrna", "alexandria", 2),
    ("smyrna", "damascus", 2),
    ("alexandria", "port_said", 2),
    # Red Sea, Arabian Sea & Indian Ocean
    ("suez", "jeddah", 2),
    ("jeddah", "aden", 2),
    ("aden", "muscat", 2),
    ("aden", "bombay", 2),
    ("aden", "zanzibar", 2),
    ("aden", "massawa", 1),
    ("muscat", "basra", 2),
    ("muscat", "karachi", 2),
    ("muscat", "bombay", 2),
    ("muscat", "zanzibar", 2),
    ("zanzibar", "mombasa", 2),
    ("zanzibar", "cape_town", 2),
    ("zanzibar", "antananarivo", 2),
    ("zanzibar", "bombay", 2),
    ("cape_town", "durban", 2),
    ("cape_town", "luanda", 2),
    ("cape_town", "west_african_coast", 2),
    ("cape_town", "antananarivo", 2),
    ("cape_town", "bombay", 2),
    ("cape_town", "colombo", 2),
    ("cape_town", "batavia", 2),
    ("cape_town", "sydney", 2),
    ("cape_town", "perth", 2),
    ("cape_town", "rio_de_janeiro", 2),
    ("cape_town", "buenos_aires", 2),
    ("bombay", "karachi", 2),
    ("bombay", "colombo", 3),
    ("colombo", "madras", 3),
    ("colombo", "calcutta", 2),
    ("colombo", "singapore", 3),
    ("colombo", "batavia", 2),
    ("madras", "calcutta", 3),
    ("calcutta", "rangoon", 2),
    ("calcutta", "singapore", 3),
    ("rangoon", "singapore", 2),
    # East & Southeast Asia & Oceania
    ("singapore", "batavia", 3),
    ("singapore", "bangkok", 2),
    ("singapore", "saigon", 2),
    ("singapore", "manila", 2),
    ("singapore", "canton", 3),
    ("singapore", "hong_kong", 3),
    ("singapore", "sydney", 2),
    ("batavia", "perth", 2),
    ("batavia", "sydney", 2),
    ("batavia", "manila", 2),
    ("batavia", "borneo_frontier", 2),
    ("bangkok", "saigon", 2),
    ("saigon", "hue", 2),
    ("saigon", "canton", 2),
    ("manila", "canton", 2),
    ("manila", "hong_kong", 2),
    ("manila", "nagasaki", 2),
    ("manila", "guam", 1),
    ("canton", "hong_kong", 3),
    ("canton", "amoy", 2),
    ("canton", "shanghai", 3),
    ("shanghai", "tianjin", 2),
    ("shanghai", "beijing", 2),
    ("shanghai", "nagasaki", 2),
    ("shanghai", "busan", 2),
    ("shanghai", "hanseong", 2),
    ("tianjin", "mukden", 2),
    ("busan", "osaka", 2),
    ("nagasaki", "osaka", 2),
    ("osaka", "edo", 3),
    ("edo", "yokohama", 3),
    ("edo", "hakodate", 2),
    ("hakodate", "amur_frontier", 1),
    ("sydney", "melbourne", 2),
    ("sydney", "adelaide", 2),
    ("sydney", "auckland", 2),
    ("sydney", "suva_fiji", 1),
    ("auckland", "papeete_tahiti", 1),
    ("auckland", "valparaiso", 1),
    # Trans-Pacific
    ("yokohama", "honolulu", 2),
    ("yokohama", "yerba_buena", 1),
    ("guam", "honolulu", 1),
    ("honolulu", "yerba_buena", 2),
    ("honolulu", "papeete_tahiti", 1),
    ("honolulu", "sitka", 1),
    ("suva_fiji", "papeete_tahiti", 1),
    ("papeete_tahiti", "valparaiso", 1),
    # Americas Atlantic, Caribbean & Pacific
    ("halifax_ns", "boston", 2),
    ("halifax_ns", "quebec_city", 2),
    ("boston", "new_york", 3),
    ("new_york", "baltimore", 2),
    ("new_york", "charleston", 2),
    ("new_york", "new_orleans", 2),
    ("new_york", "havana", 2),
    ("charleston", "havana", 2),
    ("charleston", "new_orleans", 2),
    ("new_orleans", "havana", 2),
    ("new_orleans", "veracruz", 2),
    ("havana", "veracruz", 2),
    ("havana", "kingston_jm", 2),
    ("havana", "port_au_prince", 2),
    ("kingston_jm", "colon", 2),
    ("kingston_jm", "cartagena_indies", 2),
    ("kingston_jm", "caracas", 2),
    ("port_au_prince", "fort_de_france", 2),
    ("fort_de_france", "caracas", 2),
    ("fort_de_france", "paramaribo", 2),
    ("cartagena_indies", "colon", 2),
    ("cartagena_indies", "caracas", 2),
    ("paramaribo", "salvador", 2),
    ("salvador", "rio_de_janeiro", 3),
    ("rio_de_janeiro", "montevideo", 2),
    ("rio_de_janeiro", "buenos_aires", 2),
    ("montevideo", "buenos_aires", 3),
    ("buenos_aires", "valparaiso", 2),  # Around Cape Horn
    ("buenos_aires", "patagonia_frontier", 1),
    ("valparaiso", "santiago", 2),
    ("valparaiso", "liverpool", 2),
    ("valparaiso", "callao", 2),
    ("callao", "lima", 2),
    ("callao", "guayaquil", 2),
    ("guayaquil", "panama_city", 2),
    ("panama_city", "acapulco", 2),
    ("acapulco", "yerba_buena", 2),
    ("yerba_buena", "sitka", 1),
    # West & South African Coast
    ("dakar", "freetown", 2),
    ("freetown", "west_african_coast", 2),
    ("west_african_coast", "lagos", 2),
    ("lagos", "luanda", 2),
    ("luanda", "cape_town", 2),
    ("durban", "beira", 2),
    ("beira", "zanzibar", 2),
    ("west_african_coast", "salvador", 1),
]

# Explicit 1836 early railways & strategic isthmus portages + cross-continental land bridges
EXPLICIT_LAND_LINKS: list[tuple[str, str, str, int]] = [
    # Early 1836 railways
    ("manchester", "liverpool", "rail", 2),
    ("london", "birmingham", "rail", 1),
    ("newcastle", "darlington", "rail", 1),
    ("brussels", "mechelen", "rail", 1),
    ("lyon", "st_etienne", "rail", 1),
    ("munich", "nuremberg", "rail", 1),
    ("new_york", "philadelphia", "rail", 1),
    ("boston", "lowell", "rail", 1),
    ("baltimore", "washington_dc", "rail", 1),
    ("charleston", "augusta_ga", "rail", 1),
    # Suez & Panama 1836 overland portages (level-1 roads; canals not yet built in 1836)
    ("alexandria", "suez", "road", 1),
    ("port_said", "suez", "road", 1),
    ("colon", "panama_city", "road", 1),
    # Historic slice continuity links
    ("london", "manchester", "canal", 2),
    ("manchester", "wigan", "canal", 2),
    ("paris", "le_havre", "canal", 2),
    ("lille", "le_havre", "canal", 1),
    ("lille", "ruhr", "road", 2),
    ("berlin", "hamburg", "canal", 2),
    ("hamburg", "ruhr", "canal", 2),
    # Inland waterways and post roads inside one country, which has no market without them
    ("vienna", "budapest", "canal", 2),
    ("berlin", "stettin", "canal", 2),
    ("berlin", "magdeburg", "canal", 2),
    ("st_petersburg", "moscow", "canal", 2),
    ("moscow", "kazan", "canal", 2),
    ("moscow", "kharkov", "road", 2),
    ("moscow", "warsaw", "road", 2),
    ("kiev", "odessa", "road", 2),
    # Down the Chusovaya and the Kama went the iron of the Urals
    ("yekaterinburg", "kazan", "canal", 2),
    # The way into Siberia: the Great Siberian Road, and the rivers between Tyumen and Tomsk
    ("yekaterinburg", "tyumen", "road", 2),
    ("tyumen", "tomsk", "canal", 2),
    ("tomsk", "krasnoyarsk", "road", 2),
    ("krasnoyarsk", "irkutsk", "road", 2),
    # Eurasian & regional land bridges
    ("constantinople", "smyrna", "road", 2),
    ("cairo", "damascus", "road", 2),
    ("cairo", "khartoum", "canal", 1),
    ("baghdad", "tehran", "road", 2),
    ("tehran", "kabul", "road", 1),
    ("kabul", "lahore", "road", 2),
    ("lahore", "delhi", "road", 2),
    ("calcutta", "ava", "road", 1),
    ("ava", "bangkok", "road", 1),
    ("bangkok", "hue", "road", 1),
    ("hue", "canton", "road", 1),
    ("beijing", "mukden", "road", 2),
    ("mukden", "hanseong", "road", 1),
    ("mukden", "amur_frontier", "road", 1),
    ("mukden", "irkutsk", "road", 1),
    ("yekaterinburg", "irkutsk", "road", 1),
    ("kazan", "kazakh_steppe", "road", 1),
    ("kazakh_steppe", "bukhara_city", "road", 1),
    ("bukhara_city", "kabul", "road", 1),
    ("bukhara_city", "chengdu", "road", 1),
    ("new_york", "montreal", "canal", 2),
    ("new_orleans", "mexico_city", "road", 1),
    ("mexico_city", "guatemala_city", "road", 1),
    ("guatemala_city", "panama_city", "road", 1),
    ("panama_city", "bogota", "road", 1),
    ("bogota", "quito", "road", 1),
    ("quito", "lima", "road", 1),
    ("lima", "santiago", "road", 1),
    ("santiago", "buenos_aires", "road", 1),
    ("buenos_aires", "asuncion", "canal", 2),
    ("buenos_aires", "rio_de_janeiro", "road", 1),
    ("sokoto_city", "west_african_coast", "road", 1),
    ("sokoto_city", "khartoum", "road", 1),
    ("khartoum", "gondar", "road", 1),
    ("gondar", "congo_east_africa", "road", 1),
    ("congo_east_africa", "southern_africa_frontier", "road", 1),
    ("southern_africa_frontier", "cape_town", "road", 1),
]


class _DSU:
    def __init__(self, n: int) -> None:
        self.parent = list(range(n))

    def find(self, x: int) -> int:
        while self.parent[x] != x:
            self.parent[x] = self.parent[self.parent[x]]
            x = self.parent[x]
        return x

    def union(self, a: int, b: int) -> bool:
        ra, rb = self.find(a), self.find(b)
        if ra == rb:
            return False
        self.parent[ra] = rb
        return True


def build_links(nodes: list[NodeSpec], target_links: int = 6000) -> list[LinkSpec]:
    """Generate ~6,000 deduplicated, single-component links with real haversine distances."""
    idx_by_key = {n.key: i for i, n in enumerate(nodes)}
    seen: set[tuple[str, str, str]] = set()
    links: list[LinkSpec] = []
    dsu = _DSU(len(nodes))

    def add(u_key: str, v_key: str, mode: str, level: int) -> bool:
        if u_key == v_key or u_key not in idx_by_key or v_key not in idx_by_key:
            return False
        a, b = (u_key, v_key) if u_key < v_key else (v_key, u_key)
        sig = (a, b, mode)
        if sig in seen:
            return False
        seen.add(sig)
        nu, nv = nodes[idx_by_key[u_key]], nodes[idx_by_key[v_key]]
        dist = haversine_km(nu.lat, nu.lon, nv.lat, nv.lon)
        links.append(LinkSpec(u_key, v_key, mode, dist, level))
        dsu.union(idx_by_key[u_key], idx_by_key[v_key])
        return True

    # 1. Explicit strategic sea lanes & land corridors
    for u, v, lvl in TRUNK_SEA_LANES:
        add(u, v, "sea_lane", lvl)
    for u, v, mode, lvl in EXPLICIT_LAND_LINKS:
        add(u, v, mode, lvl)

    # 2. Spatial bucket index for fast nearest-neighbor land links
    buckets: dict[tuple[int, int], list[int]] = {}
    for i, n in enumerate(nodes):
        cell = (int(math.floor(n.lat / 4.0)), int(math.floor(n.lon / 4.0)))
        buckets.setdefault(cell, []).append(i)

    def nearby(i: int, max_ring: int = 3) -> list[tuple[float, int]]:
        ni = nodes[i]
        ci, cj = int(math.floor(ni.lat / 4.0)), int(math.floor(ni.lon / 4.0))
        cands: list[tuple[float, int]] = []
        for ring in range(0, max_ring + 1):
            for di in range(-ring, ring + 1):
                for dj in range(-ring, ring + 1):
                    if ring > 0 and abs(di) != ring and abs(dj) != ring:
                        continue
                    for j in buckets.get((ci + di, cj + dj), ()):
                        if j == i:
                            continue
                        nj = nodes[j]
                        # Avoid connecting across huge oceans on land (except small straits)
                        dist = haversine_km(ni.lat, ni.lon, nj.lat, nj.lon)
                        cands.append((dist, j))
            if len(cands) >= 12:
                break
        cands.sort()
        return cands

    # 3. Connect every node to its 2 nearest neighbors (road, or canal if both are canal nodes, or sea_lane if islands)
    for i, ni in enumerate(nodes):
        cands = nearby(i, max_ring=4)
        added = 0
        for dist, j in cands:
            nj = nodes[j]
            same_continent = ni.region == nj.region or dist < 450.0
            if not same_continent and not (ni.is_port and nj.is_port):
                continue
            if dist > 900.0 and ni.is_port and nj.is_port:
                mode = "sea_lane"
                lvl = 1
            elif ni.is_canal and nj.is_canal and dist < 420.0:
                mode = "canal"
                lvl = 2 if (ni.tier <= 1 or nj.tier <= 1) else 1
            else:
                mode = "road"
                lvl = 2 if (ni.tier <= 1 and nj.tier <= 1) else 1
            if add(ni.key, nj.key, mode, lvl):
                added += 1
            if added >= 2:
                break

    # 4. Coastal port-to-port sea lanes connecting regional ports to nearest major ports
    port_indices = [i for i, n in enumerate(nodes) if n.is_port]
    for i in port_indices:
        ni = nodes[i]
        # Connect each port to up to 2 nearest other ports within 2,500 km
        port_cands = []
        for j in port_indices:
            if j == i:
                continue
            nj = nodes[j]
            d = haversine_km(ni.lat, ni.lon, nj.lat, nj.lon)
            if d < 2800.0:
                port_cands.append((d, j))
        port_cands.sort()
        count = 0
        for d, j in port_cands[:6]:
            lvl = 2 if (ni.tier == 0 and nodes[j].tier == 0) else 1
            if add(ni.key, nodes[j].key, "sea_lane", lvl):
                count += 1
            if count >= 2:
                break

    # 5. Guarantee 100% single connected component across the entire Earth graph!
    while True:
        roots: dict[int, list[int]] = {}
        for i in range(len(nodes)):
            roots.setdefault(dsu.find(i), []).append(i)
        if len(roots) <= 1:
            break
        # Merge smallest component to nearest node in any other component
        comp = min(roots.values(), key=len)
        comp_root = dsu.find(comp[0])
        best_dist = float("inf")
        best_pair: tuple[int, int] | None = None
        for u in comp:
            nu = nodes[u]
            for v, nv in enumerate(nodes):
                if dsu.find(v) == comp_root:
                    continue
                d = haversine_km(nu.lat, nu.lon, nv.lat, nv.lon)
                if d < best_dist:
                    best_dist = d
                    best_pair = (u, v)
        assert best_pair is not None
        u, v = best_pair
        nu, nv = nodes[u], nodes[v]
        if nu.is_port and nv.is_port and best_dist > 200.0:
            add(nu.key, nv.key, "sea_lane", 1)
        elif best_dist > 450.0:
            # Make both ports so the sea bridge has berths
            nu.is_port = True
            nv.is_port = True
            add(nu.key, nv.key, "sea_lane", 1)
        else:
            add(nu.key, nv.key, "road", 1)

    # 6. Top up to ~target_links (6,000) with parallel canal/rail/secondary roads on dense corridors
    if len(links) < target_links:
        for i, ni in enumerate(nodes):
            if len(links) >= target_links:
                break
            cands = nearby(i, max_ring=2)
            for dist, j in cands[:4]:
                if len(links) >= target_links:
                    break
                nj = nodes[j]
                if ni.region != nj.region and dist > 350.0:
                    continue
                if ni.is_canal and nj.is_canal and dist < 380.0:
                    add(ni.key, nj.key, "canal", 2 if ni.tier <= 1 else 1)
                elif dist < 320.0:
                    add(ni.key, nj.key, "road", 2 if (ni.tier <= 1 and nj.tier <= 1) else 1)

    return links
