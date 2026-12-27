# Evidence for tree growth and reproduction

The park shows **one possible trajectory for a surviving plant**. Trial conditions differ between species. Comparisons in one park do not predict which species will outperform its neighbors. The optional [establishment model](establishment.md) applies soil and summer water scenarios to these baseline curves. Neighboring trees affect [crown geometry](architecture.md). The app omits transplant shock, failure, competition for water and damage. Years beyond the supplied curves use a [tapered projection](plants.md) through year 20. No Miyawaki multiplier is applied.

Edit [the catalog](../data/plants) directly using the [editing guide](plants.md). The formulas below record how the current values were prepared. They do not run in the app. In these notes, `t` counts years **since planting**. Height and crown diameter use metres. Values rounded to centimetres do not imply that degree of accuracy.

## Juvenile size

### First growing season at Pantanillos

The [University of Chile field report, table 3](https://reforestemos.org/wp-content/uploads/2025/10/2018-11monitoreo-pantanillo.pdf#page=27) gives plot means for mixed restoration following pine clearance. Use the 2,500 plants/ha treatment. For quillay use [figures 15 and 16](https://reforestemos.org/wp-content/uploads/2025/10/2018-11monitoreo-pantanillo.pdf#page=29) at equivalent 2 × 2 m spacing in a separate trial. One growing season approximates year one. Use the authors' reported lengths as height proxies. Infer stock height by subtracting the first increment. The trial reports root-collar diameter (DAC), which anchors the approximate primary stem thickness in [the architecture model](architecture.md).

| ID | Inferred stock, cm | First increment, cm | Year 1, cm | Year 1 DAC, mm |
|---|---:|---:|---:|---:|
| `arrayan` | 19 | 9 | 28 | 3.24 |
| `peumo` | 28.2 | 6.8 | 35 | 4.56 |
| `litre` | 22.57 | 9.43 | 32 | 4.50 |
| `hualo` | 49.1 | 14.9 | 64 | 5.67 |
| `maqui` | 58.4 | 14.6 | 73 | 6.28 |
| `quillay` | 28.7 | 27.3 | 56 | 6.94 |

The report notes insufficient replication for statistical comparisons for arrayán and maqui. These are one site's means. The treatment is much less dense than a Miyawaki patch. The [2017–2022 follow-up](https://reforestemos.org/wp-content/uploads/2025/10/2022-pantanillos.pdf) reports a second survey in November 2021. It used different plots, so these points compare groups of surviving plants. The reported survival of hualo even increases between samples. These measurements do not track the same individuals.

| 2017 planting, 2,500/ha | Height at year 4 | Collar | How the catalog uses it |
|---|---:|---:|---|
| Hualo | 1.52 m | 22.6 mm | Interpolate from year one, extrapolate at 29.3 cm/year |
| Peumo | 0.69 m | 18.2 mm | Interpolate from year one, extrapolate at 11.3 cm/year |
| Maqui | 2.09 m | Unavailable | Interpolate from year one, apply the separate 39 cm/year estimate below from year four |
| Quillay planting area | 0.76 m | 17.7 mm | Plot the area mean for comparison only. Keep the more vigorous park scenario and exclude its collar from the model. |

The [follow-up tables on pp. 6–7](https://reforestemos.org/wp-content/uploads/2025/10/2022-pantanillos.pdf#page=6) also report a separate 2018 planting at 2,500 plants/ha. The chart includes these year-three values as comparisons. The 2017 and 2018 plantings experienced different weather and establishment conditions. The 2017 observations of 85% and 94% survival for hualo illustrate why the surveys cannot be combined into an individual survival history.

| Species | Year 3, 2018 cohort | Collar | Survival |
|---|---:|---:|---:|
| Hualo | 0.84 m | 12.2 mm | 55% |
| Peumo | 0.28 m | 5.7 mm | 61% |
| Maqui | 0.83 m | 10.1 mm | 63% |
| Litre | 0.50 m | 8.1 mm | 63% |
| Quillay | 0.53 m | 6.5 mm | 80% |

The year-four report lacks a 2017 value in this treatment for arrayán and litre. Both species keep illustrative growth after year one. The new width estimates preserve the prior width-to-height ratios. These assumptions can lead to markedly different results elsewhere. For comparison, a [central Chilean nurse tree trial](https://cipav.org.co/wp-content/uploads/2023/10/Actas-XII-Congreso-Internacional-Silvopastoril.pdf#page=1024) found less than 1 cm of height growth for unirrigated maitén during its first observation period. An [individual cultivated in Santiago](https://www.investigacion.patrimoniocultural.gob.cl/sites/www.investigacion.patrimoniocultural.gob.cl/files/2021-11/Reverdecer_y_colorear_santiago.pdf#page=120) reportedly exceeded 6 m by age five. Neither is sufficient to choose a site-independent trajectory.

### Northern Patagonia

[Nacif et al. (2023), Table 1 and Fig. 3](https://www.scielo.cl/pdf/bosque/v44n1/0717-9200-bosque-44-01-219.pdf#page=6) followed bare-root stock aged three to four years in Río Negro, Argentina. The south slope (LS) has the longest series, 2013–2021. Use that site's means across canopy openings. The last point in Fig. 3 is eight years after planting. The survival column describes the trial. A height is conditional on survival.

| Species | Year 8 height | Collar | Survival | Use |
|---|---:|---:|---:|---|
| Lenga | 2.30 m | 26.8 mm | 47% | Anchor |
| Ñirre | 1.30 m | 19.1 mm | 27% | Anchor |
| Coigüe | 2.60 m | 32.7 mm | 48% | Compare with the faster Chilean design |
| Raulí | 4.10 m | 40.1 mm | 43% | Compare with the faster Chilean design |
| Roble | 4.20 m | 40.2 mm | 67% | Compare with the faster Chilean design |

For lenga and ñirre retain the assumed stock sizes. Use the delayed establishment and acceleration in Fig. 3 to shape the intervening estimates. Extend the last assumed increment for two more years, then apply the standard taper. Keep the existing estimated crown-to-height ratio for each year. These data have limited transferability to Chilean parks. Year eight is the only directly measured height in these two curves.

For the other three species the design uses open-grown Chilean plots near Lake Maihue. The contrast with the Patagonian observations combines planting stock, climate, management and sampling. The app excludes the other sample's collar from the design. For all five species the illustrative reproductive threshold assumes two-year stock independently of the trial stock.

### Other planted stock

The following rows use measured heights at specific times after planting.

| ID | Evidence and model |
|---|---|
| `notro` | [Embothrium coccineum, growth section](https://www.researchgate.net/publication/259147663_Embothrium_coccineum) reports a trial at San José de Mariquina planted in 1991 at 2 × 2 m with two-season stock. Interpolate between mean heights of 1.09 m at planting, 6.72 m at year 6 and 9.04 m at year 12. This gives 8.27 m at year 10 and 8.65 m at year 11. The chart marks the reported 9.04 m at year 12. Width begins extrapolation after year 10 and height after year 12. The publication's interval rates and early units are inconsistent with the endpoints, so the model uses those heights directly. |
| `boldo` | [INFOR, El Yali shade trial, section 3.1](https://bibliotecadigital.infor.cl/bitstream/handle/20.500.12220/27297/boldo-final.pdf#page=82) reports mean height 44 cm, cumulative gain 27 cm, crown diameter 29 cm, root collar 16.6 mm (range 5–35 mm), eight branches and 80% survival at three years. Height `0.17 + 0.09t` follows from these means. Crown `0.11 + 0.06t` assumes a starting width close to the observed year-three proportion. Later years extrapolate both slopes. [Longaví](https://bibliotecadigital.infor.cl/bitstream/handle/20.500.12220/27297/boldo-final.pdf#page=88) under shade averaged 41 cm tall and 23 cm wide at three years. |
| `lingue` | [INFOR, Cañete experiment, tables 4–5](https://revista.infor.cl/index.php/infor/article/download/521/528/581#page=11). Use the most vigorous treatment, 130 cm³ nursery containers, 1 × 1 m spacing and mesh, with 43 survivors and 57.3% survival. Mean root-collar diameter was 18.81 mm. For height the text gives centimetres despite a conflicting table heading. Connect assumed 0.49 m stock to 118.30 cm at five years and continue the slope, `0.49 + 0.1386t`. |
| `coigue`, `roble`, `rauli` | [Bosque 24(3), table 5](https://www.scielo.cl/pdf/bosque/v24n3/Art02.pdf#page=7). Year 10 uses equal weights for four open-field plots near Lake Maihue. The arithmetic means are 7.705, 8.3825 and 8.4575 m respectively. Retaining those digits avoids rounding the last increment before extrapolation. The study measured trunk diameter at breast height, so it supplies no root-collar input. The intervening years are illustrative. |
| `alerce` | [UACh arboretum at Valdivia](https://arboretumuach.cl/Descargas/art10.pdf). Ten years after planting three-year-old stock, the two stand means give height `(2.60 + 2.89) / 2 ≈ 2.75` and crown diameter `(1.67 + 1.81) / 2 = 1.74`. Give both stands equal weight. Roughly half of the trees were transplanted a second time in year four. Intermediate values are estimates. |

For `algarrobo`, [INFOR, Quilapilún, table 7](https://revista.infor.cl/index.php/infor/article/download/485/492/545#page=8) records shoot height and root-collar diameter from planting through three growing seasons. Treatment T2 received fertilizer and hydrogel, plus irrigation during drought. Forty of fifty plants were evaluated. The authors excluded plants affected by other vegetation or shade. The measurements fall at different months, so the year indices approximate growing seasons.

| Model year | Survey | Height (cm) | Collar (mm) |
|---|---|---:|---:|
| 0 | Jun 2013 | 51.1 | 5.2 |
| 1 | Sep 2014 | 66.9 | 13.1 |
| 2 | Jun 2015 | 67.0 | 16.2 |
| 3 | Nov 2016 | 81.9 | 23.1 |

For years 4–11 interpolate to the 2.35 m mean in [FAO’s account of Prosopis chilensis in Copiapó](https://www.fao.org/4/AD314S/AD314S04.htm), treating plantation age 11 as years since planting. This joins two different sites and cohorts. Copiapó's arid marginal soils may be a poor match for an irrigated park. No collar measurements from that second site enter the model. Crown width retains the earlier illustrative proportions through year ten and the year-ten ratio for year eleven.

For `palma-chilena`, [the Jubaea imaging study, table 1](https://pmc.ncbi.nlm.nih.gov/articles/PMC9233369/#Tab1) lists four separate juveniles with total heights 46, 26, 44 and 62 cm at ages 4, 5, 7 and 13. The model starts with assumed 28 cm stock at age three. Years one to three are illustrative. From year four to ten it connects the last two observations at 3 cm per year. The sample gives a size reference only. The younger individuals differ considerably, and basal diameter cannot substitute for crown diameter.

Other projections transfer **average increments** to assumed planting stock. Short-term rates carried through year ten are particularly uncertain.

| ID | Evidence and model |
|---|---|
| `araucaria` | [Lusk & Le-Quesne 2000, table 1](https://rchn.biologiachile.cl/pdfs/2000/3/Lusk_%26_Le-Quesne_2000.pdf). Sun-grown juveniles in Nahuelbuta averaged 169 mm per year, 2.1 years between branch whorls and 351 mm between whorls. Use `0.60 + 0.169t`. The shaded comparison was 111 mm per year and 2.6 years per whorl. Ages at coring height were 13–38 years, so transfer to young stock is an assumption. |
| `ulmo` | [González, Donoso & Fraver 1997, table 2](https://revistas.uach.cl/pdf/bosque/v18n1/art07.pdf#page=4). Eighteen plants in a mixed planting in forest gaps averaged 39.8 cm per year over two seasons. Use `0.58 + 0.398t`. |
| `guayacan` | [FIA and Universidad de Chile, table 7](https://doi.org/10.13140/RG.2.1.3462.4729). First-year height gains for three planting cohorts in Coquimbo averaged 3.13 cm. Use `0.27 + 0.0313t`. These cohorts do not give three consecutive years for any individual. |
| `canelo`, `maqui` | [Muñoz & González 2009, figure 2B and results](https://www.scielo.cl/pdf/rchnat/v82n2/art02.pdf#page=7). Six forest gaps tracked from 1994 to 2003. Apply 40 cm per year for established canelo regeneration and 39 cm per year for new maqui recruits from 0.62 m at planting for canelo and 2.09 m at year four for maqui. Both species were sparse. The study involved natural regeneration, so these are proxies for transplanted stock. |
| `patagua` | [Chilean MMA, 18th assessment](https://clasificacionespecies.mma.gob.cl/wp-content/uploads/2023/01/Crinodendron_patagua_18RCE_FINAL.pdf#page=2) cites 50–70 cm per year early in cultivation. Use the midpoint for three years from 0.56 m stock, then an illustrative 0.44 m per year. Both the breakpoint and the later rate are design choices. |

For `frangel`, [Salas & Donoso (2013), Simiente 83, pp. 62–63](https://esdocs.com/doc/1624160/simiente-83---sociedad-agron%C3%B3mica-de-chile) sampled natural regeneration aged 8–22 years in Lagunillas, at 1,700–1,900 m elevation. Growth ranged from 0.94 to 6.5 cm/year. Use the midrange of 3.72 cm/year on assumed 31 cm stock, `0.31 + 0.0372t`. This is a low-confidence proxy for planted juveniles. The midrange may differ from the sample mean.

The original illustrative crown diameter to height ratios guide most width estimates. Only boldo and alerce have direct crown measurements among the calibrations above.

Two additional sources help interpret the curves. [Quillay under intensive establishment](https://www.fao.org/4/XII/0377-B4.htm) can gain 0.5–1.2 m per year initially. The catalog averages about 0.46 m per year over the first three years and assumes good conditions. [Avellano plantations at Villarrica and Molina](https://revista.infor.cl/index.php/infor/article/view/466) inform the general scale of growth. Older timber stands do not provide annual park measurements.

## First reproductive season

`first_bloom_year` and `first_fruit_year` are integer display thresholds, measured after planting. For published **ages from germination**, assume two-year-old nursery plants and subtract two. These illustrative age assumptions are independent of the plant sizes reported at Pantanillos. Stock age is a scenario choice independent of height. Replace the offset when the nursery provides a real age. Ranges, propagation methods and source quality matter. Even after onset, fruit set depends on sex, weather, compatible pollen, pollinators and site. A dash below leaves that threshold unspecified. A timing value does not create fruit geometry.

| ID | Bloom | Fruit | Basis |
|---|---:|---:|---|
| `maqui` | 3 | 3 | [Technical orchard manual, p. 11](https://opia.fia.cl/601/articles-113380_archivo_01.pdf#page=11) describes first fruiting shoots in the third year **after planting**. No nursery offset. This is a managed orchard scenario for fruit-bearing plants. |
| `arrayan` | 1 | 1 | [Maturana, p. 11](https://fundacionalerce3000.com/wp-content/uploads/2026/07/Informe-Practica-Profesional-Jesus-Maturana.pdf#page=11) reports observations of flowering and fruiting as early as age three. An early possibility from a secondary account. |
| `quillay` | 3 | — | [INFOR, quillay honey production, p. 6](https://revista.infor.cl/index.php/infor/article/download/493/500/553#page=6) gives at least four to five years for seed-grown trees. Use five. Cuttings and grafts can be earlier. |
| `patagua` | 3 | — | [MMA](https://clasificacionespecies.mma.gob.cl/wp-content/uploads/2023/01/Crinodendron_patagua_18RCE_FINAL.pdf#page=2) gives cultivated reproductive maturity around ages four to five. Use five. Wild timing unknown. |
| `canelo` | 8 | — | [Maturana, p. 18](https://fundacionalerce3000.com/wp-content/uploads/2026/07/Informe-Practica-Profesional-Jesus-Maturana.pdf#page=18) reports flowers around age ten. Secondary account. |
| `notro` | 2 | 2 | [Species chapter](https://www.researchgate.net/publication/259147663_Embothrium_coccineum) suggests both before age five in suitable sites. Use age four as a provisional estimate. |
| `ulmo` | 3 | — | [Portal Botánico, Eucryphia cordifolia](https://www.portalbotanico.cl/dicotiledoneas/superrosidae/fabidae/oxalidales) suggests the fifth year. Horticultural guidance, low confidence. |
| `naranjillo` | 8 | — | [Portal Botánico, Citronella mucronata](https://www.portalbotanico.cl/ornamentales/superasteridas-ornamentales) suggests ten years. Horticultural guidance, low confidence. |
| `avellano` | 4 | 5 | [INFOR collection manual, p. 12](https://bibliotecadigital.infor.cl/bitstream/handle/20.500.12220/30337/30337.pdf?isAllowed=y&sequence=2#page=12) reports first fruits at age seven. Infer flowering one year earlier from the [time to fruit maturity](https://www.scielo.cl/scielo.php?pid=S0717-92002005000300010&script=sci_arttext). |
| `algarrobo` | 3 | — | [ACHIPPA presentation, slide 22](https://www.pumahuida.cl/wp-content/uploads/2019/03/PRESENTACION-OFICIAL-ACHIPPA-DIC-2007.pdf#page=22) gives first flowering at age five on a shared phenology chart for *P. chilensis* and *P. alba*. Provisional. |
| `coigue`, `roble`, `lenga`, `nirre`, `rauli`, `hualo` | 18 | — | [Biología reproductiva en Nothofagus](https://www.academia.edu/110620137/Domesticaci%C3%B3n_y_mejora_gen%C3%A9tica_de_raul%C3%AD_y_roble) and [Plantas vasculares en el bosque caducifolio de Aysén](https://www.researchgate.net/publication/359064808_Plantas_vasculares_en_el_bosque_caducifolio_de_Aysen_Vascular_plants_in_the_deciduous_forest_of_Aysen_Prologo_Foreword_Dr_Juan_Marcos_Henriquez) suggest a general 20–30 year range for reproduction in this genus. The lower edge puts onset at year 18 after planting. This is a genus-level assumption for all six, with no claim to a species-specific age. |

## Other checks

- [INFOR, espino](https://bibliotecadigital.infor.cl/bitstream/handle/20.500.12220/1277/8971-2.pdf?isAllowed=y&sequence=1#page=84) cites a mean increment of 0.30 m/year. The existing first decade averages 0.313 m/year. The [Quilapilún survey, Table 11](https://snifa.sma.gob.cl/General/Descargar/2061200005224#page=69) gives heights shortly after planting, with varying planting dates. It cannot supply an annual increment.
- The [Puerto Ingeniero Ibáñez manual](https://rioibanez.cl/wp-content/uploads/2023/05/Manual-Normativo-Material-Vegetal-Puerto-Ingeniero-Ibanez-15-03-2022-1.pdf#page=39) suggests 2 m in five years for both calafate and michay. Stock age and management are unspecified. The slower display curves remain provisional.
- For murtilla, [Guenuleo et al. (2020), pp. 221–227](https://botanicaargentina.org.ar/wp-content/uploads/2020/08/boletin55_2-COLOR_COMPLETO.pdf#page=67) measured annual shoot lengths. A shoot can grow obliquely or from low on the plant, so those lengths cannot replace whole-plant heights. Ripe fruit in February–April spans summer and autumn. Bloom onset at age two or three is possible, with four years reported as an average.

## Field records in the expanded library

The [regional guide](native-flora.md) covers the 76 additional species. Six trees have seven stored field heights. The observations come from distinct treatments and places.

| Tree | Years after planting | Site and use in the curve |
|---|---:|---|
| Tepa, olivillo and laurel | 11 | [Muñoz (2009), table 1](https://ceachile.org/revista/cdn/GA_18_Munoz.pdf#page=8) records mean heights of 3.66, 2.18 and 4.09 m for 20, 35 and 26 survivors in mixed restoration on Isla del Rey. Their mean maximum crown spans of 1.70, 0.9557 and 1.59 m serve as diameter estimates. Crowns in an open park could differ. |
| Tamarugo | 10 | [FAO, table 13](https://www.fao.org/4/ad315s/AD315S03.htm) reports 6.4 m mean total height in stand 148, plot 31 in the Pampa del Tamarugal. The reported coefficient of variation is 20%. The single mean gives no local crown diameter. |
| Ciprés de las Guaitecas | 10 | [Galindo et al. (2021), figure 5](https://www.scielo.cl/scielo.php?pid=S0717-92002021000200217&script=sci_arttext) gives approximately 0.694 m height and 19.6 mm collar diameter on raised moss mounds on Chiloé. Survival was 78% in that treatment, 50% on undisturbed moss and 42% on mineral soil. |
| Ruil | 0 and 2 | [INFOR, restoration chapter V, figure 5 and annex 1](https://bibliotecadigital.infor.cl/bitstream/handle/20.500.12220/32506/32506.pdf?isAllowed=y&sequence=3#page=470) gives 24 cm initially and 43 cm after two growing seasons for rooted cuttings in eleven planting nuclei at El Desprecio after fire. Only 26% survived. The later trajectory shows a survivor. |

For [coigüe de Chiloé](https://www.sciencedirect.com/science/article/pii/S0378112721000463), five times the reported annual increment of about 17.4 cm gives 87 cm. Adding that gain to an assumed 34 cm planting height gives 1.21 m at year five. The starting size makes this an estimate. Likewise, a [Quebrada de Cardones study](https://revistas.uta.cl/pdf/1132/cap6fe1.pdf) documents a 7 cm gain in one shorter cactus candelabro. The design starts with an established 1.48 m plant and uses similar early gains. Its true age and first fork date are unknown.

For wholly estimated profiles the starting points were planting, years one, three, six and ten. A shape-preserving cubic filled the intervening annual samples, using the harmonic mean of adjacent slopes where they have the same sign and zero at a plateau. Profiles with particular study years can instead supply individual annual estimates. The app reads those values from each `growth.json`, interpolates linearly within a year and applies the same taper to missing years as elsewhere in the catalog.

## Remaining gaps

The original search covered 34 trees. Keep the existing design curves where evidence describes only maximum height, nursery germination, mature stands, coppice regrowth, another species or survival alone. For example, the [ñirre height model](https://www.scielo.cl/pdf/bosque/v32n2/art04.pdf#page=3) starts its age scale at 1.3 m. The [peumo monograph](https://investigacion.conaf.cl/archivos/repositorio_documento/2018/11/004_2011-DOCUMENTOS_MONOGRAFIA_PEUMO.pdf#page=35) gives useful nursery measurements in small containers. Neither translates directly to a decade after transplanting into a park.

Prioritize repeat measurements of the same planted individuals. Record stock age and height, planting date, two perpendicular crown diameters, first flowering, first mature fruit, mortality, water supply, light and spacing. Keep seedlings, grafts and root sprouts separate. Substitute locally measured years first, then interpolate gaps and document the site in `growth_source`.
