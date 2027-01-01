# Sources of 1836

## Forces

`forces_1836.csv` holds what the sources say, in men and ships, untouched by the scale of the game. `scripts/earth/forces.py` turns it into armies and fleets. Whoever gives armies or navies more depth starts from the table, not from those units.

| column | meaning |
|---|---|
| `kind` | what was counted; `_fit` is fit for sea, `_all` every hull on the list |
| `use` | `yes`: counts toward the armies of the game. Several years of one kind are averaged, different kinds are added. Ships are all `no`: the sources count them too differently to convert by one rule |
| `read` | `direct`: read in the source itself. `summary`: only in the summary of a web search, so check it before relying on it |

No figure was found for the armies of Bavaria, Hanover, the Dutch East Indies, Persia, Morocco, Oman, Afghanistan, Bukhara, Burma, Nepal, Korea, Siam, Dai Nam, Peru-Bolivia, Ethiopia, and Sokoto, nor for the fleets of the Netherlands, Portugal, Piedmont-Sardinia, the Two Sicilies, Austria, Oman, Brazil, and China.

| key | source |
|---|---|
| `cow` | Correlates of War, National Material Capabilities v7.0, `milper`: https://correlatesofwar.org/data-sets/national-material-capabilities/ |
| `fenn` | Fenn on the Funds, 3rd edition (1840), entry on Austria: https://s3.amazonaws.com/escoe-website/wp-content/uploads/2018/10/15174353/Fenn-on-the-Funds-3rd-Edition-1840.pdf |
| `eic` | World History Encyclopedia, citing Barrow: https://www.worldhistory.org/article/2080/the-armies-of-the-east-india-company/ |
| `eic_wiki` | https://en.wikipedia.org/wiki/Presidency_armies |
| `jedrysiak` | Jędrysiak, Roczniki Dziejów Społecznych i Gospodarczych 81 (2020): http://rdsg-ihpan.edu.pl/images/RDSG_pdfy/2020_81/09_Jedrysiak.pdf |
| `bogazici` | Iron Ships and Iron Men, thesis, Boğaziçi University: https://digitalarchive.library.bogazici.edu.tr/server/api/core/bitstreams/b2601f85-5c2d-4d2e-aa75-a405b588c271/content |
| `shipscribe` | https://www.shipscribe.com/marvap/intro1.html |
| `daly` | Daly, Russian Seapower and "the Eastern Question", 1827–41 (1991) |
| `hansard` | Commons, 14 December 1837: https://api.parliament.uk/historic-hansard/commons/1837/dec/14/russia |
| `mariners_mirror` | The Egyptian Navy of Muhammad Ali Pasha, The Mariner's Mirror 105:2 (2019): https://www.tandfonline.com/doi/abs/10.1080/00253359.2019.1589113 |
| `revista_naval` | Revista de Historia Naval 157, pp. 119–144: https://armada.defensa.gob.es/archivo/mardigitalrevistas/rhn/2023/158/08N158Art5.pdf |
| `navalhistory_dk` | http://navalhistory.dk/English/Naval_Lists/Types/ShipsOfTheLine.htm |
| `minpaku` | Bureaucracy and Army in Tokugawa Japan: https://minpaku.repo.nii.ac.jp/record/3210/files/SES25_003.pdf |
| `wiki_qing` | https://en.wikipedia.org/wiki/Military_of_the_Qing_dynasty |
| `wiki_sikh` | https://en.wikipedia.org/wiki/Sikh_Khalsa_Army |
| `wiki_azov` | https://en.wikipedia.org/wiki/Russian_ship_of_the_line_Azov_(1826) |
| `wiki_sweden` | https://en.wikipedia.org/wiki/List_of_ships_of_the_line_of_the_Royal_Swedish_Navy |

## Debts

`debts_1836.csv` holds what states owed and took in. `scripts/earth/debts.py` turns it into starting debts (ADR-092). Everything is from [Fenn on the Funds, 3rd edition (1840)](https://s3.amazonaws.com/escoe-website/wp-content/uploads/2018/10/15174353/Fenn-on-the-Funds-3rd-Edition-1840.pdf), read in the source itself; `page` is the printed number.

| column | meaning |
|---|---|
| `kind` | `debt`: all that a state owes. `loan`: the part of it that was raised in the country of `lender`. `revenue`: of one year |
| `amount`, `unit` | as in the source, but all rows of a country in one unit |
| `year` | that the figure is for, or in which the loan was raised; empty where the source does not say |
| `use` | `yes`: counts. A country needs one debt and one revenue, and everything no loan accounts for is owed at home. `no`: kept for whoever finds the missing figure |
