# Editing the plant library

The [catalog](../data/plants) contains 150 native Chilean plants. The library groups 67 trees, 38 shrub-layer plants including five cacti, and 45 ground-layer plants including five ferns. The [regional guide](native-flora.md) maps the 76 additions to their sources. The demo uses **illustrative annual sizes**. Each record describes a surviving plant under the conditions in its growth notes. Herbaceous sizes represent the seasonal peak. Season changes adjust the visible foliage and flowers. [Site scenarios](establishment.md) adjust woody establishment. The [crown model](architecture.md) adjusts tree spread for nearby trees. It omits pruning, shading and mortality. Use the [pocket forest guide](miyawaki.md) to plan local observations.

See the [catalog audit](plant-audit.md) for evidence gaps, disagreements and a reproducible spreadsheet export.

## Review one plant

Click the park name, expand **Catalog data** and select **Review a plant**. Choose one folder such as [data/plants/boldo](../data/plants/boldo). Click a row to inspect its evidence. Enter the correction, study or field notes, conditions and reviewer. Choose **Apply to this field**, then **Save changes** and **Back to park**. The editor works offline. Opening a publication requires a connection.

Press **F5** to validate the full library and update the park. Inspect **Specimen study** at the relevant age and season. The editor validates each correction against the same rules as the catalog. Use a text editor to add a missing parameter, observation or year.

| File in each folder | What belongs here |
|---|---|
| [traits.json](../data/plants/boldo/traits.json) | Identity, form, colors, seasonal traits, fruit and published Rasgos-CL values. |
| [growth.json](../data/plants/boldo/growth.json) | Annual heights and diameters, branching and blade dimensions in `growth`, observations, first bloom and fruit ages, optional `increment_retention` and `water_response`. |
| [sources.json](../data/plants/boldo/sources.json) | Citations, fields they support, interpretation and optional reviewer and date. |

For a parallel review, give each reviewer a different species folder and a [review kit](plant-audit.md#regenerate-the-spreadsheet-and-portable-kit) for their platform. Return the folder under its original name. Review the three files together. The editor checks for external edits before writing and saves files individually. Keep a backup or use version control.

## Record evidence

Select **Unreviewed** to find fields with no evidence entry. A botanical reference in **Sources** can be background reading. Each claim identifies the particular fields it covers. An evidence label describes how a value was obtained. It does not certify local accuracy or independent verification.

| Basis | Use for |
|---|---|
| `measured` | A study observation or directly reported sample mean, with conditions. |
| `reported` | A published description or database trait. |
| `inferred` | A calculation such as the midpoint of a published leaf range. Explain the calculation. |
| `estimated` | A model assumption, transferred rate or extrapolation. |
| `illustrative` | A visual choice such as an RGB color or a simplified display count. |

For a manual edit, add a citation to `references` and a matching entry to `evidence`. This example illustrates the field syntax.

```json
{
  "references": {
    "trial": "INFOR, El Yali shade trial, section 3.1, p. 82"
  },
  "evidence": [
    {
      "fields": ["height_m[3]", "spread_m[3]"],
      "basis": "measured",
      "source": "trial",
      "notes": "Mean total height and crown diameter in metres after three years under shade."
    }
  ]
}
```

A field such as `height_m` covers the series. A more specific path such as `height_m[3]` overrides it for that year. Indexes start at zero. `observations[0].height_m` is the first field observation, regardless of its year. Recheck indices when inserting or moving observations. Use each exact path once. The first three bases require a source. Every entry needs notes. Add `"reviewer": "initials, YYYY-MM-DD"` to record who reviewed it. Supply links or complete publication details and page numbers. An empty evidence file is `{"references": {}, "evidence": []}`.

To check one folder independently, run the packaged executable from its directory. On Windows the pipe shows output from the graphical executable.

```powershell
.\miyawaki.exe --check-plant data/plants/boldo | Out-Host
.\miyawaki.exe --check-catalog data/plants | Out-Host
```

On Linux and macOS use `./miyawaki --check-plant data/plants/boldo` or `./miyawaki --check-catalog data/plants`. A successful check exits with 0. Checks cover field names, value ranges, source references and evidence paths. Reviewers must check the actual publications, taxa, units and site conditions themselves.

## Correct a size

1. Open the plant’s `growth.json`. For example, [arrayan](../data/plants/arrayan/growth.json) is *Luma apiculata*.
2. Edit the corresponding entries in `height_m` and `spread_m`. Each array holds 11 to 21 **absolute** sizes in metres. The first entry is planting stock at year 0, the third is year 2 and the 21st is year 20. For a year-2 tree measured at 95 cm tall with a crown 70 cm across, enter `0.95` and `0.70` in the third positions. Spread is the **full diameter**. The app interpolates linearly between adjacent years and holds the endpoint sizes outside this range.
3. Record the source, location, stock size, density, watering regime and years measured in `sources.json`. Update the optional `growth_source` summary displayed in the app. Keep estimates distinguishable from measured values. Changes apply to every occurrence of the species, including those in saved parks.
4. Save as UTF-8 and press **F5** in the app, or click the park name and choose **Catalog data → Reload catalog**. The current park and camera stay in place. If validation fails, the previous catalog stays active. The app looks for `data/plants/` in the working directory, then beside the executable. It uses the embedded library if neither directory exists. A folder on disk represents the complete library. Keep previous customizations from older single-file catalogs in a backup and transfer the changed fields into the corresponding folders.

## Extend a curve through year 20

Append annual values to either array to replace the projection. The app fills the two tails independently. After the last supplied year it multiplies the preceding annual gain by `increment_retention` at each step. A flat or declining final interval gives zero further growth. Put this optional number from 0 to 1 alongside `height_m`. Defaults are 0.94 for trees, 0.78 for shrubs and 0 for herbs and grasses.

For example, a tree gaining 0.50 m from year 9 to 10 gains 0.47 m in year 11 and about 0.44 m in year 12. These defaults are design assumptions. Use 0 to hold the last sizes, or enter all 21 values for full control. **Specimen study** flags extrapolation when either curve needs it.

## Correct branch growth or flowering age

In `growth.json`, use `observations` to plot measurements alongside an estimate. Changing an observed height leaves the annual curve unchanged. Edit `height_m` to change the model. Use `collar_mm` for measured stem diameter at the root collar and `growth_source` to identify the site. Record an observed survival percentage in `survival_pct`. For a separate sample, set `comparison_only` to true to protect the model from unrelated stem measurements. In Specimen study hover over an orange ring for the values. Use [the architecture guide](architecture.md) to adjust the optional `growth` object. It controls shoot initiation, branching delays, crown shape, stem thickness, leaf dimensions and lifespan, whorls and palm fronds. The [growth evidence](growth-research.md) and [leaf measurements](leaf-dimensions.md) list the source of each calibration. Most branching rates remain estimates.

Use `first_bloom_year` and `first_fruit_year` in `growth.json` for whole years **after planting**. Zero allows the trait at planting. A value above 20 hides it throughout the timeline. Fruit defaults to the first bloom year. A fruit year given alone also sets the bloom threshold. With neither field, trees have an illustrative three-year delay while shrubs and herbs can flower from planting. The small reference studies remain available for identification.

## Add a species

Copy a similar species folder under `data/plants/`. Give the folder and `traits.json` the same new `id`. Remove `order` to append it to the library. Replace copied references and clear unsupported observations, water overrides, growth notes and Rasgos values. The app discovers folders automatically. Keep backups outside the library. Use a unique, stable `id` with lowercase ASCII letters, digits and hyphens. The editor reserves `bench` and `patch`. Saved designs and the demo refer to IDs, so keep existing IDs even if a scientific name changes.

| Field | How to choose a value |
|---|---|
| `name`, `scientific` | Common name and scientific name, including subspecies or variety where relevant. Accents are supported. |
| `signature` | A short identifying feature, such as the peeling cinnamon bark of arrayán. Some cues describe the real plant in greater detail than the 3D model shows. |
| `habitat` | Optional, searchable description of one representative Chilean site. Include regional cues, substrate, light or moisture and attach a field source. Older records can omit it. The field has no effect on plant growth. |
| `group` | Library category. Use `Tree`, `Shrub` or `Flower`. Cacti use `Shrub`. Grasses, rushes, sedges and ferns use `Flower`. |
| `form` | Geometry. Use `Round`, `Spreading`, `Column`, `Conifer` (tapered silhouette), `Weeping`, `Whorled`, `Palm`, `Shrub`, `Cactus`, `Grass`, `Fern` or `Flower`. Coigüe is a broadleaf tree rendered with a tapered silhouette. |
| `foliage`, `accent`, `bark` | Three RGB integers each, 0 to 255. Accent controls leaf highlights, blooms or seed heads. Bark controls wood or stems. |
| `height_m`, `spread_m` | 11 to 21 positive values each. A constant plateau or a decrease is allowed. |
| `rasgos_*` | Optional published traits. Delete copied values unless verified for the new taxon. See the [trait mapping](#rasgos-cl-trait-mapping). |
| `growth_source` | Optional provenance. Absent entries use design estimates throughout. |

No code changes are required for an existing form. For a new silhouette, extend `Form` in `src/catalog.rs` and dispatch its geometry in `src/models.rs`. The interpolation function is `Species::size`.

## Shape a plant

The model separates the branching pattern, individual leaves and flower clusters. For instance, arrayán uses multiple stems, mottled cinnamon bark, small opposite leaves and white flowers. Quillay uses an umbrella crown, fissured grey bark, alternating leaves and five-pointed flowers. Correct the relevant inputs independently of the size curves.

The design draws on PlantStudio’s separate controls for [leaf arrangement and branching](https://kurtz-fernhout.com/PlantStudio/help/plantstudioMeristem_parameters.html), [flower stalks and clusters](https://kurtz-fernhout.com/PlantStudio/help/plantstudioInflorescence_parameters.html) and [individual organs](https://kurtz-fernhout.com/PlantStudio/help/paramhints.htm). Miyawaki uses procedural geometry with annual size targets. It does not simulate biomass allocation or meristem development.

| Input | Meaning |
|---|---|
| `architecture` | Branch layout. Choose `Standard`, `MultiStem`, `Umbrella`, `Open` or `Layered`. |
| `frond` | For `Fern`, choose `Pinnate`, `Divided` or `Maidenhair`. Use a basal compound leaf and `division_pairs` for the number of pinna pairs. Keep `bloom` empty and omit flower and fruit fields. See [ampe](../data/plants/ampe/traits.json). |
| `ribs`, `stem_diameter_cm` | For `Cactus`, supply 4–48 longitudinal ribs and set `thorn_count` per areole. Omit stem diameter for a globose cactus. A diameter of 1–100 cm describes a single column. Arms emerge as the full spread grows beyond that width. `MultiStem` branches near the base and `Umbrella` forks high. See [quisco](../data/plants/quisco/traits.json). |
| `bark_pattern`, `bark_accent`, `twig_bark` | Choose `Smooth`, `Mottled`, `Exfoliating` or `Fissured`. Optionally set a contrasting RGB color and a separate color for thin branches. |
| `leaf_margin` | Choose `Standard` (default), `Revolute` for rolled-under edges, `Undulate` for waves, `PairedCrenate` for paired rounded teeth or `Biserrate` for two sizes of teeth. The close 3D leaves use a few representative teeth per side. |
| `phyllotaxis` | Leaf arrangement. Choose `Alternate`, `Opposite`, `Basal` or `Whorled`. Alternate also covers spiral placement. Araucaria has whorled branches and spirally attached leaves. |
| `leaf_shape` | Choose `Oval`, `Lanceolate`, `Linear`, `Round`, `Lobed`, `Compound`, `Scale`, `Needle`, `Strap`, `Heart` or `Spiny`. Pick the most recognizable trait if several apply. |
| `bipinnate` | Use `true` for twice-divided foliage on a `Compound` leaf. The close-up draws paired pinnae carrying smaller leaflets, as in [espino](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&epi=186&id=122228) and [fuinque](https://www.chilebosque.cl/fac/fac_lomatia_ferruginea.html). The twig diagram represents the opposite upper leaves of fuinque. Counts are schematic. |
| `division_pairs` | Number of paired divisions along a compound leaf. Set 1–32. Each division is a leaflet on a once-divided leaf or a pinna on a bipinnate leaf. |
| `leaflet_pairs` | Number of secondary leaflet pairs per pinna on a bipinnate leaf, 1–32. The diagram shows all pairs. The 3D model samples up to six primary pairs and four secondary pairs, or ten secondary pairs for a single primary pair. |
| `terminal_division` | Set true for one additional unpaired division at the tip, as on avellano. |
| `leaf_teeth`, `apiculate` | In the shoot diagram and detailed foliage, set an illustrative number of teeth per side or give a broad leaf a short pointed tip. Defaults are 0 and false. |
| `leaf_vein`, `petiole` | Optional RGB highlights for the midrib and leaf stalk. See litre and maqui. |
| `leaf_underside`, `thorn_count` | Optional RGB for the lower surface and number of points per spine cluster. Calafate uses three, [michay](https://www.curriculumnacional.cl/estudiante/621/articles-255542_recurso_pdf.pdf) five. Spines along the shoot are independent of teeth on the blade. |
| `leaf_scale`, `crown_density`, `flower_scale` | Visual multipliers in the range 0.1–3. Start at 1. Leaf scale controls relative blade size or width. |
| `inflorescence` | Rendering style. Choose `Standard`, `Pendant`, `Raceme`, `Spike`, `Tube`, `Lily`, `Star`, `Pouch`, `Cup`, `Plume`, `Rush`, `Rosette`, `Capitulum`, `Panicle`, `Orchid`, `Awned`, `Cyme`, `Umbel` or `Corymb`. Use `Capitulum` for a low bromeliad head, central by default or lateral with `Open`, and `Rosette` for a tall Puya spike. |
| `scape` | Optional RGB for the flowering stalk. Chagualillo has a red stalk against grey-green leaves. |
| `petals`, `flowers_per_cluster` | Optional integer counts. Petal count can represent visible tepals, lobes or lips. Use zero petals with a positive stamen count for a flower like corcolén. Cluster counts must be positive and simplify dense sprays and flower heads. Specialized shapes can override counts. |
| `stamens` | Optional number of visible stamens in the detailed flower study. When absent, the general model uses the petal count as a visual placeholder. Specialist forms can override this. |
| `floral_detail` | Optional detail geometry for the inset. Choose `Standard` for the default based on `inflorescence`, `LobedBell` for pendent three-lobed petals, `Stellate` for petals alternating with sepals, `Pompon` for a head of long filaments, `Globe` for a spherical head of small flowers, `Pea` for wings and keel, `Urn`, `Recurved` for a tube with reflexed tips, `FreeTepals` for four separate curved segments, `Trumpet` or `TwoLipped`. |
| `flower`, `flower_center` | Optional RGB bloom and center colors. Shrubs and herbs default to `accent` for blooms. Trees without `flower` omit visible blossoms, including wind-pollinated beeches. |

Use **Compare** to check changes. Press **F5** after saving. The app keeps the same two IDs and rotations when both entries are still present. For new species, check the leafy shoot, flowering season and winter state before adjusting overall size. The insets are schematic. The park uses simplified clusters and samples exposed shoots to keep large scenes responsive.

For [arrayán](https://biologia.utalca.cl/icb/?page_id=2244) and [ulmo](https://fundacionphilippi.cl/catalogo/eucryphia-cordifolia/) the large stamen counts in the file convey “numerous” visually. They are illustrative. [Quillay](https://fundacionphilippi.cl/catalogo/quillaja-saponaria/) uses ten within a reported range of ten to twelve. [Chilco](https://sib.gob.ar/especies/Fuchsia-magellanica) uses eight. [Alstroemeria](https://www.tandfonline.com/doi/full/10.1080/00173134.2010.529503) uses six. The flower insets for [espino](https://www.fotonaturaleza.cl/catalogo.php?Especie=1181) and [matico](https://fundacionphilippi.cl/catalogo/buddleja-globosa/) show an entire head. [Mayu](https://www.curriculumnacional.cl/estudiante/621/articles-255584_recurso_pdf.pdf) shows the relative lengths of the standard and keel.

The [boldo](https://biologia.utalca.cl/icb/?page_id=2209) inset represents a male flower. Its female flowers differ. [Corcolén](https://www.curriculumnacional.cl/estudiante/621/articles-255586_recurso_pdf.pdf) shows 36 filaments within the reported range of 30–50. [Huilli](https://fundacionphilippi.cl/catalogo/leucocoryne-ixioides/) has three fertile stamens and three sterile staminodes. The catalog counts the three fertile stamens. Shoot illustrations use selected traits, so fine differences in venation, hairiness and tooth spacing can be missing. See [lenga](https://www.chilebosque.cl/fac/fac_nothofagus_pumilio.html) and [ñirre](https://www.chilebosque.cl/fac/fac_nothofagus_antarctica.html) for examples of similar leaves.

## Add seasonal fruit

Copy this entry into `traits.json` for a branched tree, shrub or cactus. Keep a comma between fields.

```json
"fruit": {"shape": "Berry", "color": [51, 31, 64], "seasons": ["Autumn"], "scale": 0.76, "calyx": true}
```

Choose a form by comparing the [tree examples](tree-audit.md).

| `shape` | Visible form |
|---|---|
| `Berry` | Smooth fruit. Set `calyx` to true for the persistent four-part crown on arrayán and chequén. |
| `Drupe` | Oval stone fruit. Set `round` to true for a spherical drupe. |
| `Nut` | Rounded shell with a small projection at the tip, as on avellano. |
| `Follicle` | One hanging chamber with a longitudinal seam and projecting style, as on notro. |
| `Follicles` | Five open chambers in a star, as on quillay. |
| `Pod` | Flattened curved legume as on algarrobo. Set `round` to true for a thick, slightly bent pod as on espino. |

Use the optional `aspect` to set body length divided by width, excluding any stem or projecting style. For example, `2.8` gives a pod roughly 5.6 cm long for 2 cm of width. Values from 0.5 to 5 are supported for berries, drupes, nuts, single follicles and round pods. The artist's `scale` controls visibility relative to the tree, ranges from 0.1 to 3 and defaults to 1. List at least one season. Omit the field for trees without a fruit model. In **Specimen study** the selected season controls the fruit inset. The full plant observes both age and season. The separate `rasgos_fruit` trait is preserved as a reference.

## Adjust seasons

- `bloom` lists the approximate Chilean display seasons as an array, for example `["Spring", "Summer"]`. Spring covers September–November, summer December–February, autumn March–May and winter June–August. An empty array suppresses bloom. Grass displays include visible seed heads. Dates vary with latitude, elevation and rainfall.
- `habit` controls foliage persistence. Choose `Evergreen`, `Deciduous`, `SemiDeciduous`, `Perennial` or `Grass`. Use `autumn` to specify a fall RGB color. Winter foliage defaults to 100%, 0%, 42%, 30% or 80%, respectively.
- `winter_retention`, `summer_retention` and `autumn_retention` override seasonal persistence with a fraction from 0 to 1. For example, [palo rosado](https://www.cultura.gob.cl/wp-content/uploads/2023/03/antologia-ciudadana-lecturas-medioambiente.pdf#page=20) loses leaves in summer and blooms in winter. Its winter setting is 1 and summer setting is 0.09. [Huilli](https://www.scielo.cl/scielo.php?lng=en&nrm=iso&pid=S0365-28072004000200009&script=sci_arttext&tlng=es) has a summer resting period. The precise fractions are visual estimates.
- [Arrayán](https://www.chilebosque.cl/fac/fac_luma_apiculata.html) and [avellano](https://www.chilebosque.cl/fac/fac_gevuina_avellana.html) use a summer–autumn flowering window centered on the January–May period. [Espino](https://biblioteca.inia.cl/server/api/core/bitstreams/0394d5e9-5b4c-4fd5-b621-76aee9d98e9e/content) and [palqui](https://investigacion.conaf.cl/archivos/repositorio_documento/2018/11/002_2011-LIBRO.pdf#page=31) use deciduous foliage. Espino can flower before the leaves return.
- These controls describe a representative seasonal appearance. Reproductive maturity, individual flowering intervals and local rainfall triggers need separate observation. In particular, a visible flower spike on a young *Puya* indicates its morphology and potential bloom season.

## Rasgos-CL trait mapping

We matched 102 catalog names exactly to `accepted_species` in the [Rasgos-CL species table](https://github.com/dylancraven/Rasgos-CL/blob/a097417af7098b6a7568a4114d398e255687e772/Data/RasgosCL_aggregatedspp.csv). We copied 472 aggregate trait values. Missing observations are omitted. The annual profiles, leaf dimensions, seasonal windows, colors and geometry use separate sources and estimates. For example, the 25 m reference for arrayán gives no age at which that height is attained.

| Catalog field | Source trait | Matches | Interpretation |
|---|---|---:|---|
| `rasgos_max_height_m` | `Max_plant_height` | 101 | Species-level maximum in metres, used to check the estimates |
| `rasgos_leaf` | `Leaf_organization_1` | 98 | Simple or compound leaves |
| `rasgos_leaf_habit` | `Leaf_habit` | 92 | Published foliage habit, independent of the displayed `habit` |
| `rasgos_fruit` | `Fruit_type_2` | 94 | Fleshy or dry fruit wall |
| `rasgos_pollination` | `Pollination_syndrome_2` | 87 | Recorded syndrome, including wind, insect or animal pollination |

To update a record, filter by the binomial and `traitName`, check `traitUnit` and copy `traitValue`. Review observation counts and agreement before applying the aggregate to a local population. The renderer reads the separate visual fields so regional corrections can leave published values intact.

Credit to Alfaro, Pérez-Tello, Acevedo, Ovalle, Segovia & Craven (2023), [Rasgos-CL, a functional trait database of Chilean woody plants](https://doi.org/10.1111/geb.13755). Selected and reformatted under the [repository's](https://github.com/dylancraven/Rasgos-CL) [CC BY 2.0 license](https://creativecommons.org/licenses/by/2.0/).

## Evidence and limits

- Check accepted names, synonyms and regional ranges in the Universidad de Concepción [Catálogo de plantas vasculares de Chile](https://herbariodigital.cl/catalog/) and its [taxonomic list](https://static.herbariodigital.cl/docs/base_catalogo_plantas.pdf). The collection spans very different habitats. For example, [pata de guanaco](https://www.herbariodigital.cl/catalog/details/2843/) and [capachito](https://herbariodigital.cl/catalog/details/2406/) have different regional distributions. Choose locally appropriate taxa for a real project.
- For coigüe, roble and raulí, year-10 heights of 7.7, 8.4 and 8.46 m are rounded, unweighted averages of four open-plot means per species in [Bosque 24(3), table 5](https://www.scielo.cl/pdf/bosque/v24n3/Art02.pdf#page=7). Those mixed plantations near Lake Maihue are a size reference for the mockup. Conditions in a dense urban planting will differ. All intermediate years and crown diameters are estimates.
- For alerce, the [Universidad Austral de Chile arboretum study](https://arboretumuach.cl/Descargas/art10.pdf) measured two stands in Valdivia ten years after planting three-year-old nursery stock. Averaging the two stand means gives a year-10 height of 2.75 m rounded and crown diameter of 1.74 m. Earlier points in both curves are estimates.
- [INFOR's avellano plantations](https://revista.infor.cl/index.php/infor/article/view/466) provide a growth scale check for older trees. The [ODEPA pasture guide](https://www.odepa.gob.cl/wp-content/uploads/2010/02/Manejo_sostenible_de_praderas.pdf#page=93) describes 1–1.5 m stems in junquillo. The demo uses the midpoint for a mature clump.
- Araucaria uses the sun-grown juvenile rate in the [growth notes](growth-research.md), consistent with the [Ministry of the Environment species account](https://clasificacionespecies.mma.gob.cl/wp-content/uploads/2019/10/Araucaria_araucana_14RCE_FINAL.pdf). Early vigor for romerillo reflects a [Santiago urban planting trial](https://pmc.ncbi.nlm.nih.gov/articles/PMC12526016/), which measured seasonal shoot growth. The app does not equate seasonal shoot growth of romerillo with its annual increase in height. Height descriptions in [Alstroemerias chilenas](https://www.corma.cl/wp-content/uploads/2020/01/Alstroemerias-Chilenas.pdf) provide a scale check for the eight *Alstroemeria* records.
- Site effects can be large. For example, [INFOR's quillay study](https://bibliotecadigital.infor.cl/bitstream/handle/20.500.12220/18862/26578.pdf?isAllowed=y&sequence=1#page=27) reports height gains around 10–15 cm per year in its study area, much lower than this demo's favorable scenario. Replace the illustrative curves with local measurements before making field decisions.

## Regional starting points

The [sclerophyll guide](esclerofilo.md) covers the three **Esclerófilo** mixes and the additional 14 tree references.

The [planting templates](../data/templates.json) reference stable catalog IDs. Each pair in `mix` gives a species and relative weight by individual. Check the regional palette before adjusting the weights. The values for density, clustering and composition are design assumptions. A forest inventory or local site survey can support a more specific mix.

- **Central woodland** and **Miyawaki grove** draw on central Chile's sclerophyll forest. Quillay, peumo, espino, maitén and boldo appear together in [CONAF's forest type descriptions](https://oficinavirtual.conaf.cl/archivos/recursos/normativas_instructivos/Normativa%20Forestal_Version_octubre%202025.pdf#page=64). The grove uses [dense planting across layers](miyawaki.md).
- **Sunny meadow** gives 45 of 100 parts to [*Nassella laevissima*](https://www.pumahuida.cl/especies/nassella-laevissima/), a grass suited to full sun. Try it on an open margin and check whether adjacent crowns shade it by year 10.
- **Southern forest** uses coigüe and ulmo in the upper canopy, with avellano and arrayán in lower strata. See [CONAF's Chiloé management plan](https://www.conaf.cl/centro-documental/plan-de-manejo-del-pn-chiloe/?filename=PN+Chiloe.pdf&ind=1719514684738&refresh=68bbcb01616321757137665&wpdmdl=60016#page=79).
- **Patagonian edge** combines lenga, ñirre, calafate and chaura, all recorded in the Aysén deciduous forest of [Parque Nacional Patagonia](https://www.conaf.cl/parque_nacionales/parque-nacional-patagonia/). Several grasses share the name coirón. The catalog uses [*Festuca gracillima*](https://herbariodigital.cl/catalog/details/3744/), one of the species recorded in Aysén.

## Botanical references by species

Use these accounts for the original 74 records and the [regional guide](native-flora.md) for the 76 additions. Each folder's `sources.json` connects specific measurements and display choices to the references. For example, peumo can have alternate or nearly opposite leaves, and the renderer uses one arrangement per species.

| Trees | Shrubs | Grasses, rushes and flowers |
|---|---|---|
| [Arrayán](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&epi=186&id=122339) | [Chilco](https://www.curriculumnacional.cl/sites/default/files/newtenberg/614/articles-254404_recurso_pdf.pdf#page=1) | [Amancay](https://gefhumedales.mma.gob.cl/wp-content/uploads/2022/06/GUIA_FLORA_COSTERA_23-06-2022.pdf#page=94) |
| [Quillay](https://oficinavirtual.conaf.cl/recursos/man_tec_otros/Fichas%20de%20especies/Quillay.pdf#page=1) | [Murtilla](https://fundacionphilippi.cl/catalogo/ugni-molinae/) | [Alstroemeria](https://www.corma.cl/wp-content/uploads/2020/01/Alstroemerias-Chilenas.pdf#page=70) |
| [Peumo](https://www.chilebosque.cl/fac/fac_cryptocarya_alba.html) | [Calafate](https://www.corma.cl/wp-content/uploads/2023/03/Guia-Plantas-de-Alta-Montana-2022-WEB.pdf#page=108) | [Azulillo](https://fundacionphilippi.cl/catalogo/pasithea-caerulea/) |
| [Boldo](https://www.museoschile.gob.cl/sites/www.museoschile.gob.cl/files/2024-06/Boldo.pdf#page=1) | [Michay](https://simbio.mma.gob.cl/Especies/VistaImpresion/7519) | [Capachito](https://repositorioambiental.mma.gob.cl/wp-content/uploads/2019/09/Libro-Colorear-1.pdf#page=52) |
| [Maitén](https://fundacionphilippi.cl/catalogo/maytenus-boaria/) | [Corcolén](https://www.chilebosque.cl/fac/fac_azara_serrata.html) | [Añañuca](https://fundacionphilippi.cl/catalogo/zephyranthes-bagnoldii/) |
| [Canelo](https://www.chilebosque.cl/fac/fac_drimys_winteri.html) | [Romerillo](https://www.corma.cl/wp-content/uploads/2023/03/Guia-Plantas-de-Alta-Montana-2022-WEB.pdf#page=64) | [Pata de guanaco](https://simbio.mma.gob.cl/Especies/Details/17708) |
| [Araucaria](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122237) | [Colliguay](https://fundacionphilippi.cl/catalogo/colliguaja-odorifera/) | [Lirio del campo](https://simbio.mma.gob.cl/Especies/VistaImpresion/6927) |
| [Palma chilena](https://clasificacionespecies.mma.gob.cl/wp-content/uploads/2019/12/Jubaea_chilensis_16RCE_PAC.pdf#page=25) | [Palqui](https://fundacionphilippi.cl/catalogo/cestrum-parqui/) | [Coirón](https://www.mhnv.gob.cl/sites/www.mhnv.gob.cl/files/images/articles-96119_archivo_03.pdf#page=16) |
| [Coigüe](https://chilebosque.cl/fac/fac_nothofagus_dombeyi.html) | [Mayu](https://www.corma.cl/wp-content/uploads/2020/03/arbustos-para-web.pdf#page=276) | [Cortadera](https://www.curriculumnacional.cl/estudiante/621/articles-261100_recurso_01.pdf#page=103) |
| [Roble](https://www.chilebosque.cl/fac/fac_nothofagus_obliqua.html) | [Quebracho](https://fundacionphilippi.cl/catalogo/senna-candolleana/) | [Junquillo](https://gefhumedales.mma.gob.cl/wp-content/uploads/2022/06/GUIA_FLORA_COSTERA_23-06-2022.pdf#page=106) |
| [Lenga](https://www.chilebosque.cl/fac/fac_nothofagus_pumilio.html) | [Matico](https://www.chilebosque.cl/fac/fac_buddleja_globosa.html) | [Chagual](https://clasificacionespecies.mma.gob.cl/wp-content/uploads/2019/10/Puya_chilensis_P07.pdf#page=1) |
| [Ñirre](https://www.chilebosque.cl/fac/fac_nothofagus_antarctica.html) | [Ñipa](https://fundacionphilippi.cl/catalogo/escallonia-rubra-var-rubra/) | [Nalca](https://colegiodearqueologos.cl/wp-content/uploads/2017/11/guia-de-campo_plantas-silvestres-comestibles-y-medicinales-de-chile-y-otras-partes-del-mundo.pdf#page=92) |
| [Raulí](https://bibliotecadigital.infor.cl/bitstream/handle/20.500.12220/17367/25076.pdf?isAllowed=y&sequence=1#page=8) | [Taique](https://www.corma.cl/wp-content/uploads/2020/03/arbustos-para-web.pdf#page=134) | [Calle-calle](https://airenuble.mma.gob.cl/wp-content/uploads/2024/05/06_Guia-Areas-Verdes-Chillan.pdf#page=91) |
| [Hualo](https://simbio.mma.gob.cl/Especies/Details/7129) | [Pichi](https://simbio.mma.gob.cl/Especies/Details/7295) | [Huilli](https://fundacionphilippi.cl/catalogo/leucocoryne-ixioides/) |
| [Notro](https://simbio.mma.gob.cl/Especies/Details/15361) | [Chaura](https://fundacionphilippi.cl/wp-content/uploads/2018/10/guia-de-campo_plantas-silvestres-comestibles-y-medicinales-de-chile-y-otras-partes-del-mundo1.pdf#page=36) | [Maicillo](https://fundacionphilippi.cl/catalogo/sisyrinchium-striatum/) |
| [Ulmo](https://www.chilebosque.cl/fac/fac_eucryphia_cordifolia.html) | [Zarzaparrilla](https://www.curriculumnacional.cl/614/articles-255506_recurso_pdf.pdf#page=1) | [Nassella](https://www.herbariodigital.cl/catalog/details/5120/) |
| [Avellano chileno](https://www.chilebosque.cl/fac/fac_gevuina_avellana.html) | [Guindo santo](https://clasificacionespecies.mma.gob.cl/wp-content/uploads/2019/10/Eucryphia_glutinosa.pdf#page=1) | [Tulipán del monte](https://www.corma.cl/wp-content/uploads/2020/03/guia-de-campo-orquideas-2015-web.pdf#page=26) |
| [Espino](https://biblioteca.inia.cl/server/api/core/bitstreams/0394d5e9-5b4c-4fd5-b621-76aee9d98e9e/content#page=1) | [Salvia chilena](https://chileanendemics.rbge.org.uk/es/taxa/lepechinia-salviae-lindl-epling) | [Chagualillo](https://chileanendemics.rbge.org.uk/es/taxa/puya-coerulea-lindl-var-coerulea) |
| [Alerce](https://www.sag.gob.cl/sites/default/files/Cupressaceae%2520nativas%2520libro.pdf#page=29) | [Chuquiraga](https://bibliotecadigital.ciren.cl/bitstream/handle/20.500.13082/33300/GUIA-Flora-y-Fauna.pdf#page=157) | [Azulillo cordillerano](https://fundacionphilippi.cl/catalogo/tecophilaea-cyanocrocus/) |
| [Fuinque](https://www.chilebosque.cl/fac/fac_lomatia_ferruginea.html) | [Palo rosado](https://www.cultura.gob.cl/wp-content/uploads/2023/03/antologia-ciudadana-lecturas-medioambiente.pdf#page=20) | [Flor de la cuncuna](https://www.corma.cl/wp-content/uploads/2023/03/Guia-Plantas-de-Alta-Montana-2022-WEB.pdf#page=116) |
