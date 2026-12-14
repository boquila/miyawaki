# What does extra establishment work buy?

At **Year 5**, open **Soil & water**. Choose **Dry years 1–3** with no irrigation. Try **2 yrs**, then **3 yrs**. Each click compares one edit against the previous settings. Change only soil or irrigation at a time to isolate its effect. For the example below, first set **Soil → Compacted**.

![Year five growth and water use before and after watering the first two summers](../assets/screenshots/care.png)

**Before** and **Now** use the current planting, camera, year and season. Hold the button below the park to see the previous treatment when plant sizes differ. The app builds that view on demand. A blue hover preview is a temporary rescaling of the current branches. Click to regenerate the plants. The comparison lasts for the session and leaves the saved design at the applied setting. A change to density is separate from the comparison. Review patch spacing under **Miyawaki**.

Select a tree or shrub for its individual response. Click empty ground for a mean weighted by actual tree counts. Shrub-only designs use a shrub mean. The chart shows height, or crown width when only width changes. Click a year to inspect it. The [Why? panel](../assets/screenshots/evidence.png) explains assumptions and how many individuals use general drought estimates.

**Use these as sensitivity tests.** The default is the original [catalog curve](growth-research.md) with no added stress. The curves combine different sites, stock ages and water regimes. Some already contain stress. The app cannot infer a plot's rainfall, rooting volume, survival, competition or maintenance quality. A modelled difference of centimetres is not a claim of centimetre accuracy.

## Estimate the workload

For a 4 × 5 m bed at three woody plants per square metre, compare these quantities. Select **20 m²** in the area field if the design includes paths or other untreated space.

| Dry-site option | Weekly watering rounds | Water for 60 plants | Soil worked | Compost |
| --- | ---: | ---: | ---: | ---: |
| No care | 0 | 0 | 0 | 0 |
| Compacted, year 1 only | 17 | 2.04 m³ | 0 | 0 |
| Water | 47 | 5.64 m³ | 0 | 0 |
| Shallow till and two summers | 47 | 5.64 m³ | 3 m³ | 0 |
| Full prep | 47 | 5.64 m³ | 12 m³ | 2 m³ |
| Full prep plus year 3 irrigation | 69 | 8.28 m³ | 12 m³ | 2 m³ |

- Water counts every hand-placed and generated tree or shrub, even in a sampled view. The allowance is **2 L per plant per week**. The first and second dry seasons use 17 and 30 weekly rounds, rounded from the four and seven dry months observed by [Ovalle et al., sections 2.2–2.3](https://capes.cl/wp-content/uploads/2016/04/Ovalle-et-al.-2015.pdf#page=4). This budgets the dry periods only. Their trial also watered both arms for 90 days after transplant. The app excludes common planting water, herbs, flushing, leakage and replacement plants. **None** means no supplemental summer water.
- The [Chilean Miyawaki preparation guide](https://www.miyawaki.cl/paso4-preparacion-del-area-del-proyecto-miyawaki/) describes a much more intensive starting regime around 5 L/m²/day. At three plants/m² that is 35 L/m²/week versus the app's 6 L/m²/week. Do not assume the same survival, or that either rate will meet local demand. Compare measured soil moisture, infiltration, rainfall and delivered litres before extending a schedule.
- Earthwork is treated area × working depth. Compost is area × layer thickness before mixing. The two volumes overlap. The app counts the deepest pass once. Price topsoil replacement, any finishing pass, mulch and weeds separately. **Auto** estimates planted patch area by summing final counts divided by density, capped at site area. This approximates path and exclusion losses. With no populated patches it uses the gross site. Enter the actual bed area for scattered plants, small beds or mixed manual and patch designs. The area controls quantities only. The growth assumption is site-wide.
- Convert volumes to time using the measured flow at the emitters in m³/hour and the contractor's measured productivity in m³/hour. Divide each volume by its corresponding rate. Include access and setup for every watering round. For pumping, idealised electricity in kWh is `0.002725 × pumped m³ × total dynamic head in metres / pump-system efficiency` from gravitational potential energy at 1,000 kg/m³ and 9.81 m/s². Use measured efficiency as a fraction. The panel leaves hours, energy and prices to site-specific inputs.

A useful first decision is whether soil is actually restricting roots. On intact ground with adequate rain the model gives no gain from extra irrigation. On a disturbed site compare shallow tillage with deep work at the same water supply. If the design works under both canopy envelopes, test a small bed before paying for the deeper intervention. On a dry site, compare survival as well as size. A larger survivor can coexist with an expensive replacement problem.

## Costs and limits

Open **Costs & limits** for a 20-year estimate in Chilean pesos. Rates start blank. Enter the treated area, then the unit costs for the work in this plan. The [example screenshot](../assets/screenshots/costs.png) uses fictional rates and limits to illustrate a plan within budget but above its annual water allowance.

- Enter rates per m³ for water, earthwork and each material. The visit rate applies once per weekly irrigation round across the site. Weeding uses the cost per m² per year. Include labour and delivery in the relevant rates. The estimate excludes plant purchases, replacements and other unlisted work.
- A zero rate leaves an item unpriced. The app flags missing rates and displays a partial subtotal. It multiplies each quantity by its rate and rounds each line to whole pesos before summing. The total is for care on the current design.
- Set an optional total budget and annual water limit in m³. Zero removes a limit. The main panel flags an excess. The annual check uses the highest single year. Limits never change the watering schedule. Adjust **By year** and recheck.
- Export CSV for item quantities, unit rates, line totals, unpriced items and annual water use with overages. Rates and limits are saved with the design independently of treatment presets.

## Water evidence

The quick tests at the bottom of the inactive **Miyawaki** page assume three dry summers. **No care** and **Water** use compacted ground. **Full prep** uses deep loosening plus compost. The last two irrigate the first two summers. On the main page click **By year → 3**. The timeline moves to year 3. **Height gain vs no irrigation** compares height at the end of that summer with and without the selected dose. The lower card compares your last change. Choose a year on either the timeline or the grid to change which summer you edit. Amber marks drought and blue marks irrigation. A year 3 intervention starts to show after year 2. Earlier years stay fixed. With **Enough rain**, watering only changes the budget.

The [CONAF Cerro El Roble report, page 25](https://investigacion.conaf.cl/archivos/repositorio_documento/2018/12/034_2010-DOCUMENTOS_INFORME-FINAL.pdf#page=25) describes conditional irrigation under stress in years 2 and 3. It supplies no universal third-year height effect. For years 3–20 the app uses **22 weekly rounds** as a reference, rounding the November–March period in a [central Chile field experiment](https://www.mdpi.com/1999-4907/17/9/1027). Extending that duration to later years is a scenario choice. At 2 L per week for 60 plants, year 3 adds **2.64 m³**. Turn individual years on or off to model a discontinuous programme.

In a dry year let `r` be the fraction of that year's potential extension retained without watering. The model uses `r + (1 − r) × relief`. With irrigation off, relief is zero. Otherwise it is `min(1, litres / reference litres) × min(1, weeks / reference weeks)`. For example, 1 L for 11 of 22 weeks covers 25% of the modelled deficit. The two caps prevent a large dose from replacing missed weeks. Full relief is optimistic. This interpolation is a sensitivity test without a fitted dose curve. The bundled data extrapolate **all** year 3–20 drought responses using the 0.4993 fallback below.

| Plants | Dry share of annual extension, years 1 and 2 | Evidence and interpretation |
| --- | --- | --- |
| Quillay | 1, 1 | [Ovalle et al. 2015, Fig. 3b](https://capes.cl/wp-content/uploads/2016/04/Ovalle-et-al.-2015.pdf#page=7) found no significant end-of-trial shoot height difference. A neutral height scenario does not exclude other effects. |
| Peumo | 0, 0 | Same trial. Unwatered plants showed little net shoot gain and only 10.4% survived versus 70.83% with water. Zero extension is a severe stress test approximating stasis. The split between years is assumed. The app keeps every individual alive. |
| Espino and colliguay | 0.3525 and 0.3121 respectively in year 1, then fallback | [Figueroa et al. 2025, Table 1](https://pmc.ncbi.nlm.nih.gov/articles/PMC12526016/) compared four irrigated Santiago plots. Divide the two low-dose shoot means summed together by the two high-dose means summed together. Espino gives (6.2 + 7.3) / (16.7 + 21.6), colliguay (1.4 + 3.5) / (10.7 + 5.0). These are shoot-length proxies. All plots received water, plot replication was limited and the doses differ from the park budget. |
| Romerillo | 1, then fallback | Same Santiago table. No detectable shoot-growth effect. |
| Litre and boldo | 1, then fallback | [Central Chile field experiment, Table 2](https://www.mdpi.com/1999-4907/17/9/1027) tested 600 seedlings, five blocks and 2 L/week versus none. The pooled first-year height effect was nonsignificant. Diameter and survival differed. This also tempers confidence in the stronger Santiago shoot proxies for espino and colliguay. |
| Other woody plants, including arrayán | 0.4993, 0.4993 | A [temperate and subtropical forest meta-analysis](https://nldxb.njfu.edu.cn/EN/10.12302/j.issn.1000-2006.202601021) reported a 50.07% reduction in height increment under drought. This is a transferred stress scenario with particularly high uncertainty for shrubs. It is not a Chilean species calibration. |
| Herbs and grasses | Unchanged | Insufficient basis to apply woody height or spread responses to seasonal, clonal or bulbous plants. |

## Soil evidence

**Soil** converts each requested depth to a volume before mixing. At 20 m², **Leaf mix** gives 1 m³ compost and 1 m³ cultivated *tierra de hojas*. A 7.6 cm surface layer adds 1.52 m³ of wood chips. Use leaf mould made from collected leaves. Leave forest topsoil and litter in place. A [Universidad de Chile study](https://repositorio.uchile.cl/handle/2250/209658) considers composted pruning waste as an alternative to harvested leaf soil. Treating the two compost inputs as interchangeable in the model is a simplification. Humus de lombriz, wood mulch and weed years are planning quantities. They receive no independent growth or water credit.

For intact ground the quantities alone change. Select a disturbed profile or a preparation recipe to test root-zone recovery. On disturbed ground the model interpolates from compacted to shallow tillage as loosening reaches 15 cm. The remaining shift toward the rebuilt spread factor is proportional to both the fraction of the next 45 cm loosened and the fraction of 10 cm supplied by compost plus leaf mould. Both fractions stop at 1. The silt penalty eases with deeper loosening alone. These intermediate responses are design assumptions between trial treatments.

[Layman et al. 2016, experiment 1](https://www.treefund.org/wp-content/uploads/2006/07/Layman_etal_2016.pdf) compared four profiles in Virginia. These treatments are analogues for disturbed construction sites. The table gives approximate sixth-year canopy areas read from [Figure 2](https://www.treefund.org/wp-content/uploads/2006/07/Layman_etal_2016.pdf#page=7) in m² and measured five-year bulk densities at 15–20 cm from Table 1 in g/cm³.

| Profile | Maple | Elm | Swamp white oak | Bur oak | Cherry | Density | Spread factor |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Intact (UN) | 15.2 | 31 | 12.8 | 9.5 | 10 | 1.61 | 1.000 |
| Compacted (TP) | 11.2 | 21 | 10.5 | 9 | 8.1 | 1.76 | 0.900 |
| Shallow till (ET) | 13.8 | 28 | 10.8 | 11.5 | 9.3 | 1.68 | 0.953 |
| Deep + compost (SPR) | 14.7 | 39 | 10.9 | 12.7 | 11.2 | 1.49 | 1.058 |

For each species take the square root of treated area divided by intact area to convert an area ratio to a diameter ratio. Use the median across species. Apply the result to **tree spread increments** for six seasons to preserve year-zero dimensions. This attenuates the endpoint contrast. Individual species varied substantially. Some differences were statistically weak. The reconstructed treatment combined 10 cm of leaf compost, subsoiling to 60 cm, 10 cm of topsoil and shallow tillage. ET used 12–15 cm tillage, budgeted here at 15 cm. The trial cannot isolate compost alone. Changing the priced volume does not establish a biological dose response.

**Silty soil** is a separate, optional sensitivity test for silt and silt loam. [Ampoorter et al., Fig. 2](https://backoffice.biblio.ugent.be/download/1892474/1892502) reported a mean compacted-to-uncompacted total sapling height ratio of 0.87 for silt, with a 95% bootstrap interval of 0.76–0.97. Other texture groups did not show a clear decline. We assume a restrictive subsoil persists after shallow tillage and is relieved by deep work. The six-year endpoint is borrowed from the canopy trial. Neither the timing nor relief assumption was measured in this meta-analysis.

**Aeration depends on moisture.** At the same texture, lower density usually means more total pore space. Approximate total porosity as `1 − dry bulk density / particle density`, then subtract volumetric water content to estimate air-filled porosity. [USDA NRCS](https://www.nrcs.usda.gov/sites/default/files/2022-10/Soil%20Bulk%20Density%20Moisture%20Aeration.pdf) uses about 2.65 g/cm³ for mineral particles. Organic amendments change particle density. Test both texture and moisture at rooting depth. A loose saturated bed can still lack air. The trial density in the data file is descriptive. It does not supply a universal growth curve or an optimum.

## Reproduce or replace the estimates

Edit shared settings in [establishment.json](../data/establishment.json) or one plant’s [growth.json](../data/plants/boldo/growth.json), press **F5**, then repeat the same comparison. Saved designs remember the scenario and area, and use the current calibration. Archive the data files with a design for reproducibility.

- `dry_increment_ratio` and each plant’s `water_response.dry` entry are retained fractions in [0, 1]. Supply one to 20 entries starting in year 1. A `null` or missing year uses the fallback. To replace the third-year assumption for one species, enter its observed fraction as the third value. Record the study and endpoint in `water_response.source` and the citation in `sources.json`. Keep measured heights and original observations in the same plant’s `growth.json`.
- `soil_years` sets the horizon N. For compacted silt the height increment factor is `max(0, (0.87 H[N] − H[0]) / (H[N] − H[0]))` for a positive total gain. Edit `compacted_silt_height_ratio` to test the interval above. Other profiles use 1. Edit each soil's `spread_ratio` independently.
- For each positive annual increment, multiply height gain by the water and height factors, and spread gain by the water and spread factors. Using water sensitivity for spread and multiplying responses are modelling assumptions. Negative increments pass through. After each treatment window the corresponding factor returns to 1. Earlier absolute differences persist, with no compounding or assumed catch-up. Fractional years interpolate between adjacent values.
- `dry_weeks` and `litres_per_plant_week` set reference rounds and doses. `work_cm` and `compost_cm` set profile depths and interpolation anchors. `bulk_density` documents the trial. `miyawaki` controls density, number of irrigated summers, mulch and weed years for the [switch](miyawaki.md).
- Saved `care.schedule` holds 20 summers with `dry`, `irrigate`, `weeks` and `litres`. For a ten-summer schedule, years 11–20 start with no added drought or irrigation. Older designs without it retain their original two dry summers when `dry` is true and water the first `summers` years. Explicit depths in `care.layers` override the profile. Existing custom schedules and layers stay in the design after F5. Reapply a preset to pick up changed defaults.

## How to decide locally

[Morales et al.](https://doi.org/10.1111/1365-2664.70242) found 51 documents, 21 quantitative assessments, seven with controls and three with replication. The review found little support for broad claims of accelerated growth or cost efficiency. [Natural England's early comparison](https://naturalengland.blog.gov.uk/2024/09/19/testing-the-miyawaki-method-in-our-urban-greenspaces/) illustrates why survival matters. Higher up-front planting effort coincided with 79% versus 47% survival in that trial. Its costs and climate do not transfer directly to Chile.

Use a local [Miyawaki mix](miyawaki.md) with the same species, spacing, stock, mulch and weed control across replicated blocks. Within each block randomly assign existing ground, shallow tillage and deep preparation, each with and without supplemental irrigation where plant welfare permits. Include deep loosening without compost if the amendment itself is the question. Test planting density separately. Record initial height, two crown diameters, weekly litres, moisture and labour. Revisit at the same season each year. Report plot-level survival, growth among surviving plants, actual canopy cover accounting for overlap, and cost per survivor. Replace the transferred ratios with matched plot contrasts and check them on a separate site.
