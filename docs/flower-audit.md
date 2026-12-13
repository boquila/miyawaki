# Visual audit of shrubs, grasses and flowers

I reviewed the 20 shrub and 20 herb or grass models in the bundled catalog, including year 10 portraits in their first listed flowering season. I also checked the close-ups produced by the comparison renderer. The goal was to identify a plant from a combination of habit, leaves and flowers, especially where color alone makes two species hard to distinguish. This was a visual review against published descriptions. A Chilean botanist has yet to validate the results.

## What to check in the app

Compare these pairs in their flowering season. Rotate the model to check how each flower attaches to its stem. The close-up shows the structure of an individual flower or head at an independent scale.

| Pair or group | Diagnostic feature used in the model |
|---|---|
| Coirón and flechilla | The compact tuft and short heads of coirón contrast with the arching blades and open, bent-awned panicles of [Nassella laevissima](https://www.scielo.cl/pdf/gbot/v64n2/art01.pdf#page=34). |
| Cortadera and junquillo | [Cortaderia selloana](https://www.rhs.org.uk/plants/4431/cortaderia-selloana/details) has arching leaves and pale, feathered plumes. The brown [Juncus procerus](https://app.floraargentina.edu.ar/new-app/cono-sur/especie.php?id=23744&origen=externo) clusters sit beside a continuing upright bract. |
| Calle-calle and maicillo | Both have fans of sword-shaped leaves. [Libertia](https://escenarioshidricos.cl/wp-content/uploads/2026/02/Macrofitas-Bioindicadoras-Mallolafken_.pdf#page=64) has three large white segments alternating with three small ones. [Sisyrinchium](https://fundacionphilippi.cl/catalogo/sisyrinchium-striatum/) has whorls of pale yellow flowers, brown veins and three stamens. |
| Huilli, azulillo and azul de cordillera | [Leucocoryne](https://fundacionphilippi.cl/catalogo/leucocoryne-ixioides/) has stalks radiating from a common point, three fertile stamens and three sterile staminodes. [Pasithea](https://fundacionphilippi.cl/catalogo/pasithea-caerulea/) bears blue flowers on a branching stem. [Tecophilaea](https://powo.science.kew.org/taxon/urn%3Alsid%3Aipni.org%3Anames%3A285875-2/general-information) has a short stalk and a white throat. |
| Chagual and chagualillo | Look for a serrated rosette, stout flowering stalk and tubular flowers. [Puya chilensis](https://fundacionphilippi.cl/catalogo/puya-chilensis/) has yellow-green blooms and bare branch tips. The [Puya coerulea](https://ma.daemlinares.cl/wp-content/uploads/2019/07/joyas-de-do%C3%B1ihue-y-la-r.n.-robleria-del-cobre-de-loncha.pdf#page=84) study emphasizes a red stalk and blue-violet flowers. |
| Facelia and the orchid | [Phacelia secunda](https://fundacionphilippi.cl/wp-content/uploads/2023/05/Guia-Plantas-de-Alta-Montana.pdf#page=116) has a curled cyme that ends in buds. The [Chloraea alpina](https://www.corma.cl/wp-content/uploads/2020/03/Guia-de-Campo-Orquideas-de-Chile-2006.pdf#page=32) close-up shows its fused column, three-lobed lip and five raised ridges. |
| Calafate and michay | Look for node spines, smaller oval leaves and isolated golden flowers in [calafate](https://fundacionphilippi.cl/wp-content/uploads/2023/05/Guia-Plantas-de-Alta-Montana.pdf#page=108). Michay has spiny leaf margins and hanging clusters. |
| Murtilla, chaura and chilco | [Ugni](https://www.nzflora.info/factsheet/taxon/Ugni-molinae.html) has overlapping pale bell petals and short stamens. [Gaultheria](https://fundacionphilippi.cl/wp-content/uploads/2018/10/guia-de-campo_plantas-silvestres-comestibles-y-medicinales-de-chile-y-otras-partes-del-mundo1.pdf#page=36) has a constricted white urn. [Fuchsia magellanica](https://fundacionphilippi.cl/catalogo/fuchsia-magellanica/) has four red sepals, shorter purple petals and eight conspicuous stamens. |
| Pichi, romerillo and corcolén | [Fabiana](https://fundacionphilippi.cl/wp-content/uploads/2018/10/guia-de-campo_plantas-silvestres-comestibles-y-medicinales-de-chile-y-otras-partes-del-mundo1.pdf#page=33) has small overlapping scales along the twigs. Romerillo has narrow projecting leaves. [Azara serrata](https://biologia.utalca.cl/icb/?page_id=2182) has toothed leaves and tufts of yellow stamens. |

## Editing and verification

Start with the [catalog guide](plants.md). The design borrows [PlantStudio's separation of branches, stalks and flower arrangement](https://kurtz-fernhout.com/PlantStudio/help/plantstudioInflorescence_parameters.html). The implementation draws the geometry from scratch in Rust.

- Use `inflorescence` to choose a head or stalk layout. `Awned` belongs to `Grass`, while `Cyme` and `Umbel` belong to `Flower`. Set `scape` to an RGB triplet for a contrasting flower stalk.
- `petals: 0` with a positive `stamens` value draws a stamen tuft. Omitting `petals` leaves the flower count unspecified. `thorn_count` controls the arms on the woody spines. `leaf_teeth` affects a sample of exposed oval and lanceolate leaves.
- For a new geometry family, edit `src/models/ground/herbs.rs`, `src/models/ground/shrubs.rs` or `src/models/ground.rs`. Check `src/models/ground/macro_view.rs` and `src/models/details.rs` separately for the comparison close-up.
- Run `cargo test --offline models::` once dependencies are cached. These tests cover finite geometry, nominal flowering dimensions, seasonal selection, leaf placement, flower head parameters and macro rendering. Visually check the edited species at planting and year 10, both in and out of bloom.

## Limits

The models exaggerate small features, abbreviate dense clusters and simplify the number of visible leaves, teeth and stamens. The three Alstroemerias still share an illustrated tepal pattern. The model omits fruit development, geographic variation and flower-by-flower timing. Bloom windows illustrate possible appearance, including for slow-maturing plants such as Puya. They cannot establish the first flowering age, whether a given planting will flower or whether a particular identification is correct.
