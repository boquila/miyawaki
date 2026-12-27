# Plan by area

For a blank site, click **New park**, name it, choose dimensions or the **20 ha** preset and select **Create park**. Sites of at least one hectare open in Patch planner. **Site size → Apply changes** keeps existing positions and rejects dimensions that would cut them off.

Choose **Scenarios → Reserva Central → Patch planner** to explore the five-patch [Reserva Central design](../data/reserva-central.json). This opens an editable copy of the example. Choose **Ctrl+Z** to restore your previous layout.

For an 80 ha site open [Parque Los Arrayanes](../data/scenarios/arrayanes.json). The lake groves overlap the mixed woods. Later patches carve out the glades, circular lawns and boardwalk planting bed. The bed has individually placed trees and flowers so editing the surrounding grove keeps the entrance intact.

![A 500 by 400 metre site with a walking path, woodlands, meadow and two denser groves](../assets/screenshots/site.png)

## Draw and adjust

1. Click **Draw patch** to start a new boundary using the current mix. Select a template, then drag a rectangle. For a polygon, click the corners and press Enter or click the first corner. **Ctrl+Z**, Backspace or a right-click removes the last corner. **Ctrl+Y** restores it. Finish the shape before saving or switching tools. Esc cancels the draft.
2. In God view, right-click open ground in a patch to edit it directly. In Patch planner, select a patch by clicking inside its boundary or choosing its number in the menu. The menu also reaches areas hidden by other patches. **Changes to the mix now edit that patch.** Choose **New patch** from the list or **Draw patch** before changing the template for another area.
3. Drag a white corner to reshape a selected patch. Drag a green **+** to add a corner. Zoom in for shorter edges. Right-click a corner to remove it. A patch needs at least three corners. Drag its green number and area badge to move it. **Ctrl-drag** the badge to copy it. Use **Remix** to change the random seed. Delete removes a selected patch. Undo and redo include the rules and geometry.
4. **Fill site** creates a patch over the whole site. When patches already exist this button reads **Cover site**. Fully covered patches under a full-site rectangle are dimmed. Remove or reshape the rectangle to reveal them. Later patches take priority, so a clearing cuts out earlier planting. The displayed area measures the polygon. The plant count reflects the path and all later boundaries. Manual placements stay independent and can overlap patches.
5. Scroll to zoom. Drag away from the handles to pan, or right-drag while drawing. Close the planner to return to the previous camera. The fit button returns to the north-up plan. The scale bar measures horizontal distance. Grid spacing adapts to zoom.
6. Double-click the plan to see that location in 3D. On large sites **Walk** starts near the overhead focus when zoomed in or on a nearby path at whole-site scale. Click a plant while walking or hover it and press **I** to inspect the full specimen. Esc returns you to the previous view.

In God view, right-click a generated plant or select it and click **its name ▾** to change one individual. Hover over an option to preview the replacement in place. The design saves the choice by stem seed in the patch's `swaps` list. Quantities and CSV exports include the change. The mix weights stay the same. Resizing a patch or changing density can move or hide a stem. **Remix** generates new seeds and clears individual swaps. A copied patch also starts with fresh seeds.

![A closer look inside the first woodland](../assets/screenshots/grove.png)

## Choose a mix

The three [Esclerófilo templates](esclerofilo.md) cover hillside, dry valley and ravine settings. The library search accepts mix names with or without accents.

The [template file](../data/templates.json) includes fourteen illustrative plantings and a clearing. Check the [regional notes](plants.md#regional-starting-points) before adapting them. **Plants / m²** controls total density. Click a number to type or drag to adjust. Use **Clump** to increase the distance in metres over which nearby individuals tend to share a species. At zero, species are independently sampled.

### Six more Chilean habitats

The habitat references below informed the species choices. The densities, weights and clump sizes are design examples. Each template distributes plants within the entire polygon. Draw separate patches for a wet bank and a dry terrace. The editor does not infer a water table, flood exposure or shade from a pond or the surrounding crowns.

| Template | How to use it |
|---|---|
| Pampa del Tamarugal | Start sparse. Tamarugo and brea occur where roots can reach groundwater in the [northern interior thorn forest](https://simbio.mma.gob.cl/Ecosistemas/Details/31). Dry ground alone cannot establish this community. |
| Northern river terrace | Try chañar and algarrobo blanco with brea and grama salada. Reserve sauce chileno for the wettest ground. [Tarapacá’s biodiversity strategy describes these vegetation layers](https://metadatos.mma.gob.cl/sinia/articles-48829_estrategia_Conservacion_Biodiversidad_R_Tarapaca.pdf#page=38). [Oasis del Chañar](../data/scenarios/chanar.json) separates three planting zones across the valley. |
| Central rocky slope | Place groups of quisco and colliguay among scattered quillay and litre. [The Andean sclerophyll forest record](https://simbio.mma.gob.cl/Ecosistemas/VistaImpresion/44) describes sunny exposures. [Mirador del Quisco](../data/scenarios/quisco.json) adds a separate bed with sandillón and chagualillo. |
| Valdivian canopy | Use tineo, tepa, olivillo, ulmo and smaller evergreen trees for the main stand. The [coastal temperate forest record](https://simbio.mma.gob.cl/Ecosistemas/VistaImpresion/75) describes the canopy and its associated species. |
| Fern garden | Use a smaller, sheltered patch with damp soil. In [Sendero del Tineo](../data/scenarios/tineo.json), ampe, costilla de vaca and palito negro grow with chilco and evergreen trees. Check the [habitat of ampe](https://simbio.mma.gob.cl/Especies/VistaImpresion/5985) before placing it in full sun. |
| Southern wet woodland | Try pitra, tepú, arrayán and canelo on low ground, with ferns and rushes along the margin. This mixes elements of [swamp vegetation within the coastal forest](https://simbio.mma.gob.cl/Ecosistemas/Details/75) and [waterlogged forests on Chiloé](https://simbio.mma.gob.cl/Ecosistemas/Details/82). |

Set **Ground cover** in the park settings to change the scenery. Search the library by template name or try a habitat term such as `groundwater`, `ravines` or `Aysen`. Each species folder contains its own evidence in `sources.json`.

### Adjust weights and save mixes

Weights are relative, by individual. A weight of 2 gives twice the chance of a weight of 1. The percentage is the target share. Hover a row to check its realized quantity. Small patches and heavy clustering can produce visibly different proportions. Click the thumbnail to study a species. To replace it throughout the mix, click its **name** and choose a different species. The list starts with members of the same group and skips species already in the mix. Your replacement keeps the weight, locations and seed. Individual stem overrides still take priority. **Ctrl+Z** restores the previous mix of an existing patch. Choose **+ Add**, search by name and press **Enter** to add the highlighted species. Remove a row with ×.

**Save mix** stores a named copy on this computer. The design JSON also carries the complete recipe and seed of each patch. Open another person's design, select a patch and use **Save mix** to reuse its settings locally.

For a shared template, append an object to the array in [data/templates.json](../data/templates.json) and press F5. Give it a unique name. An example with 500 plants per hectare follows.

```json
{
  "name": "Open grove",
  "density": 0.05,
  "cluster_m": 2.5,
  "mix": [["quillay", 5], ["boldo", 3], ["romerillo", 2]]
}
```

Templates refer to IDs in [the plant library](../data/plants). F5 validates the catalog and template file together. Existing patches retain their mix until you reapply a template. Edits to species traits and growth curves apply to all instances immediately.

## Counts, coordinates and scale

Open **Export plan or planting list**. Choose **Labeled site plan · PNG** for a north-up sheet showing patch boundaries, plant counts and scale. The sheet fits the whole site, omits figures and may skip overlapping numbers or long lists. Use the CSV for the complete list.

![Labeled plan of Reserva Central](../assets/screenshots/plan.png)

The CSV menu offers quantities by patch and species, or a row for each individual with coordinates in metres. The site center is the origin. Positive X points east and positive Z points south. Patch 0 is manual planting. Benches are excluded. Both exports include the full realization, independent of the displayed year, camera and level of detail.

An unobstructed rectangle uses the rounded density times area, with a minimum of one for positive density. Positions are jittered within cells. For other shapes the generator clips the grid to the boundary. Paths and ponds exclude centers with a small buffer. There is no guaranteed minimum separation, setback from manual objects or crown clearance. A saved plan reproduces the same positions and mix with the same generator. Keep a coordinate CSV with an issued design if positions need to stay fixed across future generator changes.

The [dense test](../assets/screenshots/dense.png) fills 500 × 400 m with 600,000 plants at 3/m² with the path disabled. This is a scale test. Real sites require a locally appropriate mix, spacing, soil assessment and monitoring. The [crown model](architecture.md) accounts for neighbors even when the renderer skips individual trees. Annual size estimates omit mortality and local climate.

The editor supports rectangular sites from 24 × 18 m to 100 ha, up to 1,000 m per side, 256 patches, 128 corners per boundary, 4 plants/m² and four million candidate positions across patch bounding boxes. Use patches for mass planting. Individual placements retain their identities when the renderer simplifies distant models. The closest trees, shrubs and flowers get more detailed shoots, leaves and flowers in Walk and at high zoom. Large plantings simplify distant crowns and sample crowded views. The **Sampled view** badge flags thinning in the overhead view. In Walk, trees gradually change detail as you approach them. Distant vegetation fades between 76 and 95 m. Open a specimen to see its complete model.

## Implementation

- `src/planting.rs` validates shapes, distributes plants, resolves overlap and produces CSV files.
- `src/gui/planner.rs` handles boundary drawing, transformation and history. `src/gui/planner/panel.rs` contains template controls.
- `src/landscape/lod.rs` uses patch density and each plant's seed to decide where its branches change detail. Drawing and picking in `src/landscape/draw.rs` share the same transition weights. `src/models/distance.rs` supplies the simpler shapes.
- [reserva-central.json](../data/reserva-central.json) is a normal saved design. Its gallery card reads this file when available. Use **Ctrl+O** to open a separate copy.
