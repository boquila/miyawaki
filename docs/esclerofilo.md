# Chilean sclerophyll woodland

The [plant library](../data/plants) includes all ten trees named in [CONAF’s description of the esclerófilo forest type, page 64](https://oficinavirtual.conaf.cl/archivos/recursos/normativas_instructivos/Libro%20normativa%20F%20version%202026.pdf#page=64). This is a regional checklist. A dry inland slope, a shaded ravine and a high Andean woodland support different communities. Check nearby reference stands before choosing species or proportions.

## Try the woodland mixes

Search for `esclerofilo` in the library to see the plants in all three mixes. Open **Patch planner**, choose an **Esclerófilo** template and draw an area. The mixes follow broad habitat differences in the [MMA woodland guide](https://repositorioambiental.mma.gob.cl/wp-content/uploads/2019/10/366G1-Gu%C3%ADa-reconocimiento-bosque-escler%C3%B3filo.pdf#page=6) and [central Chilean vegetation descriptions](https://expedientes.mma.gob.cl/storage/2025/05/29/expedientes/pdf/doc_6_20250529141223.pdf#page=17). Densities and weights are editable design estimates.

| Hillside | Dry valley | Ravine |
|---|---|---|
| ![Litre](../assets/screenshots/litre.png) | ![Algarrobo](../assets/screenshots/algarrobo.png) | ![Patagua](../assets/screenshots/patagua.png) |
| Look for yellow leaf veins on litre. | Compare the [curved pods of algarrobo](https://fundacionphilippi.cl/wp-content/uploads/2018/10/guia-de-campo_plantas-silvestres-comestibles-y-medicinales-de-chile-y-otras-partes-del-mundo1.pdf#page=53) with espino in summer. | Inspect the [three lobes on each white petal of patagua](https://clasificacionespecies.mma.gob.cl/wp-content/uploads/2023/01/Crinodendron_patagua_18RCE_FINAL.pdf#page=2) in spring and the [red leaf stalks of maqui](https://biologia.utalca.cl/icb/?page_id=2177). |

## Ten reference trees

The existing quillay (`quillay`), peumo (`peumo`), espino (`espino`), maitén (`maiten`) and boldo (`boldo`) are joined by the following five trees. Compare the leaves, flowers and fruit in different seasons. The ID in each row is the value to use in [planting templates](../data/templates.json).

| Tree and ID | Identification cue | Where to try it in a design |
|---|---|---|
| [Litre](https://biologia.utalca.cl/icb/?page_id=2193) · `litre` | Simple grey-green leaves with conspicuous yellow veins. The ripe drupes are pale. | Sunny, well-drained slopes |
| [Algarrobo chileno](https://clasificacionespecies.mma.gob.cl/wp-content/uploads/2019/10/Prosopis_chilensis_2711.pdf) · `algarrobo` | Bipinnate foliage, paired thorns, narrow yellow flower spikes and long pods. Compare espino’s round flower heads. | Dry, open valley floors |
| [Belloto del norte](https://www.chilebosque.cl/fac/fac_beilschmiedia_miersii.html) · `belloto-del-norte` | Opposite leaves with prominent veins and large oval fruit. | Sheltered ravines with more available moisture |
| [Bollén](https://fundacionphilippi.cl/catalogo/kageneckia-oblonga/) · `bollen` | Coarsely toothed oblong leaves and five white petals. The fruit opens into a star. | Open sclerophyll slopes |
| [Molle](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122406) · `molle` | Broad simple leaves and pinkish drupes. This record represents *Schinus latifolia*. | Coastal and lower slopes |

## Nine additional trees and small trees

These are options for margins and transitions across central Chile. The examples below describe habitat choices. The program does not enforce them.

| Setting | Species and useful contrasts |
|---|---|
| Drier woodland and scrub | [Huingán](https://biologia.utalca.cl/icb/?page_id=2220) (`huingan`) bears spiny shoots and dark violet drupes. [Guayacán](https://www.chilebosque.cl/fac/fac_porlieria_chilensis.html) (`guayacan`) has small paired leaflets, violet flowers and twisted stems. |
| Moist valleys and streambanks | [Patagua](https://fundacionphilippi.cl/catalogo/crinodendron-patagua/) (`patagua`) has hanging white bells. [Chequén](https://clasificacionespecies.mma.gob.cl/wp-content/uploads/2022/04/Luma_chequen_18RCE_INICIAL.pdf) (`chequen`) has opposite leaves, solitary white flowers and dark berries. Compare the cinnamon bark of arrayán. |
| Forest gaps and edges | [Maqui](https://biologia.utalca.cl/icb/?page_id=2177) (`maqui`) has opposite serrated leaves and nearly black berries. [Lingue](https://biologia.utalca.cl/icb/?page_id=2205) (`lingue`) has glossy alternate leaves with smooth margins and dark drupes. |
| Sheltered south-central transitions | [Naranjillo](https://simbio.mma.gob.cl/Especies/Details/9598) (`naranjillo`) has sharp leaf tips and fragrant pale flowers. [Belloto del sur](https://www.chilebosque.cl/fac/fac_beilschmiedia_berteroana.html) (`belloto-del-sur`) has rounder fruit than belloto del norte. |
| Upper Andean woodland margin | [Frangel](https://www.chilebosque.cl/fac/fac_kageneckia_angustifolia.html) (`frangel`) has much narrower toothed leaves than bollén. Both have five fruit follicles arranged in a star. See [the Ministry’s account](https://simbio.mma.gob.cl/Especies/Details/7483) for its elevation and flowering season. |

## Names, evidence and limits

The new records use the scientific names in the [Rasgos-CL species table](https://github.com/dylancraven/Rasgos-CL/blob/a097417af7098b6a7568a4114d398e255687e772/Data/RasgosCL_aggregatedspp.csv) to preserve an exact lookup. Chile's vascular plant catalog accepts [*Lithraea caustica*](https://herbariodigital.cl/catalog/details/20686/) for the record spelled *Lithrea caustica* and lists [*Prosopis chilensis* under *Neltuma chilensis*](https://www.herbariodigital.cl/catalog/details/17180/). Huingán also appears as *Schinus polygamus*. The IDs stay the same if a name changes.

All 14 records include Rasgos-CL maximum height, leaf organization, leaf habit and fruit type. Thirteen include pollination syndrome. Naranjillo has no value for that trait in this extract. The [trait mapping, attribution and editing instructions](plants.md#rasgos-cl-trait-mapping) apply to these records. Guayacán, huingán, chequén and maqui can grow as shrubs or small trees. Each has one entry in the tree category.

**Check the [observations behind each curve](growth-research.md).** Most annual values and crown widths are estimates. Flowering windows can vary across sites. The visual traits show representative individuals. The app can show flowers and fruit on one model even when male and female flowers occur on separate plants. Some species use an estimated age threshold for flowering or fruit. It cannot predict fertility. The capsule shapes of patagua and guayacán are omitted. Leaf teeth, branch tips, flower counts and fruit colors are simplified for visibility.

The library still omits many local associates, including litre-forest understory herbs, climbers and succulents. Existing shrubs such as colliguay and romerillo retain their own entries. The reference list and templates are starting points for design. Local provenance, conservation needs and site suitability require a separate assessment.
