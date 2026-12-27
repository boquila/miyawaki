# Chilean flora by habitat

The [offline field guide](https://github.com/boquila/miyawaki/tree/main/assets/demos#flora-of-chile) lets you browse all 150 species without installing the editor. Choose **76 additions** to see the plants covered below. Filter by planting mix or compare the same specimen at years two and ten.

The 76 additions include 33 trees, 13 shrubs, five cacti, five ferns and 20 other ground-layer plants. In the library, search for a place such as **Chiloé** or a setting such as **ravine**. Hover over the plant, compare it with a neighbor, then open **Study** and change the season. Use **Habitat source ↗** to open the account for the setting shown under the name. Species names take priority in search.

Each plant name below opens its field notes. The last column links to the source for one representative setting. Labels in Spanish include local common names and descriptive library names. Check the scientific name and regional range in the [Chilean vascular plant catalogue](https://static.herbariodigital.cl/docs/base_catalogo_plantas.pdf). Each record points to the relevant page. Taxonomic treatments can differ, particularly for cacti, ferns and local varieties.

These groups help browse the library. Individual sites within a group can differ by thousands of metres in elevation or by a full season of rainfall. A habitat label does not change the simulation. The [templates](../data/templates.json) give starting mixes with illustrative weights. Use the [field observations](growth-research.md#field-records-in-the-expanded-library) and [evidence audit](plant-audit.md) to distinguish data from assumptions.

## Northern river terraces and salt flats

Use **Northern river terrace** for a valley with a water table. The [Tarapacá biodiversity strategy](https://metadatos.mma.gob.cl/sinia/articles-48829_estrategia_Conservacion_Biodiversidad_R_Tarapaca.pdf#page=38) describes a canopy of chañar and algarrobo blanco, with brea in the shrub layer and grama salada at ground level. Much of the original woodland has been converted to agriculture. Treat the mix as a reconstruction and put willows at the wetter edge. Compare this with the sparser **Pampa del Tamarugal** mix. The [FAO tamarugo study](https://www.fao.org/4/ad315s/AD315S03.htm) provides an age-specific height in a dry landscape with groundwater. The park does not calculate groundwater depth or salinity.

In summer, look for the pink heads of brea above the grass. The [Río Lluta wetland guide](https://ced.cl/wp-content/uploads/2023/11/compressed_350540597.pdf#page=74) reports abundant bloom from December to March. Compare the narrow panicles of grama salada with [E. Perry's 1944 collection from Calama](https://herbariodigital.cl/182247/). The specimen label and the online record disagree on the month. The model uses [early December flowering in Argentina's Salado grasslands](https://revistas.unne.edu.ar/index.php/eco/article/download/8254/7837/25255#page=8) as a seasonal estimate for this species.

| Plant and evidence | Scientific name | Representative site and source |
|---|---|---|
| [Chañar](../data/plants/chanar/sources.json) | *Geoffroea decorticans* | [Northern alluvial terraces and dry valleys with groundwater](https://metadatos.mma.gob.cl/sinia/articles-48829_estrategia_Conservacion_Biodiversidad_R_Tarapaca.pdf#page=38) |
| [Algarrobo blanco](../data/plants/algarrobo-blanco/sources.json) | *Prosopis alba* | [Northern desert valleys over an accessible water table](https://metadatos.mma.gob.cl/sinia/articles-48829_estrategia_Conservacion_Biodiversidad_R_Tarapaca.pdf#page=38) |
| [Sauce chileno](../data/plants/sauce-chileno/sources.json) | *Salix humboldtiana* | [Wet riverbanks and sandy stream margins from Arica to Araucanía](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122400) |
| [Brea](../data/plants/brea/sources.json) | *Tessaria absinthioides* | [Saline floodplains and moist edges of northern thorn groves](https://metadatos.mma.gob.cl/sinia/articles-48829_estrategia_Conservacion_Biodiversidad_R_Tarapaca.pdf#page=38) |
| [Grama salada](../data/plants/grama-salada/sources.json) | *Distichlis spicata* | [Salty meadow edges and low ground in northern valleys](https://metadatos.mma.gob.cl/sinia/articles-48829_estrategia_Conservacion_Biodiversidad_R_Tarapaca.pdf#page=38) |
| [Tamarugo](../data/plants/tamarugo/sources.json) | *Prosopis tamarugo* | [Pampa del Tamarugal salt flats with groundwater](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122389) |

## Cacti and dry scrub

Study quisco and copao side by side. Both form vertical columns. [Quisco](https://www.corma.cl/wp-content/uploads/2020/03/cactaceas_chilenas_2013.pdf#page=57) branches low on the **Central rocky slope**. The northern [candelabro](https://www.corma.cl/wp-content/uploads/2020/03/cactaceas_chilenas_2013.pdf#page=17) forms a high fork with almost bare arms. Scrub past year six to see the fork emerge. Compare the globose copiapoa with sandillón to see how ribs and spine clusters change the outline. The geometry samples the spines and simplifies the wool at growing tips.

| Plant and evidence | Scientific name | Representative site and source |
|---|---|---|
| [Quisco](../data/plants/quisco/sources.json) | *Echinopsis chiloensis* | [Sunlit central Chilean hills from Elqui to the Maule basin](https://www.corma.cl/wp-content/uploads/2020/03/cactaceas_chilenas_2013.pdf#page=57) |
| [Copao](../data/plants/copao/sources.json) | *Eulychnia acida* | [Dry hills of Atacama and Coquimbo south to Illapel](https://www.corma.cl/wp-content/uploads/2020/03/cactaceas_chilenas_2013.pdf#page=99) |
| [Cactus candelabro](../data/plants/candelabro/sources.json) | *Browningia candelaris* | [Arid precordillera of Arica and Tarapacá, near 2,500 m](https://www.corma.cl/wp-content/uploads/2020/03/cactaceas_chilenas_2013.pdf#page=17) |
| [Copiapoa ceniza](../data/plants/copiapoa-ceniza/sources.json) | *Copiapoa cinerea* | [Hills and coastal ravines near Taltal, Antofagasta](https://www.corma.cl/wp-content/uploads/2020/03/cactaceas_chilenas_2013.pdf#page=22) |
| [Sandillón](../data/plants/sandillon/sources.json) | *Eriosyce aurata* | [Rocky slopes from Atacama to Santiago, including the high Elqui valley](https://www.corma.cl/wp-content/uploads/2020/03/cactaceas_chilenas_2013.pdf#page=63) |
| [Carbonillo](../data/plants/carbonillo/sources.json) | *Cordia decandra* | [Dry inland scrub from Copiapó south to Illapel](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122269) |
| [Lúcumo silvestre](../data/plants/lucumo-silvestre/sources.json) | *Pouteria splendens* | [Rocky coastal hills of southern Choapa and Valparaíso](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122385) |

## Sclerophyll forest, mountain streams and coastal refuges

The [central Chilean woodland guide](esclerofilo.md) gives local starting palettes. Dry slopes and damp ravines can occur within the same region. Compare a shaded ruil site in Maule with an open stand of roble de Santiago. To study a stream margin, look for culén or lun on the sunnier bank. For a contrasting flower shape, compare the free tepals of radal and avellanillo with the wings and keel of pelú.

| Plant and evidence | Scientific name | Representative site and source |
|---|---|---|
| [Roble de Santiago](../data/plants/roble-de-santiago/sources.json) | *Nothofagus macrocarpa* | [Central mountain forests in both ranges at 800–2,200 m](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122362) |
| [Ciprés de la cordillera](../data/plants/cipres-de-la-cordillera/sources.json) | *Austrocedrus chilensis* | [Sunny, rocky slopes with shallow soil in the Andes](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122241) |
| [Lleuque](../data/plants/lleuque/sources.json) | *Prumnopitys andina* | [Moderately moist forest of the Maule and Araucanía foothills](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122391) |
| [Ruil](../data/plants/ruil/sources.json) | *Nothofagus alessandrii* | [Shaded south-facing ravines of the Maule coastal range](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122356) |
| [Queule](../data/plants/queule/sources.json) | *Gomortega keule* | [Moist coastal ravines of Maule and Biobío, 50–300 m](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122311) |
| [Pitao](../data/plants/pitao/sources.json) | *Pitavia punctata* | [Shaded coastal streams in Maule and Biobío with peumo and boldo](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122375) |
| [Luma del norte](../data/plants/luma-del-norte/sources.json) | *Legrandia concinna* | [Damp Andean ravines in Maule and Ñuble with roble](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122331) |
| [Avellanillo](../data/plants/avellanillo/sources.json) | *Lomatia dentata* | [Rocky slopes and damp woodland from Choapa to northern Chiloé](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122335) |
| [Radal](../data/plants/radal/sources.json) | *Lomatia hirsuta* | [Open forest edges in both mountain ranges, 150–1,200 m](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122337) |
| [Pelú](../data/plants/pelu/sources.json) | *Sophora cassioides* | [Deep, moist soil in shady river woods and at lake edges](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122411) |
| [Corontillo](../data/plants/corontillo/sources.json) | *Escallonia pulverulenta* | [Open forest and stony ravines of the central foothills](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122296) |
| [Culén](../data/plants/culen/sources.json) | *Otholobium glandulosum* | [Sunny streambanks and damp ravines of central Chile](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122367) |
| [Huayún](../data/plants/huayun/sources.json) | *Rhaphithamnus spinosus* | [Humid valleys and streamside scrub in both foothill ranges](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122397) |
| [Lun](../data/plants/lun/sources.json) | *Escallonia myrtoidea* | [Sunny mountain streambanks in central Chile to 2,500 m](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122295) |

## Temperate rain forest

Use **Valdivian canopy** to compare crown layers. Try tepa, olivillo and laurel separately in **Study** at year eleven. Their height references come from [one restoration planting on Isla del Rey](https://ceachile.org/revista/cdn/GA_18_Munoz.pdf#page=8). The three mañíos illustrate different conifers. In this catalog flowers are omitted for cone-bearing trees. Meli has a tapered crown too, but belongs to the myrtle family.

Switch latué from winter to summer in **Study**. Its hanging violet flowers follow the [late winter and early spring account for Osorno and Valdivia](https://laderasur.com/articulo/latue-la-planta-sagrada-y-letal-de-los-bosques-del-sur-de-chile/). The yellow berries reflect a field note by Landrum and Bricker near Los Muermos on 18 January 1988, preserved as [Arizona State University Vascular Plant Herbarium specimen ASU0049201](https://api.gbif.org/v1/occurrence/2270554473) via GBIF under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The season shown is an inference from this observation.

| Plant and evidence | Scientific name | Representative site and source |
|---|---|---|
| [Tineo](../data/plants/tineo/sources.json) | *Weinmannia trichosperma* | [Moist Valdivian forest, ravines and lake margins](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122417) |
| [Tepa](../data/plants/tepa/sources.json) | *Laureliopsis philippiana* | [Deep, moist soils of the southern rain forest](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122329) |
| [Olivillo](../data/plants/olivillo/sources.json) | *Aextoxicon punctatum* | [Humid coastal forest and wind-exposed sea cliffs](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122232) |
| [Laurel](../data/plants/laurel/sources.json) | *Laurelia sempervirens* | [Temperate forest in the Coastal Range and Andes](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122327) |
| [Tiaca](../data/plants/tiaca/sources.json) | *Caldcluvia paniculata* | [Shaded coastal ravines, streams and southern lakes](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122262) |
| [Luma](../data/plants/luma/sources.json) | *Amomyrtus luma* | [Humid southern forest and stream banks](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122234) |
| [Meli](../data/plants/meli/sources.json) | *Amomyrtus meli* | [Moist forest understorey, Biobío to Los Lagos](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122235) |
| [Mañío macho](../data/plants/manio-macho/sources.json) | *Podocarpus nubigenus* | [Wet southern woodland, often on boggy soils](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122377) |
| [Mañío hembra](../data/plants/manio-hembra/sources.json) | *Saxegothaea conspicua* | [Humid temperate forest from Maule to Aysén](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122404) |
| [Mañío de hojas largas](../data/plants/manio-de-hojas-largas/sources.json) | *Podocarpus salignus* | [Moist streamside forest from Maule to Los Lagos](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122378) |
| [Pitrilla](../data/plants/pitrilla/sources.json) | *Myrceugenia planipes* | [Moist Valdivian scrub and the understorey of tall forest](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122351) |
| [Chinchín](../data/plants/chinchin/sources.json) | *Azara microphylla* | [Moist, well-drained edges of southern coigüe forest](https://www.corma.cl/wp-content/uploads/2020/03/arbustos-para-web.pdf#page=56) |
| [Latué](../data/plants/latue/sources.json) | *Latua pubiflora* | [Open secondary forest in the coastal range from Valdivia to Chiloé](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122324) |
| [Huella](../data/plants/huella/sources.json) | *Corynabutilon vitifolium* | [Bright edges and stream clearings of southern coastal forest](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122271) |
| [Canelo enano](../data/plants/canelo-enano/sources.json) | *Drimys andina* | [High southern forest beneath araucaria, coigüe or alerce](https://chileanendemics.rbge.org.uk/taxa/drimys-andina-reiche-r-rodr-quezada) |

## Wet forest, peat and water margins

Use **Southern wet woodland** to see how low branches of tepú and pitra spread beside canelo. The [Parque Katalapi flora](https://www.parquekatalapi.cl/wp-content/uploads/2019/07/Flora-de-PichiquillaipeKatalapi_small.pdf#page=69) describes dense tepuales. At an exposed site, check peat depth, seasonal flooding and local plant records before transferring a species. The southern cypress follows a planted mound treatment on Chiloé.

| Plant and evidence | Scientific name | Representative site and source |
|---|---|---|
| [Pitra](../data/plants/pitra/sources.json) | *Myrceugenia exsucca* | [Watercourses and swamp forests, mainly in the south](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122346) |
| [Tepú](../data/plants/tepu/sources.json) | *Tepualia stipularis* | [Waterlogged forest and dense southern tepuales](https://www.parquekatalapi.cl/wp-content/uploads/2019/07/Flora-de-PichiquillaipeKatalapi_small.pdf#page=69) |
| [Temu](../data/plants/temu/sources.json) | *Blepharocalyx cruckshanksii* | [Shaded streams and swamp forest of central and southern Chile](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122252) |
| [Chaquihue](../data/plants/chaquihue/sources.json) | *Crinodendron hookerianum* | [Streambanks and wet ñadi soils from Cautín to Chiloé](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122273) |
| [Coigüe de Chiloé](../data/plants/coigue-de-chiloe/sources.json) | *Nothofagus nitida* | [Very wet southern coastal forest on moderately drained peat](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122363) |
| [Ciprés de las Guaitecas](../data/plants/cipres-de-las-guaitecas/sources.json) | *Pilgerodendron uviferum* | [Southern peat forest and coastal wetlands from Chiloé to Patagonia](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122373) |
| [Cola de zorro](../data/plants/cola-de-zorro/sources.json) | *Cortaderia araucana* | [Sunny damp banks from lowlands to sub-Andean scrub](https://www.corma.cl/wp-content/uploads/2020/03/arbustos-para-web.pdf#page=130) |

## Ferns and bromeliads

In **Fern garden**, compare the pale-backed divided blade of ampe, the simpler paired pinnae of costilla de vaca and the fan-shaped final segments of palito negro. Young fronds curl in spring. The model omits spore cases. A separate set of bromeliads shows how [puñeñe](https://www.corma.cl/wp-content/uploads/2020/03/arbustos-para-web.pdf#page=166) colors the center of the rosette, [chupón](https://www.corma.cl/wp-content/uploads/2020/03/arbustos-para-web.pdf#page=186) bears lateral heads and chagual azul sends up a tall stalk.

| Plant and evidence | Scientific name | Representative site and source |
|---|---|---|
| [Ampe](../data/plants/ampe/sources.json) | *Lophosoria quadripinnata* | [Damp, shaded forest floor from Maule to Aysén](https://www.corma.cl/wp-content/uploads/2022/04/Guia-de-Campo-Helechos-de-Chile-Continental-Insular.pdf#page=88) |
| [Costilla de vaca](../data/plants/costilla-de-vaca/sources.json) | *Blechnum chilense* | [Shady stream banks, marshes and saturated soil](https://www.corma.cl/wp-content/uploads/2022/04/Guia-de-Campo-Helechos-de-Chile-Continental-Insular.pdf#page=36) |
| [Palito negro](../data/plants/palito-negro/sources.json) | *Adiantum chilense* | [Moist soil under woodland or at the forest edge](https://www.corma.cl/wp-content/uploads/2022/04/Guia-de-Campo-Helechos-de-Chile-Continental-Insular.pdf#page=19) |
| [Arriquilquil](../data/plants/arriquilquil/sources.json) | *Blechnum hastatum* | [Open slopes, beneath shrubs and by springs](https://www.corma.cl/wp-content/uploads/2022/04/Guia-de-Campo-Helechos-de-Chile-Continental-Insular.pdf#page=38) |
| [Helecho andino](../data/plants/helecho-andino/sources.json) | *Polystichum andinum* | [Andean slopes from Santiago to the southern mountains](https://www.corma.cl/wp-content/uploads/2023/03/Guia-Plantas-de-Alta-Montana-2022-WEB.pdf#page=148) |
| [Puñeñe](../data/plants/punene/sources.json) | *Fascicularia bicolor subsp. canaliculata* | [Wet rocks in coastal and Valdivian forest](https://www.corma.cl/wp-content/uploads/2020/03/arbustos-para-web.pdf#page=166) |
| [Chupón](../data/plants/chupon/sources.json) | *Greigia sphacelata* | [Shaded moist soils in the southern coastal range](https://www.corma.cl/wp-content/uploads/2020/03/arbustos-para-web.pdf#page=186) |
| [Cardoncillo](../data/plants/cardoncillo/sources.json) | *Ochagavia carnea* | [Steep, damp rock faces and river cutbanks of central Chile](https://www.corma.cl/wp-content/uploads/2020/03/arbustos-para-web.pdf#page=236) |
| [Chagual azul](../data/plants/chagual-azul/sources.json) | *Puya alpestris subsp. alpestris* | [Sunny, rocky north-facing slopes of the Andean foothills](https://www.corma.cl/wp-content/uploads/2020/03/arbustos-para-web.pdf#page=246) |

## Andean and Patagonian plants

Altitude and exposure matter. The northern queñoa occupies much higher terrain than the rain-loving coigüe de Magallanes. [CORMA’s mountain flora](https://www.corma.cl/wp-content/uploads/2023/03/Guia-Plantas-de-Alta-Montana-2022-WEB.pdf) describes the Nevados de Chillán–Laguna del Laja corridor. Search for **Andean** to compare plants of the high grasslands with those of sheltered openings.

| Plant and evidence | Scientific name | Representative site and source |
|---|---|---|
| [Queñoa de altura](../data/plants/quenoa-de-altura/sources.json) | *Polylepis tarapacana* | [Northern Altiplano, around 4,000–4,800 m](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122381) |
| [Coigüe de Magallanes](../data/plants/coigue-de-magallanes/sources.json) | *Nothofagus betuloides* | [Rainy subantarctic forest of western Patagonia and Tierra del Fuego](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122359) |
| [Carex andina](../data/plants/carex-andina/sources.json) | *Carex andina* | [Andean grassland at 1,200–3,300 m from Coquimbo to Magallanes](https://www.corma.cl/wp-content/uploads/2023/03/Guia-Plantas-de-Alta-Montana-2022-WEB.pdf#page=142) |
| [Lúzula](../data/plants/luzula/sources.json) | *Luzula racemosa* | [High Andean turf and southern montane meadows](https://www.corma.cl/wp-content/uploads/2023/03/Guia-Plantas-de-Alta-Montana-2022-WEB.pdf#page=176) |
| [Lirio silvestre](../data/plants/lirio-silvestre/sources.json) | *Sisyrinchium patagonicum* | [Montane openings in the Nevados de Chillán–Laguna del Laja corridor](https://www.corma.cl/wp-content/uploads/2023/03/Guia-Plantas-de-Alta-Montana-2022-WEB.pdf#page=172) |
| [Clavelillo azul](../data/plants/clavelillo-azul/sources.json) | *Solenomelus segethii* | [Andean and sub-Andean slopes from Coquimbo to Magallanes](https://www.corma.cl/wp-content/uploads/2023/03/Guia-Plantas-de-Alta-Montana-2022-WEB.pdf#page=174) |

## Wild lilies and terrestrial orchids

Compare the five added *Alstroemeria* records with the earlier amancay, alstroemeria and lirio del campo. The [Chilean lily guide](https://www.corma.cl/wp-content/uploads/2020/01/Alstroemerias-Chilenas.pdf) distinguishes coastal, Andean and Patagonian populations. Despite its name, amancay del desierto is the low Patagonian species here. In the [orchid guide](https://www.corma.cl/wp-content/uploads/2020/03/guia-de-campo-orquideas-2015-web.pdf), compare foliage as well as color. Palomita bears a whorl partway up the stem. The orquídea magallánica model emphasizes its green network on pale sepals.

| Plant and evidence | Scientific name | Representative site and source |
|---|---|---|
| [Lirio andino](../data/plants/lirio-andino/sources.json) | *Alstroemeria andina var. andina* | [Sandy and gravelly high Andean slopes in northern Chile](https://www.corma.cl/wp-content/uploads/2020/01/Alstroemerias-Chilenas.pdf#page=31) |
| [Lirio citrino](../data/plants/lirio-citrino/sources.json) | *Alstroemeria citrina* | [Sunlit dry espinal with grasses at 1,500–1,720 m](https://www.corma.cl/wp-content/uploads/2020/01/Alstroemerias-Chilenas.pdf#page=41) |
| [Lirio morado](../data/plants/lirio-morado/sources.json) | *Alstroemeria magnifica* | [Rocky Coquimbo coast near La Serena](https://www.corma.cl/wp-content/uploads/2020/01/Alstroemerias-Chilenas.pdf#page=74) |
| [Lirio de Huasco](../data/plants/lirio-de-huasco/sources.json) | *Alstroemeria schizanthoides var. schizanthoides* | [Sunlit stony slopes of Huasco and northern Coquimbo](https://www.corma.cl/wp-content/uploads/2020/01/Alstroemerias-Chilenas.pdf#page=114) |
| [Amancay del desierto](../data/plants/amancay-del-desierto/sources.json) | *Alstroemeria patagonica* | [Patagonian steppe from Chile Chico to Última Esperanza](https://www.corma.cl/wp-content/uploads/2020/01/Alstroemerias-Chilenas.pdf#page=88) |
| [Orquídea magallánica](../data/plants/orquidea-magallanica/sources.json) | *Chloraea magellanica* | [Southern Andes from Talca south to Tierra del Fuego](https://www.corma.cl/wp-content/uploads/2020/03/guia-de-campo-orquideas-2015-web.pdf#page=53) |
| [Palomita](../data/plants/palomita/sources.json) | *Codonorchis lessonii* | [Southern woodland down to the lenga forests of Tierra del Fuego](https://www.corma.cl/wp-content/uploads/2020/03/guia-de-campo-orquideas-2015-web.pdf#page=71) |
| [Varita de oro](../data/plants/varita-de-oro/sources.json) | *Gavilea lutea* | [Partly shaded gaps in lenga and ñirre woods of Torres del Paine](https://www.chlorischile.cl/pdf-s/chloris%207-1.pdf#page=15) |
| [Gavilú](../data/plants/gavilu/sources.json) | *Chloraea gavilu* | [Central Chile from Valparaíso to the woods of Los Ríos](https://www.corma.cl/wp-content/uploads/2020/03/guia-de-campo-orquideas-2015-web.pdf#page=44) |
| [Orquídea especiosa](../data/plants/orquidea-especiosa/sources.json) | *Chloraea speciosa* | [Southern Chile from Biobío to Llanquihue](https://www.corma.cl/wp-content/uploads/2020/03/guia-de-campo-orquideas-2015-web.pdf#page=64) |

## Juan Fernández

Both species are island endemics. The chonta model shows juvenile growth and omits the fruit of adult palms. Compare the island canelo with mainland canelo to see how two related species occupy quite different sites. Consult the [MMA account](https://clasificacionespecies.mma.gob.cl/wp-content/uploads/2025/11/Drimys_confertifolia_20RCE_FINAL.pdf#page=3) for the island species’ flowering and fruiting calendar.

| Plant and evidence | Scientific name | Representative site and source |
|---|---|---|
| [Chonta de Juan Fernández](../data/plants/chonta/sources.json) | *Juania australis* | [Island forest and exposed ridges of Robinson Crusoe, 190–900 m](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122317) |
| [Canelo de Juan Fernández](../data/plants/canelo-de-juan-fernandez/sources.json) | *Drimys confertifolia* | [Sunny dry slopes on Robinson Crusoe and Alejandro Selkirk](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122289) |
