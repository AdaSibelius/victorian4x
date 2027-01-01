"""50 historical 1836-1914 goods, buildings, production methods, professions, and rules."""

from __future__ import annotations

# 50 goods: first 10 preserve the exact keys, prices, and weights of Phase 1.
GOODS: list[tuple[str, str, float, float]] = [
    # Existing 10 core goods
    ("grain", "Grain", 18.0, 1.0),
    ("coal", "Coal", 10.0, 2.0),
    ("timber", "Timber", 12.0, 1.5),
    ("raw_cotton", "Raw Cotton", 24.0, 0.8),
    ("cloth", "Cloth", 40.0, 0.5),
    ("clothing", "Clothing", 65.0, 0.4),
    ("iron", "Iron", 36.0, 1.8),
    ("machinery", "Machinery", 120.0, 2.5),
    ("arms_munitions", "Arms & Munitions", 110.0, 1.2),
    ("fine_goods", "Fine Goods", 150.0, 0.3),
    # Staple foods & beverages (+9)
    ("rice", "Rice", 20.0, 1.0),
    ("livestock", "Livestock", 26.0, 1.2),
    ("fish", "Fish", 22.0, 0.9),
    ("sugar", "Sugar", 30.0, 0.8),
    ("tea", "Tea", 48.0, 0.3),
    ("coffee", "Coffee", 44.0, 0.4),
    ("tobacco", "Tobacco", 38.0, 0.4),
    ("wine_spirits", "Wine & Spirits", 42.0, 0.7),
    ("processed_food", "Processed Food", 36.0, 0.8),
    # Fibers, forest & colonial commodities (+9)
    ("wool", "Wool", 26.0, 0.7),
    ("silk", "Raw Silk", 62.0, 0.25),
    ("flax_hemp", "Flax & Hemp", 22.0, 0.8),
    ("hides_leather", "Hides & Leather", 32.0, 0.7),
    ("dyes_indigo", "Dyes & Indigo", 46.0, 0.4),
    ("palm_oil", "Palm Oil", 28.0, 0.9),
    ("rubber", "Rubber", 52.0, 0.6),
    ("spices", "Spices", 60.0, 0.25),
    ("opium", "Opium", 75.0, 0.2),
    # Minerals, energy & chemicals (+11)
    ("iron_ore", "Iron Ore", 14.0, 2.4),
    ("steel", "Steel", 58.0, 1.8),
    ("copper", "Copper", 45.0, 1.5),
    ("tin_lead", "Tin & Lead", 38.0, 1.6),
    ("precious_metals", "Precious Metals", 180.0, 0.1),
    ("salt", "Salt", 14.0, 1.4),
    ("sulfur_nitrates", "Sulfur & Nitrates", 28.0, 1.5),
    ("oil", "Petroleum", 34.0, 1.2),
    ("chemicals", "Chemicals", 54.0, 1.0),
    ("fertilizer", "Fertilizer", 32.0, 1.3),
    ("explosives", "Explosives", 68.0, 0.9),
    # Manufactured consumer & capital goods (+11)
    ("silk_textiles", "Silk Textiles", 95.0, 0.3),
    ("furniture", "Furniture", 48.0, 1.0),
    ("paper", "Paper", 36.0, 0.6),
    ("glass_ceramics", "Glass & Ceramics", 52.0, 0.8),
    ("tools", "Tools & Hardware", 56.0, 1.0),
    ("soap_candles", "Soap & Candles", 34.0, 0.6),
    ("leather_goods", "Leather Goods", 62.0, 0.5),
    ("brick_cement", "Brick & Cement", 18.0, 2.2),
    ("naval_stores", "Naval Stores", 42.0, 1.0),
    ("artillery", "Artillery", 145.0, 2.2),
    ("rolling_stock", "Rolling Stock", 165.0, 3.0),
]

assert len(GOODS) == 50, f"Expected 50 goods, got {len(GOODS)}"
GOOD_PRICE = {key: price for key, _, price, _ in GOODS}

# 8 locked professions (ADR-058). Basic needs stay globally ubiquitous; luxury needs span
# consumer & colonial goods while preserving Phase 1 per-1000 basket cost parity so wages stay stable.
PROFESSIONS: list[dict] = [
    {
        "key": "laborers",
        "name": "Laborers",
        "basic_needs": [("grain", 2.5), ("clothing", 0.25)],
        "luxury_needs": [
            ("coal", 0.15),
            ("salt", 0.04),
            ("fish", 0.03),
            ("soap_candles", 0.02),
            ("tobacco", 0.02),
        ],
    },
    {
        "key": "farmers",
        "name": "Farmers",
        "basic_needs": [("grain", 2.0), ("timber", 0.3)],
        "luxury_needs": [
            ("clothing", 0.18),
            ("salt", 0.08),
            ("tools", 0.05),
            ("sugar", 0.06),
            ("tea", 0.04),
            ("leather_goods", 0.04),
            ("soap_candles", 0.04),
        ],
    },
    {
        "key": "artisans",
        "name": "Artisans",
        "basic_needs": [("grain", 2.2), ("clothing", 0.4), ("coal", 0.5)],
        "luxury_needs": [
            ("fine_goods", 0.04),
            ("livestock", 0.08),
            ("wine_spirits", 0.06),
            ("coffee", 0.05),
            ("furniture", 0.05),
            ("glass_ceramics", 0.05),
            ("leather_goods", 0.05),
            ("paper", 0.04),
            ("processed_food", 0.05),
        ],
    },
    {
        "key": "machinists",
        "name": "Machinists",
        "basic_needs": [("grain", 2.4), ("clothing", 0.45), ("coal", 0.6)],
        "luxury_needs": [
            ("fine_goods", 0.05),
            ("livestock", 0.10),
            ("processed_food", 0.10),
            ("sugar", 0.08),
            ("coffee", 0.06),
            ("tobacco", 0.06),
            ("furniture", 0.06),
            ("tools", 0.06),
            ("soap_candles", 0.08),
            ("paper", 0.06),
        ],
    },
    {
        "key": "clerks",
        "name": "Clerks",
        "basic_needs": [("grain", 2.0), ("clothing", 0.5), ("coal", 0.5)],
        "luxury_needs": [
            ("fine_goods", 0.06),
            ("paper", 0.14),
            ("tea", 0.08),
            ("coffee", 0.08),
            ("sugar", 0.08),
            ("rice", 0.08),
            ("furniture", 0.08),
            ("glass_ceramics", 0.08),
            ("leather_goods", 0.06),
            ("wine_spirits", 0.06),
        ],
    },
    {
        "key": "officers",
        "name": "Officers",
        "basic_needs": [("grain", 2.0), ("clothing", 0.6), ("coal", 0.6)],
        "luxury_needs": [
            ("fine_goods", 0.14),
            ("wine_spirits", 0.20),
            ("tobacco", 0.14),
            ("livestock", 0.18),
            ("coffee", 0.12),
            ("tea", 0.10),
            ("silk_textiles", 0.08),
            ("leather_goods", 0.10),
            ("spices", 0.08),
            ("paper", 0.08),
        ],
    },
    {
        "key": "capitalists",
        "name": "Capitalists",
        "basic_needs": [("grain", 2.0), ("clothing", 0.8), ("coal", 1.0)],
        "luxury_needs": [
            ("fine_goods", 0.85),
            ("clothing", 0.45),
            ("silk_textiles", 0.40),
            ("precious_metals", 0.25),
            ("wine_spirits", 0.45),
            ("furniture", 0.40),
            ("glass_ceramics", 0.35),
            ("tea", 0.25),
            ("coffee", 0.25),
            ("spices", 0.25),
            ("opium", 0.15),
            ("sugar", 0.30),
            ("processed_food", 0.30),
        ],
    },
    {
        "key": "landowners",
        "name": "Landowners",
        "basic_needs": [("grain", 2.0), ("clothing", 0.7), ("coal", 0.9)],
        "luxury_needs": [
            ("fine_goods", 0.65),
            ("clothing", 0.35),
            ("silk_textiles", 0.35),
            ("precious_metals", 0.20),
            ("wine_spirits", 0.40),
            ("furniture", 0.30),
            ("glass_ceramics", 0.25),
            ("spices", 0.20),
            ("opium", 0.20),
            ("tea", 0.20),
            ("tobacco", 0.25),
            ("rice", 0.25),
            ("livestock", 0.30),
        ],
    },
]

# Buildings & methods: first 13 buildings preserve original keys/methods for full compatibility.
BUILDINGS: list[dict] = [
    # Original 13 buildings
    {
        "key": "grain_farm",
        "name": "Grain Farm",
        "cost": [("timber", 12.0)],
        "days": 60,
        "methods": ["open_field_farming", "steam_threshing"],
    },
    {
        "key": "coal_mine",
        "name": "Coal Mine",
        "cost": [("timber", 15.0), ("iron", 8.0)],
        "days": 90,
        "methods": ["hand_mining", "atmospheric_pumping"],
    },
    {
        "key": "logging_camp",
        "name": "Logging Camp",
        "cost": [("timber", 8.0)],
        "days": 45,
        "methods": ["hand_felling", "steam_sawmills"],
    },
    {
        "key": "cotton_plantation",
        "name": "Cotton Plantation",
        "cost": [("timber", 14.0)],
        "days": 75,
        "methods": ["manual_harvest"],
    },
    {
        "key": "textile_mill",
        "name": "Textile Mill",
        "cost": [("timber", 20.0), ("iron", 12.0)],
        "days": 120,
        "methods": ["hand_looms", "power_looms_method", "woollen_looms"],
    },
    {
        "key": "clothing_workshop",
        "name": "Clothing Workshop",
        "cost": [("timber", 16.0), ("iron", 6.0)],
        "days": 90,
        "methods": ["tailoring_workshops", "steam_garment_works"],
    },
    {
        "key": "ironworks",
        "name": "Ironworks",
        "cost": [("timber", 18.0), ("iron", 20.0)],
        "days": 180,
        "methods": ["charcoal_smelting", "coke_smelting", "hot_blast_smelting"],
    },
    {
        "key": "machine_works",
        "name": "Machine Works",
        "cost": [("timber", 20.0), ("iron", 25.0)],
        "days": 180,
        "methods": ["artisan_foundry", "steam_machine_works"],
    },
    {
        "key": "arsenal",
        "name": "Arsenal",
        "cost": [("timber", 18.0), ("iron", 22.0)],
        "days": 150,
        "methods": ["musket_smithing", "precision_arsenal"],
    },
    {
        "key": "luxury_works",
        "name": "Fine Goods Manufactory",
        "cost": [("timber", 16.0), ("iron", 10.0)],
        "days": 120,
        "methods": ["guild_crafts"],
    },
    {
        "key": "shipyard",
        "name": "Shipyard",
        "cost": [("timber", 35.0), ("iron", 18.0)],
        "days": 210,
        "methods": ["wooden_slips", "steam_dockyard"],
    },
    {
        "key": "port",
        "name": "Commercial Port",
        "cost": [("timber", 30.0), ("iron", 15.0)],
        "days": 180,
        "methods": ["sail_quays", "coaling_wharf"],
    },
    {
        "key": "university",
        "name": "University",
        "cost": [("timber", 25.0), ("iron", 10.0)],
        "days": 240,
        "methods": ["classical_academy", "polytechnic_institute"],
    },
    # Agriculture, ranching, fisheries & plantations
    {
        "key": "rice_paddy",
        "name": "Rice Paddy",
        "cost": [("timber", 10.0)],
        "days": 60,
        "methods": ["irrigated_rice"],
    },
    {
        "key": "livestock_ranch",
        "name": "Livestock Ranch",
        "cost": [("timber", 10.0)],
        "days": 50,
        "methods": ["pastoral_herding", "wool_ranching"],
    },
    {
        "key": "fishery",
        "name": "Fishery",
        "cost": [("timber", 14.0), ("cloth", 2.0)],
        "days": 60,
        "methods": ["coastal_fishing"],
    },
    {
        "key": "sugar_plantation",
        "name": "Sugar Plantation",
        "cost": [("timber", 14.0), ("iron", 4.0)],
        "days": 75,
        "methods": ["cane_sugar_estate"],
    },
    {
        "key": "tea_estate",
        "name": "Tea Estate",
        "cost": [("timber", 12.0)],
        "days": 75,
        "methods": ["tea_cultivation"],
    },
    {
        "key": "coffee_plantation",
        "name": "Coffee Plantation",
        "cost": [("timber", 12.0)],
        "days": 75,
        "methods": ["coffee_harvest"],
    },
    {
        "key": "tobacco_plantation",
        "name": "Tobacco Plantation",
        "cost": [("timber", 12.0)],
        "days": 60,
        "methods": ["tobacco_curing"],
    },
    {
        "key": "vineyard_distillery",
        "name": "Vineyard & Distillery",
        "cost": [("timber", 14.0), ("brick_cement", 8.0)],
        "days": 90,
        "methods": ["traditional_vintners", "grain_distilling"],
    },
    {
        "key": "silk_plantation",
        "name": "Silk & Mulberry Estate",
        "cost": [("timber", 12.0)],
        "days": 75,
        "methods": ["sericulture"],
    },
    {
        "key": "flax_hemp_farm",
        "name": "Flax & Hemp Farm",
        "cost": [("timber", 10.0)],
        "days": 55,
        "methods": ["bast_fiber_farming"],
    },
    {
        "key": "dye_plantation",
        "name": "Indigo & Dye Plantation",
        "cost": [("timber", 12.0)],
        "days": 70,
        "methods": ["indigo_vats"],
    },
    {
        "key": "palm_rubber_estate",
        "name": "Tropical Oil & Rubber Estate",
        "cost": [("timber", 12.0)],
        "days": 70,
        "methods": ["palm_oil_pressing", "wild_rubber_tapping"],
    },
    {
        "key": "spice_opium_estate",
        "name": "Spice & Poppy Estate",
        "cost": [("timber", 12.0)],
        "days": 75,
        "methods": ["spice_groves", "poppy_harvest"],
    },
    # Mining & extraction
    {
        "key": "iron_mine",
        "name": "Iron Mine",
        "cost": [("timber", 14.0), ("iron", 6.0)],
        "days": 90,
        "methods": ["open_pit_ore", "deep_shaft_ore"],
    },
    {
        "key": "metal_mine",
        "name": "Copper & Tin Mine",
        "cost": [("timber", 14.0), ("iron", 8.0)],
        "days": 90,
        "methods": ["copper_mining", "tin_lead_mining"],
    },
    {
        "key": "precious_mine",
        "name": "Gold & Silver Mine",
        "cost": [("timber", 16.0), ("iron", 10.0)],
        "days": 120,
        "methods": ["bullion_mining"],
    },
    {
        "key": "salt_mineral_works",
        "name": "Salt & Nitrate Works",
        "cost": [("timber", 12.0)],
        "days": 60,
        "methods": ["salt_pans", "nitrate_digging"],
    },
    {
        "key": "oil_well",
        "name": "Oil Well",
        "cost": [("timber", 18.0), ("iron", 12.0)],
        "days": 120,
        "methods": ["hand_dug_wells", "steam_drilling"],
    },
    # Processing, chemicals & manufacturing
    {
        "key": "food_cannery",
        "name": "Food Mill & Cannery",
        "cost": [("timber", 14.0), ("brick_cement", 10.0)],
        "days": 90,
        "methods": ["grain_milling", "rice_provisions"],
    },
    {
        "key": "steelworks",
        "name": "Steelworks",
        "cost": [("brick_cement", 20.0), ("iron", 24.0)],
        "days": 180,
        "methods": ["crucible_steel", "bessemer_converter"],
    },
    {
        "key": "chemical_works",
        "name": "Chemical & Fertilizer Works",
        "cost": [("brick_cement", 18.0), ("iron", 14.0)],
        "days": 150,
        "methods": ["leblanc_soda", "nitrate_fertilizer", "black_powder_mill"],
    },
    {
        "key": "silk_mill",
        "name": "Silk Weaving Mill",
        "cost": [("timber", 18.0), ("iron", 8.0)],
        "days": 120,
        "methods": ["jacquard_silk_looms"],
    },
    {
        "key": "furniture_paper_mill",
        "name": "Furniture & Paper Works",
        "cost": [("timber", 16.0), ("iron", 6.0)],
        "days": 90,
        "methods": ["cabinetmaking", "rag_paper_mill"],
    },
    {
        "key": "glass_brick_kiln",
        "name": "Glass, Ceramic & Brick Kiln",
        "cost": [("timber", 14.0), ("iron", 6.0)],
        "days": 90,
        "methods": ["brick_kilns", "glass_pottery_works"],
    },
    {
        "key": "tooling_smithy",
        "name": "Tool & Hardware Works",
        "cost": [("timber", 16.0), ("iron", 14.0)],
        "days": 120,
        "methods": ["blacksmith_forges", "steel_toolworks"],
    },
    {
        "key": "tannery_soapworks",
        "name": "Tannery & Soapworks",
        "cost": [("timber", 14.0), ("brick_cement", 8.0)],
        "days": 90,
        "methods": ["cordwainer_tannery", "tallow_soap_boiling"],
    },
    {
        "key": "ropewalk_ordnance",
        "name": "Ropewalk & Ordnance Foundry",
        "cost": [("timber", 20.0), ("iron", 18.0)],
        "days": 150,
        "methods": ["naval_ropewalk", "cannon_foundry", "locomotive_shops"],
    },
]

METHODS: list[dict] = [
    # --- Original 24 methods (exact keys preserved; inputs/outputs balanced) ---
    {
        "key": "open_field_farming",
        "name": "Open-Field Farming",
        "inputs": [],
        "outputs": [("grain", 60.0)],
        "workforce": [("farmers", 520), ("laborers", 200)],
        "equipment": [],
    },
    {
        "key": "steam_threshing",
        "name": "Steam Threshing",
        "inputs": [("coal", 4.0), ("fertilizer", 2.0)],
        "outputs": [("grain", 105.0)],
        "workforce": [("farmers", 900), ("machinists", 100)],
        "equipment": [("machinery", 4.0)],
        "unlocked_by": "steam_engine",
    },
    {
        "key": "hand_mining",
        "name": "Hand-Hewn Mining",
        "inputs": [("timber", 4.0)],
        "outputs": [("coal", 50.0)],
        "workforce": [("laborers", 1200)],
        "equipment": [],
    },
    {
        "key": "atmospheric_pumping",
        "name": "Steam-Pumped Shafts",
        "inputs": [("timber", 6.0), ("coal", 5.0), ("explosives", 1.0)],
        "outputs": [("coal", 95.0)],
        "workforce": [("laborers", 1000), ("machinists", 120)],
        "equipment": [("machinery", 6.0), ("iron", 4.0), ("rolling_stock", 1.0)],
        "unlocked_by": "steam_engine",
    },
    {
        "key": "hand_felling",
        "name": "Hand Felling",
        "inputs": [],
        "outputs": [("timber", 45.0)],
        "workforce": [("laborers", 520)],
        "equipment": [],
    },
    {
        "key": "steam_sawmills",
        "name": "Steam Sawmills",
        "inputs": [("coal", 4.0), ("tools", 1.0)],
        "outputs": [("timber", 82.0)],
        "workforce": [("laborers", 700), ("machinists", 80)],
        "equipment": [("machinery", 5.0)],
        "unlocked_by": "steam_engine",
    },
    {
        "key": "manual_harvest",
        "name": "Manual Harvest",
        "inputs": [],
        "outputs": [("raw_cotton", 115.0)],
        "workforce": [("laborers", 640)],
        "equipment": [],
    },
    {
        "key": "hand_looms",
        "name": "Hand Looms",
        "inputs": [("raw_cotton", 20.0)],
        "outputs": [("cloth", 24.0)],
        "workforce": [("artisans", 600), ("laborers", 500)],
        "equipment": [("timber", 4.0)],
    },
    {
        "key": "power_looms_method",
        "name": "Power Looms",
        "inputs": [("raw_cotton", 36.0), ("coal", 6.0), ("dyes_indigo", 2.0)],
        "outputs": [("cloth", 56.0)],
        "workforce": [("laborers", 600), ("machinists", 120)],
        "equipment": [("machinery", 8.0), ("iron", 3.0)],
        "unlocked_by": "power_looms",
    },
    {
        "key": "woollen_looms",
        "name": "Woollen Mills",
        "inputs": [("wool", 20.0), ("dyes_indigo", 1.0)],
        "outputs": [("cloth", 26.0)],
        "workforce": [("artisans", 520), ("laborers", 460)],
        "equipment": [("timber", 4.0)],
    },
    {
        "key": "tailoring_workshops",
        "name": "Tailoring Workshops",
        "inputs": [("cloth", 18.0)],
        "outputs": [("clothing", 22.0)],
        "workforce": [("artisans", 640), ("laborers", 240)],
        "equipment": [("timber", 2.0)],
    },
    {
        "key": "steam_garment_works",
        "name": "Steam Garment Works",
        "inputs": [("cloth", 30.0), ("coal", 4.0)],
        "outputs": [("clothing", 40.0)],
        "workforce": [("laborers", 520), ("machinists", 100)],
        "equipment": [("machinery", 6.0)],
        "unlocked_by": "power_looms",
    },
    {
        "key": "charcoal_smelting",
        "name": "Charcoal Smelting",
        "inputs": [("timber", 12.0), ("iron_ore", 12.0)],
        "outputs": [("iron", 22.0)],
        "workforce": [("laborers", 800), ("artisans", 140)],
        "equipment": [("timber", 4.0)],
    },
    {
        "key": "coke_smelting",
        "name": "Coke Puddling",
        "inputs": [("coal", 18.0), ("iron_ore", 18.0)],
        "outputs": [("iron", 34.0)],
        "workforce": [("laborers", 760), ("machinists", 80), ("clerks", 40)],
        "equipment": [("iron", 6.0), ("machinery", 4.0)],
        "unlocked_by": "puddling",
    },
    {
        "key": "hot_blast_smelting",
        "name": "Hot Blast Furnaces",
        "inputs": [("coal", 16.0), ("iron_ore", 24.0)],
        "outputs": [("iron", 50.0)],
        "workforce": [("laborers", 700), ("machinists", 140), ("clerks", 50)],
        "equipment": [("iron", 10.0), ("machinery", 8.0)],
        "unlocked_by": "hot_blast",
    },
    {
        "key": "artisan_foundry",
        "name": "Artisan Foundry",
        "inputs": [("iron", 12.0), ("timber", 6.0), ("coal", 6.0)],
        "outputs": [("machinery", 9.0)],
        "workforce": [("artisans", 520), ("laborers", 360), ("clerks", 40)],
        "equipment": [("iron", 4.0)],
    },
    {
        "key": "steam_machine_works",
        "name": "Steam Machine Works",
        "inputs": [("iron", 16.0), ("steel", 4.0), ("coal", 10.0), ("copper", 2.0)],
        "outputs": [("machinery", 18.0)],
        "workforce": [("machinists", 320), ("laborers", 440), ("clerks", 60)],
        "equipment": [("machinery", 6.0), ("iron", 6.0)],
        "unlocked_by": "steam_engine",
    },
    {
        "key": "musket_smithing",
        "name": "Musket Smithing",
        # Forged with charcoal, so that arms do not wait for coal in the many places that have none.
        "inputs": [("iron", 4.0), ("timber", 10.0)],
        "outputs": [("arms_munitions", 18.0)],
        "workforce": [("artisans", 480), ("laborers", 320), ("officers", 40)],
        "equipment": [("iron", 4.0)],
    },
    {
        "key": "precision_arsenal",
        "name": "Precision Arsenal",
        "inputs": [("iron", 10.0), ("steel", 4.0), ("coal", 6.0), ("explosives", 3.0)],
        "outputs": [("arms_munitions", 34.0)],
        "workforce": [("machinists", 240), ("laborers", 360), ("officers", 50)],
        "equipment": [("machinery", 8.0)],
        "unlocked_by": "rifled_muskets",
    },
    {
        "key": "guild_crafts",
        "name": "Guild Crafts",
        "inputs": [("cloth", 6.0), ("timber", 4.0), ("precious_metals", 1.0)],
        "outputs": [("fine_goods", 15.0)],
        "workforce": [("artisans", 600), ("clerks", 60)],
        "equipment": [("timber", 2.0)],
    },
    {
        "key": "wooden_slips",
        "name": "Wooden Slipways",
        "inputs": [
            ("timber", 6.0),
            ("iron", 2.0),
            ("cloth", 2.0),
            ("naval_stores", 2.0),
            ("artillery", 0.5),
        ],
        "outputs": [],
        "workforce": [("artisans", 100), ("laborers", 140), ("officers", 10)],
        "equipment": [("timber", 10.0), ("iron", 4.0)],
    },
    {
        "key": "steam_dockyard",
        "name": "Steam Dockyard",
        "inputs": [
            ("timber", 5.0),
            ("iron", 5.0),
            ("coal", 4.0),
            ("machinery", 2.0),
            ("artillery", 1.0),
        ],
        "outputs": [],
        "workforce": [("machinists", 60), ("laborers", 120), ("clerks", 20), ("officers", 10)],
        "equipment": [("machinery", 10.0), ("iron", 10.0)],
        "unlocked_by": "paddle_warships",
    },
    {
        "key": "sail_quays",
        "name": "Sail Quays",
        "inputs": [("timber", 2.0)],
        "outputs": [],
        "workforce": [("laborers", 120), ("clerks", 20)],
        "equipment": [("timber", 6.0)],
    },
    {
        "key": "coaling_wharf",
        "name": "Coaling Wharf",
        "inputs": [("coal", 2.0), ("timber", 2.0)],
        "outputs": [],
        "workforce": [("laborers", 140), ("clerks", 25), ("machinists", 15)],
        "equipment": [("iron", 6.0), ("machinery", 4.0)],
        "unlocked_by": "paddle_warships",
    },
    {
        "key": "classical_academy",
        "name": "Classical Academy",
        "inputs": [("fine_goods", 0.5), ("coal", 1.0)],
        "outputs": [],
        "workforce": [("clerks", 80), ("landowners", 10)],
        "equipment": [("timber", 4.0)],
    },
    {
        "key": "polytechnic_institute",
        "name": "Polytechnic Institute",
        "inputs": [("fine_goods", 1.0), ("coal", 2.0), ("iron", 1.0)],
        "outputs": [],
        "workforce": [("clerks", 100), ("machinists", 25)],
        "equipment": [("machinery", 4.0)],
        "unlocked_by": "central_statistics",
    },
    # --- New agricultural, ranching, fishery & plantation methods ---
    {
        "key": "irrigated_rice",
        "name": "Irrigated Rice Paddies",
        "inputs": [],
        "outputs": [("rice", 58.0)],
        "workforce": [("farmers", 580), ("laborers", 220)],
        "equipment": [],
    },
    {
        "key": "pastoral_herding",
        "name": "Pastoral Herding",
        "inputs": [],
        "outputs": [("livestock", 32.0), ("hides_leather", 14.0)],
        "workforce": [("farmers", 460), ("laborers", 180)],
        "equipment": [],
    },
    {
        "key": "wool_ranching",
        "name": "Wool Shearing Stations",
        "inputs": [],
        "outputs": [("wool", 38.0), ("livestock", 12.0)],
        "workforce": [("farmers", 420), ("laborers", 200)],
        "equipment": [],
    },
    {
        "key": "coastal_fishing",
        "name": "Coastal & Deep-Sea Fisheries",
        "inputs": [("timber", 3.0), ("salt", 4.0)],
        "outputs": [("fish", 52.0)],
        "workforce": [("laborers", 540), ("artisans", 80)],
        "equipment": [("naval_stores", 2.0)],
    },
    {
        "key": "cane_sugar_estate",
        "name": "Cane & Beet Sugar Estate",
        "inputs": [("timber", 4.0)],
        "outputs": [("sugar", 44.0)],
        "workforce": [("laborers", 640), ("farmers", 120)],
        "equipment": [("iron", 2.0)],
    },
    {
        "key": "tea_cultivation",
        "name": "Tea Cultivation",
        "inputs": [],
        "outputs": [("tea", 26.0)],
        "workforce": [("farmers", 480), ("laborers", 260)],
        "equipment": [],
    },
    {
        "key": "coffee_harvest",
        "name": "Coffee Harvest",
        "inputs": [],
        "outputs": [("coffee", 28.0)],
        "workforce": [("laborers", 520), ("farmers", 180)],
        "equipment": [],
    },
    {
        "key": "tobacco_curing",
        "name": "Tobacco Curing",
        "inputs": [("timber", 2.0)],
        "outputs": [("tobacco", 32.0)],
        "workforce": [("laborers", 500), ("farmers", 180)],
        "equipment": [],
    },
    {
        "key": "traditional_vintners",
        "name": "Traditional Vintners",
        "inputs": [("timber", 3.0), ("glass_ceramics", 2.0)],
        "outputs": [("wine_spirits", 32.0)],
        "workforce": [("farmers", 400), ("artisans", 220)],
        "equipment": [("timber", 3.0)],
    },
    {
        "key": "grain_distilling",
        "name": "Grain & Rum Distilling",
        "inputs": [("grain", 14.0), ("sugar", 6.0), ("coal", 4.0)],
        "outputs": [("wine_spirits", 36.0)],
        "workforce": [("laborers", 420), ("artisans", 180)],
        "equipment": [("copper", 2.0)],
    },
    {
        "key": "sericulture",
        "name": "Mulberry Sericulture",
        "inputs": [],
        "outputs": [("silk", 20.0)],
        "workforce": [("farmers", 440), ("artisans", 180)],
        "equipment": [],
    },
    {
        "key": "bast_fiber_farming",
        "name": "Flax, Hemp & Jute Retting",
        "inputs": [],
        "outputs": [("flax_hemp", 48.0)],
        "workforce": [("farmers", 480), ("laborers", 200)],
        "equipment": [],
    },
    {
        "key": "indigo_vats",
        "name": "Indigo & Madder Vats",
        "inputs": [],
        "outputs": [("dyes_indigo", 26.0)],
        "workforce": [("laborers", 540), ("farmers", 140)],
        "equipment": [],
    },
    {
        "key": "palm_oil_pressing",
        "name": "Palm & Vegetable Oil Pressing",
        "inputs": [],
        "outputs": [("palm_oil", 40.0)],
        "workforce": [("laborers", 560), ("farmers", 120)],
        "equipment": [],
    },
    {
        "key": "wild_rubber_tapping",
        "name": "Rubber Tapping",
        "inputs": [],
        "outputs": [("rubber", 22.0)],
        "workforce": [("laborers", 520)],
        "equipment": [],
    },
    {
        "key": "spice_groves",
        "name": "Spice Groves",
        "inputs": [],
        "outputs": [("spices", 20.0)],
        "workforce": [("farmers", 420), ("laborers", 220)],
        "equipment": [],
    },
    {
        "key": "poppy_harvest",
        "name": "Opium Poppy Harvest",
        "inputs": [],
        "outputs": [("opium", 18.0)],
        "workforce": [("farmers", 460), ("laborers", 200)],
        "equipment": [],
    },
    # --- Mining & extraction methods ---
    {
        "key": "open_pit_ore",
        "name": "Open-Pit Iron Mining",
        "inputs": [("timber", 3.0)],
        "outputs": [("iron_ore", 72.0)],
        "workforce": [("laborers", 820)],
        "equipment": [("rolling_stock", 0.5)],
    },
    {
        "key": "deep_shaft_ore",
        "name": "Steam-Drained Ore Shafts",
        "inputs": [("timber", 5.0), ("coal", 5.0), ("explosives", 1.5)],
        "outputs": [("iron_ore", 120.0)],
        "workforce": [("laborers", 860), ("machinists", 100)],
        "equipment": [("machinery", 5.0)],
        "unlocked_by": "steam_engine",
    },
    {
        "key": "copper_mining",
        "name": "Copper Mining & Smelting",
        "inputs": [("coal", 6.0), ("timber", 4.0)],
        "outputs": [("copper", 28.0)],
        "workforce": [("laborers", 720), ("artisans", 100)],
        "equipment": [("iron", 3.0)],
    },
    {
        "key": "tin_lead_mining",
        "name": "Tin & Lead Mining",
        "inputs": [("timber", 4.0), ("coal", 4.0)],
        "outputs": [("tin_lead", 30.0)],
        "workforce": [("laborers", 680), ("artisans", 80)],
        "equipment": [("iron", 3.0)],
    },
    {
        "key": "bullion_mining",
        "name": "Silver & Gold Amalgamation",
        "inputs": [("timber", 5.0), ("iron", 3.0)],
        "outputs": [("precious_metals", 10.0)],
        "workforce": [("laborers", 780), ("artisans", 100)],
        "equipment": [("iron", 4.0)],
    },
    {
        "key": "salt_pans",
        "name": "Salt Pans & Brine Pits",
        "inputs": [("timber", 2.0)],
        "outputs": [("salt", 68.0)],
        "workforce": [("laborers", 660)],
        "equipment": [],
    },
    {
        "key": "nitrate_digging",
        "name": "Sulfur & Saltpeter Digging",
        "inputs": [("timber", 3.0)],
        "outputs": [("sulfur_nitrates", 44.0)],
        "workforce": [("laborers", 720)],
        "equipment": [],
    },
    {
        "key": "hand_dug_wells",
        "name": "Hand-Dug Oil Pits",
        "inputs": [("timber", 4.0)],
        "outputs": [("oil", 32.0)],
        "workforce": [("laborers", 640)],
        "equipment": [],
    },
    {
        "key": "steam_drilling",
        "name": "Steam-Drilled Derricks",
        "inputs": [("iron", 4.0), ("coal", 5.0)],
        "outputs": [("oil", 62.0)],
        "workforce": [("laborers", 580), ("machinists", 100)],
        "equipment": [("machinery", 6.0)],
        "unlocked_by": "steam_engine",
    },
    # --- Processing, chemicals & manufacturing methods ---
    {
        "key": "grain_milling",
        "name": "Flour & Preserved Provisions",
        "inputs": [("grain", 16.0), ("livestock", 6.0), ("salt", 4.0), ("tin_lead", 2.0)],
        "outputs": [("processed_food", 36.0)],
        "workforce": [("laborers", 420), ("artisans", 160)],
        "equipment": [("timber", 3.0)],
    },
    {
        "key": "rice_provisions",
        "name": "Rice & Fish Provisions",
        "inputs": [("rice", 16.0), ("fish", 8.0), ("salt", 4.0)],
        "outputs": [("processed_food", 34.0)],
        "workforce": [("laborers", 440), ("artisans", 140)],
        "equipment": [("timber", 3.0)],
    },
    {
        "key": "crucible_steel",
        "name": "Crucible Steel",
        "inputs": [("iron", 14.0), ("coal", 14.0)],
        "outputs": [("steel", 24.0)],
        "workforce": [("artisans", 320), ("laborers", 520), ("clerks", 40)],
        "equipment": [("iron", 6.0)],
    },
    {
        "key": "bessemer_converter",
        "name": "Bessemer Converter Steel",
        "inputs": [("iron", 22.0), ("coal", 12.0)],
        "outputs": [("steel", 42.0)],
        "workforce": [("laborers", 580), ("machinists", 160), ("clerks", 50)],
        "equipment": [("machinery", 8.0), ("iron", 8.0)],
        "unlocked_by": "bessemer_process",
    },
    {
        "key": "leblanc_soda",
        "name": "Leblanc Alkali & Acids",
        "inputs": [("salt", 12.0), ("sulfur_nitrates", 8.0), ("coal", 10.0)],
        "outputs": [("chemicals", 26.0)],
        "workforce": [("laborers", 500), ("artisans", 140), ("clerks", 40)],
        "equipment": [("iron", 4.0)],
    },
    {
        "key": "nitrate_fertilizer",
        "name": "Nitrate & Guano Fertilizer",
        "inputs": [("sulfur_nitrates", 12.0), ("chemicals", 4.0)],
        "outputs": [("fertilizer", 36.0)],
        "workforce": [("laborers", 480), ("clerks", 30)],
        "equipment": [("iron", 3.0)],
    },
    {
        "key": "black_powder_mill",
        "name": "Powder & Explosives Mill",
        "inputs": [("sulfur_nitrates", 12.0), ("chemicals", 5.0), ("timber", 4.0)],
        "outputs": [("explosives", 22.0)],
        "workforce": [("laborers", 420), ("artisans", 140), ("clerks", 30)],
        "equipment": [("iron", 4.0)],
    },
    {
        "key": "jacquard_silk_looms",
        "name": "Silk Weaving Looms",
        "inputs": [("silk", 12.0), ("dyes_indigo", 2.0)],
        "outputs": [("silk_textiles", 18.0)],
        "workforce": [("artisans", 520), ("laborers", 220)],
        "equipment": [("timber", 4.0)],
    },
    {
        "key": "cabinetmaking",
        "name": "Cabinetmaking & Joinery",
        "inputs": [("timber", 18.0), ("cloth", 3.0), ("tools", 1.5)],
        "outputs": [("furniture", 24.0)],
        "workforce": [("artisans", 520), ("laborers", 240)],
        "equipment": [("timber", 3.0)],
    },
    {
        "key": "rag_paper_mill",
        "name": "Rag & Pulp Paper Mill",
        "inputs": [("timber", 10.0), ("flax_hemp", 8.0), ("chemicals", 3.0)],
        "outputs": [("paper", 30.0)],
        "workforce": [("laborers", 440), ("artisans", 200), ("clerks", 30)],
        "equipment": [("iron", 3.0)],
    },
    {
        "key": "brick_kilns",
        "name": "Brick & Lime Kilns",
        "inputs": [("coal", 8.0), ("timber", 6.0)],
        "outputs": [("brick_cement", 60.0)],
        "workforce": [("laborers", 660)],
        "equipment": [],
    },
    {
        "key": "glass_pottery_works",
        "name": "Glass & Porcelain Works",
        "inputs": [("coal", 10.0), ("chemicals", 4.0), ("tin_lead", 3.0)],
        "outputs": [("glass_ceramics", 26.0)],
        "workforce": [("artisans", 480), ("laborers", 320)],
        "equipment": [("brick_cement", 6.0)],
    },
    {
        "key": "blacksmith_forges",
        "name": "Iron Tool Forges",
        "inputs": [("iron", 10.0), ("timber", 6.0), ("coal", 6.0)],
        "outputs": [("tools", 24.0)],
        "workforce": [("artisans", 460), ("laborers", 320)],
        "equipment": [("iron", 3.0)],
    },
    {
        "key": "steel_toolworks",
        "name": "Steel Hardware Works",
        "inputs": [("steel", 10.0), ("timber", 6.0), ("coal", 8.0), ("rubber", 2.0)],
        "outputs": [("tools", 38.0)],
        "workforce": [("machinists", 200), ("laborers", 420), ("clerks", 40)],
        "equipment": [("machinery", 6.0)],
        "unlocked_by": "steam_engine",
    },
    {
        "key": "cordwainer_tannery",
        "name": "Tannery & Footwear",
        "inputs": [("hides_leather", 14.0), ("timber", 4.0), ("rubber", 1.5)],
        "outputs": [("leather_goods", 22.0)],
        "workforce": [("artisans", 460), ("laborers", 280)],
        "equipment": [("timber", 2.0)],
    },
    {
        "key": "tallow_soap_boiling",
        "name": "Soap, Oil & Candle Works",
        "inputs": [("palm_oil", 10.0), ("chemicals", 4.0), ("oil", 3.0)],
        "outputs": [("soap_candles", 36.0)],
        "workforce": [("laborers", 460), ("artisans", 160)],
        "equipment": [("iron", 2.0)],
    },
    {
        "key": "naval_ropewalk",
        "name": "Ropewalk & Sailcloth Loft",
        "inputs": [("flax_hemp", 14.0), ("timber", 8.0), ("oil", 2.0)],
        "outputs": [("naval_stores", 28.0)],
        "workforce": [("artisans", 380), ("laborers", 360)],
        "equipment": [("timber", 4.0)],
    },
    {
        "key": "cannon_foundry",
        "name": "Ordnance Foundry",
        "inputs": [("iron", 12.0), ("copper", 4.0), ("coal", 8.0), ("explosives", 3.0)],
        "outputs": [("artillery", 12.0)],
        "workforce": [("artisans", 340), ("laborers", 360), ("officers", 40)],
        "equipment": [("iron", 6.0)],
    },
    {
        "key": "locomotive_shops",
        "name": "Locomotive & Wagon Works",
        "inputs": [("steel", 10.0), ("iron", 8.0), ("timber", 10.0), ("machinery", 3.0), ("coal", 8.0)],
        "outputs": [("rolling_stock", 14.0)],
        "workforce": [("machinists", 260), ("laborers", 420), ("clerks", 50)],
        "equipment": [("machinery", 6.0), ("iron", 6.0)],
    },
]

from scripts.earth.era_methods import BUILDING_ERA_METHODS, ERA_METHODS

for _b in BUILDINGS:
    _b["methods"].extend(BUILDING_ERA_METHODS.get(_b["key"], []))
METHODS.extend(ERA_METHODS)

HARVEST_CROPS: list[str] = [
    "grain",
    "rice",
    "raw_cotton",
    "sugar",
    "tea",
    "coffee",
    "tobacco",
    "wool",
    "silk",
    "flax_hemp",
    "dyes_indigo",
    "spices",
    "opium",
]


def reference_wage(prof_key: str) -> float:
    """Mirror `sim::economy::labor::reference_wage` at base prices."""
    prof = next(p for p in PROFESSIONS if p["key"] == prof_key)
    basic = sum(GOOD_PRICE[g] * a for g, a in prof["basic_needs"])
    luxury = sum(GOOD_PRICE[g] * a for g, a in prof["luxury_needs"])
    # workforce_share = 0.12 (locked in economy.ron)
    return (basic + luxury) / 1000.0 / 0.12


def validate_economy_defs() -> None:
    """Verify all 50 goods are produced & consumed and every productive method is solvent."""
    good_keys = {g[0] for g in GOODS}
    produced: set[str] = set()
    consumed: set[str] = set()

    for prof in PROFESSIONS:
        for g, _ in prof["basic_needs"] + prof["luxury_needs"]:
            assert g in good_keys, f"Unknown good {g} in profession {prof['key']}"
            consumed.add(g)

    method_map = {m["key"]: m for m in METHODS}
    for b in BUILDINGS:
        for g, _ in b["cost"]:
            assert g in good_keys, f"Unknown good {g} in building {b['key']}"
            consumed.add(g)
        for mk in b["methods"]:
            assert mk in method_map, f"Unknown method {mk} in building {b['key']}"

    for m in METHODS:
        in_cost = sum(GOOD_PRICE[g] * a for g, a in m["inputs"])
        out_val = sum(GOOD_PRICE[g] * a for g, a in m["outputs"])
        wages = sum(reference_wage(p) * w for p, w in m["workforce"])
        for g, _ in m["inputs"] + m["equipment"]:
            assert g in good_keys, f"Unknown input/equip {g} in {m['key']}"
            consumed.add(g)
        for g, _ in m["outputs"]:
            assert g in good_keys, f"Unknown output {g} in {m['key']}"
            produced.add(g)
        if m["outputs"]:
            va = out_val - in_cost
            ratio = va / max(wages, 1.0)
            assert ratio >= 0.60, (
                f"Method {m['key']} has low VA/wage ratio at base prices: "
                f"out={out_val:.1f}, in={in_cost:.1f}, VA={va:.1f}, wages={wages:.1f}, ratio={ratio:.2f}"
            )

    # arms_munitions is consumed by armies, fleets, and components (military.ron / components.ron).
    consumed.add("arms_munitions")
    missing_prod = good_keys - produced
    missing_cons = good_keys - consumed
    assert not missing_prod, f"Unproduced goods: {sorted(missing_prod)}"
    assert not missing_cons, f"Unconsumed goods: {sorted(missing_cons)}"


def format_amounts(items: list[tuple[str, float]]) -> str:
    if not items:
        return "[]"
    inner = ", ".join(f'(good: "{g}", amount: {a:.2f})' for g, a in items)
    return f"[{inner}]"


def render_goods_ron() -> str:
    lines = [
        "// Full 1836-1914 Earth — Trade goods (50).",
        "// Prices are pounds sterling per unit; weights are metric tons per unit.",
        "[",
    ]
    for key, name, price, tons in GOODS:
        lines.append(
            f'    (key: "{key}", name: "{name}", base_price: {price:.1f}, tons_per_unit: {tons:.2f}),'
        )
    lines.append("]")
    return "\n".join(lines) + "\n"


def render_buildings_ron() -> str:
    lines = ["// Full 1836-1914 Earth — Building types.", "["]
    for b in BUILDINGS:
        methods = ", ".join(f'"{m}"' for m in b["methods"])
        lines.append("    (")
        lines.append(f'        key: "{b["key"]}",')
        lines.append(f'        name: "{b["name"]}",')
        lines.append(f'        construction_cost: {format_amounts(b["cost"])},')
        lines.append(f'        construction_days: {b["days"]},')
        lines.append(f"        methods: [{methods}],")
        lines.append("    ),")
    lines.append("]")
    return "\n".join(lines) + "\n"


def render_methods_ron() -> str:
    lines = [
        "// Full 1836-1914 Earth — Production methods.",
        "// Quantities are per building level per week; equipment is installed per level to switch.",
        "[",
    ]
    for m in METHODS:
        wf = ", ".join(f'(profession: "{p}", workers: {w})' for p, w in m["workforce"])
        lines.append("    (")
        lines.append(f'        key: "{m["key"]}",')
        lines.append(f'        name: "{m["name"]}",')
        lines.append(f'        inputs: {format_amounts(m["inputs"])},')
        lines.append(f'        outputs: {format_amounts(m["outputs"])},')
        lines.append(f"        workforce: [{wf}],")
        lines.append(f'        equipment: {format_amounts(m["equipment"])},')
        if "unlocked_by" in m:
            lines.append(f'        unlocked_by: "{m["unlocked_by"]}",')
        lines.append("    ),")
    lines.append("]")
    return "\n".join(lines) + "\n"


def render_professions_ron() -> str:
    lines = [
        "// Full 1836-1914 Earth — Professions (8 locked by ADR-058).",
        "// Basic and luxury needs are per 1,000 people per week.",
        "[",
    ]
    for p in PROFESSIONS:
        lines.append("    (")
        lines.append(f'        key: "{p["key"]}",')
        lines.append(f'        name: "{p["name"]}",')
        lines.append(f'        basic_needs: {format_amounts(p["basic_needs"])},')
        lines.append(f'        luxury_needs: {format_amounts(p["luxury_needs"])},')
        lines.append("    ),")
    lines.append("]")
    return "\n".join(lines) + "\n"


def render_economy_ron() -> str:
    crops = ", ".join(f'"{c}"' for c in HARVEST_CROPS)
    return f"""// The numbers behind the economy's rules. Locked ADR-006 constants preserved.
(
    market: (
        // Locked by ADR-006: target = base * (1 + swing * ratio), price += speed * (target - price).
        price_swing: 0.75,
        price_speed: 0.5,
    ),
    industry: (
        throughput_per_level: 0.02,
        throughput_bonus_max: 0.3,
        // Locked by ADR-006.
        wear_per_month: 0.02,
        input_weeks: 2.0,
        storage_weeks: 1.25,
        hiring_speed: 0.5,
        working_capital_weeks: 12.0,
        dividend_share: 0.20,
    ),
    labor: (
        workforce_share: 0.12,
        wage_swing: 0.5,
        wage_speed: 0.1,
    ),
    population: (
        savings_weeks: 4.0,
        luxury_spending: 0.25,
        luxury_baskets_max: 15.0,
        births_per_year: 0.035,
        deaths_per_year: 0.022,
        hunger_deaths_per_year: 0.03,
        migration_per_month: 0.02,
        owners: ["capitalists", "landowners"],
    ),
    harvest: (
        spread: 0.2,
        crops: [{crops}],
    ),
    freight: (
        // Locked by ADR-006: above 90% load, cost * (1 + 2 * (load - 0.9) / 0.1).
        free_load: 0.9,
        full_surcharge: 2.0,
        // Stores open with what this is above one week (ADR-091).
        stock_weeks: 1.75,
        smallest_shipment: 0.1,
        starting_tariff: 0.1,
        link_upgrade_days: 90,
        berths: [(building: "port", tons_per_level: 800.0)],
    ),
)
"""
