# Plant evidence audit

This pass covered 34 trees, 20 shrubs and 20 herbaceous plants. It checks data transcription, the rationale for selected parameters and how they appear in the model. Blind identification by botanists and validation against local planting records remain open.

## Review a plant

1. Open `Plant-audit.csv` in the review kit. Filter `id` to a single plant. Review `Low agreement` first, then `No field evidence`, then the estimates that matter to your design.
2. Open [the offline editor](review.html) in Edge or Chrome and choose that plant's folder. Select a field, enter the correction, record the source and conditions, and save. The spreadsheet is a snapshot. Only the files in the plant folder change the model.
3. Return the three JSON files together. Follow the [editing guide](plants.md) to reload and compare. For appearance, try **Blind review** in Specimen study before looking at the label. Record the age, season, first guess and which trait misled you.

## What the evidence covers

The audit exports 4,056 rows. Each stored annual value and each observation component gets its own row. An RGB triplet or a list of seasons counts as one row. A specific year can override a whole-curve evidence label. Study observations and the matching points on a curve may refer to the same observation. These counts measure documentation coverage only.

| Basis | Rows | Interpretation |
|---|---:|---|
| Measured | 75 | Study values, including observation years and sample means |
| Reported | 558 | Published descriptions and database values |
| Inferred | 354 | Calculations and interpretations, such as a representative leaf outline |
| Estimated | 1,660 | Transferred rates, interpolation and other assumptions |
| Illustrative | 704 | Display choices such as colors or a sample count of stamens |
| Unreviewed | 705 | No field-specific note. Includes 148 group and form labels and 140 names as well as biological gaps |

The export skips internal IDs, sorting and citation strings as separate rows. Years projected beyond the last supplied value have no stored annual row. The [growth notes](growth-research.md) explain extrapolation through year 20. Shrub and herb trajectories remain estimates even where a flora supports the adult size. A neutral height response under a watering scenario says nothing about survival.

## Read the study conditions

- **Boldo** uses the [El Yali trial](https://bibliotecadigital.infor.cl/bitstream/handle/20.500.12220/27297/boldo-final.pdf#page=82) at year three. The 44 cm mean height covers individuals from 11 to 120 cm. The 16.6 mm collar diameter is a separate measurement. The visible branch count is inferred.
- **Lingue** uses a [Cañete trial](https://revista.infor.cl/index.php/infor/article/download/521/528/581#page=11) under mesh at 1 m spacing. The selected treatment had 57.3% survival. The model depicts a survivor.
- **Algarrobo** uses [Quilapilún measurements](https://revista.infor.cl/index.php/infor/article/download/485/492/545#page=8) for years zero to three. Later heights interpolate toward [a different plantation in Copiapó](https://www.fao.org/4/AD314S/AD314S04.htm). **Frangel** transfers a range midpoint from older natural regeneration. Prioritize both for local measurement.
- **Belloto del sur** follows the spring peak in [Hornillos, Linares](https://revistaschilenas.uchile.cl/handle/2250/153285?show=full). The [flora](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122249) lists July and August. Check local flowering dates before using this for seasonal planning.
- **Compound foliage** now distinguishes [algarrobo](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122388) from [espino](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122228) by the number and arrangement of divisions. Diagrams retain the chosen counts. The park samples them for speed. See [leaf dimensions](leaf-dimensions.md) and [flower details](flower-audit.md).

## Rasgos-CL disagreements

All 258 copied values matched the [pinned species table](https://github.com/dylancraven/Rasgos-CL/blob/a097417af7098b6a7568a4114d398e255687e772/Data/RasgosCL_aggregatedspp.csv). This verifies transcription. Ten categorical values had agreement below 80%. That threshold is a review priority chosen for this project. The agreement column describes the contributing records and cannot establish the probability of a trait at a particular site.

| Field | Plants requiring review |
|---|---|
| Leaf habit | Algarrobo, colliguay, matico, salvia, zarzaparrilla |
| Leaf organization | Zarzaparrilla |
| Pollination | Michay, palo rosado, pichi, roble |

Keep the aggregate in `rasgos_*` separate from any local correction to the displayed trait. The reviewer can record conflicting observations in the field notes. See [trait mapping and attribution](plants.md#rasgos-cl-trait-mapping) for Alfaro et al. (2023), CC BY 2.0.

## Regenerate the spreadsheet and portable kit

Use Python 3.10 or later from the project root. Download the [exact CSV](https://raw.githubusercontent.com/dylancraven/Rasgos-CL/a097417af7098b6a7568a4114d398e255687e772/Data/RasgosCL_aggregatedspp.csv) as `rasgos.csv` without opening and resaving it in a spreadsheet.

```sh
python scripts/audit_plants.py --rasgos rasgos.csv --csv Plant-audit.csv --kit Miyawaki-Plant-Review.zip
```

The script checks the file hash, exact scientific names, units and aggregate values. It stops on discrepancies so a correction cannot silently overwrite the published data. Omit `--rasgos rasgos.csv` for a local export without the comparison, record counts, agreement scores or low-agreement flags. The saved source notes remain available offline. Use the app's catalog validation for geometry constraints and field references.
