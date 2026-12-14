# How the plants develop

Open a tree in **Specimen study**. Turn on **Fixed scale** and **Wood only**, then drag across the height chart. The first switch keeps one camera scale for the life of this specimen. The second isolates the woody framework of a branching tree, including evergreen species. Turn it off to check leaves, flowers and fruit. Compare the same quillay at two ages below.

| Year 3 | Year 10 |
|---|---|
| ![Small quillay at fixed scale](../assets/screenshots/seedling.png) | ![Older quillay at the same scale](../assets/screenshots/framework.png) |

## Growing beside other trees

In the second decade, the model slows scaffold aging to 32% of its initial rate as the leader slows. This keeps older structural branches lower in the crown. The rate is a modeling assumption in `src/models/trees/shoots.rs`. The [annual growth taper](plants.md) can be adjusted per species. The catalog describes a surviving specimen in open space.

In the park, the crown solver in `src/crowns.rs` uses a grid of 3 m cells. It indexes all trees, including patch stems that are too distant to draw. For each visible tree it looks up neighbors within the sum of their projected radii. It keeps the strongest competitor in each of eight directions, weighted by relative height and overlap.

Two equally wide trees share the space halfway between their stems. A wider tree receives proportionally more room. Compression eases in over the first 12% of overlap. Branches and foliage approach the boundary gradually while the stem location and all vertex heights stay fixed. The limit relaxes above the neighboring crown, with 5% headroom for leaf tips. The selection ring samples this envelope at 65% of the tree height. The mean is the average of 16 diameters through the stem. It can be much wider than the gap along one row.

[Van der Zee et al.](https://pmc.ncbi.nlm.nih.gov/articles/PMC8557382/) describe how neighboring crown surfaces fit together in three dimensions. The app approximates that behavior for design review. Its coefficients have no local field calibration. Contact can remain at first touch, among dense clusters and between individual shoots. The solver does not simulate wind, branch fractures, water competition, shade-driven mortality or self-thinning. Moving a neighbor changes the current estimate immediately. No pruning history accumulates when scrubbing time.

## Correcting one species

Edit the species’ [growth.json](../data/plants/quillay/growth.json) and press **F5**. Keep the existing ID to update saved designs. The [plant guide](plants.md) explains the annual size arrays and seasonal fields. The [growth notes](growth-research.md) identify measured time points and assumptions. This example shows a subset of the controls for quillay. Merge the relevant fields into the existing record.

```json
{
  "first_bloom_year": 3,
  "observations": [
    {"year": 1, "height_m": 0.56, "collar_mm": 6.94, "survival_pct": 99.4},
    {"year": 3, "height_m": 0.53, "collar_mm": 6.5, "survival_pct": 80, "comparison_only": true},
    {"year": 4, "height_m": 0.76, "collar_mm": 17.7, "survival_pct": 89, "comparison_only": true}
  ],
  "growth": {
    "branches_per_year": 2,
    "branch_life_years": 6.5,
    "crown_opening_years": 8,
    "branch_rise": 0.48,
    "leaf_length_cm": 3,
    "leaf_width_cm": 1.75
  }
}
```

The optional `observations` array belongs at the species level. Enter positive heights in metres and optional root-collar diameters in millimetres, sorted by year from 0 to 20. The chart plots these observations as ochre rings over the green design curve. Hover over the chart for exact values. Changes to reference heights never overwrite the design curve. To make the model follow them, edit the corresponding annual values in `height_m` and update `spread_m` separately. Document the site and assumptions in `growth_source`.

Set `comparison_only` to true for a separate site, cohort or management regime. Its measurements appear on hover as **Other sample**. The stem calculation skips those observations entirely. Omit the flag for a calibration point.

The optional `survival_pct` is the percentage alive in that study sample, from 0 to 100. Omit it for an unknown rate. It does not remove plants or predict losses in the design.

The remaining collar measurements anchor stem thickness. The model preserves relative slenderness until the first observed diameter, interpolates linearly between observations and blends to the illustrative taper over five years after the last measurement. Bark texture, roots and small variations in the cross section extend beyond the nominal radius.

All fields in `growth` are optional. Start with `height_m` and `spread_m`. They specify the envelope of a surviving plant, including the crown. Each past year's height determines where a piece of the leader ends. Editing year two also moves the limbs attached to that growth unit in later years. New stems emerge from the base on multi-stemmed trees. Spacing, light, rainfall and neighboring crowns do not drive the curves.

| Field in `growth` | What it controls |
|---|---|
| `nursery_branches` | Initial visible primary axes. Default 4 for layered trees and 5 otherwise. |
| `branches_per_year` | New primary axes initiated per year, averaged over time. Defaults range from 1.75 to 2.25 by architecture. Small side shoots are separate. |
| `branch_zone_start` | Earliest insertion point for a long branch as a fraction of each year's new leader. Zero distributes nodes throughout the year's extension. Values closer to one concentrate stronger branches near its tip. |
| `bud_delay_years` | Delay from node formation to a long lateral branch. Default 0.38 years plus a seeded offset of up to 0.12. Secondary branches wait for the corresponding parent segment and the same base delay. |
| `branch_life_years` | Typical time to retirement of a primary axis. Default 7. Lower nursery branches retire earlier. Foliage thins in the last 1.35 years and then the limb drops. Dead snags and wounds are omitted. |
| `crown_opening_years`, `branch_rise` | Duration of the transition to the later habit, and the typical fraction of remaining leader height that a scaffold rises. Both affect future extensions. A larger rise makes branches more upright. |
| `crown_widest_at` | Relative height where the upper crown begins to narrow. Accepts 0.25 to 0.85. Omit for the default envelope. |
| `leader_wave`, `basal_splay` | Lateral bend amplitude as a fraction of crown radius (0–0.38) and outward lean per metre of stem extension near the base (0–0.65). Strong bends use an intermediate section that preserves earlier branch junctions. |
| `branch_girth` | Radius multiplier for scaffold branches, 0.5–1.65. The root collar retains its own calibration. |
| `spray_depth` | Vertical thickness multiplier for foliage on side branches, 0.35–1.5. Smaller values make flatter tiers. |
| `secondary_drop` | Downward deflection of outer secondary branches as a fraction of height, 0–0.26. Develops over 2.5 years and inclines the outer leaves. |
| `leaf_length_cm`, `leaf_width_cm` | Blade length and full width. See the [34-species measurement table](leaf-dimensions.md). Close shoots limit leaves to the available space. Exposed crown clusters magnify some blades to represent overlapping foliage. |
| `leaf_life_years` | Retention of leaves on dated annual shoots, or the life of a palm frond. Season settings can remove leaves earlier. Interior foliage and distant crowns simplify this history. |
| `shoot` | Optional node and lateral model for opposite leaves. See the arrayán example below. |
| `node_curve` | Optional annual shoot lengths and node counts for alternate leaves in two or three rows. Use only one of `node_curve` and `shoot` per species. |
| `whorl_interval_years` | Time between tiers on a `Whorled` tree. |
| `fronds_per_year`, `pinnate_year` | Rate of frond initiation on a `Palm` and first eligible planting year for new, divided fronds. Existing blades keep their original form. |

The seed is permanent. Rewinding reconstructs the same nodes, branch angles and surviving wood. Old axes thicken, and each extension adds a segment. Short terminal sprays, thorns and fine forks are procedural approximations. The envelope and hierarchy are most detailed on individual nearby plants. [Distant models](patches.md) retain changes in habit and age with fewer branches, and [seasonal settings](plants.md#adjust-seasons) act independently.

## Evidence behind the controls

**Arrayán.** [Puntieri et al. (2018)](https://ri.conicet.gov.ar/server/api/core/bitstreams/3cce5386-50ce-4fb9-b116-fe5b1445c14e/content#page=5) examined 312 annual shoots in Patagonia. Their short, intermediate and long groups had 2–7, 8–20 and 21–46 nodes. The arrays below follow that order. The first probability describes developing branches during extension. The second describes bearing some reproductive structures in the sampled population. The renderer applies that second probability to representative outer twigs after maturity and season checks. It does not predict fruit set.

```json
{
  "shoot": {
    "length_mm": [38, 139],
    "long_internode_mm": 12,
    "branch_probability": [0.032, 0.63, 0.951],
    "reproductive_probability": [1, 0.849, 0.293]
  }
}
```

The two lengths approximate the cumulative spacing to nodes 7 and 20 from figure 4. For longer shoots, each additional 12 mm gives one more estimated node up to 46. These three inputs are approximations. The paired leaves rotate 90° at successive nodes and shrink near the tip. Longer shoots have an early growth maximum around node nine and frequent branching around nodes nine to eleven. The representative lateral count and size remain illustrative. This study concerns shoots. A 20 cm lateral extension cannot be read as a 20 cm increase in tree height.

**Coigüe and lenga shoots.** [Puntieri et al. (2001), table 1](https://www.ojs.darwin.edu.ar/index.php/darwiniana/article/download/193/180/384#page=5) measured annual shoots on young trees in Río Negro, Argentina. The study sampled 52 trees of each species. Coigües were 10–15 years old and lengas 12–20. The authors grouped shoots by node count. The park uses the group means in reverse to estimate nodes from shoot length. Applying this approximation to younger planting stock and to shoots already bearing lateral branches is uncertain.

| Species | 7–10 nodes | 11–20 nodes | 21–41 nodes |
|---|---|---|---|
| Coigüe | 2.5 cm, 8 nodes | 11.7 cm, 14.5 nodes | 35.2 cm, 25.9 nodes |
| Lenga | 1.5 cm, 7.4 nodes | 15.6 cm, 15.1 nodes | 38 cm, 24.1 nodes |

To recalibrate coigüe, update the corresponding entries in both arrays under `growth`. Keep three increasing positive values in each. The model interpolates linearly from zero through the means and extends the last slope. It rounds to whole nodes and caps the result at 41. This affects leaves on individual shoots. The number of main branches and annual tree heights remain independent.

```json
{
  "node_curve": {
    "length_cm": [2.5, 11.7, 35.2],
    "mean_nodes": [8, 14.5, 25.9],
    "basal_scales": 2,
    "third_rank_above_cm": 30
  }
}
```

The first few nodes bear scale leaves. The renderer subtracts `basal_scales` before spacing the green leaves, using two for [coigüe, table 2](https://doi.org/10.1139/b00-069) and four for [lenga, based on proximal lateral buds](https://publications.cirad.fr/une_notice.php?dk=477692). These are representative counts. A 35.2 cm coigüe shoot consequently draws 24 green leaves. [Barthélémy et al. (1999)](https://botanicaargentina.org.ar/wp-content/uploads/2018/08/29-38005.pdf#page=5) describe two rows of leaves on most shoots and three on some vigorous coigüe shoots. Coigüe uses three rows above 30 cm when the estimate exceeds 20 nodes. Omit `third_rank_above_cm` for two rows throughout, as in lenga.

**Leaf survival.** [Lusk and colleagues, table 1](https://besjournals.onlinelibrary.wiley.com/doi/10.1111/j.1365-2435.2008.01384.x) give means of 0.8 years for maqui, 2.8 for ulmo and fuinque, 3.8 for arrayán and 5.2 for avellano. [A southern Chilean rainforest study](https://besjournals.onlinelibrary.wiley.com/doi/10.1111/1365-2745.13314) lists one year for notro. Coigüe uses [2.1 years in Puyehue seedlings](https://www2.udec.cl/~egianoli/Ann_Bot-2011-Lusk-419-28%5B1%5D.pdf#page=3). [A different mixed stand](https://bsapubs.onlinelibrary.wiley.com/doi/10.2307/2656765) gave three to four years for coigüe and four to five months for roble and lenga. The latter two use 4.5 months, rounded to the nearest visible cohort at whole-year steps. Winter hides deciduous leaves. Adult belloto del sur in [Hornillos ravine, Linares](https://revistaschilenas.uchile.cl/handle/2250/153285?show=full) retained leaves for three to four years. The model uses a midpoint of 3.5 years across ages.

**Branching.** [Coigüe and lenga](https://pmc.ncbi.nlm.nih.gov/articles/PMC4243677/) have differentiated annual growth units and delayed branches. They use a one-year delay. Young [coigüe](https://pmc.ncbi.nlm.nih.gov/articles/PMC4233779/) can produce one to three vigorous branches near the distal end of each annual leader unit. The model concentrates them in the last 32% of this segment, compared with the last 52% for lenga. The fractions are illustrative and can be changed with `branch_zone_start`. The shorter delay for [roble and raulí](https://revistas.unc.edu.ar/index.php/BSAB/article/download/6262/7348) is illustrative. Boldo starts with two visible branches and adds two per year. The year-three count of eight and the net gain of six at [El Yali](https://bibliotecadigital.infor.cl/bitstream/handle/20.500.12220/27297/boldo-final.pdf#page=82) imply a starting count of two. This treats total branch counts as a proxy for visible primary axes. The timing within each year and the rate after year three are estimates. [Quillay](https://www.jardibotanic.org/fotos/pdf/publicacion_3_82_THE-MONUMENTAL-ARBORETUM-ENGLISH.pdf#page=179) changes from a relatively narrow young crown toward a spreading one. The transition duration is assumed.

| Araucaria | Palma chilena |
|---|---|
| ![Young Araucaria with four distinct levels](../assets/screenshots/araucaria.png) | ![Juvenile palm with simple leaves and new divided fronds](../assets/screenshots/palm.png) |

**Araucaria.** [Lusk and Le-Quesne](https://rchn.biologiachile.cl/pdfs/2000/3/Lusk_%26_Le-Quesne_2000.pdf) report a mean 2.1 years per whorl and 351 mm between whorls in sun. Each new tier attaches at the leader height on its emergence date. One tier is present at planting, an assumption about stock age. To model the shaded comparison, change both the interval to 2.6 and the height increments to 0.111 m per year. The editor does not infer shade from other trees.

**Palma chilena.** [Juvenile MRI observations](https://pmc.ncbi.nlm.nih.gov/articles/PMC9233369/) inform the 139.5° divergence angle and leaf counts. With assumed three-year-old stock, new fronds become pinnate around biological age five, following [Guzmán et al.](https://revistas.unal.edu.co/index.php/cal/article/view/68728) and [the Chilean species assessment](https://clasificacionespecies.mma.gob.cl/wp-content/uploads/2019/12/Jubaea_chilensis_16RCE_PAC.pdf#page=3). Six starting leaves, 1.65 new fronds per year and 5.8 years of retention approximate the observed counts. The retention is extrapolated from [older palms](https://www.treesandshrubsonline.org/articles/jubaea/jubaea-chilensis/). The low base represents overlapping sheaths. The tree remains juvenile over the entire simulation.
