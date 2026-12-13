# Miyawaki guide

Design a native Chilean park from a 24 × 18 m garden to a 25 ha landscape. Inspect its first ten years from above or at eye level. The sample design opens at year 6 with 240 plants, three benches and a winding gravel path.

![God view at year 6](../assets/screenshots/park.png)

## Run

Extract the Windows bundle and open `miyawaki.exe`, keeping the `data` folder next to it. From a source checkout, use `cargo run --release` with stable Rust and a desktop OpenGL 3.3 driver. The app works offline.

1. Click the park name to rename the design, switch the path on or off or start an empty park. Choose **Scenarios** just below the name to load an example.
2. Choose a plant or **Objects → Park bench** and click the ground. Click again to place another. **R** rotates the preview. Right-click or press **Esc** to finish.
3. Click a model to inspect it. Hover on the chart to see annual height, spread and the source note. Drag the selected model to move it. **R** rotates by 45° and **Delete** removes it.
4. Drag empty ground to orbit, right-drag to pan and scroll to zoom. The square corners button resets the camera. The grid adapts to the zoom level.
5. Click or drag along the timeline to select a year. **Space** plays or pauses growth. All plants start in year 0. Benches stay the same size.
6. In **Walk**, use WASD or the arrow keys, hold Shift for a faster pace and drag to turn. **Esc** restores the overhead camera. Walking is bounded to the plot and allows passage through models.
7. Use **Ctrl+Z** and **Ctrl+Y** to undo and redo. **Ctrl+S** saves a JSON layout and **Ctrl+O** opens one. The app also remembers the last park locally. Layouts store species IDs, positions in metres, rotations in radians, seeds, year and season. They use the current catalog when reopened.
8. Use the camera button or **Ctrl+E** in either park view to save a PNG without the interface. The full window becomes the frame, so the aspect ratio can differ slightly from the editor.

![Eye-level view of the same planting](../assets/screenshots/walk.png)

## Open a scenario

![Six loadable designs](../assets/screenshots/gallery.png)

**Parque Nativo** opens the original layout. **Paseo en familia** opens that same park at eye level, with the adult and child on the path in spring of year 6. **Reserva Central** opens a 20 ha patch plan.

| Design | What to explore |
| --- | --- |
| [Laguna del Sur](../assets/screenshots/lagoon.png) | Follow the oval path past the reeds and nalcas. Try the shoreline from the benches. |
| [Plaza del Sol](../assets/screenshots/plaza.png) | Four approaches meet at a circular palm court. Compare the autumn canopy with winter. |
| [Bosque de Bolsillo](../assets/screenshots/pocket.png) | Follow a timber boardwalk between six editable planting patches. The Miyawaki setup starts on. Try restoring the sparse layout. |

Save your design before switching if you want to keep a separate file. **Ctrl+Z** restores the previous planting and care settings. The camera, figures and preview date are view controls. Layouts save the terrain type, plants, benches, patches and care settings. Paths and the pond have fixed shapes. The path switch leaves the pond in place. Generated plants avoid the paved areas and water. Place manual objects with care.

## Measure the park

Find **Dimensions** and **People** below the plant count. Some scenarios start with figures visible. Both tools leave the planting list and undo history alone.

- **Dimensions** shows site lengths and a scale bar. Selecting a plant or bench switches to height, width and distances from its centre to the nearer boundary on each axis. Zoom in to reveal short dimensions. Patch planner adds lengths to the active boundary.
- Hold **Alt** and click two ground points to measure horizontal distance. The ruler snaps to manual object centres, site corners and patch vertices within ten screen points. Press **Esc** to clear. The plane is flat. Allow for slopes and real survey tolerances before setting out a site.
- **People** places two stationary figures mid-stride near the view centre or selected object. In Walk, they appear ahead of you. Toggle off and back on to place them elsewhere. The adult is 1.70 m tall. The child is 1.22 m, rounded from the [WHO height reference for boys at age seven](https://www.who.int/docs/default-source/child-growth/growth-reference-5-19-years/height-for-age-%285-19-years%29/hfa-boys-5-19years-z.pdf#page=1). Figures appear in the rendered PNG if enabled. Dimension lines stay in the editor.

![Site dimensions and static figures](../assets/screenshots/dimensions.png)

![Adult and child at walking height](../assets/screenshots/people.png)

## Compare establishment options

Select **Year 5** and click **Soil & water** under the year. Click **No care** and hover the **Water** preset. Blue shows the effect of watering the first two of three dry summers. Click to apply. Hover **Full prep** to add deep soil work and compost. The top three presets replace the whole treatment plan, preserving texture and treated area. Use the tabs underneath for individual changes.

- **Plan** sets the starting soil, texture, dry summers and consecutive irrigation years.
- [Water](../assets/screenshots/water.png) lets you select any year from 1 to 10. Try **3 → Dry summer → Irrigate**. Compare the extra height for that year, then switch to **Enough rain**. The height difference drops to zero. The water still counts. Drag the litres and weeks or click to type.
- [Soil](../assets/screenshots/soil.png) converts depths into volumes. Try **Leaf mix** or **Half prep** and set the area actually treated. Scroll for weed care and assumptions.
- **Changes** previews the [Miyawaki setup](miyawaki.md) against your design. Switch it on, adjust the settings and use **Restore** or **Keep edits**. Scroll to compare individual patches or draw a grove.

**Reset** restores initial patch spacing if the method is active and returns to the catalog curves. **Esc** closes the panel. The design saves the applied settings.

The [evidence and costing guide](establishment.md) explains the area estimate, water budget, growth assumptions and editable calibration. The panel totals the complete program even at an intermediate year. Quantities use the entire planting list.

## Graphics

Click the park name and find **Graphics**. **Auto** starts with full detail and switches to **Laptop** for the session if motion stays slow. Choose **Laptop** directly to reduce geometry, shadow resolution and the frequency of growth updates. **Detail** keeps the highest park quality. The preference stays on this computer.

All modes keep the planting list, growth curves and positions unchanged. A distant plant can have a simpler crown or be part of a sampled patch. Open **Specimen study** for identification. Clean PNG exports use Detail and can take longer. The [performance notes](performance.md) explain the measurements and how to repeat them.

## Plan a large site

Open **Patch planner → 20 ha example**. Draw a rectangle or polygon, set plants per square metre and species weights, and decide how strongly plants cluster. Later patches override earlier areas. Save reusable mixes, double-click the plan to visit a spot, and export quantities or individual coordinates to CSV. [See the planner guide](patches.md) for all controls and the [template file](../data/templates.json) for editable defaults.

![Twenty-hectare site plan](../assets/screenshots/site.png)

## Identify and compare

Press **I** while hovering over a plant, click one in Walk, or use the expand button in Compare. Rotate the model, examine the shoot and flower, and switch seasons. **Blind review** hides names and changes the browsing order. Left and Right cycle through specimens and Space reveals the name. The [tree audit](tree-audit.md) and [flower audit](flower-audit.md) explain the botanical references and remaining simplifications.

![Chilco study](../assets/screenshots/study.png)

Pause over a plant in either view to see its names and seasonal state. Choose **Compare** in the library or **Compare plant traits** on a selected specimen. Click a column and pick a replacement from the library. Drag a portrait to turn it. Hover over the portrait to magnify it, or hover over the leaf or flower study to enlarge that detail. Search also matches traits, bloom seasons and the names of planting mixes. Try `esclerofilo` to browse the three [central Chilean woodland mixes](esclerofilo.md). For example, try `Winter`, `Opposite` or `Lanceolate`.

![Arrayán and Quillay in the botanical comparison](../assets/screenshots/compare.png)

In **Specimen study** drag along the height chart to change the year. Switch on **Fixed scale** to hold the camera steady. On branching trees **Wood only** isolates the stem and branches. Ochre rings mark field observations. Hover over the chart to compare them with model values. Hover over the size estimate to check the source. See [how plants develop](architecture.md) for an example.

By default portraits fit each specimen independently. Read the dimensions below them for scale, or place both in the park to compare at true relative size. Library images show the reference plant in bloom when available. The comparison and park follow the selected season, while the leaf and flower insets stay available year-round for identification. In Specimen study the flower inset switches to a fruit study during the configured fruiting season. The models show representative structures and simplify anatomy. See the [flower comparison](../assets/screenshots/flowers.png).

## Four seasons at year 10

Choose the Chilean season separately from age. Deciduous trees retain their branching in winter. Evergreen canopies, grass seed heads, flowers, dormancy, ground color and light change independently. [Walk through winter](../assets/screenshots/winter-walk.png) to inspect sightlines.

| Spring · Sep–Nov | Summer · Dec–Feb |
|---|---|
| ![Spring](../assets/screenshots/spring.png) | ![Summer](../assets/screenshots/summer.png) |
| **Autumn · Mar–May** | **Winter · Jun–Aug** |
| ![Autumn](../assets/screenshots/autumn.png) | ![Winter](../assets/screenshots/winter.png) |

## Change the plants

Edit [data/plants.json](../data/plants.json), save and press **F5**. To correct year 2 for arrayán, change the third number in `height_m` and `spread_m` of the `arrayan` record. Both are absolute dimensions in metres. To add a species, copy a similar entry and give it a unique ID, names, form, colors, sizes and provenance. See the [editing and sources guide](plants.md).

The catalog has 34 trees, 20 shrubs and 20 grasses, rushes and flowering herbs. [Rasgos-CL](https://github.com/dylancraven/Rasgos-CL) supplies 258 reference values across the 54 woody species, covering maximum height, leaf organization and persistence, fruit type and pollination. Missing values appear as dashes. Annual size curves and seasonal windows remain design estimates. The demo spans several Chilean habitats. Check local suitability before planting.

**Quick bed** plants 12 mixed trees and shrubs in a 2 × 2 m bed as one undoable edit. Each plant can then be moved independently. Density changes spacing only. The model omits competition and mortality. The [method guide](miyawaki.md) covers local species selection, soil preparation, field monitoring and evidence limits.

## Source layout

See [development and CI](development.md) to run local checks, refresh all screenshots and verify release archives.

| Module | Responsibility |
| --- | --- |
| `src/main.rs`, `src/lib.rs`, `src/gui/` | Thin native entry point, eframe app shell, egui controls and interactions |
| `src/establishment.rs`, `src/gui/care.rs`, `src/gui/care/editor.rs` | Site response model, input quantities, ghost comparison and treatment editor |
| `src/gui/scenarios.rs`, `src/terrain/garden.rs` | Example layouts and terrain shared by rendering and patch exclusions |
| `src/gui/scale.rs`, `src/models/people.rs` | Projected measurements and static scale figures |
| `src/catalog.rs` | Validates JSON and interpolates height and spread |
| `src/park.rs` | Serializable park, demo layout, quick bed and undo history |
| `src/planting.rs`, `src/landscape.rs` | Deterministic area planting, CSV exports and camera-dependent model detail |
| `src/models/` | Procedural plant forms and bench geometry |
| `src/terrain.rs` | Ground, fixed path and decorative terrain |
| `src/camera.rs`, `src/mesh.rs` | Cameras, picking, scene assembly and library thumbnails |
| `src/render/` | Glow draw callback, GPU buffers, lighting and shadow map |

Run `cargo test` for catalog validation, geometry, projection, layout round trips, history and simulated UI interactions. Run `cargo clippy --all-targets -- -D warnings` for lint checks.

For reproducible screenshots, set `MIYAWAKI_CAPTURE` to an output PNG path. Optionally set `MIYAWAKI_VIEW` to `gallery`, `native`, `lagoon`, `plaza`, `pocket`, `reserve`, `care`, `soil`, `water`, `method`, `dimensions`, `people`, `walk`, `inspect`, `compare`, `flowers`, `study`, `blind`, `site`, `dense`, `grove`, `trail`, `plant:<id>` or a year from 0 to 10. Set `MIYAWAKI_SEASON` to `Spring`, `Summer`, `Autumn` or `Winter`. In a specimen capture, set `MIYAWAKI_YEAR` to choose an age, `MIYAWAKI_WOOD=1` to show branches or `MIYAWAKI_FIXED=1` to hold scale. Set `MIYAWAKI_CLEAN=1` for a park render without the interface. Run the app once. It renders the sample and exits without saving it over the current layout.
