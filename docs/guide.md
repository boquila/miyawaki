# Miyawaki guide

Design a native Chilean park from a 24 × 18 m garden to a 100 ha landscape. Inspect its first 20 years from above or at eye level. The sample design opens at year 6 with 240 plants, three benches and a winding gravel path.

![God view at year 6](../assets/screenshots/park.png)

## Run

Follow the [installation instructions](../README.md#installation) for your desktop. Keep the `data` folder beside the executable. The app works offline. Click **?** for [help with the current tool](../assets/screenshots/help.png) and the installed version.

The top row groups **God view**, **Walk**, **Patch planner** and **Paths & ponds**. The green tab marks the current mode. On narrow windows the last two labels shorten to **Patches** and **Paths**. Choose **God view** to return to the asset library and the previous overhead camera. Finish or cancel an unfinished outline before switching modes.

1. Choose [New park](../assets/screenshots/new.png) for a blank site at year 0, or **Scenarios** to load an example. Click the park name or the site size above the map to rename or resize it. Choose **Apply changes** to keep your edits.
2. Choose a plant or **Objects → Park bench**, then click the ground. **Ctrl+F** focuses the library search. Type a name, habitat, trait, season or mix. Try `groundwater`, `Aysen`, `helechos` or `cacti`. **Flowers** includes ferns and **Shrubs** includes cacti. Use the arrow keys to highlight a result and press **Enter** to choose it. Click again on the ground to place another. **R** rotates the preview. [Done](../assets/screenshots/placing.png) selects the last individual you placed. Right-click or press **Esc** to finish without selecting.
3. [Select a plant](../assets/screenshots/inspect.png) to view its dimensions. Hover on its chart for height, spread and the source. Drag on the chart to change the year. **Study** opens a close-up. Drag a selected manual placement to move it. **Ctrl-drag** a plant or bench to place a copy. Copying a patch plant leaves the patch intact and makes an independent placement. **R** rotates it by 45°, **Ctrl+D** lets you place a copy and **Delete** removes it.
4. Drag empty ground to orbit, right-drag to pan and scroll to zoom. The square corners button resets the camera. The grid adapts to the zoom level.
5. Click or drag along the timeline to select a year. **Space** plays or pauses growth. All plants start in year 0. Benches stay the same size.
6. In **Walk**, use WASD or the arrow keys, hold Shift for a faster pace and drag to turn. **H** hides or restores the controls. **L** cycles through **Morning**, **Day** and **Golden hour**. **Esc** restores the overhead camera. Walking is bounded to the plot and allows passage through models.
7. Use **Ctrl+Z** and **Ctrl+Y** to undo and redo. **Ctrl+S** saves a JSON layout and **Ctrl+O** opens one. The app also remembers the last park locally. Layouts store species IDs, positions in metres, rotations in radians, seeds, year, season, light, ground cover, camera angles and whether scale figures are shown. They use the current catalog when reopened.
8. Use the camera button or **Ctrl+E** in either park view to save a PNG without the interface. The full window becomes the frame, so the aspect ratio can differ slightly from the editor. The renderer freezes the wind and water and combines four samples to smooth fine edges when the Detail buffers are available.

![Eye-level view of the same planting](../assets/screenshots/walk.png)

## Open a scenario

![Ten editable designs with a Walk button on each card](../assets/screenshots/gallery.png)

Click a card to edit the park in **God view**, or choose **Walk** on the card to start at eye level. Try **Parque Nativo** for the original planting or **Paseo en familia** for the same design with figures. Click **Walk** to join the adult and child on the path. For a 20 ha project, open **Reserva Central** and choose **Patch planner**.

| Design | What to explore |
| --- | --- |
| [Sendero del Tineo](../assets/screenshots/tineo.png) | [Walk the boardwalk](../assets/screenshots/tineo-walk.png) at golden hour. Look for divided fern fronds in the shade and broad nalca leaves by the water. |
| [Mirador del Quisco](../assets/screenshots/quisco.png) | [Follow the gravel path](../assets/screenshots/quisco-walk.png) through a rocky slope in morning light. Compare the branching quisco with the rounded sandillón. |
| [Oasis del Chañar](../assets/screenshots/chanar.png) | [Cross the channel](../assets/screenshots/chanar-walk.png) beneath Chilean willows. Notice the patches of salt grass and the open woodland on dry ground. |
| [Laguna del Sur](../assets/screenshots/lagoon.png) | Follow the oval path past the reeds and nalcas. Choose [Walk](../assets/screenshots/waterfront.png) for a close view of the ripples and the shallows. |
| [Plaza del Sol](../assets/screenshots/plaza.png) | Four approaches meet at a circular palm court. Compare the autumn canopy with winter. |
| [Bosque de Bolsillo](../assets/screenshots/pocket.png) | Follow a timber boardwalk between six editable planting patches. The Miyawaki setup starts on. Try restoring the sparse layout. |
| [Parque Los Arrayanes](../assets/screenshots/arrayanes.png) | Explore 80 ha in autumn of year 16. The arrayán groves around [two lakes](../assets/screenshots/lakeshore.png) give way to roble, raulí, coigüe and ulmo in the outer woods. Choose [Walk](../assets/screenshots/arrayanes-walk.png) to start on the central boardwalk. Edit the groves and clearings in **Patch planner**. |

Use **Save** for a separate JSON file. After switching designs, **Ctrl+Z** brings back the previous park, camera, figures, year, season and planning view. Undoing an ordinary edit keeps your current viewpoint. The gallery reads the same design format as **Open**. Edit a JSON file in `data/scenarios` such as [native.json](../data/scenarios/native.json), or [reserva-central.json](../data/reserva-central.json), to change what a card loads. The optional `view` object stores `yaw` and `tilt` in radians, `people` as a boolean and `daylight` as `Morning`, `Day` or `Golden`. The top-level `ground_cover` accepts `Meadow`, `Woodland` or `Dry`. Older files default to `Day` and `Meadow`. When figures are visible, `people_pose` stores their shared `position` in metres as [x, y, z] and `yaw` in radians. Older designs get an initial position on opening. Card thumbnails are snapshots.

## Draw paths and ponds

In God view, right-click a visible path or pond to open it for editing. To draw a new one, choose **Paths & ponds** above the park. Click a shape on the map or in the list. Choose gravel, stone or timber for a path and set its width. Use **Closed loop** to join the ends. Switch between straight segments and smooth curves.

![Editing the lakeside path](../assets/screenshots/paths.png)

- **Draw path** and **Draw pond** start a shape. Click points, then press Enter. Paths need two points and loops or ponds need three. Right-drag to pan.
- Drag a white point to reshape. Drag a **+** to insert a point, zooming in if needed. Right-click a point to remove it. Drag the shape to move it or hold Ctrl while dragging to copy it. Delete removes the selected shape.
- Patch counts update automatically. Generated stems keep a 16 cm clearance from paths and ponds. Check individual placements and benches after moving a boundary. They keep their positions.
- Older files convert their fixed paths and pond into editable shapes on opening. The new curves and constant path widths can change the number of generated stems near an edge. Save a copy if you need to keep the original file.

## Resume a design

The local autosave includes unfinished patch, path and pond outlines. Finish drawing before exporting or saving a JSON file. If the app cannot read a saved park or mix, click the park name and open **Recover autosaves**. Restore missing catalog entries, reload with **F5** and choose **Open copy** when available. **Export original** saves the raw RON data for manual recovery. A damaged file may still need repair.

## Preview an edit

Hover over a light setting, season, year, path material or patch mix to see its effect on the park. You can also try rotations, removals, a new patch layout, the Miyawaki method and undo or redo before clicking. Large sites can take a moment to update. Moving away restores the current design. Only committed changes reach your saved file or export.

## Swap a plant

Select a plant in **God view** and click **its name ▾** at the top of the inspector. Right-clicking the plant opens the same list. Hover over a candidate to see it growing in the selected spot at the current age and season. The label marks its height and the ring follows its crown. Move off the list to see the original again. Click to keep the change or press **Esc** to cancel.

The portraits use a standard display size. Compare the height and open spread underneath. The list puts the same plant group first. Type a common name, scientific name or habitat to search across groups. Accents are optional. Use ↑ and ↓ to preview results and **Enter** to apply one.

The replacement keeps its location, orientation and seed. The inspector updates its growth curve for the current year and site. **Ctrl+Z** undoes a swap. For a plant generated by a patch, the name dropdown changes just that stem. **Edit patch** opens the [planting rules](patches.md) for the whole area.

![Changing a quillay in place](../assets/screenshots/swap.png)

## Measure the park

Find **Dimensions** and **People** at the top left of the park in God view and Walk. Some scenarios start with figures visible. Both tools leave the planting list and undo history alone.

- **Dimensions** lets you hover over an individual plant or a patch plant to see its name and estimated height at the displayed age. In God view, click to keep the measurement and move the timeline to see growth. Hover another plant to check its height, then move away to return to the selection. God view also shows site lengths and a scale bar. Select a plant or bench to see width and distances from its centre to the nearer boundary on each axis. Tree width follows the current viewing angle, so orbit to check clearance in another direction. Zoom in to reveal short dimensions. Patch planner adds lengths to the active boundary.
- Hold **Alt** and click two ground points to measure horizontal distance. The ruler snaps to manual object centres, site corners and patch vertices within ten screen points. Press **Esc** to clear. The plane is flat. Allow for slopes and real survey tolerances before setting out a site.
- **People** places two stationary figures mid-stride near the view centre or selected object. Turning them on in Walk places them ahead of you. Once placed, the pair stays at the same spot facing the same way when you switch modes, save or reopen. Toggle off and back on to place them elsewhere. The adult is 1.70 m tall. The child is 1.22 m, rounded from the [WHO height reference for boys at age seven](https://www.who.int/docs/default-source/child-growth/growth-reference-5-19-years/height-for-age-%285-19-years%29/hfa-boys-5-19years-z.pdf#page=1). Figures appear in the rendered PNG if enabled. Dimension lines stay in the editor.

![Site dimensions and static figures](../assets/screenshots/dimensions.png)

![Adult and child at walking height](../assets/screenshots/people.png)

## Compare establishment options

Open **Soil & water** under the timeline. Try **Dry years 1–3**, then **2 yrs** of watering. Click **3 yrs** to see what the third summer alone adds. The panel compares the last change at the displayed age. **Hold to see before** shows the earlier treatment in the same park. Release to return. You can also click the growth chart to change years.

Click a tree or shrub to see its estimates, or click empty ground to return to the planting average. **Why?** explains the evidence and any missing data. At year 0 every treatment starts with the same nursery stock. Water quantities cover all 20 years. Width estimates in the care panel assume open space.

- [Soil](../assets/screenshots/soil.png) opens preparation choices, leaf mould, mulch and treated area.
- [By year](../assets/screenshots/water.png) follows the timeline. Click a year to pause and see its park. Amber underlines mark dry summers and blue tiles mark irrigation. At planting, the controls edit the first summer. Choose **Irrigate** to set the dose and weekly rounds. Switching it off keeps the values for later.
- [Miyawaki](miyawaki.md) previews the full treatment and spacing changes. Choose **Apply Miyawaki method** to try it. **Restore** undoes the package. **Keep edits** keeps your adjustments.
- [Costs & limits](establishment.md#costs-and-limits) opens unit rates, the project budget, an annual water limit and CSV export.

**Reset** returns to catalog growth and restores original spacing when the method is active. **Esc** returns from details and then closes the panel. The design saves the applied settings and prices. The [evidence guide](establishment.md) explains the model and how to calibrate it.

## Lighting and focus

Use the light controls under the seasons to compare east light in the morning, midday shadows and low light from the west. Hover for a preview or click to keep the light for the saved design and rendered PNG. These are seasonal illustrations. They do not predict sunlight for a particular site or date.

In **Walk**, scroll to zoom from 1× to 3.5×. With **Cinematic lighting** on, point at a nearby leaf or flower and press **F**. The lens holds that distance while you reframe the shot. Press **H** for an unobstructed view, then **Ctrl+E** to export. Press **F** again to clear focus. Leaving Walk resets zoom and focus.

![Chilco and ferns in focus on the edge of the boardwalk](../assets/screenshots/tineo-focus.png)

Click the park name, choose **Ground cover** and click **Apply changes**. **Meadow** gives you open grass, **Woodland** gives you a darker floor with short grass and leaf litter, and **Dry ground** adds rocks and bare soil. Changing the scenery leaves the plant list, growth and irrigation calculations alone. Pick a [regional mix](patches.md#six-more-chilean-habitats) separately in the planner.

## Graphics

Press **F8** in the editor or click the park name and choose **Graphics**. **Apply changes** saves the settings on this computer. **Cancel** leaves them alone. Design files, plant studies and clean PNG exports keep their original detail.

![The graphics panel with Auto active and the individual controls for plants, shadows and lighting](../assets/screenshots/graphics.png)

On the first launch, **Auto** times a short walk through Sendero del Tineo at the current window size. It aims for 60 fps, or the display refresh rate on a slower screen. It can step down if movement stays slow. You can skip the check with **Use Low now**. To repeat it after switching displays or power modes, choose **Run auto setup** and apply. The test garden is separate from the open design.

| Preset | Plant detail | 3D resolution | Main effects |
|---|---|---:|---|
| Detail | Full | 100% | Soft shadows, wind, grass, reflections, ambient occlusion, sunbeams and bloom |
| Balanced | Standard | 85% | Lighter shadows, wind, grass, cinematic lighting and ambient occlusion |
| Laptop | Standard | 100% | Lighter shadows and simpler water, with multisampling off |
| Low | Reduced | 67% | Simple lighting and still water with shadows, grass blades and multisampling off |
| Minimum | Reduced | 50% | Same effects as Low with fewer pixels to draw |

[Compare the five presets](https://github.com/boquila/miyawaki/tree/main/assets/demos#graphics-presets) in three gardens. To keep a fixed look, choose a preset directly. Changing plant detail, resolution or any effect selects **Custom**. Try turning off water reflections and sun shadows first. On a high-resolution display, reduce **3D resolution** to keep menus and labels sharp while drawing fewer pixels in the park. Turn on **Show frame rate in motion** for a reading while walking, orbiting or playing growth. Idle views repaint less often to save power. Turning off **Water motion** and **Wind in Walk** also stops the extra redraws for ripples and moving leaves.

**Cinematic lighting** enables lens focus, ambient occlusion, sunbeams and bloom. Sunbeams also need shadows and appear in Walk. Anti-aliasing depends on driver support and the size of the image. Large designs, very slow graphics hardware and other applications can still limit the frame rate. See [measurements and limitations](performance.md#choosing-a-preset).

In Walk, branches and leaves come into view gradually as you approach. Turning in place keeps each tree at the same detail level. Foliage and scale figures fade when they brush the lens. In God view, the amount of ground on screen and the distance from the center of the view determine which branches you see.

All modes keep the planting list, growth curves and positions unchanged. A distant plant can have a simpler crown or be part of a sampled patch. Open **Specimen study** for identification. Clean PNG exports use Detail and can take longer. The [performance notes](performance.md) explain the measurements and how to repeat them.

## Plan a large site

Choose **New park → 500 × 400 m → Create park** for a blank 20 ha plan. Open **Scenarios → Reserva Central → Patch planner** to try five editable patches. Draw a rectangle or polygon, set plants per square metre and species weights, and decide how strongly plants cluster. Later patches override earlier areas. Save reusable mixes, double-click the plan to visit a spot, and export quantities or individual coordinates to CSV. [See the planner guide](patches.md) for all controls and the [template file](../data/templates.json) for editable defaults.

![Twenty-hectare site plan](../assets/screenshots/site.png)

## Identify and compare

Press **I** while hovering over a plant, click one in Walk, or choose **Study** in Compare. Select **A** or **B** and press **I** to study that side. Rotate the model, examine the shoot and flower, and switch seasons. **Habitat source ↗** opens the reference for the setting shown under the scientific name. This is one example within the plant’s range. The link stays hidden with the name during blind review. **Blind review** switches to another specimen, hides names and changes the browsing order. Left and Right cycle through specimens and Space reveals the name. The [tree audit](tree-audit.md) and [flower audit](flower-audit.md) explain the botanical references and remaining simplifications.

![Chilco study](../assets/screenshots/study.png)

Pause over a plant in either view to see its names and seasonal state. Choose **Compare** in the library or on a selected specimen. Click a column or press **A** or **B** and pick a replacement from the library. Choosing a plant already shown selects its column. Drag a portrait to turn it. Hover over the portrait to magnify it, or hover over the leaf or flower study to enlarge that detail. Search also matches habitat notes, traits, bloom seasons and the names of planting mixes. Try `esclerofilo` to browse the three [central Chilean woodland mixes](esclerofilo.md). For example, try `Winter`, `Opposite` or `Lanceolate`.

![Arrayán and Quillay in the botanical comparison](../assets/screenshots/compare.png)

In **Specimen study** drag along the height chart to change the year. Switch on **Fixed scale** to hold the camera steady. On branching trees **Wood only** isolates the stem and branches. Ochre rings mark field observations. Hover over the chart to compare them with model values. Hover over the size estimate to check the source. See [how plants develop](architecture.md) for an example.

By default portraits fit each specimen independently. Read the dimensions below them for scale, or place both in the park to compare at true relative size. Library images show the reference plant in bloom when available. The comparison and park follow the selected season, while the leaf and flower insets stay available year-round for identification. In Specimen study the flower inset switches to a fruit study during the configured fruiting season. The models show representative structures and simplify anatomy. See the [flower comparison](../assets/screenshots/flowers.png).

| [Ampe](../assets/screenshots/ampe.png) | [Quisco](../assets/screenshots/quisco-study.png) |
| --- | --- |
| ![Ampe fronds](../assets/screenshots/ampe.png) | ![Quisco ribs and flowers](../assets/screenshots/quisco-study.png) |
| Look for the divisions of a frond. The fern produces spores. | Follow the ribs up the green stem and look for the spines. |

## Check the space between trees

Use **Ctrl+O** to open [quillay-grove.json](../data/quillay-grove.json). The three trees are 3.6 m apart. Select the middle tree and drag the timeline from planting to year 20. The white ring narrows along the row. **Mean crown** averages 16 widths around the tree at 65% of its height. Hover over **Crowded** for the open-grown reference. Move one neighbor away and the crown regains room on that side. A trunk spacing warning means the estimated stem bases intersect. Move one tree to give it more room.

![Three quillays at year 20 with the middle crown selected](../assets/screenshots/neighbors.png)

The park keeps the trunks where you planted them. Higher branches can extend over shorter trees, so overhead views can still show overlapping foliage. **Study** shows the individual plant in open space. See [how the model works](architecture.md) for its limits.

## Four seasons at year 10

Choose the Chilean season separately from age. Deciduous trees retain their branching in winter. Evergreen canopies, grass seed heads, flowers, dormancy, ground color and light change independently. [Walk through winter](../assets/screenshots/winter-walk.png) to inspect sightlines.

| Spring · Sep–Nov | Summer · Dec–Feb |
|---|---|
| ![Spring](../assets/screenshots/spring.png) | ![Summer](../assets/screenshots/summer.png) |
| **Autumn · Mar–May** | **Winter · Jun–Aug** |
| ![Autumn](../assets/screenshots/autumn.png) | ![Winter](../assets/screenshots/winter.png) |

## Change the plants

Click the park name, expand **Catalog data** and choose **Review a plant**. Choose a species folder under [data/plants](../data/plants), save and press **F5** after returning to the park. To correct year 2 for arrayán, edit `height_m[2]` and `spread_m[2]` in [growth.json](../data/plants/arrayan/growth.json). Both are absolute dimensions in metres. To add a species, copy a similar folder and give it a unique ID, names, form, colors, sizes and provenance. See the [editing and sources guide](plants.md).

The catalog has 150 species. The [regional guide](native-flora.md) links each of the 76 additions to its evidence. The tree group has 67 species, the shrub group has 38 including five cacti, and the ground layer has 45 including five ferns. [Rasgos-CL](https://github.com/dylancraven/Rasgos-CL) supplies 472 reference values for 102 species, covering maximum height, leaf organization and persistence, fruit type and pollination. Missing values appear as dashes. Annual size curves and seasonal windows remain design estimates. The demo spans several Chilean habitats. Check local suitability before planting.

**Quick bed** plants 12 mixed trees and shrubs in a 2 × 2 m bed as one undoable edit. Each plant can then be moved independently. Tree crowns adjust to the available space. The preview assumes survival. The [method guide](miyawaki.md) covers local species selection, soil preparation, field monitoring and evidence limits.

## Source layout

See [development and CI](development.md) to run local checks, refresh all screenshots and verify release archives.

| Module | Responsibility |
| --- | --- |
| `src/main.rs`, `src/lib.rs`, `src/gui/` | Thin native entry point, eframe app shell, egui controls and interactions |
| `src/establishment.rs`, `src/budget.rs`, `src/gui/care.rs`, `src/gui/care/` | Site response, quantities, costs and treatment comparisons |
| `src/gui/scenarios.rs`, `src/gui/ground.rs`, `src/terrain/garden.rs` | Scenario loader, shape editor and geometry shared by rendering and planting |
| `src/gui/preview.rs` | Temporary hover choices, scene previews and click handling |
| `src/gui/scale.rs`, `src/models/people.rs` | Projected measurements and static scale figures |
| `src/catalog.rs` | Validates JSON and projects annual height and spread |
| `src/crowns.rs` | Indexes nearby stems and estimates directional crown limits |
| `src/park.rs` | Serializable park, legacy file conversion, quick bed and undo history |
| `src/planting.rs`, `src/landscape.rs` | Deterministic area planting, CSV exports and camera-dependent model detail |
| `src/models/` | Procedural plant forms and bench geometry |
| `src/terrain.rs` | Ground cover, stones, decorative terrain and grass placement |
| `src/camera.rs`, `src/mesh.rs` | Cameras, picking, scene assembly and library thumbnails |
| `src/render/` | Glow draw callback, GPU buffers, grass, lighting, shadows, reflections and post-processing |

Run `cargo test` for catalog validation, geometry, projection, layout round trips, history and simulated UI interactions. Run `cargo clippy --all-targets -- -D warnings` for lint checks.

For reproducible screenshots, set `MIYAWAKI_CAPTURE` to an output PNG path. Optionally set `MIYAWAKI_VIEW` to `gallery`, `graphics`, `settings`, `help`, `paths`, `plan`, `new`, `placing`, `native`, `lagoon`, `plaza`, `pocket`, `reserve`, `arrayanes`, `tineo`, `quisco`, `chanar`, `care`, `soil`, `water`, `method`, `costs`, `evidence`, `dimensions`, `people`, `walk`, `inspect`, `neighbors`, `swap`, `compare`, `flowers`, `study`, `blind`, `site`, `dense`, `grove`, `trail`, `plant:<id>` or a year from 0 to 20. Set `MIYAWAKI_SEASON` to `Spring`, `Summer`, `Autumn` or `Winter`. Set `MIYAWAKI_LIGHT` to `morning`, `day` or `golden`. Use `MIYAWAKI_YEAR` to choose an age for a scene or specimen. These options override the saved scenario. In a specimen capture, set `MIYAWAKI_WOOD=1` to show branches or `MIYAWAKI_FIXED=1` to hold scale. Prefix a scenario with `walk:` for its eye-level view. Try `walk:tineo` for the boardwalk, `walk:lagoon` for the pond or `walk:arrayanes` with `MIYAWAKI_YAW=-1.42` to face the lake. For a Walk close-up, set `MIYAWAKI_ZOOM` to a magnification between 1 and 3.5 and `MIYAWAKI_FOCUS_M` to the focus distance in metres. Set `MIYAWAKI_WATER_TIME` and `MIYAWAKI_WIND_TIME` in seconds to capture a specific wave pattern and foliage pose. Both default to zero. Set `MIYAWAKI_CLEAN=1` for a park render without the interface. Run the app once. It renders the sample and exits without saving it over the current layout.

For a larger scripted image, set `MIYAWAKI_SIZE` to `1080p`, `1440p` or `4k`. See [wide captures](development.md#wide-captures) for an example.
