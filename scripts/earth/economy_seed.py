"""Allocate 1836 populations (1:50 scale), plots, bondage, buildings, and zero-debt treasuries."""

from __future__ import annotations

import hashlib
from dataclasses import dataclass

from scripts.earth.countries import COUNTRIES, COUNTRY_BY_KEY, POP_SCALE
from scripts.earth.economy_defs import (
    BUILDINGS,
    GOOD_PRICE,
    GOODS,
    METHODS,
    reference_wage,
)
from scripts.earth.forces import FORCES
from scripts.earth.geography import NodeSpec
from scripts.earth.network import LinkSpec
from scripts.earth.yards import free_hands_for_yards

METHOD_BY_KEY = {m["key"]: m for m in METHODS}
BUILDING_BY_KEY = {b["key"]: b for b in BUILDINGS}

# Sub-theater population weights (historical thousands) for multi-theater colonial empires so
# European metropoles and overseas colonies each receive their exact 1836 population shares.
THEATER_POP_K: dict[tuple[str, str], int] = {
    ("britain", "west_europe"): 25500,
    ("britain", "south_asia"): 186000,
    ("britain", "se_asia"): 500,
    ("britain", "north_america"): 2900,  # Canada ~1.9M + British West Indies ~1.0M
    ("britain", "africa"): 350,
    ("britain", "oceania"): 250,
    ("france", "west_europe"): 33600,
    ("france", "mena"): 1700,  # Algeria
    ("france", "north_america"): 300,  # French Caribbean & Guiana
    ("spain", "west_europe"): 13800,
    ("spain", "se_asia"): 3200,  # Philippines
    ("spain", "north_america"): 1200,  # Cuba & Puerto Rico
    ("netherlands", "west_europe"): 2800,
    ("netherlands", "se_asia"): 18200,  # Dutch East Indies
    ("netherlands", "south_america"): 200,  # Suriname
    ("portugal", "west_europe"): 3500,
    ("portugal", "africa"): 2100,  # Angola & Mozambique
}

# Resource tag -> (building_key, default_method_key)
RESOURCE_BUILDING: dict[str, tuple[str, str]] = {
    "grain": ("grain_farm", "open_field_farming"),
    "coal": ("coal_mine", "hand_mining"),
    "timber": ("logging_camp", "hand_felling"),
    "raw_cotton": ("cotton_plantation", "manual_harvest"),
    "rice": ("rice_paddy", "irrigated_rice"),
    "livestock": ("livestock_ranch", "pastoral_herding"),
    "wool": ("livestock_ranch", "wool_ranching"),
    "fish": ("fishery", "coastal_fishing"),
    "sugar": ("sugar_plantation", "cane_sugar_estate"),
    "tea": ("tea_estate", "tea_cultivation"),
    "coffee": ("coffee_plantation", "coffee_harvest"),
    "tobacco": ("tobacco_plantation", "tobacco_curing"),
    "wine_spirits": ("vineyard_distillery", "traditional_vintners"),
    "silk": ("silk_plantation", "sericulture"),
    "flax_hemp": ("flax_hemp_farm", "bast_fiber_farming"),
    "dyes_indigo": ("dye_plantation", "indigo_vats"),
    "palm_oil": ("palm_rubber_estate", "palm_oil_pressing"),
    "rubber": ("palm_rubber_estate", "wild_rubber_tapping"),
    "spices": ("spice_opium_estate", "spice_groves"),
    "opium": ("spice_opium_estate", "poppy_harvest"),
    "iron_ore": ("iron_mine", "open_pit_ore"),
    "copper": ("metal_mine", "copper_mining"),
    "tin_lead": ("metal_mine", "tin_lead_mining"),
    "precious_metals": ("precious_mine", "bullion_mining"),
    "salt": ("salt_mineral_works", "salt_pans"),
    "sulfur_nitrates": ("salt_mineral_works", "nitrate_digging"),
    "oil": ("oil_well", "hand_dug_wells"),
    "brick_cement": ("glass_brick_kiln", "brick_kilns"),
}


@dataclass
class SeededWorld:
    plots: dict[str, int]
    buildings: list[tuple[str, str, str, int]]  # (node, building, method, level)
    pops: list[tuple[str, str, int, bool]]  # (node, profession, size, enslaved)
    treasuries: dict[str, float]


def _det(key: str) -> float:
    return int.from_bytes(hashlib.blake2b(key.encode("utf-8"), digest_size=8).digest(), "big") / float(1 << 64)


def _best_method(building_key: str, preferred: str, techs: set[str]) -> str:
    """Choose preferred method if unlocked, or the best tech-unlocked upgrade for industrial nations."""
    upgrades: dict[str, list[tuple[str, str]]] = {
        "coal_mine": [("atmospheric_pumping", "steam_engine")],
        "textile_mill": [("power_looms_method", "power_looms")],
        "clothing_workshop": [("steam_garment_works", "power_looms")],
        "ironworks": [("coke_smelting", "puddling")],
        "machine_works": [("steam_machine_works", "steam_engine")],
    }
    if preferred in ("hand_mining", "hand_looms", "tailoring_workshops", "charcoal_smelting", "artisan_foundry"):
        for cand, req in upgrades.get(building_key, []):
            if req in techs:
                return cand
    m = METHOD_BY_KEY[preferred]
    req = m.get("unlocked_by")
    if req is None or req in techs:
        return preferred
    # Fallback to first unlocked method on the building
    for mk in BUILDING_BY_KEY[building_key]["methods"]:
        if METHOD_BY_KEY[mk].get("unlocked_by") is None:
            return mk
    return BUILDING_BY_KEY[building_key]["methods"][0]


def seed_economy(nodes: list[NodeSpec], links: list[LinkSpec]) -> SeededWorld:
    """Build starting pops, plots, buildings, and 13-week zero-debt treasuries for Earth 1836."""
    sea_nodes: set[str] = set()
    for l in links:
        if l.mode == "sea_lane":
            sea_nodes.add(l.from_key)
            sea_nodes.add(l.to_key)

    # 1) Allocate population to every node at uniform 1:50 scale
    node_pop: dict[str, int] = {}
    nodes_by_country: dict[str, list[NodeSpec]] = {c["key"]: [] for c in COUNTRIES}
    for n in nodes:
        if n.owner is not None:
            nodes_by_country[n.owner].append(n)
        else:
            # Frontier population: modest indigenous/settler base (1,500 - 4,000 sim = 75k-200k real)
            node_pop[n.key] = int(1600 + 2200 * _det(n.key + "_fpop"))

    for c in COUNTRIES:
        ckey = c["key"]
        cnodes = nodes_by_country[ckey]
        assert cnodes, f"Country {ckey} owns no nodes"
        # Group by region if theater overrides exist
        regions_present = sorted({n.region for n in cnodes})
        has_override = any((ckey, r) in THEATER_POP_K for r in regions_present)
        if has_override:
            for r in regions_present:
                rnodes = [n for n in cnodes if n.region == r]
                pop_k = THEATER_POP_K.get((ckey, r), max(100, c["pop_k"] // 20))
                target_sim = max(len(rnodes) * 1000, round(pop_k * 1000 / POP_SCALE))
                wsum = sum(n.urban_weight for n in rnodes)
                for n in rnodes:
                    node_pop[n.key] = max(1200, round(target_sim * (n.urban_weight / wsum)))
        else:
            target_sim = max(len(cnodes) * 1200, round(c["pop_k"] * 1000 / POP_SCALE))
            wsum = sum(n.urban_weight for n in cnodes)
            for n in cnodes:
                node_pop[n.key] = max(1200, round(target_sim * (n.urban_weight / wsum)))

    # 2) Build starting pops (8 professions + enslaved where legal) and plots
    plots: dict[str, int] = {}
    pops: list[tuple[str, str, int, bool]] = []

    for n in nodes:
        pop = node_pop[n.key]
        workers = pop * 0.12
        if n.owner is None:
            # Frontier: mostly farmers & laborers, small clerk/artisan presence
            f_sz = round(pop * 0.56)
            l_sz = round(pop * 0.36)
            a_sz = round(pop * 0.05)
            cl_sz = max(50, pop - f_sz - l_sz - a_sz)
            for prof, sz in (("farmers", f_sz), ("laborers", l_sz), ("artisans", a_sz), ("clerks", cl_sz)):
                if sz > 0:
                    pops.append((n.key, prof, sz, False))
            plots[n.key] = max(150, round(workers * 0.72 * n.arable_headroom))
            continue

        c = COUNTRY_BY_KEY[n.owner]
        is_cap = n.key == c["capital"]
        is_metro = not n.is_colony
        ind = c["industry_tier"] if is_metro else 1
        base_urban = c["urban"] if is_metro else 0.10
        # Urban hubs have fewer farmers and more laborers/artisans/clerks/owners
        urban_boost = 0.22 if is_cap else (0.10 if n.tier == 0 else (0.04 if n.tier == 1 else -0.04))
        u = max(0.06, min(0.75, base_urban + urban_boost))

        # Profession shares summing to 1.0
        owner_cap = (0.020 if ind >= 3 else 0.012) if (is_cap or n.tier <= 1) else 0.006
        owner_land = 0.022 if is_cap else (0.014 if n.tier <= 1 else 0.010)
        officers = 0.024 if is_cap else (0.016 if n.tier <= 1 else 0.012)
        clerks = 0.075 if is_cap else (0.050 if n.tier <= 1 else 0.038)
        machinists = (0.055 if n.tier == 0 else 0.025) if ind >= 3 else ((0.020 if n.tier == 0 else 0.008) if ind == 2 else 0.0)
        artisans = max(0.03, u * (0.34 if ind >= 2 else 0.26))
        rem = max(0.20, 1.0 - (owner_cap + owner_land + officers + clerks + machinists + artisans))

        # Split remaining between farmers & laborers based on rurality
        base_plot_ratio = c["plot_ratio"] if is_metro else 0.76
        if n.owner == "britain" and is_metro:
            base_plot_ratio = 0.29
        farmer_frac = max(0.10, min(0.82, base_plot_ratio * (1.0 - 0.35 * u)))
        farmers_share = rem * farmer_frac
        laborers_share = rem - farmers_share

        raw_counts = {
            "farmers": max(100, round(pop * farmers_share)),
            "laborers": max(100, round(pop * laborers_share)),
            "artisans": max(50, round(pop * artisans)),
            "machinists": round(pop * machinists),
            "clerks": max(50, round(pop * clerks)),
            "officers": max(30, round(pop * officers)),
            "capitalists": round(pop * owner_cap),
            "landowners": max(20, round(pop * owner_land)),
        }

        # Apply historically sourced 1836 slavery ONLY where country law permits it
        slavery_legal = "slavery" in c["laws"]
        ens_share = n.slavery_share if slavery_legal else 0.0
        if ens_share > 0.0:
            ens_total = round(pop * ens_share)
            ens_lab = min(raw_counts["laborers"] - 50, round(ens_total * 0.65))
            ens_farm = min(raw_counts["farmers"] - 50, ens_total - max(0, ens_lab))
            if ens_lab > 0:
                raw_counts["laborers"] -= ens_lab
                pops.append((n.key, "laborers", ens_lab, True))
            if ens_farm > 0:
                raw_counts["farmers"] -= ens_farm
                pops.append((n.key, "farmers", ens_farm, True))

        for prof, sz in raw_counts.items():
            if sz > 0:
                pops.append((n.key, prof, sz, False))

        # Plots: farmers plus a share of rural workers, scaled by arable headroom
        # Keep Old World plot ratios aligned with ADR-058 targets (Britain ~29%, France ~56%, Prussia ~62%, agrarian ~76%)
        if n.owner == "britain" and is_metro:
            plot_share = 0.24 if n.tier <= 1 else 0.34
        elif not is_metro and n.arable_headroom >= 1.7:
            plot_share = 0.72 * n.arable_headroom
        else:
            plot_share = base_plot_ratio * (0.75 if is_cap else (0.92 if n.tier == 1 else 1.04)) * min(n.arable_headroom, 1.35)
        plots[n.key] = max(80, round(workers * plot_share))

    # 3) Place starting buildings
    buildings_map: dict[tuple[str, str], tuple[str, int]] = {}

    def add_b(nkey: str, bkey: str, mkey: str, lvl: int) -> None:
        if lvl <= 0:
            return
        k = (nkey, bkey)
        if k in buildings_map:
            old_m, old_l = buildings_map[k]
            buildings_map[k] = (old_m, max(old_l, lvl))
        else:
            buildings_map[k] = (mkey, lvl)

    for n in nodes:
        pop = node_pop[n.key]
        workers = pop * 0.12
        c = COUNTRY_BY_KEY[n.owner] if n.owner else None
        techs = set(c["techs"]) if c else set()
        is_cap = c is not None and n.key == c["capital"]
        is_metro = not n.is_colony
        ind = (c["industry_tier"] if is_metro else 1) if c else 0

        # Ports on every sea-lane node so berths match sea connectivity
        if n.key in sea_nodes or n.is_port:
            plvl = 3 if (is_cap or n.tier == 0) else (2 if n.tier == 1 else 1)
            add_b(n.key, "port", "sail_quays", plvl)

        # Capitals & major hubs: public/strategic institutions + core consumer industries
        if is_cap:
            add_b(n.key, "university", "classical_academy", 2 if ind >= 3 else 1)
            add_b(n.key, "arsenal", "musket_smithing", 1)
            if n.key in sea_nodes:
                add_b(n.key, "shipyard", "wooden_slips", 2 if ind >= 3 else 1)
            # Every country capital produces basic clothing & fine goods
            add_b(n.key, "clothing_workshop", _best_method("clothing_workshop", "tailoring_workshops", techs), max(1, min(6, round(workers / 2200))))
            add_b(n.key, "luxury_works", "guild_crafts", max(1, min(4, round(workers / 3500))))
            add_b(n.key, "furniture_paper_mill", "cabinetmaking", 1)
            add_b(n.key, "tannery_soapworks", "cordwainer_tannery", 1)

        # Scale factor for productive buildings on this node (keep staffing sustainable)
        scale = max(1, min(5, round(workers / 1800)))

        # Primary resource buildings
        placed_res = 0
        for res in n.resources:
            if res in RESOURCE_BUILDING and placed_res < 2:
                bkey, mkey = RESOURCE_BUILDING[res]
                best_m = _best_method(bkey, mkey, techs)
                lvl = max(1, scale // 2) if n.tier == 2 else scale
                add_b(n.key, bkey, best_m, lvl)
                placed_res += 1

        # Ubiquitous staple grain & timber presence on rural/tier-1 nodes without enough food
        if n.owner is not None and placed_res == 0:
            add_b(n.key, "grain_farm", "open_field_farming", max(1, scale // 2))
        elif n.owner is not None and n.tier <= 1 and ("grain" not in n.resources):
            if _det(n.key + "_gf") < 0.55:
                add_b(n.key, "grain_farm", "open_field_farming", max(1, scale // 2))

        # Industrial & manufacturing distribution across tier-0 and tier-1 hubs
        if c is not None and n.tier <= 1:
            h = _det(n.key + "_mfg")
            if ind >= 3:
                if "coal" in n.resources or "iron_ore" in n.resources:
                    add_b(n.key, "ironworks", _best_method("ironworks", "charcoal_smelting", techs), max(1, scale // 2))
                    add_b(n.key, "steelworks", "crucible_steel", 1)
                    add_b(n.key, "machine_works", _best_method("machine_works", "artisan_foundry", techs), 1)
                if n.tier == 0 or h < 0.35:
                    add_b(n.key, "textile_mill", _best_method("textile_mill", "hand_looms", techs), max(1, scale))
                    add_b(n.key, "clothing_workshop", _best_method("clothing_workshop", "tailoring_workshops", techs), max(1, scale // 2))
                if h < 0.25:
                    add_b(n.key, "chemical_works", "leblanc_soda", 1)
                    add_b(n.key, "tooling_smithy", "blacksmith_forges", 1)
                elif h < 0.45:
                    add_b(n.key, "glass_brick_kiln", "glass_pottery_works", 1)
                    add_b(n.key, "furniture_paper_mill", "rag_paper_mill", 1)
                elif h < 0.65:
                    add_b(n.key, "food_cannery", "grain_milling", 1)
                    add_b(n.key, "tannery_soapworks", "tallow_soap_boiling", 1)
                elif h < 0.80:
                    add_b(n.key, "ropewalk_ordnance", "naval_ropewalk", 1)
                else:
                    add_b(n.key, "ropewalk_ordnance", "cannon_foundry", 1)
            elif ind == 2:
                if h < 0.30:
                    add_b(n.key, "textile_mill", _best_method("textile_mill", "hand_looms", techs), max(1, scale // 2))
                    add_b(n.key, "clothing_workshop", _best_method("clothing_workshop", "tailoring_workshops", techs), 1)
                elif h < 0.50:
                    add_b(n.key, "ironworks", _best_method("ironworks", "charcoal_smelting", techs), 1)
                    add_b(n.key, "tooling_smithy", "blacksmith_forges", 1)
                elif h < 0.70:
                    add_b(n.key, "food_cannery", "grain_milling", 1)
                    add_b(n.key, "glass_brick_kiln", "brick_kilns", 1)
                else:
                    add_b(n.key, "furniture_paper_mill", "cabinetmaking", 1)
                    add_b(n.key, "tannery_soapworks", "cordwainer_tannery", 1)
            else:
                if h < 0.25:
                    add_b(n.key, "textile_mill", "hand_looms", 1)
                elif h < 0.45:
                    add_b(n.key, "clothing_workshop", "tailoring_workshops", 1)
                elif h < 0.60:
                    add_b(n.key, "food_cannery", "rice_provisions" if n.region in ("east_asia", "south_asia", "se_asia") else "grain_milling", 1)
                elif h < 0.72:
                    add_b(n.key, "glass_brick_kiln", "brick_kilns", 1)

    # 4) Explicit iconic 1836 industrial anchors guaranteeing ALL 50 goods are richly produced on day 1
    iconic_anchors: list[tuple[str, str, str, int]] = [
        ("london", "shipyard", "wooden_slips", 2),
        ("london", "luxury_works", "guild_crafts", 3),
        ("london", "ropewalk_ordnance", "naval_ropewalk", 2),
        ("manchester", "textile_mill", "power_looms_method", 5),
        ("manchester", "machine_works", "steam_machine_works", 2),
        ("manchester", "ropewalk_ordnance", "locomotive_shops", 2),
        ("birmingham", "steelworks", "crucible_steel", 3),
        ("birmingham", "tooling_smithy", "blacksmith_forges", 3),
        ("birmingham", "ropewalk_ordnance", "cannon_foundry", 2),
        ("liverpool", "shipyard", "wooden_slips", 2),
        ("liverpool", "tannery_soapworks", "tallow_soap_boiling", 2),
        ("liverpool", "chemical_works", "leblanc_soda", 2),
        ("wigan", "coal_mine", "atmospheric_pumping", 3),
        ("wigan", "ironworks", "coke_smelting", 2),
        ("bristol", "metal_mine", "tin_lead_mining", 2),
        ("glasgow", "shipyard", "wooden_slips", 2),
        ("glasgow", "chemical_works", "black_powder_mill", 2),
        ("paris", "luxury_works", "guild_crafts", 3),
        ("paris", "chemical_works", "leblanc_soda", 2),
        ("paris", "furniture_paper_mill", "rag_paper_mill", 2),
        ("lyon", "silk_mill", "jacquard_silk_looms", 3),
        ("marseille", "tannery_soapworks", "tallow_soap_boiling", 2),
        ("bordeaux", "vineyard_distillery", "traditional_vintners", 3),
        ("le_havre", "shipyard", "wooden_slips", 2),
        ("lille", "textile_mill", "hand_looms", 3),
        ("lille", "chemical_works", "nitrate_fertilizer", 2),
        ("berlin", "machine_works", "artisan_foundry", 2),
        ("berlin", "chemical_works", "black_powder_mill", 2),
        ("essex", "chemical_works", "black_powder_mill", 4),
        ("wilmington_de", "chemical_works", "black_powder_mill", 3),
        ("versailles", "chemical_works", "black_powder_mill", 3),
        ("ghent", "chemical_works", "black_powder_mill", 2),
        ("bautzen", "chemical_works", "black_powder_mill", 1),
        ("st_petersburg", "chemical_works", "black_powder_mill", 2),
        ("vienna", "chemical_works", "black_powder_mill", 2),
        ("ruhr", "coal_mine", "hand_mining", 4),
        ("ruhr", "ironworks", "coke_smelting", 3),
        ("ruhr", "steelworks", "crucible_steel", 2),
        ("ruhr", "ropewalk_ordnance", "cannon_foundry", 2),
        ("brussels", "ropewalk_ordnance", "locomotive_shops", 1),
        ("brussels", "glass_brick_kiln", "glass_pottery_works", 2),
        ("amsterdam", "ropewalk_ordnance", "naval_ropewalk", 2),
        ("amsterdam", "vineyard_distillery", "grain_distilling", 2),
        ("vienna", "glass_brick_kiln", "glass_pottery_works", 2),
        ("prague", "glass_brick_kiln", "glass_pottery_works", 2),
        ("milan", "silk_mill", "jacquard_silk_looms", 2),
        ("naples", "salt_mineral_works", "nitrate_digging", 3),
        ("st_petersburg", "ropewalk_ordnance", "naval_ropewalk", 2),
        ("st_petersburg", "flax_hemp_farm", "bast_fiber_farming", 3),
        ("moscow", "textile_mill", "woollen_looms", 4),
        ("moscow", "ironworks", "charcoal_smelting", 3),
        ("yekaterinburg", "ironworks", "charcoal_smelting", 4),
        # The fields of Krivoy Rog opened in 1881, so the ironworks of Moscow need a mine nearby.
        ("lipetsk", "iron_mine", "open_pit_ore", 1),
        ("tiflis", "oil_well", "hand_dug_wells", 3),
        ("constantinople", "ironworks", "charcoal_smelting", 2),
        ("vienna", "ironworks", "coke_smelting", 2),
        ("prague", "ironworks", "coke_smelting", 3),
        ("calcutta", "ironworks", "charcoal_smelting", 3),
        ("beijing", "ironworks", "charcoal_smelting", 4),
        ("wuhan", "ironworks", "charcoal_smelting", 4),
        ("osaka", "ironworks", "charcoal_smelting", 2),
        ("new_york", "ropewalk_ordnance", "locomotive_shops", 1),
        ("new_york", "shipyard", "wooden_slips", 2),
        ("new_york", "chemical_works", "nitrate_fertilizer", 2),
        ("boston", "textile_mill", "hand_looms", 3),
        ("boston", "tannery_soapworks", "cordwainer_tannery", 2),
        ("charleston", "cotton_plantation", "manual_harvest", 4),
        ("new_orleans", "sugar_plantation", "cane_sugar_estate", 3),
        ("havana", "sugar_plantation", "cane_sugar_estate", 4),
        ("havana", "tobacco_plantation", "tobacco_curing", 3),
        ("rio_de_janeiro", "coffee_plantation", "coffee_harvest", 4),
        ("salvador", "palm_rubber_estate", "wild_rubber_tapping", 3),
        ("lima", "salt_mineral_works", "nitrate_digging", 3),
        ("budapest", "salt_mineral_works", "nitrate_digging", 2),
        ("santiago", "metal_mine", "copper_mining", 3),
        ("buenos_aires", "livestock_ranch", "pastoral_herding", 4),
        ("calcutta", "dye_plantation", "indigo_vats", 4),
        ("calcutta", "spice_opium_estate", "poppy_harvest", 4),
        ("calcutta", "tea_estate", "tea_cultivation", 2),
        ("madras", "spice_opium_estate", "spice_groves", 3),
        ("singapore", "metal_mine", "tin_lead_mining", 3),
        ("batavia", "spice_opium_estate", "spice_groves", 4),
        ("batavia", "oil_well", "hand_dug_wells", 2),
        ("shanghai", "silk_mill", "jacquard_silk_looms", 4),
        ("shanghai", "glass_brick_kiln", "glass_pottery_works", 3),
        ("canton", "tea_estate", "tea_cultivation", 5),
        ("edo", "silk_mill", "jacquard_silk_looms", 2),
        ("osaka", "metal_mine", "copper_mining", 2),
        ("west_african_coast", "palm_rubber_estate", "palm_oil_pressing", 4),
        ("sydney", "livestock_ranch", "wool_ranching", 3),
    ]
    node_owner_map = {n.key: n.owner for n in nodes}
    for nkey, bkey, mkey, lvl in iconic_anchors:
        if nkey in node_owner_map:
            # A landmark works as the list says, whatever the rules above put into the same place.
            level = max(lvl, buildings_map.get((nkey, bkey), ("", 0))[1])
            buildings_map[nkey, bkey] = (mkey, level)

    # Every garrison and naval base has an arsenal of its own, so that its forces find arms there.
    for places in FORCES.values():
        for nkey in dict.fromkeys(nkey for nodes in places for nkey in nodes):
            add_b(nkey, "arsenal", "musket_smithing", 1)

    # 4b) Ensure every country has sufficient staple grain, cloth, and clothing capacity
    # proportional to its non-plot market demand so no major country opens in structural famine.
    for c in COUNTRIES:
        ckey = c["key"]
        techs = set(c["techs"])
        cnodes = nodes_by_country[ckey]
        tot_pop = sum(node_pop[n.key] for n in cnodes)
        tot_workers = tot_pop * 0.12
        tot_plots = sum(plots[n.key] for n in cnodes)
        plot_cov = min(0.95, tot_plots / max(tot_workers, 1.0))
        market_k = (tot_pop / 1000.0) * (1.0 - 0.72 * plot_cov)

        def cur_output(good_key: str) -> float:
            total = 0.0
            for (nk, _), (mk, lvl) in buildings_map.items():
                if node_owner_map[nk] == ckey:
                    for g, amt in METHOD_BY_KEY[mk]["outputs"]:
                        if g == good_key:
                            total += amt * lvl
            return total

        # Grain floor: ~2.6 units per 1,000 market-dependent people
        grain_need = 2.6 * market_k
        grain_have = cur_output("grain")
        if grain_have < grain_need:
            extra_lvls = int((grain_need - grain_have) / 60.0) + 1
            rural = sorted(cnodes, key=lambda n: (-node_pop[n.key]))
            for idx in range(extra_lvls):
                target = rural[idx % len(rural)]
                k = (target.key, "grain_farm")
                old_m, old_l = buildings_map.get(k, ("open_field_farming", 0))
                buildings_map[k] = (old_m, old_l + 1)

        # Clothing & cloth floor: ~0.42 clothing units per 1,000 market-dependent people
        cloth_m = _best_method("textile_mill", "hand_looms", techs)
        garment_m = _best_method("clothing_workshop", "tailoring_workshops", techs)
        garment_out = METHOD_BY_KEY[garment_m]["outputs"][0][1]
        cloth_out = METHOD_BY_KEY[cloth_m]["outputs"][0][1]
        clothing_need = 0.42 * market_k
        clothing_have = cur_output("clothing")
        if clothing_have < clothing_need:
            extra_g = int((clothing_need - clothing_have) / garment_out) + 1
            hubs = sorted(cnodes, key=lambda n: (n.tier, -node_pop[n.key]))
            for idx in range(extra_g):
                target = hubs[idx % max(1, min(len(hubs), 18))]
                k = (target.key, "clothing_workshop")
                old_m, old_l = buildings_map.get(k, (garment_m, 0))
                buildings_map[k] = (old_m, old_l + 1)

        cloth_need = 0.45 * market_k
        cloth_have = cur_output("cloth")
        if cloth_have < cloth_need:
            extra_c = int((cloth_need - cloth_have) / cloth_out) + 1
            hubs = sorted(cnodes, key=lambda n: (n.tier, -node_pop[n.key]))
            for idx in range(extra_c):
                target = hubs[idx % max(1, min(len(hubs), 18))]
                k = (target.key, "textile_mill")
                old_m, old_l = buildings_map.get(k, (cloth_m, 0))
                buildings_map[k] = (old_m, old_l + 1)

    # 4c) Leave shipyards and arsenals the workers they need.
    landmarks = {(nkey, bkey) for nkey, bkey, _, _ in iconic_anchors}
    towns = {c: [n.key for n in cnodes] for c, cnodes in nodes_by_country.items()}
    free_hands_for_yards(buildings_map, pops, towns, landmarks)

    buildings = [(nk, bk, mk, lvl) for (nk, bk), (mk, lvl) in sorted(buildings_map.items())]

    # Verify all 50 goods are produced on day 1
    day1_goods: set[str] = set()
    for _, _, mk, _ in buildings:
        for g, _ in METHOD_BY_KEY[mk]["outputs"]:
            day1_goods.add(g)
    all_goods = {g[0] for g in GOODS}
    missing = all_goods - day1_goods
    assert not missing, f"Goods with zero starting buildings on day 1: {sorted(missing)}"

    # 5) Compute zero-debt starting treasuries = max(20_000, 13 weeks of estimated regular spending)
    w_clerk = reference_wage("clerks")
    w_lab = reference_wage("laborers")
    public_types = {"port", "shipyard", "university"}

    pop_by_country: dict[str, int] = {c["key"]: 0 for c in COUNTRIES}
    for n in nodes:
        if n.owner:
            pop_by_country[n.owner] += node_pop[n.key]

    public_cost_by_country: dict[str, float] = {c["key"]: 0.0 for c in COUNTRIES}
    for nk, bk, mk, lvl in buildings:
        owner = node_owner_map[nk]
        if owner and bk in public_types:
            m = METHOD_BY_KEY[mk]
            in_c = sum(GOOD_PRICE[g] * a for g, a in m["inputs"])
            w_c = sum(reference_wage(p) * cnt for p, cnt in m["workforce"])
            public_cost_by_country[owner] += (in_c + w_c) * lvl

    treasuries: dict[str, float] = {}
    for c in COUNTRIES:
        ckey = c["key"]
        tot_pop = pop_by_country[ckey]
        rates_dict = dict(c["rates"])
        schools_rate = rates_dict.get("Schools", 0.5)
        officials_w = (3.0 + schools_rate) * (tot_pop / 1000.0) * w_clerk
        garrison_w = 5.0 * (tot_pop / 1000.0) * 0.8 * w_lab
        weekly = officials_w + garrison_w + public_cost_by_country[ckey]
        # 13 weeks of estimated regular spending (ADR-062 reserve target), floored at £20,000
        treasury = max(20_000.0, round(weekly * 13.0, -3))
        treasuries[ckey] = float(treasury)

    return SeededWorld(plots=plots, buildings=buildings, pops=pops, treasuries=treasuries)
