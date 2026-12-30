"""2,500 named 1836 Earth nodes across 12 regions with realistic lat/lon, resources, and bondage."""

from __future__ import annotations

import hashlib
import math
from dataclasses import dataclass, field


@dataclass
class NodeSpec:
    key: str
    name: str
    region: str
    owner: str | None  # Country key or None for Control::Frontier
    lat: float
    lon: float
    is_port: bool = False
    is_canal: bool = False
    is_rail: bool = False
    urban_weight: float = 1.0
    tier: int = 2  # 0 = capital/mega-hub, 1 = regional hub/port, 2 = district/town
    resources: tuple[str, ...] = ()
    slavery_share: float = 0.0
    arable_headroom: float = 1.10
    is_colony: bool = False


@dataclass
class Zone:
    """A historical province/theater centered on a real anchor city with `count` total nodes."""

    anchor_key: str
    anchor_name: str
    region: str
    owner: str | None
    lat: float
    lon: float
    count: int
    lat_span: float
    lon_span: float
    is_port: bool = False
    is_canal: bool = False
    is_rail: bool = False
    urban_weight: float = 3.0
    resources: tuple[str, ...] = ()
    slavery_share: float = 0.0
    arable_headroom: float = 1.10
    is_colony: bool = False
    subnames: tuple[str, ...] = ()
    port_sub_fraction: float = 0.15


def _det_float(seed_str: str) -> float:
    digest = hashlib.blake2b(seed_str.encode("utf-8"), digest_size=8).digest()
    return int.from_bytes(digest, "big") / float(1 << 64)


# 12 Regions totaling EXACTLY 2,500 nodes:
# 1. Western Europe (380)  2. Central/N Europe (340)  3. E Europe/Russia (280)
# 4. Ottoman/MENA (210)    5. South Asia (250)        6. East Asia (310)
# 7. SE Asia (130)         8. North America (270)     9. South America (150)
# 10. Sub-Saharan Africa (110) 11. Central Asia (35)  12. Oceania/Pacific (35)
ZONES: list[Zone] = [
    # === 1. BRITISH ISLES & WESTERN EUROPE (380 nodes) ===
    # Britain metropole (94)
    Zone("london", "London", "west_europe", "britain", 51.5, -0.1, 20, 1.2, 2.0, True, True, True, 9.0, ("grain", "brick_cement", "fish"), 0.0, 1.05, False, ("Thames Valley", "Kent", "Sussex", "Surrey", "Essex", "Hertford", "Berkshire", "Buckingham", "Oxford", "Bedford", "Cambridge", "Suffolk", "Norfolk", "Hampshire", "Wiltshire", "Dorset", "Somerset", "Portsmouth", "Southampton")),
    Zone("manchester", "Manchester", "west_europe", "britain", 53.5, -2.2, 12, 0.9, 1.4, False, True, True, 6.0, ("coal", "iron_ore", "wool"), 0.0, 1.05, False, ("Salford", "Bolton", "Oldham", "Rochdale", "Blackburn", "Preston", "Burnley", "Stockport", "Bury", "Halifax", "Huddersfield")),
    Zone("liverpool", "Liverpool", "west_europe", "britain", 53.4, -3.0, 8, 0.8, 1.0, True, True, True, 5.5, ("salt", "fish", "grain"), 0.0, 1.05, False, ("Birkenhead", "Chester", "St Helens", "Warrington", "Runcorn", "Lancaster", "Barrow")),
    Zone("wigan", "Wigan", "west_europe", "britain", 53.55, -2.63, 6, 0.6, 0.9, False, True, True, 3.8, ("coal", "iron_ore"), 0.0, 1.05, False, ("Leigh", "Chorley", "Ormskirk", "Skelmersdale", "Ashton")),
    Zone("birmingham", "Birmingham", "west_europe", "britain", 52.5, -1.9, 14, 1.1, 1.6, False, True, True, 5.5, ("coal", "iron_ore", "brick_cement"), 0.0, 1.05, False, ("Wolverhampton", "Coventry", "Derby", "Nottingham", "Leicester", "Stafford", "Stoke", "Shrewsbury", "Worcester", "Hereford", "Warwick", "Northampton", "Lincoln")),
    Zone("bristol", "Bristol", "west_europe", "britain", 51.45, -2.6, 10, 1.2, 1.8, True, True, False, 4.2, ("copper", "tin_lead", "wool", "coal"), 0.0, 1.06, False, ("Cardiff", "Swansea", "Merthyr", "Exeter", "Plymouth", "Falmouth", "Truro", "Bath", "Gloucester")),
    Zone("newcastle", "Newcastle", "west_europe", "britain", 54.97, -1.6, 10, 1.2, 1.5, True, True, True, 4.5, ("coal", "iron_ore", "tin_lead", "fish"), 0.0, 1.06, False, ("Sunderland", "Durham", "Darlington", "Middlesbrough", "York", "Leeds", "Sheffield", "Hull", "Carlisle")),
    Zone("glasgow", "Glasgow", "west_europe", "britain", 55.86, -4.25, 10, 1.8, 2.2, True, True, True, 5.0, ("coal", "iron_ore", "wool", "fish", "timber"), 0.0, 1.08, False, ("Edinburgh", "Leith", "Dundee", "Aberdeen", "Paisley", "Greenock", "Ayr", "Stirling", "Inverness")),
    Zone("dublin", "Dublin", "west_europe", "britain", 53.35, -6.26, 14, 2.2, 2.6, True, True, False, 4.2, ("grain", "livestock", "flax_hemp", "fish"), 0.0, 1.05, False, ("Belfast", "Cork", "Limerick", "Galway", "Waterford", "Derry", "Sligo", "Kilkenny", "Wexford", "Drogheda", "Armagh", "Kerry", "Mayo")),
    # France metropole (131)
    Zone("paris", "Paris", "west_europe", "france", 48.85, 2.35, 25, 1.6, 2.5, False, True, False, 8.5, ("grain", "wine_spirits", "brick_cement"), 0.0, 1.06, False, ("Versailles", "Rouen", "Orleans", "Chartres", "Reims", "Troyes", "Amiens", "Beauvais", "Sens", "Meaux", "Evreux", "Blois", "Tours", "Le Mans", "Alencon", "Auxerre", "Chalon", "Soissons", "Laon", "Compiegne", "Fontainebleau", "Melun", "Rambouillet", "Dreux")),
    Zone("le_havre", "Le Havre", "west_europe", "france", 49.49, 0.11, 17, 1.4, 2.5, True, True, False, 4.5, ("timber", "fish", "grain", "livestock"), 0.0, 1.08, False, ("Caen", "Cherbourg", "Brest", "Rennes", "Nantes", "St Malo", "Lorient", "Quimper", "Dieppe", "Vannes", "St Brieuc", "Laval", "Angers", "St Nazaire", "Fecamp", "Granville")),
    Zone("lille", "Lille", "west_europe", "france", 50.63, 3.06, 16, 1.2, 2.2, False, True, False, 5.0, ("coal", "iron_ore", "flax_hemp", "sugar"), 0.0, 1.06, False, ("Dunkirk", "Calais", "Arras", "Valenciennes", "Douai", "Cambrai", "St Quentin", "Metz", "Nancy", "Strasbourg", "Mulhouse", "Colmar", "Verdun", "Sedan", "Epinal")),
    Zone("lyon", "Lyon", "west_europe", "france", 45.76, 4.83, 22, 2.0, 2.8, False, True, True, 5.5, ("silk", "coal", "wine_spirits", "iron_ore"), 0.0, 1.08, False, ("St Etienne", "Grenoble", "Dijon", "Besancon", "Clermont", "Valence", "Chambery", "Macon", "Roanne", "Vienne", "Bourg", "Nevers", "Moulins", "Bourges", "Limoges", "Le Puy", "Annecy", "Belfort", "Lons", "Chalon Sur Saone", "Autun")),
    Zone("marseille", "Marseille", "west_europe", "france", 43.3, 5.37, 20, 1.6, 3.0, True, True, False, 5.2, ("wine_spirits", "silk", "salt", "fish", "oil"), 0.0, 1.08, False, ("Toulon", "Nice", "Avignon", "Montpellier", "Nimes", "Perpignan", "Aix", "Arles", "Sete", "Beziers", "Narbonne", "Cannes", "Gap", "Digne", "Ajaccio", "Bastia", "Carcassonne", "Albi", "Rodez")),
    Zone("bordeaux", "Bordeaux", "west_europe", "france", 44.84, -0.58, 21, 2.2, 2.8, True, True, False, 4.8, ("wine_spirits", "timber", "grain", "livestock"), 0.0, 1.08, False, ("Toulouse", "Bayonne", "La Rochelle", "Poitiers", "Pau", "Agen", "Perigueux", "Angouleme", "Niort", "Rochefort", "Montauban", "Tarbes", "Auch", "Cahors", "Brive", "Dax", "Cognac", "Saintes", "Chateauroux", "Guéret")),
    # Belgium & Netherlands & Switzerland (55)
    Zone("brussels", "Brussels", "west_europe", "belgium", 50.85, 4.35, 18, 1.1, 1.8, True, True, True, 5.5, ("coal", "iron_ore", "flax_hemp", "sugar"), 0.0, 1.05, False, ("Antwerp", "Ghent", "Liege", "Charleroi", "Bruges", "Namur", "Mons", "Louvain", "Mechelen", "Ostend", "Tournai", "Verviers", "Kortrijk", "Hasselt", "Arlon", "Dinant", "Ypres")),
    Zone("amsterdam", "Amsterdam", "west_europe", "netherlands", 52.37, 4.9, 19, 1.5, 1.8, True, True, False, 5.5, ("fish", "livestock", "grain", "flax_hemp", "brick_cement"), 0.0, 1.06, False, ("Rotterdam", "The Hague", "Utrecht", "Haarlem", "Leiden", "Groningen", "Maastricht", "Eindhoven", "Arnhem", "Nijmegen", "Breda", "Tilburg", "Dordrecht", "Delft", "Zwolle", "Leeuwarden", "Middelburg", "Alkmaar")),
    Zone("bern", "Bern", "west_europe", "switzerland", 46.95, 7.45, 18, 1.1, 2.0, False, True, False, 3.8, ("livestock", "timber", "silk", "salt"), 0.0, 1.06, False, ("Zurich", "Geneva", "Basel", "Lausanne", "Lucerne", "St Gallen", "Winterthur", "Lugano", "Fribourg", "Neuchatel", "Schaffhausen", "Chur", "Sion", "Aarau", "Solothurn", "Thun", "Bellinzona")),
    # Spain & Portugal metropoles (100)
    Zone("madrid", "Madrid", "west_europe", "spain", 40.42, -3.7, 20, 2.0, 3.0, False, False, False, 5.2, ("wool", "grain", "wine_spirits", "tin_lead"), 0.0, 1.08, False, ("Toledo", "Valladolid", "Salamanca", "Burgos", "Segovia", "Avila", "Cuenca", "Guadalajara", "Soria", "Palencia", "Leon", "Zamora", "Ciudad Real", "Albacete", "Caceres", "Badajoz", "Talavera", "Aranjuez", "Medina del Campo")),
    Zone("barcelona", "Barcelona", "west_europe", "spain", 41.38, 2.17, 20, 2.0, 2.6, True, True, False, 5.0, ("wine_spirits", "silk", "iron_ore", "salt"), 0.0, 1.08, False, ("Valencia", "Zaragoza", "Tarragona", "Girona", "Lleida", "Alicante", "Castellon", "Murcia", "Cartagena", "Palma", "Tortosa", "Reus", "Huesca", "Teruel", "Pamplona", "Logrono", "Elche", "Mahon", "Ibiza")),
    Zone("seville", "Seville", "west_europe", "spain", 37.39, -5.98, 20, 1.6, 3.0, True, True, False, 4.6, ("copper", "tin_lead", "wine_spirits", "grain", "wool"), 0.0, 1.08, False, ("Cadiz", "Malaga", "Granada", "Cordoba", "Almeria", "Huelva", "Jaen", "Jerez", "Algeciras", "Ronda", "Marbella", "Linares", "Ubeda", "Antequera", "Ecija", "Motril", "Lorca", "Tenerife", "Las Palmas")),
    Zone("bilbao", "Bilbao", "west_europe", "spain", 43.26, -2.93, 16, 1.4, 3.2, True, False, False, 4.0, ("iron_ore", "coal", "fish", "timber"), 0.0, 1.08, False, ("San Sebastian", "Santander", "Oviedo", "Gijon", "La Coruna", "Vigo", "Ferrol", "Santiago Compostela", "Lugo", "Ourense", "Pontevedra", "Vitoria", "Aviles", "Laredo", "Castro")),
    Zone("lisbon", "Lisbon", "west_europe", "portugal", 38.72, -9.14, 24, 3.0, 1.6, True, True, False, 4.8, ("wine_spirits", "fish", "salt", "timber", "wool"), 0.0, 1.08, False, ("Porto", "Coimbra", "Braga", "Setubal", "Evora", "Faro", "Aveiro", "Viseu", "Leiria", "Santarem", "Guarda", "Beja", "Castelo Branco", "Viana", "Braganca", "Vila Real", "Portalegre", "Covilha", "Funchal", "Ponta Delgada", "Lagos Algarve", "Tavira", "Elvas")),
    # === 2. CENTRAL & NORTHERN EUROPE (340 nodes) ===
    # Prussia (72)
    Zone("berlin", "Berlin", "central_europe", "prussia", 52.52, 13.4, 18, 1.8, 2.8, False, True, False, 7.0, ("grain", "timber", "brick_cement"), 0.0, 1.08, False, ("Potsdam", "Brandenburg", "Frankfurt Oder", "Magdeburg", "Halle", "Erfurt", "Stettin", "Stralsund", "Greifswald", "Cottbus", "Landsberg", "Stendal", "Halberstadt", "Wittenberg", "Torgau", "Kolberg", "Koslin")),
    Zone("ruhr", "Ruhr", "central_europe", "prussia", 51.45, 7.01, 18, 1.4, 2.0, False, True, False, 5.8, ("coal", "iron_ore", "wool", "wine_spirits"), 0.0, 1.06, False, ("Cologne", "Dusseldorf", "Essen", "Dortmund", "Duisburg", "Bochum", "Elberfeld", "Aachen", "Bonn", "Koblenz", "Trier", "Munster", "Bielefeld", "Paderborn", "Minden", "Krefeld", "Solingen")),
    Zone("breslau", "Breslau", "central_europe", "prussia", 51.11, 17.03, 18, 1.6, 2.8, False, True, False, 4.6, ("coal", "iron_ore", "flax_hemp", "grain"), 0.0, 1.08, False, ("Gleiwitz", "Beuthen", "Oppeln", "Liegnitz", "Gorlitz", "Glatz", "Schweidnitz", "Posen", "Bromberg", "Gnesen", "Lissa", "Kalisz Border", "Ratibor", "Neisse", "Brieg", "Glogau", "Waldenburg")),
    Zone("konigsberg", "Konigsberg", "central_europe", "prussia", 54.71, 20.51, 18, 1.6, 3.0, True, True, False, 4.2, ("grain", "timber", "flax_hemp", "fish"), 0.0, 1.10, False, ("Danzig", "Memel", "Elbing", "Tilsit", "Thorn", "Insterburg", "Allenstein", "Graudenz", "Marienburg", "Braunsberg", "Gumbinnen", "Pillau", "Stolp", "Dirschau", "Marienwerder", "Lauenburg", "Rastenburg")),
    # Other German states (68): Bavaria (26), Hanover & Hansa (24), Saxony (18)
    Zone("munich", "Munich", "central_europe", "bavaria", 48.14, 11.58, 26, 2.2, 3.2, False, True, True, 4.8, ("grain", "timber", "wine_spirits", "salt"), 0.0, 1.08, False, ("Nuremberg", "Furth", "Augsburg", "Regensburg", "Wurzburg", "Bamberg", "Passau", "Bayreuth", "Ingolstadt", "Landshut", "Stuttgart", "Ulm", "Heilbronn", "Karlsruhe", "Mannheim", "Heidelberg", "Freiburg", "Konstanz", "Speyer", "Kaiserslautern", "Aschaffenburg", "Coburg", "Ansbach", "Tubingen", "Pforzheim")),
    Zone("hanover_city", "Hanover", "central_europe", "hanover", 52.37, 9.73, 14, 1.8, 2.4, False, True, False, 4.0, ("grain", "livestock", "tin_lead", "salt"), 0.0, 1.08, False, ("Bremen", "Braunschweig", "Gottingen", "Osnabruck", "Oldenburg", "Emden", "Hildesheim", "Celle", "Luneburg", "Kassel", "Frankfurt Main", "Mainz", "Darmstadt")),
    Zone("hamburg", "Hamburg", "central_europe", "hanover", 53.55, 9.99, 10, 1.0, 1.6, True, True, False, 5.5, ("timber", "fish", "grain"), 0.0, 1.06, False, ("Lubeck", "Rostock", "Schwerin", "Wismar", "Cuxhaven", "Stade", "Harburg", "Bremerhaven", "Wiesbaden")),
    Zone("dresden", "Dresden", "central_europe", "saxony", 51.05, 13.74, 18, 1.1, 2.2, False, True, False, 4.8, ("coal", "copper", "tin_lead", "flax_hemp"), 0.0, 1.06, False, ("Leipzig", "Chemnitz", "Zwickau", "Plauen", "Freiberg", "Meissen", "Bautzen", "Zittau", "Weimar", "Jena", "Gotha", "Eisenach", "Gera", "Altenburg", "Meiningen", "Dessau", "Anhalt")),
    # Austria / Habsburg Empire (92)
    Zone("vienna", "Vienna", "central_europe", "austria", 48.21, 16.37, 22, 1.8, 3.0, False, True, False, 7.2, ("grain", "iron_ore", "timber", "wine_spirits", "salt"), 0.0, 1.08, False, ("Graz", "Linz", "Salzburg", "Innsbruck", "Klagenfurt", "Steyr", "Wiener Neustadt", "St Polten", "Villach", "Bregenz", "Trento", "Bolzano", "Trieste", "Ljubljana", "Maribor", "Fiume", "Pula", "Zadar", "Split", "Dubrovnik", "Kotor")),
    Zone("prague", "Prague", "central_europe", "austria", 50.08, 14.44, 20, 1.5, 3.0, False, True, False, 5.2, ("coal", "iron_ore", "sugar", "flax_hemp"), 0.0, 1.06, False, ("Brno", "Pilsen", "Ostrava", "Olomouc", "Liberec", "Budweis", "Karlsbad", "Pardubice", "Jihlava", "Znojmo", "Teplice", "Usti", "Opava", "Teschen", "Hradec", "Kladno", "Kolin", "Cheb", "Tabor")),
    Zone("budapest", "Budapest", "central_europe", "austria", 47.5, 19.04, 22, 2.2, 3.6, False, True, False, 5.5, ("grain", "livestock", "wine_spirits", "copper", "precious_metals"), 0.0, 1.12, False, ("Pressburg", "Debrecen", "Szeged", "Miskolc", "Pecs", "Gyor", "Kassa", "Temesvar", "Arad", "Nagyvarad", "Kolozsvar", "Hermannstadt", "Brasov", "Zagreb", "Osijek", "Novi Sad", "Subotica", "Szekesfehervar", "Sopron", "Eger", "Banska Bystrica")),
    Zone("krakow", "Krakow", "central_europe", "austria", 50.06, 19.94, 14, 1.5, 3.6, False, True, False, 4.0, ("salt", "oil", "grain", "timber"), 0.0, 1.08, False, ("Lemberg", "Przemysl", "Tarnow", "Rzeszow", "Stanislawow", "Tarnopol", "Czernowitz", "Drohobycz", "Boryslaw", "Brody", "Wieliczka", "Nowy Sacz", "Kolomyia")),
    Zone("milan", "Milan", "central_europe", "austria", 45.46, 9.19, 14, 1.2, 2.6, True, True, False, 5.5, ("silk", "rice", "grain", "wine_spirits"), 0.0, 1.06, False, ("Venice", "Verona", "Brescia", "Bergamo", "Padua", "Vicenza", "Mantua", "Cremona", "Pavia", "Como", "Udine", "Treviso", "Piacenza")),
    # Italian states (60): Piedmont (16), Two Sicilies (22), Papal (11), Tuscany (11)
    Zone("turin", "Turin", "central_europe", "piedmont_sardinia", 45.07, 7.69, 16, 2.0, 1.8, True, True, False, 4.8, ("silk", "wine_spirits", "grain", "iron_ore"), 0.0, 1.06, False, ("Genoa", "Alessandria", "Novara", "Asti", "Cuneo", "Savona", "Vercelli", "Biella", "Aosta", "Sanremo", "Cagliari", "Sassari", "Oristano", "Alghero", "Olbia")),
    Zone("naples", "Naples", "central_europe", "two_sicilies", 40.85, 14.27, 22, 2.8, 3.0, True, False, False, 5.5, ("sulfur_nitrates", "grain", "wine_spirits", "silk", "fish"), 0.0, 1.08, False, ("Palermo", "Messina", "Catania", "Syracuse", "Agrigento", "Trapani", "Bari", "Taranto", "Brindisi", "Lecce", "Foggia", "Salerno", "Reggio Calabria", "Cosenza", "Catanzaro", "Caserta", "L Aquila", "Pescara", "Potenza", "Marsala", "Caltanissetta")),
    Zone("rome", "Rome", "central_europe", "papal_states", 41.9, 12.5, 11, 1.8, 1.8, True, True, False, 4.8, ("grain", "wine_spirits", "wool", "salt"), 0.0, 1.08, False, ("Bologna", "Ancona", "Perugia", "Ferrara", "Ravenna", "Rimini", "Civitavecchia", "Viterbo", "Spoleto", "Pesaro")),
    Zone("florence", "Florence", "central_europe", "tuscany", 43.77, 11.25, 11, 1.4, 1.6, True, True, False, 4.6, ("silk", "wine_spirits", "iron_ore", "grain"), 0.0, 1.06, False, ("Livorno", "Pisa", "Siena", "Lucca", "Arezzo", "Grosseto", "Parma", "Modena", "Reggio Emilia", "Carrara")),
    # Scandinavia (48): Denmark (18), Sweden-Norway (30)
    Zone("copenhagen", "Copenhagen", "central_europe", "denmark", 55.68, 12.57, 18, 2.2, 3.0, True, False, False, 4.8, ("grain", "livestock", "fish"), 0.0, 1.08, False, ("Aarhus", "Odense", "Aalborg", "Kiel", "Flensburg", "Altona", "Schleswig", "Elsinore", "Esbjerg", "Roskilde", "Ribe", "Horsens", "Randers", "Viborg", "Bornholm", "Reykjavik", "Torshavn")),
    Zone("stockholm", "Stockholm", "central_europe", "sweden_norway", 59.33, 18.07, 18, 4.5, 4.5, True, True, False, 4.6, ("iron_ore", "timber", "copper", "fish"), 0.0, 1.12, False, ("Gothenburg", "Malmo", "Uppsala", "Norrkoping", "Karlskrona", "Gefle", "Falun", "Orebro", "Linkoping", "Kalmar", "Sundsvall", "Umea", "Lulea", "Kiruna", "Visby", "Karlstad", "Jonkoping")),
    Zone("christiania", "Christiania", "central_europe", "sweden_norway", 59.91, 10.75, 12, 5.5, 4.5, True, False, False, 3.8, ("timber", "fish", "copper", "iron_ore"), 0.0, 1.12, False, ("Bergen", "Trondheim", "Stavanger", "Drammen", "Kristiansand", "Tromso", "Alesund", "Narvik", "Hammerfest", "Fredrikstad", "Skien")),
    # === 3. EASTERN EUROPE & RUSSIAN EMPIRE (280 nodes, 25 Frontiers) ===
    Zone("st_petersburg", "St. Petersburg", "east_europe", "russia", 59.93, 30.33, 28, 3.2, 5.0, True, True, False, 7.5, ("timber", "flax_hemp", "fish", "grain"), 0.0, 1.12, False, ("Kronstadt", "Novgorod", "Pskov", "Narva", "Reval", "Riga", "Dorpat", "Libau", "Mitau", "Helsinki", "Abo", "Vyborg", "Tampere", "Oulu", "Vaasa", "Petrozavodsk", "Arkhangelsk", "Vologda", "Tver", "Velikiye Luki", "Murmansk", "Kemi", "Kuopio", "Pori", "Cherepovets", "Rybinsk", "Kostroma")),
    Zone("moscow", "Moscow", "east_europe", "russia", 55.75, 37.62, 38, 3.5, 5.5, False, True, False, 7.8, ("flax_hemp", "grain", "timber", "iron_ore"), 0.0, 1.12, False, ("Tula", "Yaroslavl", "Nizhny Novgorod", "Vladimir", "Kaluga", "Ryazan", "Smolensk", "Orel", "Kursk", "Voronezh", "Tambov", "Penza", "Ivanovo", "Kolomna", "Serpukhov", "Bryansk", "Lipetsk", "Yelets", "Murom", "Arzamas", "Saransk", "Viazma", "Rzhev", "Kostroma South", "Kineshma", "Shuya", "Gorky", "Belgorod", "Michurinsk", "Borisoglebsk", "Stary Oskol", "Kaliningrad Steppe", "Torzhok", "Mozhaysk", "Zvenigorod", "Dmitrov", "Klin")),
    Zone("warsaw", "Warsaw", "east_europe", "russia", 52.23, 21.01, 26, 2.5, 4.5, False, True, False, 5.5, ("grain", "coal", "flax_hemp", "timber"), 0.0, 1.08, False, ("Lodz", "Lublin", "Vilna", "Minsk", "Kovno", "Grodno", "Bialystok", "Brest Litovsk", "Radom", "Kielce", "Plock", "Czestochowa", "Kalisz", "Siedlce", "Suwalki", "Vitebsk", "Mogilev", "Gomel", "Bobruisk", "Pinsk", "Daugavpils", "Slutsk", "Baranovichi", "Zamosc", "Lomza")),
    Zone("kiev", "Kiev", "east_europe", "russia", 50.45, 30.52, 34, 2.8, 5.5, False, True, False, 5.8, ("grain", "sugar", "coal", "iron_ore"), 0.0, 1.14, False, ("Kharkov", "Poltava", "Chernigov", "Zhitomir", "Vinnitsa", "Kamenets", "Kremenchug", "Ekaterinoslav", "Yuzovka", "Lugansk", "Sumy", "Kirovograd", "Cherkasy", "Bila Tserkva", "Uman", "Rovno", "Lutsk", "Berdichev", "Nezhin", "Konotop", "Izyum", "Slavyansk", "Kramatorsk", "Krivoi Rog", "Zaporozhye", "Melitopol", "Berdyansk", "Mariupol", "Taganrog", "Rostov Don", "Novocherkassk", "Bakhmut", "Pavlograd")),
    Zone("odessa", "Odessa", "east_europe", "russia", 46.48, 30.72, 20, 2.0, 4.2, True, True, False, 5.2, ("grain", "salt", "wine_spirits", "wool"), 0.0, 1.15, False, ("Sevastopol", "Simferopol", "Kherson", "Nikolayev", "Kishinev", "Tiraspol", "Kerch", "Feodosia", "Yalta", "Izmail", "Bender", "Balti", "Yevpatoria", "Genichesk", "Perekop", "Kakhovka", "Ochakov", "Akkerman", "Anapa")),
    Zone("kazan", "Kazan", "east_europe", "russia", 55.8, 49.12, 30, 3.8, 6.0, False, True, False, 4.8, ("grain", "timber", "hides_leather", "salt"), 0.0, 1.18, False, ("Saratov", "Samara", "Simbirsk", "Astrakhan", "Tsaritsyn", "Ufa", "Orenburg", "Vyatka", "Perm", "Izhevsk", "Syzran", "Balakovo", "Kamyshin", "Uralsk", "Stavropol Volga", "Sterlitamak", "Bugulma", "Chistopol", "Yelabuga", "Sarapul", "Glazov", "Kungur", "Solikamsk", "Buzuluk", "Orsk", "Pugachev", "Volsk", "Engels", "Penza East")),
    Zone("yekaterinburg", "Yekaterinburg", "east_europe", "russia", 56.84, 60.6, 22, 4.0, 5.0, False, True, False, 4.4, ("iron_ore", "copper", "precious_metals", "timber", "coal"), 0.0, 1.25, False, ("Chelyabinsk", "Nizhny Tagil", "Zlatoust", "Magnitogorsk", "Tyumen", "Tobolsk", "Kurgan", "Shadrinsk", "Troitsk", "Miass", "Serov", "Kamensk", "Irbit", "Berezovsky", "Kyshtym", "Lysva", "Chusovoy", "Alapayevsk", "Beloretsk", "Verkhoturye", "Ishim")),
    Zone("tiflis", "Tiflis", "east_europe", "russia", 41.72, 44.78, 22, 2.5, 4.5, True, False, False, 4.4, ("oil", "wine_spirits", "silk", "copper", "wool"), 0.0, 1.12, False, ("Baku", "Yerevan", "Batum", "Poti", "Kutaisi", "Ganja", "Shemakha", "Derbent", "Vladikavkaz", "Grozny", "Stavropol", "Krasnodar", "Novorossiysk", "Sochi", "Sukhumi", "Pyatigorsk", "Mozdok", "Kizlyar", "Nakhichevan", "Shusha", "Alexandropol")),
    Zone("irkutsk", "Irkutsk", "east_europe", "russia", 52.29, 104.3, 35, 6.0, 26.0, False, True, False, 3.2, ("timber", "precious_metals", "coal", "hides_leather"), 0.0, 1.80, False, ("Omsk", "Tomsk", "Krasnoyarsk", "Barnaul", "Semipalatinsk", "Biysk", "Yeniseysk", "Kansk", "Minusinsk", "Chita", "Nerchinsk", "Kyakhta", "Verkhneudinsk", "Yakutsk", "Okhotsk", "Petropavlovsk Kamchatka", "Kolyma", "Bodaybo", "Bratsk", "Achinsk", "Kuznetsk", "Novonikolayevsk", "Tara", "Surgut", "Berezovo", "Turukhansk", "Vilyuysk", "Olekminsk", "Aldan", "Sretensk", "Barguzin", "Kirensk", "Nizhneudinsk", "Khatanga")),
    # Siberian Far East / Amur / Sakhalin Frontiers (25)
    Zone("amur_frontier", "Amur Valley", "east_europe", None, 49.0, 132.0, 25, 7.0, 16.0, True, True, False, 1.2, ("timber", "fish", "precious_metals", "coal"), 0.0, 2.20, True, ("Vladivostok Bay", "Khabarovsk Confluence", "Blagoveshchensk", "Nikolayevsk", "Sakhalin North", "Sakhalin South", "Ussuri Basin", "Bureya Hills", "Zeya Goldfields", "Sikhote Alin", "Magadan Coast", "Anadyr", "Chukotka", "Kuril Chain", "Shantar Isles", "Lower Amur", "Upper Zeya", "Stanovoy Ridge", "Dzhugdzhur", "Koryak Coast", "Tugur Bay", "Ayan Port", "Udskoye", "Biysk Altai")),
    # === 4. BALKANS, OTTOMAN EMPIRE & MENA (210 nodes, 15 Frontiers) ===
    # Greece (9), Serbia (7), Danubian Principalities (14)
    Zone("athens", "Athens", "mena", "greece", 37.98, 23.73, 9, 2.2, 2.4, True, False, False, 3.8, ("wine_spirits", "silk", "fish", "salt"), 0.0, 1.08, False, ("Patras", "Syros", "Nafplio", "Corinth", "Kalamata", "Lamia", "Chalcis", "Missolonghi")),
    Zone("belgrade", "Belgrade", "mena", "serbia", 44.8, 20.46, 7, 1.2, 1.6, False, True, False, 3.4, ("livestock", "grain", "timber", "copper"), 0.0, 1.12, False, ("Kragujevac", "Smederevo", "Sabac", "Uzice", "Valjevo", "Pozarevac")),
    Zone("bucharest", "Bucharest", "mena", "danubian_principalities", 44.43, 26.1, 14, 2.2, 3.0, True, True, False, 4.0, ("grain", "oil", "salt", "timber", "livestock"), 0.0, 1.14, False, ("Iasi", "Galati", "Braila", "Craiova", "Ploiesti", "Pitesti", "Botosani", "Focsani", "Buzau", "Giurgiu", "Turnu Severin", "Bacau", "Barlad")),
    # Ottoman Empire (76)
    Zone("constantinople", "Constantinople", "mena", "ottoman_empire", 41.01, 28.97, 22, 2.2, 4.5, True, False, False, 7.2, ("silk", "grain", "wine_spirits", "coal"), 0.03, 1.10, False, ("Adrianople", "Salonica", "Sofia", "Plovdiv", "Varna", "Burgas", "Ruse", "Skopje", "Bitola", "Ioannina", "Kavala", "Gallipoli", "Bursa", "Izmit", "Tekirdag", "Vidin", "Nis", "Pristina", "Shkoder", "Sarajevo", "Mostar")),
    Zone("smyrna", "Smyrna", "mena", "ottoman_empire", 38.42, 27.14, 20, 2.4, 4.8, True, False, False, 5.2, ("tobacco", "opium", "raw_cotton", "wine_spirits", "wool"), 0.02, 1.10, False, ("Ankara", "Konya", "Antalya", "Aydin", "Manisa", "Denizli", "Kutahya", "Afyon", "Eskisehir", "Balikesir", "Mersin", "Adana", "Kayseri", "Kastamonu", "Sinop", "Zonguldak", "Rhodes", "Crete", "Chios")),
    Zone("trebizond", "Trebizond", "mena", "ottoman_empire", 41.0, 39.72, 14, 2.4, 4.5, True, False, False, 3.8, ("copper", "timber", "tobacco", "livestock"), 0.02, 1.12, False, ("Erzurum", "Samsun", "Sivas", "Diyarbakir", "Van", "Kars", "Malatya", "Elazig", "Gaziantep", "Urfa", "Mardin", "Tokat", "Amasya")),
    Zone("baghdad", "Baghdad", "mena", "ottoman_empire", 33.31, 44.36, 20, 4.5, 5.5, True, True, False, 4.6, ("grain", "wool", "oil", "salt", "spices"), 0.04, 1.15, False, ("Basra", "Mosul", "Kirkuk", "Najaf", "Karbala", "Hillah", "Sulaymaniyah", "Tikrit", "Nasiriyah", "Mecca", "Medina", "Jeddah", "Yanbu", "Tripoli Libya", "Benghazi", "Misrata", "Fezzan", "Kuwait", "Bahrain")),
    # Egypt (28), Persia (24), Morocco (12), Tunisia (7), Oman (12), Arabia/Sahara Frontiers (15)
    Zone("cairo", "Cairo", "mena", "egypt", 30.04, 31.24, 14, 3.0, 2.5, False, True, False, 6.2, ("raw_cotton", "grain", "sugar", "flax_hemp"), 0.04, 1.10, False, ("Alexandria", "Suez", "Damietta", "Rosetta", "Tanta", "Mansoura", "Zagazig", "Faiyum", "Asyut", "Luxor", "Aswan", "Port Said", "Qena")),
    Zone("damascus", "Damascus", "mena", "egypt", 33.51, 36.29, 8, 2.4, 2.4, True, False, False, 4.2, ("silk", "grain", "wool", "tobacco"), 0.03, 1.10, False, ("Aleppo", "Beirut", "Jerusalem", "Jaffa", "Tripoli Levant", "Homs", "Acre")),
    Zone("khartoum", "Khartoum", "mena", "egypt", 15.5, 32.56, 6, 3.5, 3.5, True, True, False, 2.8, ("raw_cotton", "livestock", "precious_metals"), 0.14, 1.25, True, ("Dongola", "Sennar", "Suakin", "Kassala", "El Obeid")),
    Zone("tehran", "Tehran", "mena", "persia", 35.69, 51.39, 24, 5.0, 7.5, True, False, False, 4.8, ("silk", "opium", "wool", "copper", "oil"), 0.02, 1.12, False, ("Tabriz", "Isfahan", "Shiraz", "Mashhad", "Kerman", "Yazd", "Rasht", "Qazvin", "Hamadan", "Kermanshah", "Ahvaz", "Bushehr", "Bandar Abbas", "Qom", "Kashan", "Sari", "Ardabil", "Urmia", "Zahedan", "Birjand", "Dezful", "Abadan", "Nishapur")),
    Zone("fez", "Fez", "mena", "morocco", 34.03, -5.0, 12, 3.0, 3.5, True, False, False, 3.8, ("wool", "hides_leather", "grain", "fish"), 0.04, 1.12, False, ("Marrakech", "Tangier", "Rabat", "Casablanca", "Meknes", "Tetouan", "Mogador", "Agadir", "Oujda", "Larache", "Safi")),
    Zone("tunis", "Tunis", "mena", "tunisia", 36.81, 10.18, 7, 2.2, 1.6, True, False, False, 3.6, ("grain", "wool", "salt", "fish"), 0.03, 1.10, False, ("Sfax", "Sousse", "Bizerte", "Kairouan", "Gabes", "Monastir")),
    Zone("algiers", "Algiers", "mena", "france", 36.75, 3.06, 6, 1.8, 4.5, True, False, False, 3.6, ("grain", "wine_spirits", "iron_ore", "wool"), 0.0, 1.15, True, ("Oran", "Constantine", "Bone", "Tlemcen", "Bejaia")),
    Zone("muscat", "Muscat", "mena", "oman", 23.59, 58.38, 12, 4.0, 4.0, True, False, False, 3.6, ("spices", "coffee", "fish", "salt"), 0.12, 1.15, False, ("Sohar", "Salalah", "Sur", "Nizwa", "Gwadar", "Zanzibar", "Mombasa", "Kilwa", "Lamu", "Pemba", "Bagamoyo")),
    Zone("arabia_frontier", "Najd & Interior Arabia", "mena", None, 24.5, 45.0, 15, 7.0, 9.0, True, False, False, 1.2, ("coffee", "livestock", "salt", "spices"), 0.0, 1.40, True, ("Riyadh", "Diriyah", "Hail", "Buraydah", "Hofuf", "Sanaa", "Aden", "Mocha", "Mukalla", "Dhofar", "Tamanrasset", "Ghadames", "Touggourt", "Laghouat")),
    # === 5. SOUTH ASIA (250 nodes) ===
    # British India / EIC (196)
    Zone("calcutta", "Calcutta", "south_asia", "britain", 22.57, 88.36, 48, 3.5, 5.5, True, True, False, 7.8, ("rice", "flax_hemp", "dyes_indigo", "opium", "tea", "silk", "coal"), 0.0, 1.08, True, ("Dacca", "Patna", "Murshidabad", "Chittagong", "Cuttack", "Burdwan", "Howrah", "Asansol", "Ranchi", "Gaya", "Bhagalpur", "Sylhet", "Guwahati", "Dibrugarh", "Jorhat", "Silchar", "Darjeeling", "Jalpaiguri", "Rajshahi", "Khulna", "Barisal", "Comilla", "Mymensingh", "Puri", "Balasore", "Sambalpur", "Midnapore", "Hooghly", "Nadia", "Jessore", "Purnia", "Muzaffarpur", "Darbhanga", "Monghyr", "Hazaribagh", "Dhanbad", "Jamshedpur", "Cooch Behar", "Rangpur", "Bogra", "Pabna", "Dinajpur", "Noakhali", "Shillong", "Tezpur", "Goalpara", "Cachar")),
    Zone("delhi", "Delhi", "south_asia", "britain", 28.61, 77.21, 46, 3.5, 5.5, False, True, False, 6.8, ("grain", "raw_cotton", "sugar", "dyes_indigo", "opium"), 0.0, 1.08, True, ("Lucknow", "Benares", "Agra", "Allahabad", "Cawnpore", "Meerut", "Bareilly", "Moradabad", "Aligarh", "Gorakhpur", "Faizabad", "Jhansi", "Gwalior", "Jaipur", "Jodhpur", "Udaipur", "Ajmer", "Bikaner", "Kota", "Alwar", "Bharatpur", "Mathura", "Saharanpur", "Dehradun", "Rampur", "Shahjahanpur", "Farrukhabad", "Etawah", "Mirzapur", "Jaunpur", "Azamgarh", "Basti", "Gonda", "Bahraich", "Sitapur", "Hardoi", "Unnao", "Banda", "Hamirpur", "Lalitpur", "Rewa", "Sagar", "Jabalpur", "Bhopal", "Indore")),
    Zone("bombay", "Bombay", "south_asia", "britain", 19.08, 72.88, 44, 4.5, 5.0, True, False, False, 7.0, ("raw_cotton", "opium", "salt", "timber", "spices"), 0.0, 1.10, True, ("Surat", "Ahmedabad", "Poona", "Baroda", "Nagpur", "Sholapur", "Kolhapur", "Satara", "Nasik", "Thane", "Ratnagiri", "Belgaum", "Dharwad", "Hubli", "Bijapur", "Rajkot", "Bhavnagar", "Jamnagar", "Broach", "Nadiad", "Bhuj", "Karachi", "Hyderabad Sindh", "Sukkur", "Shikarpur", "Ujjain", "Ratlam", "Mhow", "Amravati", "Akola", "Wardha", "Aurangabad", "Nanded", "Gulbarga", "Bidar", "Raipur", "Bilaspur", "Khandwa", "Burhanpur", "Dhule", "Jalgaon", "Ahmednagar", "Sangli")),
    Zone("madras", "Madras", "south_asia", "britain", 13.08, 80.27, 46, 5.0, 4.5, True, True, False, 6.6, ("rice", "raw_cotton", "spices", "coffee", "iron_ore", "dyes_indigo"), 0.0, 1.08, True, ("Hyderabad Deccan", "Bangalore", "Mysore", "Madurai", "Trichinopoly", "Tanjore", "Coimbatore", "Salem", "Calicut", "Cochin", "Trivandrum", "Mangalore", "Visakhapatnam", "Masulipatnam", "Guntur", "Nellore", "Cuddalore", "Pondicherry", "Vellore", "Kanchipuram", "Tirunelveli", "Tuticorin", "Nagapattinam", "Kumbakonam", "Erode", "Ootacamund", "Bellary", "Kurnool", "Cuddapah", "Anantapur", "Warangal", "Rajahmundry", "Kakinada", "Vijayawada", "Berhampur", "Secunderabad", "Nizamabad", "Karimnagar", "Shimoga", "Hassan", "Chitradurga", "Kolar", "Quilon", "Alleppey", "Cannanore")),
    Zone("colombo", "Colombo", "south_asia", "britain", 6.93, 79.85, 12, 2.2, 1.6, True, False, False, 4.2, ("spices", "coffee", "tea", "palm_oil"), 0.0, 1.12, True, ("Kandy", "Galle", "Trincomalee", "Jaffna", "Batticaloa", "Matara", "Negombo", "Kurunegala", "Anuradhapura", "Ratnapura", "Badulla")),
    # Sikh Empire (20), Afghanistan (12), Nepal (8), Burma (14)
    Zone("lahore", "Lahore", "south_asia", "sikh_empire", 31.55, 74.35, 20, 2.8, 3.8, False, True, False, 5.2, ("grain", "raw_cotton", "salt", "wool", "silk"), 0.0, 1.12, False, ("Amritsar", "Multan", "Peshawar", "Srinagar", "Rawalpindi", "Sialkot", "Gujranwala", "Ludhiana", "Jullundur", "Patiala", "Ferozepur", "Jhelum", "Attock", "Jammu", "Leh", "Gilgit", "Dera Ismail Khan", "Bahawalpur", "Kasur")),
    Zone("kabul", "Kabul", "south_asia", "afghanistan", 34.53, 69.17, 12, 3.2, 5.0, False, False, False, 3.8, ("wool", "hides_leather", "opium", "copper"), 0.03, 1.15, False, ("Kandahar", "Herat", "Mazar i Sharif", "Jalalabad", "Ghazni", "Kunduz", "Balkh", "Bamyan", "Farah", "Badakhshan", "Quetta")),
    Zone("kathmandu", "Kathmandu", "south_asia", "nepal", 27.71, 85.32, 8, 1.4, 3.5, False, False, False, 3.2, ("rice", "timber", "wool", "grain"), 0.0, 1.10, False, ("Patan", "Bhaktapur", "Pokhara", "Biratnagar", "Janakpur", "Nepalgunj", "Gorkha")),
    Zone("ava", "Ava", "south_asia", "burma", 21.85, 95.98, 14, 5.5, 3.5, True, True, False, 4.0, ("rice", "timber", "oil", "tin_lead", "precious_metals"), 0.08, 1.16, False, ("Rangoon", "Pegu", "Moulmein", "Bassein", "Prome", "Bhamo", "Toungoo", "Akyab", "Tavoy", "Mergui", "Myitkyina", "Lashio", "Taunggyi")),
    # === 6. EAST ASIA (310 nodes, 10 Frontiers) ===
    # Qing China (230)
    Zone("beijing", "Beijing", "east_asia", "qing_china", 39.9, 116.4, 38, 4.0, 5.5, True, True, False, 8.5, ("grain", "coal", "iron_ore", "salt", "raw_cotton"), 0.0, 1.06, False, ("Tianjin", "Baoding", "Tangshan", "Jinan", "Qingdao", "Yantai", "Taiyuan", "Datong", "Kaifeng", "Zhengzhou", "Luoyang", "Shijiazhuang", "Handan", "Xingtai", "Cangzhou", "Chengde", "Zhangjiakou", "Shanhaiguan", "Jining", "Weifang", "Zibo", "Linyi", "Dezhou", "Anyang", "Xinxiang", "Nanyang", "Xuchang", "Linfen", "Changzhi", "Pingyao", "Qinhuangdao", "Weihai", "Tengzhou", "Heze", "Shangqiu", "Zhoukou", "Zhumadian")),
    Zone("shanghai", "Shanghai", "east_asia", "qing_china", 31.23, 121.47, 46, 3.5, 5.5, True, True, False, 8.5, ("rice", "silk", "tea", "raw_cotton", "salt"), 0.0, 1.05, False, ("Nanjing", "Suzhou", "Hangzhou", "Ningbo", "Yangzhou", "Wuxi", "Changzhou", "Zhenjiang", "Nantong", "Xuzhou", "Hefei", "Wuhu", "Anqing", "Shaoxing", "Jiaxing", "Huzhou", "Wenzhou", "Taizhou", "Jinhua", "Nanchang", "Jingdezhen", "Jiujiang", "Ganzhou", "Huaian", "Yancheng", "Lianyungang", "Bengbu", "Fuyang", "Huainan", "Maanshan", "Huangshan", "Quzhou", "Lishui", "Shangrao", "Fuzhou Jiangxi", "Jian", "Pingxiang", "Yichun", "Songjiang", "Kunshan", "Changshu", "Taicang", "Yixing", "Danyang", "Chuzhou")),
    Zone("canton", "Canton", "east_asia", "qing_china", 23.13, 113.26, 40, 3.8, 6.0, True, True, False, 7.8, ("tea", "silk", "rice", "sugar", "tin_lead", "spices"), 0.0, 1.06, False, ("Foshan", "Swatow", "Amoy", "Fuzhou", "Quanzhou", "Zhangzhou", "Macau Gate", "Hong Kong", "Zhanjiang", "Zhaoqing", "Shaoguan", "Huizhou", "Meizhou", "Nanning", "Guilin", "Liuzhou", "Wuzhou", "Beihai", "Haikou", "Taipei", "Tainan", "Keelung", "Kaohsiung", "Putian", "Nanping", "Longyan", "Sanming", "Chaozhou", "Jieyang", "Jiangmen", "Maoming", "Yulin", "Baise", "Qinzhou", "Hezhou", "Sanya", "Taichung", "Changhua", "Danshui")),
    Zone("wuhan", "Wuhan", "east_asia", "qing_china", 30.59, 114.31, 36, 3.5, 5.5, False, True, False, 6.8, ("rice", "tea", "iron_ore", "coal", "raw_cotton"), 0.0, 1.06, False, ("Changsha", "Yueyang", "Xiangtan", "Hengyang", "Changde", "Yichang", "Xiangyang", "Jingzhou", "Huangshi", "Shiyan", "Xiaogan", "Xianning", "Enshi", "Shaoyang", "Yongzhou", "Chenzhou", "Huaihua", "Loudi", "Yiyang", "Zhuzhou", "Hanyang", "Wuchang", "Hankou", "Ezhou", "Huanggang", "Suizhou", "Jingmen", "Xinyang", "Luohe", "Pingdingshan", "Sanmenxia", "Hanzhong", "Ankang", "Nanzheng", "Zunyi")),
    Zone("chengdu", "Chengdu", "east_asia", "qing_china", 30.57, 104.07, 36, 4.8, 6.5, False, True, False, 6.2, ("rice", "silk", "salt", "tea", "copper", "tin_lead"), 0.0, 1.08, False, ("Chongqing", "Kunming", "Guiyang", "Dali", "Leshan", "Luzhou", "Yibin", "Nanchong", "Mianyang", "Zigong", "Neijiang", "Dazhou", "Wanzhou", "Fuling", "Xichang", "Kangding", "Qujing", "Yuxi", "Gejiu", "Tengchong", "Puer", "Anshun", "Kaili", "Bijie", "Tongren", "Xian", "Baoji", "Xianyang", "Weinan", "Yanan", "Lanzhou", "Tianshui", "Wuwei", "Zhangye", "Xining")),
    Zone("mukden", "Mukden", "east_asia", "qing_china", 41.8, 123.43, 34, 6.5, 16.0, True, True, False, 4.4, ("grain", "coal", "iron_ore", "timber", "livestock"), 0.0, 1.25, False, ("Newchwang", "Port Arthur", "Andong", "Jilin", "Changchun", "Harbin", "Qiqihar", "Jinzhou", "Fushun", "Anshan", "Liaoyang", "Chifeng", "Hohhot", "Baotou", "Urga", "Uliastai", "Kobdo", "Urumqi", "Kashgar", "Yarkand", "Khotan", "Turfan", "Hami", "Aksu", "Ili", "Lhasa", "Shigatse", "Chamdo", "Gyangtse", "Aigun", "Ningguta", "Hunchun", "Tieling")),
    # Tokugawa Japan (48)
    Zone("edo", "Edo", "east_asia", "japan", 35.68, 139.69, 26, 4.5, 4.5, True, False, False, 7.6, ("rice", "silk", "tea", "copper", "fish"), 0.0, 1.06, False, ("Yokohama", "Sendai", "Niigata", "Nagoya", "Shizuoka", "Mito", "Utsunomiya", "Maebashi", "Takasaki", "Kofu", "Nagano", "Matsumoto", "Kanazawa", "Toyama", "Fukui", "Morioka", "Akita", "Aomori", "Yamagata", "Fukushima", "Aizu", "Chiba", "Odawara", "Gifu", "Tsu")),
    Zone("osaka", "Osaka", "east_asia", "japan", 34.69, 135.5, 22, 3.8, 5.2, True, True, False, 7.0, ("rice", "raw_cotton", "silk", "coal", "copper", "fish"), 0.0, 1.06, False, ("Kyoto", "Kobe", "Hiroshima", "Nagasaki", "Fukuoka", "Kagoshima", "Kumamoto", "Sakai", "Nara", "Wakayama", "Himeji", "Okayama", "Shimonoseki", "Matsue", "Tottori", "Takamatsu", "Matsuyama", "Kochi", "Tokushima", "Oita", "Saga")),
    # Joseon Korea (22)
    Zone("hanseong", "Hanseong", "east_asia", "korea", 37.57, 126.98, 22, 4.2, 3.0, True, True, False, 5.0, ("rice", "grain", "iron_ore", "coal", "fish", "silk"), 0.16, 1.08, False, ("Incheon", "Busan", "Pyongyang", "Kaesong", "Daegu", "Gwangju", "Jeonju", "Wonsan", "Hamhung", "Chongjin", "Sinuiju", "Suwon", "Chuncheon", "Gangneung", "Cheongju", "Daejeon", "Andong Korea", "Gyeongju", "Jinju", "Mokpo", "Jeju")),
    # Hokkaido / Ryukyu / Ezo Frontier (10)
    Zone("ezo_frontier", "Ezo & Northern Isles", "east_asia", None, 43.2, 143.0, 10, 3.0, 4.5, True, False, False, 1.2, ("fish", "timber", "coal"), 0.0, 2.00, True, ("Hakodate", "Matsumae", "Sapporo Plain", "Otaru", "Kushiro", "Nemuro", "Asahikawa", "Wakkanai", "Naha Ryukyu")),
    # === 7. SOUTHEAST ASIA (130 nodes, 25 Frontiers) ===
    # Dutch East Indies (40)
    Zone("batavia", "Batavia", "se_asia", "netherlands", -6.2, 106.85, 40, 5.5, 16.0, True, False, False, 5.8, ("rice", "sugar", "coffee", "spices", "tin_lead", "oil", "rubber"), 0.04, 1.15, True, ("Surabaya", "Semarang", "Yogyakarta", "Surakarta", "Bandung", "Cirebon", "Banten", "Malang", "Kediri", "Madiun", "Pekalongan", "Tegal", "Banyuwangi", "Madura", "Bali", "Lombok", "Palembang", "Padang", "Bengkulu", "Lampung", "Jambi", "Bangka", "Belitung", "Medan", "Aceh", "Makassar", "Manado", "Ambon", "Ternate", "Banda Islands", "Kupang", "Banjarmasin", "Pontianak", "Samarinda", "Riouw", "Sumbawa", "Flores", "Seram", "Buru")),
    # Siam (18), Dai Nam (22), Spanish Philippines (18), British Malaya (7)
    Zone("bangkok", "Bangkok", "se_asia", "siam", 13.76, 100.5, 18, 5.5, 4.5, True, True, False, 4.8, ("rice", "timber", "sugar", "tin_lead", "spices"), 0.20, 1.18, False, ("Ayutthaya", "Chiang Mai", "Korat", "Phuket", "Songkhla", "Chanthaburi", "Nakhon Si Thammarat", "Phitsanulok", "Lampang", "Ubon", "Ratchaburi", "Phetchaburi", "Luang Prabang", "Vientiane", "Champasak", "Battambang", "Pattani")),
    Zone("hue", "Hue", "se_asia", "dai_nam", 16.46, 107.59, 22, 6.5, 3.8, True, True, False, 4.6, ("rice", "silk", "coal", "spices", "fish"), 0.0, 1.12, False, ("Hanoi", "Saigon", "Haiphong", "Da Nang", "Nam Dinh", "Vinh", "Quy Nhon", "Nha Trang", "Can Tho", "My Tho", "Bien Hoa", "Ha Tien", "Thanh Hoa", "Lang Son", "Lao Cai", "Thai Nguyen", "Hoi An", "Phan Thiet", "Phnom Penh", "Kampot", "Siem Reap")),
    Zone("manila", "Manila", "se_asia", "spain", 14.6, 120.98, 18, 5.5, 4.0, True, False, False, 4.6, ("sugar", "tobacco", "flax_hemp", "rice", "coffee"), 0.0, 1.16, True, ("Cebu", "Iloilo", "Cavite", "Vigan", "Laoag", "Dagupan", "Batangas", "Legazpi", "Naga", "Tacloban", "Bacolod", "Zamboanga", "Cagayan de Oro", "Davao", "Jolo", "Aparri", "Subic")),
    Zone("singapore", "Singapore", "se_asia", "britain", 1.35, 103.82, 7, 3.0, 2.5, True, False, False, 4.5, ("tin_lead", "spices", "palm_oil", "rubber"), 0.0, 1.25, True, ("Malacca", "Penang", "Kuala Lumpur", "Ipoh", "Johor", "Taiping")),
    # Borneo / New Guinea Frontiers (25)
    Zone("borneo_frontier", "Borneo & New Guinea", "se_asia", None, -1.0, 126.0, 25, 7.0, 24.0, True, False, False, 1.2, ("timber", "rubber", "palm_oil", "oil", "spices"), 0.0, 2.00, True, ("Brunei", "Sarawak", "Kuching", "Sandakan", "Jesselton", "Balikpapan", "Tarakan", "Kapuas Interior", "Mahakam", "Barito", "Central Celebes", "Halmahera", "Vogelkop", "Sorong", "Jayapura", "Merauke", "Port Moresby", "Lae", "Madang", "Rabaul", "New Ireland", "Bougainville", "Guadalcanal", "Timor Dili")),
    # === 8. NORTH AMERICA & CARIBBEAN (270 nodes, 65 Frontiers) ===
    # United States (112)
    Zone("new_york", "New York", "north_america", "united_states", 40.71, -74.01, 24, 2.5, 3.5, True, True, True, 7.8, ("grain", "iron_ore", "coal", "timber"), 0.0, 1.25, False, ("Brooklyn", "Albany", "Buffalo", "Rochester", "Syracuse NY", "Utica", "Troy", "Newark", "Trenton", "Jersey City", "Philadelphia", "Pittsburgh", "Harrisburg", "Lancaster PA", "Scranton", "Erie", "Reading", "Wilmington DE", "Allentown", "Binghamton", "Poughkeepsie", "Paterson", "Camden")),
    Zone("boston", "Boston", "north_america", "united_states", 42.36, -71.06, 16, 2.8, 3.2, True, True, True, 6.0, ("timber", "fish", "wool", "grain"), 0.0, 1.20, False, ("Lowell", "Salem MA", "Worcester MA", "Springfield MA", "Providence", "Hartford", "New Haven", "Bridgeport", "Portland ME", "Bangor", "Portsmouth NH", "Concord NH", "Manchester NH", "Burlington VT", "New Bedford")),
    Zone("washington_dc", "Washington D.C.", "north_america", "united_states", 38.91, -77.04, 18, 2.4, 3.2, True, True, True, 5.8, ("tobacco", "grain", "coal", "iron_ore"), 0.34, 1.25, False, ("Baltimore", "Richmond", "Norfolk VA", "Alexandria VA", "Petersburg VA", "Lynchburg", "Fredericksburg", "Charlottesville", "Staunton", "Wheeling", "Charleston WV", "Annapolis", "Cumberland", "Hagerstown", "Dover DE", "Roanoke", "Danville")),
    Zone("charleston", "Charleston", "north_america", "united_states", 32.78, -79.93, 20, 3.2, 4.2, True, True, True, 5.0, ("raw_cotton", "rice", "tobacco", "timber"), 0.46, 1.35, False, ("Savannah", "Columbia SC", "Augusta GA", "Macon GA", "Milledgeville", "Columbus GA", "Wilmington NC", "Raleigh", "Fayetteville", "New Bern", "Charlotte", "Asheville", "Jacksonville", "Tallahassee", "Pensacola", "St Augustine", "Beaufort", "Georgetown SC", "Athens GA")),
    Zone("new_orleans", "New Orleans", "north_america", "united_states", 29.95, -90.07, 18, 3.4, 4.8, True, True, False, 5.8, ("raw_cotton", "sugar", "timber", "tobacco"), 0.44, 1.45, False, ("Mobile", "Natchez", "Vicksburg", "Jackson MS", "Baton Rouge", "Shreveport", "Montgomery", "Tuscaloosa", "Huntsville", "Selma", "Memphis", "Nashville", "Knoxville", "Chattanooga", "Little Rock", "Fort Smith", "Natchitoches")),
    Zone("cincinnati", "Cincinnati", "north_america", "united_states", 39.1, -84.51, 16, 3.6, 5.5, False, True, False, 5.2, ("grain", "livestock", "coal", "timber", "copper"), 0.05, 1.65, False, ("Louisville", "Lexington KY", "St Louis", "Chicago", "Detroit", "Cleveland", "Columbus OH", "Toledo OH", "Dayton", "Indianapolis", "Evansville", "Vincennes", "Milwaukee", "Galena", "Peoria")),
    # British North America / Canada (28)
    Zone("montreal", "Montreal", "north_america", "britain", 45.5, -73.57, 28, 3.5, 9.5, True, True, False, 4.8, ("timber", "grain", "fish", "iron_ore", "coal"), 0.0, 1.85, True, ("Quebec City", "Toronto", "Kingston ON", "Ottawa", "Hamilton ON", "London ON", "Halifax NS", "St John NB", "Fredericton", "Charlottetown", "St Johns NL", "Sydney NS", "Trois Rivieres", "Sherbrooke", "Sorel", "Guelph", "Niagara", "Windsor ON", "Sault Ste Marie", "Thunder Bay", "Yarmouth", "Moncton", "Miramichi", "Gaspe", "Rimouski", "Chicoutimi", "Sudbury")),
    # Mexico (32), Central America (12), Caribbean (21: Spain Cuba/PR 9, Britain BWI 5, France FWI 3, Haiti 4)
    Zone("mexico_city", "Mexico City", "north_america", "mexico", 19.43, -99.13, 32, 7.5, 9.5, True, False, False, 5.8, ("precious_metals", "grain", "livestock", "raw_cotton", "coffee", "sugar"), 0.0, 1.35, False, ("Veracruz", "Guadalajara MX", "Puebla", "Guanajuato", "Zacatecas", "San Luis Potosi", "Oaxaca", "Merida", "Campeche", "Acapulco", "Monterrey", "Saltillo", "Chihuahua", "Durango", "Morelia", "Queretaro", "Toluca", "Jalapa", "Tampico", "Mazatlan", "Hermosillo", "Culiacan", "San Antonio", "Galveston", "Austin", "Santa Fe NM", "Monterey CA", "Los Angeles", "San Diego", "Yerba Buena", "Tepic")),
    Zone("guatemala_city", "Guatemala City", "north_america", "central_america", 14.63, -90.51, 12, 4.0, 5.5, True, False, False, 3.8, ("coffee", "dyes_indigo", "sugar", "timber"), 0.0, 1.30, False, ("San Salvador", "Tegucigalpa", "Comayagua", "Leon NI", "Granada NI", "Managua", "San Jose CR", "Cartago", "Quetzaltenango", "Puerto Barrios", "Belize")),
    Zone("havana", "Havana", "north_america", "spain", 23.11, -82.37, 9, 2.2, 6.5, True, False, False, 5.0, ("sugar", "tobacco", "coffee", "copper"), 0.36, 1.25, True, ("Santiago de Cuba", "Matanzas", "Camaguey", "Trinidad Cuba", "Cienfuegos", "Holguin", "San Juan PR", "Ponce PR")),
    Zone("kingston_jm", "Kingston", "north_america", "britain", 17.97, -76.79, 5, 3.5, 6.0, True, False, False, 3.4, ("sugar", "coffee", "spices", "timber"), 0.0, 1.20, True, ("Bridgetown", "Port of Spain", "Nassau", "Georgetown BG")),
    Zone("fort_de_france", "Martinique", "north_america", "france", 14.61, -61.07, 3, 4.0, 5.0, True, False, False, 3.0, ("sugar", "coffee", "wine_spirits"), 0.65, 1.20, True, ("Guadeloupe", "Cayenne")),
    Zone("port_au_prince", "Port-au-Prince", "north_america", "haiti", 18.54, -72.34, 4, 1.4, 3.2, True, False, False, 3.6, ("coffee", "sugar", "timber"), 0.0, 1.15, False, ("Cap Haitien", "Santo Domingo", "Santiago DR")),
    # North American Western / Arctic Frontiers (65)
    Zone("great_plains", "Great Plains & Rockies", "north_america", None, 41.5, -104.0, 42, 11.0, 18.0, False, True, False, 1.2, ("livestock", "grain", "precious_metals", "timber", "coal"), 0.0, 2.60, True, ("Omaha", "Council Bluffs", "Fort Laramie", "Fort Bent", "Kansas City", "Wichita", "Topeka", "Des Moines", "St Paul", "Duluth", "Fargo", "Bismarck", "Sioux Falls", "Rapid City", "Cheyenne", "Denver", "Pueblo", "Salt Lake", "Ogden", "Boise", "Helena", "Bozeman", "Missoula", "Fort Benton", "Spokane", "Walla Walla", "Fort Vancouver", "Astoria", "Seattle Sound", "Tacoma", "Sacramento Valley", "Redding", "Reno", "Tucson", "El Paso", "Abilene", "Amarillo", "Oklahoma", "Tulsa", "Red River", "Winnipeg")),
    Zone("ruperts_land", "Rupert's Land & Alaska", "north_america", None, 56.0, -112.0, 23, 10.0, 32.0, True, True, False, 1.0, ("timber", "hides_leather", "precious_metals", "fish"), 0.0, 2.20, True, ("York Factory", "Churchill", "Norway House", "Fort Garry", "Edmonton", "Calgary", "Saskatoon", "Regina", "Fort Chipewyan", "Fort Simpson", "Yellowknife", "Dawson", "Whitehorse", "Victoria BC", "New Westminster", "Prince Rupert", "Kamloops", "Sitka", "Kodiak", "Juneau", "Anchorage", "Unalaska")),
    # === 9. SOUTH AMERICA (150 nodes, 35 Frontiers) ===
    # Brazil (38)
    Zone("rio_de_janeiro", "Rio de Janeiro", "south_america", "brazil", -22.91, -43.17, 22, 5.0, 5.5, True, False, False, 6.2, ("coffee", "sugar", "precious_metals", "iron_ore", "raw_cotton"), 0.30, 1.55, False, ("Sao Paulo", "Santos", "Ouro Preto", "Belo Horizonte", "Campinas", "Niteroi", "Campos", "Vitoria ES", "Juiz de Fora", "Diamantina", "Curitiba", "Paranagua", "Porto Alegre", "Rio Grande", "Pelotas", "Desterro", "Goias", "Cuiaba", "Sorocaba", "Ribeirao Preto", "Sao Joao del Rei")),
    Zone("salvador", "Salvador", "south_america", "brazil", -12.97, -38.51, 16, 6.5, 6.5, True, True, False, 5.2, ("sugar", "tobacco", "raw_cotton", "rubber", "timber"), 0.34, 1.45, False, ("Recife", "Olinda", "Fortaleza", "Sao Luis", "Belem", "Maceio", "Natal", "Paraiba", "Aracaju", "Teresina", "Ilheus", "Feira de Santana", "Santarem Para", "Manaus", "Parnaiba")),
    # Argentina (16), Peru-Bolivia (18), Chile (12), New Granada (12), Venezuela (8), Ecuador (5), Paraguay (3), Uruguay (2), Dutch Guiana (1)
    Zone("buenos_aires", "Buenos Aires", "south_america", "argentina", -34.6, -58.38, 16, 6.0, 5.5, True, True, False, 5.2, ("livestock", "hides_leather", "wool", "grain"), 0.02, 2.20, False, ("Rosario", "Cordoba AR", "Mendoza", "Tucuman", "Salta", "Santa Fe AR", "Corrientes", "Parana", "San Juan AR", "La Rioja", "Catamarca", "Santiago del Estero", "Jujuy", "Bahia Blanca", "San Luis")),
    Zone("lima", "Lima", "south_america", "peru_bolivia", -12.05, -77.04, 18, 6.5, 5.5, True, False, False, 4.8, ("precious_metals", "sulfur_nitrates", "tin_lead", "sugar", "wool", "raw_cotton"), 0.04, 1.25, False, ("Callao", "Cuzco", "Arequipa", "Trujillo", "Piura", "Chiclayo", "Ayacucho", "Puno", "Tacna", "Iquique", "La Paz", "Potosi", "Sucre", "Cochabamba", "Oruro", "Santa Cruz BO", "Tarija")),
    Zone("santiago", "Santiago", "south_america", "chile", -33.45, -70.67, 12, 5.5, 2.0, True, False, False, 4.6, ("copper", "grain", "wine_spirits", "coal", "sulfur_nitrates"), 0.0, 1.45, False, ("Valparaiso", "Concepcion", "La Serena", "Copiapo", "Coquimbo", "Talca", "Chillan", "Valdivia", "Talcahuano", "Rancagua", "Antofagasta")),
    Zone("bogota", "Bogota", "south_america", "new_granada", 4.71, -74.07, 10, 4.5, 4.0, True, True, False, 4.4, ("coffee", "precious_metals", "tobacco", "sugar"), 0.03, 1.35, False, ("Cartagena Indies", "Medellin", "Cali", "Popayan", "Santa Marta", "Barranquilla", "Bucaramanga", "Tunja", "Pasto")),
    Zone("panama_city", "Panama City", "south_america", "new_granada", 8.98, -79.52, 2, 0.7, 0.7, True, False, False, 3.2, ("timber", "fish", "coffee"), 0.02, 1.30, False, ("Colon",)),
    Zone("caracas", "Caracas", "south_america", "venezuela", 10.48, -66.9, 8, 2.5, 4.5, True, False, False, 4.0, ("coffee", "sugar", "livestock", "oil"), 0.05, 1.40, False, ("Maracaibo", "Valencia VE", "La Guaira", "Puerto Cabello", "Barquisimeto", "Cumana", "Angostura")),
    Zone("quito", "Quito", "south_america", "ecuador", -0.18, -78.47, 5, 2.2, 2.0, True, False, False, 3.6, ("coffee", "sugar", "timber", "wool"), 0.02, 1.30, False, ("Guayaquil", "Cuenca EC", "Riobamba", "Esmeraldas")),
    Zone("asuncion", "Asuncion", "south_america", "paraguay", -25.26, -57.58, 3, 2.0, 2.0, False, True, False, 3.4, ("tobacco", "timber", "livestock"), 0.04, 1.50, False, ("Villarrica", "Concepcion PY")),
    Zone("montevideo", "Montevideo", "south_america", "uruguay", -34.9, -56.16, 2, 1.2, 1.6, True, True, False, 3.8, ("livestock", "hides_leather", "wool"), 0.04, 1.80, False, ("Paysandu",)),
    Zone("paramaribo", "Paramaribo", "south_america", "netherlands", 5.85, -55.2, 1, 0.5, 0.5, True, False, False, 2.6, ("sugar", "coffee", "timber"), 0.65, 1.30, True, ()),
    # Amazon & Patagonia Frontiers (35)
    Zone("amazon_frontier", "Amazon Basin", "south_america", None, -5.0, -64.0, 20, 7.5, 12.0, False, True, False, 1.1, ("rubber", "timber", "precious_metals"), 0.0, 2.10, True, ("Rio Negro", "Tefe", "Iquitos", "Tabatinga", "Porto Velho", "Rio Branco", "Boa Vista", "Macapa", "Altamira", "Maraba", "Beni", "Guapore", "Putumayo", "Caqueta", "Orinoco Upper", "Essequibo", "Maroni", "Tapajos", "Xingu")),
    Zone("patagonia_frontier", "Patagonia & Chaco", "south_america", None, -43.5, -67.5, 15, 11.0, 6.0, True, False, False, 1.1, ("wool", "livestock", "fish", "oil"), 0.0, 2.30, True, ("Neuquen", "Viedma", "Puerto Madryn", "Comodoro Rivadavia", "Rio Gallegos", "Ushuaia", "Punta Arenas", "Puerto Montt", "Chiloe", "Temuco", "Bariloche", "Falkland Isles", "Gran Chaco", "Formosa")),
    # === 10. SUB-SAHARAN AFRICA (110 nodes, 85 Frontiers) ===
    Zone("cape_town", "Cape Town", "africa", "britain", -33.92, 18.42, 6, 3.2, 5.5, True, False, False, 4.0, ("wool", "wine_spirits", "grain", "precious_metals"), 0.0, 1.90, True, ("Port Elizabeth", "Grahamstown", "Stellenbosch", "East London", "Durban")),
    Zone("luanda", "Luanda", "africa", "portugal", -8.84, 13.23, 4, 8.0, 12.0, True, False, False, 2.8, ("palm_oil", "coffee", "timber"), 0.35, 1.50, True, ("Benguela", "Lourenco Marques", "Mozambique Island")),
    Zone("sokoto_city", "Sokoto", "africa", "sokoto", 13.06, 5.24, 6, 3.2, 6.5, False, True, False, 4.0, ("raw_cotton", "hides_leather", "grain", "tin_lead"), 0.30, 1.25, False, ("Kano", "Katsina", "Zaria", "Bida", "Yola")),
    Zone("kumasi", "Kumasi", "africa", "ashanti", 6.69, -1.62, 2, 1.4, 1.6, False, False, False, 3.4, ("precious_metals", "palm_oil", "timber"), 0.22, 1.25, False, ("Accra Gold Coast",)),
    Zone("gondar", "Gondar", "africa", "ethiopia", 12.6, 37.47, 4, 4.2, 4.5, False, False, False, 3.4, ("coffee", "grain", "livestock", "hides_leather"), 0.12, 1.25, False, ("Addis Plateau", "Axum", "Harar")),
    Zone("antananarivo", "Antananarivo", "africa", "madagascar", -18.88, 47.51, 3, 4.5, 2.4, True, False, False, 3.2, ("rice", "livestock", "spices", "timber"), 0.22, 1.30, False, ("Tamatave", "Majunga")),
    # Uncolonized African Frontiers (85)
    Zone("west_african_coast", "West African Coast", "africa", None, 6.5, -3.5, 30, 7.5, 16.0, True, True, False, 1.4, ("palm_oil", "timber", "raw_cotton", "precious_metals", "rubber"), 0.0, 1.90, True, ("Freetown", "Monrovia", "Abidjan", "Lagos", "Benin City", "Calabar", "Bonny", "Douala", "Dakar", "St Louis Senegal", "Bathurst", "Bissau", "Conakry", "Bamako", "Timbuktu", "Segou", "Ouagadougou", "Niamey", "Gao", "Abomey", "Lome", "Cape Coast", "Ibadan", "Onitsha", "Enugu", "Libreville", "Brazzaville", "Pointe Noire", "Fernando Po")),
    Zone("congo_east_africa", "Congo & East Africa", "africa", None, -3.0, 26.0, 30, 12.0, 18.0, True, True, False, 1.2, ("rubber", "palm_oil", "copper", "coffee", "timber"), 0.0, 2.10, True, ("Leopoldville", "Stanleyville", "Elisabethville", "Matadi", "Coquilhatville", "Luluabourg", "Bangui", "Fort Lamy", "Bornu", "Wadai", "Darfur", "Juba", "Kampala", "Entebbe", "Nairobi", "Kisumu", "Tabora", "Ujiji", "Dodoma", "Dar es Salaam", "Tanga", "Mogadishu", "Berbera", "Djibouti", "Massawa", "Kigali", "Bujumbura", "Blantyre", "Zomba")),
    Zone("southern_africa_frontier", "Southern Africa Interior", "africa", None, -23.0, 26.0, 25, 10.0, 12.0, True, False, False, 1.3, ("precious_metals", "copper", "coal", "livestock", "wool"), 0.0, 2.20, True, ("Bloemfontein", "Pretoria", "Witwatersrand", "Kimberley", "Pietermaritzburg", "Ulundi", "Maseru", "Mbabane", "Gaborone", "Mafeking", "Bulawayo", "Salisbury", "Gwelo", "Livingstone", "Lusaka", "Ndola", "Tete", "Beira", "Windhoek", "Walvis Bay", "Luderitz", "Swakopmund", "Upington", "Kuruman")),
    # === 11. CENTRAL ASIA (35 nodes, 15 Frontiers) ===
    Zone("bukhara_city", "Bukhara", "central_asia", "bukhara", 39.77, 64.42, 20, 4.0, 8.5, False, True, False, 4.0, ("raw_cotton", "silk", "wool", "precious_metals", "oil"), 0.05, 1.20, False, ("Samarkand", "Tashkent", "Khiva", "Kokand", "Andijan", "Fergana", "Merv", "Ashgabat", "Karshi", "Termez", "Dushanbe", "Khujand", "Osh", "Urgench", "Nukus", "Charjou", "Krasnovodsk", "Bishkek", "Namangan")),
    Zone("kazakh_steppe", "Kazakh Steppe", "central_asia", None, 47.5, 68.0, 15, 6.0, 16.0, False, True, False, 1.1, ("livestock", "wool", "copper", "coal", "oil"), 0.0, 2.20, True, ("Verny", "Akmolinsk", "Karaganda", "Pavlodar", "Petropavl", "Kostanay", "Aktobe", "Atyrau", "Kyzylorda", "Shymkent", "Taraz", "Ust Kamenogorsk", "Zhezkazgan", "Balkhash")),
    # === 12. OCEANIA & PACIFIC (35 nodes, 35 Frontiers/Colonial) ===
    # Note: Australia settled colonies (10) under Britain, Hawaii (2) independent, Pacific/NZ/Interior Frontiers (23)
    Zone("sydney", "Sydney", "oceania", "britain", -33.87, 151.21, 10, 6.0, 12.0, True, False, False, 4.2, ("wool", "coal", "precious_metals", "timber", "grain"), 0.0, 2.40, True, ("Melbourne", "Hobart", "Launceston", "Adelaide", "Perth", "Brisbane", "Newcastle NSW", "Geelong", "Bathurst NSW")),
    Zone("honolulu", "Honolulu", "oceania", "hawaii", 21.31, -157.86, 2, 1.2, 2.0, True, False, False, 3.2, ("sugar", "coffee", "fish"), 0.0, 1.40, False, ("Hilo",)),
    Zone("pacific_frontier", "New Zealand & Pacific", "oceania", None, -36.0, 172.0, 23, 24.0, 38.0, True, False, False, 1.2, ("wool", "timber", "fish", "sugar", "palm_oil", "precious_metals"), 0.0, 2.40, True, ("Auckland", "Wellington", "Christchurch", "Dunedin", "Bay of Islands", "Nelson NZ", "Napier", "Invercargill", "Townsville", "Cairns", "Darwin", "Alice Springs", "Kalgoorlie", "Broken Hill", "Suva Fiji", "Apia Samoa", "Nukualofa", "Papeete Tahiti", "Noumea", "Guam", "Ponape", "Midway")),
]


def _slugify(text: str) -> str:
    import unicodedata

    ascii_text = unicodedata.normalize("NFKD", text).encode("ascii", "ignore").decode("ascii")
    out = []
    for ch in ascii_text.lower():
        if ch.isascii() and ch.isalnum():
            out.append(ch)
        elif out and out[-1] != "_":
            out.append("_")
    slug = "".join(out).strip("_")
    if not slug or not slug[0].isalpha():
        slug = "n_" + slug
    return slug


def _place_on_land(
    zone: Zone,
    sub_key: str,
    idx: int,
    extra: int,
    mask: object,
    anchor_on_land: bool,
) -> tuple[float, float]:
    """Place a district sub-node organically within `zone`, snapped onto Natural Earth land."""
    # Wider, non-circular spread fills regional landmass cleanly without circular blobs.
    frac = math.sqrt((idx + 0.65) / max(extra, 1))
    base_angle = idx * 2.399963229728653 + (_det_float(sub_key) - 0.5) * 0.9
    jitter_r = 0.80 + 0.45 * _det_float(sub_key + "_j")
    lat_r = zone.lat_span * 0.68
    lon_r = zone.lon_span * 0.68

    def candidate(scale: float, ang_off: float) -> tuple[float, float]:
        ang = base_angle + ang_off
        r = frac * jitter_r * scale
        lat = max(-56.0, min(70.0, zone.lat + math.sin(ang) * r * lat_r))
        lon = max(-178.0, min(178.0, zone.lon + math.cos(ang) * r * lon_r))
        return (lat, lon)

    lat, lon = candidate(1.0, 0.0)
    if not anchor_on_land or mask is None or mask.is_land(lat, lon):
        return (lat, lon)

    # Search nearby angles & shrinking radii to keep every continental town on real land.
    for scale in (1.0, 0.82, 0.65, 0.48, 0.32, 0.18):
        for step in range(1, 13):
            for sign in (1.0, -1.0):
                clat, clon = candidate(scale, sign * step * 0.45)
                if mask.is_land(clat, clon):
                    return (clat, clon)
    # Fallback tightly around anchor (guaranteed on land since anchor_on_land is True)
    return (
        max(-56.0, min(70.0, zone.lat + (math.sin(base_angle) * 0.12))),
        max(-178.0, min(178.0, zone.lon + (math.cos(base_angle) * 0.12))),
    )


def build_nodes() -> list[NodeSpec]:
    """Expand ZONES into exactly 2,500 uniquely keyed and named Earth nodes."""
    from pathlib import Path

    from .city_coords import CITY_COORDS, LandMask

    coast_bin = Path(__file__).resolve().parents[2] / "crates/app/src/ui/map/coastlines.bin"
    mask = LandMask(coast_bin) if coast_bin.is_file() else None

    nodes: list[NodeSpec] = []
    used_keys: set[str] = set()
    used_names: set[str] = set()

    def register_key(base: str) -> str:
        k = _slugify(base)
        if k not in used_keys:
            used_keys.add(k)
            return k
        idx = 2
        while f"{k}_{idx}" in used_keys:
            idx += 1
        final = f"{k}_{idx}"
        used_keys.add(final)
        return final

    def register_name(base: str) -> str:
        if base not in used_names:
            used_names.add(base)
            return base
        idx = 2
        while f"{base} {idx}" in used_names:
            idx += 1
        final = f"{base} {idx}"
        used_names.add(final)
        return final

    fixed_flags: list[bool] = []
    for zone in ZONES:
        anchor_key = register_key(zone.anchor_key)
        anchor_name = register_name(zone.anchor_name)
        anchor_on_land = mask is not None and (
            mask.is_land(zone.lat, zone.lon)
            or any(
                mask.is_land(zone.lat + dl, zone.lon + dn)
                for dl, dn in ((0.5, 0.0), (-0.5, 0.0), (0.0, 0.5), (0.0, -0.5))
            )
        )
        nodes.append(
            NodeSpec(
                key=anchor_key,
                name=anchor_name,
                region=zone.region,
                owner=zone.owner,
                lat=zone.lat,
                lon=zone.lon,
                is_port=zone.is_port,
                is_canal=zone.is_canal,
                is_rail=zone.is_rail,
                urban_weight=zone.urban_weight,
                tier=0 if zone.urban_weight >= 5.0 else 1,
                resources=zone.resources,
                slavery_share=zone.slavery_share,
                arable_headroom=zone.arable_headroom,
                is_colony=zone.is_colony,
            )
        )
        fixed_flags.append(True)

        extra = zone.count - 1
        for i in range(extra):
            raw_name = (
                zone.subnames[i]
                if i < len(zone.subnames)
                else f"{zone.anchor_name} District {i + 1}"
            )
            sub_key = register_key(raw_name)
            sub_name = register_name(raw_name)
            exact = CITY_COORDS.get(raw_name)
            if exact is not None:
                lat, lon = exact
                fixed_flags.append(True)
            else:
                lat, lon = _place_on_land(zone, sub_key, i, extra, mask, anchor_on_land)
                fixed_flags.append(False)

            sub_port = zone.is_port and (
                i == 0 or _det_float(sub_key + "_p") < zone.port_sub_fraction
            )
            sub_canal = zone.is_canal and (i < max(1, extra // 3))
            sub_rail = zone.is_rail and i == 0
            is_hub = i < 2 and zone.count >= 12
            uw = (
                zone.urban_weight * 0.55
                if is_hub
                else max(0.6, zone.urban_weight * (0.22 + 0.16 * _det_float(sub_key + "_u")))
            )
            res = zone.resources
            if len(res) > 2:
                pick = int(_det_float(sub_key + "_r") * len(res))
                res = (res[pick], res[(pick + 1) % len(res)])
            nodes.append(
                NodeSpec(
                    key=sub_key,
                    name=sub_name,
                    region=zone.region,
                    owner=zone.owner,
                    lat=round(lat, 3),
                    lon=round(lon, 3),
                    is_port=sub_port,
                    is_canal=sub_canal,
                    is_rail=sub_rail,
                    urban_weight=round(uw, 3),
                    tier=1 if (is_hub or sub_port) else 2,
                    resources=res,
                    slavery_share=zone.slavery_share,
                    arable_headroom=zone.arable_headroom,
                    is_colony=zone.is_colony,
                )
            )

    # Gentle anti-stacking separation for procedural sub-nodes (keeping land nodes on land).
    min_sep = 0.24
    for _ in range(2):
        # Spatial grid bucketing in 1-degree cells for O(N) separation
        cells: dict[tuple[int, int], list[int]] = {}
        for idx, n in enumerate(nodes):
            cells.setdefault((int(math.floor(n.lat)), int(math.floor(n.lon))), []).append(idx)
        for idx, n in enumerate(nodes):
            if fixed_flags[idx]:
                continue
            was_land = mask is not None and mask.is_land(n.lat, n.lon)
            cl, cn = int(math.floor(n.lat)), int(math.floor(n.lon))
            dlat, dlon = 0.0, 0.0
            for dl in (-1, 0, 1):
                for dn in (-1, 0, 1):
                    for other_idx in cells.get((cl + dl, cn + dn), ()):
                        if other_idx == idx:
                            continue
                        o = nodes[other_idx]
                        dy = n.lat - o.lat
                        dx = n.lon - o.lon
                        dist = math.hypot(dx, dy)
                        if 1e-6 < dist < min_sep:
                            push = (min_sep - dist) * 0.45
                            dlat += (dy / dist) * push
                            dlon += (dx / dist) * push
            if dlat != 0.0 or dlon != 0.0:
                nlat = max(-56.0, min(70.0, n.lat + dlat))
                nlon = max(-178.0, min(178.0, n.lon + dlon))
                if not was_land or mask is None or mask.is_land(nlat, nlon):
                    n.lat = round(nlat, 3)
                    n.lon = round(nlon, 3)

    strategic_ports = {
        "alexandria", "suez", "port_said", "colon", "panama_city", "yokohama", "zanzibar",
        "valparaiso", "callao", "antwerp", "rotterdam", "cadiz", "genoa", "venice", "trieste",
        "veracruz", "acapulco", "yerba_buena", "auckland", "melbourne", "adelaide", "perth",
        "durban", "mombasa", "aden", "jeddah", "basra", "karachi", "rangoon", "saigon",
        "hong_kong", "fuzhou", "amoy", "tianjin", "busan", "nagasaki", "kobe", "hakodate",
        "guam", "suva_fiji", "papeete_tahiti", "sitka", "halifax_ns", "quebec_city", "baltimore",
        "savannah", "mobile", "recife", "santos", "cartagena_indies", "guayaquil", "lagos", "dakar",
        "freetown", "dar_es_salaam", "beira", "djibouti", "massawa",
    }
    for n in nodes:
        if n.key in strategic_ports:
            n.is_port = True
            n.tier = min(n.tier, 1)

    return nodes
