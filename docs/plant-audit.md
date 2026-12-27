# Plant evidence audit

This audit covers 150 native Chilean plants across 67 trees, 38 shrub-layer species and 45 ground-layer species. See the [regional guide](native-flora.md) for the 76 additions, including five cacti and five ferns. The audit checks data transcription, the rationale for selected parameters and how they appear in the model. Blind identification by botanists and validation against local planting records remain open.

## Review a plant

1. Open `Plant-audit.csv` in the review kit. Filter `id` to a single plant. Review `Low agreement` first, then `No field evidence`, then the estimates that matter to your design.
2. In Miyawaki, click the park name and choose **Catalog data → Review a plant**. Open the plant's folder, select a field, enter the correction, record the source and conditions, and save. The spreadsheet is a snapshot. Only the files in the plant folder change the model.
3. Return the three JSON files together. Follow the [editing guide](plants.md) to reload and compare. For appearance, try **Blind review** in Specimen study before looking at the label. Record the age, season, first guess and which trait misled you.

## What the evidence covers

The audit exports 8,348 rows. Each stored annual value and each observation component gets its own row. An RGB triplet or a list of seasons counts as one row. A specific year can override a whole-curve evidence label. Study observations and the matching points on a curve may refer to the same observation. These counts measure documentation coverage only.

| Basis | Rows | Interpretation |
|---|---:|---|
| Measured | 152 | Study values, including observation years and sample means |
| Reported | 893 | Published descriptions and database values |
| Inferred | 1,587 | Calculations and interpretations, such as a representative leaf outline |
| Estimated | 3,633 | Transferred rates, interpolation and other assumptions |
| Illustrative | 1,406 | Display choices such as colors or a sample count of stamens |
| Unreviewed | 677 | No field-specific note in the original records. Includes 148 group and form labels and 140 names as well as biological gaps |

All 150 habitat summaries have a citation. The 76 additions account for 4,158 rows, each with a field note. Only 24 of those rows carry a measured label. A linked field guide can support a species' habitat or mature size while its first decade remains an estimate.

The export skips internal IDs, sorting and citation strings as separate rows. Years projected beyond the last supplied value have no stored annual row. The [growth notes](growth-research.md) explain extrapolation through year 20. Shrub and herb trajectories remain estimates even where a flora supports the adult size. A neutral height response under a watering scenario says nothing about survival.

## Compare field heights with the design

Run the following command from the project directory with Rust installed.

```sh
cargo xtask audit --observations Field-observations.csv
```

The current catalog has 40 field heights across 22 species. Of these, 31 coincide with values used to construct the curves. A zero difference there is expected. The nine rows marked `comparison_only` come from other cohorts, locations or growth scenarios. All nine heights fall below the corresponding baseline design height. The [growth notes](growth-research.md) explain the treatment and site differences.

For instance, the year-eight coigüe design gives 6.67 m, compared with 2.60 m in the [Río Negro study](https://www.scielo.cl/pdf/bosque/v44n1/0717-9200-bosque-44-01-219.pdf#page=6). At year four quillay reaches 2.32 m in the design versus 0.76 m at [Pantanillos](https://reforestemos.org/wp-content/uploads/2025/10/2022-pantanillos.pdf#page=6). Treat the current designs as optimistic when planning for similar conditions. These nine comparisons cover only two study settings and cannot estimate a general bias.

`design_minus_field_m` subtracts the field height from the stored baseline at the same year. A positive value means the design is taller. Projected years beyond the stored curve remain blank, as do missing measurements. The table excludes site modifiers. Twenty-four observations include study survival. Compare those percentages only after checking sample definitions and dates.

## Seasonal evidence

Every plant has a note for foliage habit and the flowering calendar. Each of the 50 fruit calendars has a note as well. A window means that a trait can occur during some part of the season. Check local dates before planning a display. Fifteen empty flowering calendars cover five spore-bearing ferns, eight conifers whose cones are omitted and two palms shown in their juvenile phase.

- [INIA](https://biblioteca.inia.cl/server/api/core/bitstreams/cb0196e4-3758-461d-b08e-05a22d75adb0/content#page=2) describes quillay follicles opening from February to April. [CONAF](https://investigacion.conaf.cl/archivos/repositorio_documento/2018/11/004_2011-DOCUMENTOS_MONOGRAFIA_QUILLAY.pdf#page=3) reports that the dry shells persist. The winter view shows those shells. Their exact persistence is uncertain.
- [Chequén](https://clasificacionespecies.mma.gob.cl/wp-content/uploads/2023/01/Luma_chequen_18RCE_FINAL.pdf#page=2) shows ripe fruit from late summer into autumn. The [bollén collection period](https://bibliotecadigital.infor.cl/bitstream/handle/20.500.12220/32845/32845.pdf?isAllowed=y&sequence=1#page=21) supports an autumn display. Frangel's autumn fruit remains a low-confidence estimate.
- [Salvia chilena](https://www.pumahuida.cl/especies/salvia-blanca/) can shed leaves in summer. The current model assumes watered evergreen foliage. The irrigation model does not drive seasonal leaf shedding.

## Read the study conditions

- **Boldo** uses the [El Yali trial](https://bibliotecadigital.infor.cl/bitstream/handle/20.500.12220/27297/boldo-final.pdf#page=82) at year three. The 44 cm mean height covers individuals from 11 to 120 cm. The 16.6 mm collar diameter is a separate measurement. The visible branch count is inferred.
- **Lingue** uses a [Cañete trial](https://revista.infor.cl/index.php/infor/article/download/521/528/581#page=11) under mesh at 1 m spacing. The selected treatment had 57.3% survival. The model depicts a survivor.
- **Algarrobo** uses [Quilapilún measurements](https://revista.infor.cl/index.php/infor/article/download/485/492/545#page=8) for years zero to three. Later heights interpolate toward [a different plantation in Copiapó](https://www.fao.org/4/AD314S/AD314S04.htm). **Frangel** transfers a range midpoint from older natural regeneration. Prioritize both for local measurement.
- **Belloto del sur** follows the spring peak in [Hornillos, Linares](https://revistaschilenas.uchile.cl/handle/2250/153285?show=full). The [flora](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122249) lists July and August. Check local flowering dates before using this for seasonal planning.
- **Compound foliage** now distinguishes [algarrobo](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122388) from [espino](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122228) by the number and arrangement of divisions. Diagrams retain the chosen counts. The park samples them for speed. See [leaf dimensions](leaf-dimensions.md) and [flower details](flower-audit.md).

## Rasgos-CL disagreements

All 472 copied values matched the [pinned species table](https://github.com/dylancraven/Rasgos-CL/blob/a097417af7098b6a7568a4114d398e255687e772/Data/RasgosCL_aggregatedspp.csv). This verifies transcription. Nineteen categorical values had agreement below 80%. That threshold is a review priority chosen for this project. The agreement column describes the contributing records and cannot establish the probability of a trait at a particular site.

| Field | Plants requiring review |
|---|---|
| Leaf habit | Algarrobo, colliguay, culén, huella, matico, pelú, salvia, tamarugo, zarzaparrilla |
| Leaf organization | Zarzaparrilla |
| Fruit type | Carbonillo |
| Pollination | Huayún, michay, olivillo, palo rosado, pelú, pichi, roble, sauce chileno |

Keep the aggregate in `rasgos_*` separate from any local correction to the displayed trait. For example, [mañío de hojas largas](../data/plants/manio-de-hojas-largas/sources.json) retains the published insect-pollination code pending review. The [tree flora](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122378) describes a conifer. Its model omits flowers. The reviewer can record conflicting observations in the field notes. See [trait mapping and attribution](plants.md#rasgos-cl-trait-mapping) for Alfaro et al. (2023), CC BY 2.0.

## Regenerate the spreadsheet and portable kit

The kit includes a native executable for the build machine's platform. Download the [exact CSV](https://raw.githubusercontent.com/dylancraven/Rasgos-CL/a097417af7098b6a7568a4114d398e255687e772/Data/RasgosCL_aggregatedspp.csv) as `rasgos.csv` without opening and resaving it in a spreadsheet.

```sh
cargo build --locked --release
cargo xtask audit --rasgos rasgos.csv --csv Plant-audit.csv --kit Miyawaki-Plant-Review.zip
```

The audit checks the file hash, exact scientific names, units and aggregate values. It stops on discrepancies so a correction cannot silently overwrite the published data. Omit `--rasgos rasgos.csv` for a local export without the comparison, record counts, agreement scores or low-agreement flags. The saved source notes remain available offline. Use the app's catalog validation for geometry constraints and field references.
