# Designing a pocket forest

A Miyawaki planting starts with a local reference forest. Identify which species would grow together on a comparable site, assess and prepare the soil, then intermix young plants from different vegetation layers. Mulch, water and manage weeds while the planting establishes. The Chilean practitioner guide describes [site planning](https://www.miyawaki.cl/paso3-disenar-el-bosque-en-miyawaki/) and [layering and planting](https://www.miyawaki.cl/paso5-plantacion-de-arboles-en-miyawaki/).

## Try the setup

Open **Scenarios → Bosque de Bolsillo → Soil & water → Changes**. Switch **Miyawaki method** off to inspect the baseline, then back on. On another design, **Changes** previews the differences before you apply them.

![Miyawaki settings and changes in the six-bed boardwalk design](../assets/screenshots/method.png)

The switch combines editable choices into one undoable change. It keeps local climate assumptions, silt and treated area. The defaults are examples assembled from different sources.

| Setting | Initial change | Try an intermediate option |
| --- | --- | --- |
| Soil preparation | Rebuilt profile, 60 cm loosening, 10 cm compost, zero extra leaf mould or humus | **Soil → Half prep** halves both depths. **Leaf mix** replaces half the compost with cultivated leaf mould. |
| Surface cover and maintenance | 7.6 cm wood mulch and three years of weed control | Drag the depths and scroll down to change the weed-control period. |
| Supplemental watering | Replace the schedule with 2 L per woody plant per week for 17, 30 and 22 weeks, then off in years 4–10 | Select **Water → 3** and reduce the dose or rounds. Test a later drought separately. |
| Existing patches made entirely of trees and shrubs | Set 3 plants/m², with no clustering | In **Changes**, try 1 or 2 plants/m² or choose **Prior** to keep just the care changes. Use Patch planner to tune beds individually. |

The [Chilean method overview](https://www.miyawaki.cl/metodo-de-reforestacion-miyawaki/) describes dense planting and mulch. Its [care guide](https://www.miyawaki.cl/paso6-cuidar-del-bosque-miyawaki-durante-3-anos/) describes three years of establishment care. The example chip depth uses the lower end of [Oregon State's guidance for woody ornamentals](https://extension.oregonstate.edu/catalog/ec-1629-mulching-woody-ornamentals-organic-materials). The soil and irrigation values come from separate [workload examples and trials](establishment.md). Check them against the site.

The app preserves boundaries, species weights and random seeds. Changing spacing regenerates locations and counts inside eligible patches. Hand-placed plants, benches, clearings and mixes containing herbs stay in place. If there are no eligible patches, the switch changes care alone. Use **Draw a Miyawaki grove** to start a new patch from the editable [grove template](../data/templates.json).

**Changes** lists the current differences from the original setup, including any overrides. **Restore** or switching off returns care and original patch spacing to their saved values. **Keep edits** detaches the preset and keeps the current settings. The saved design includes the baseline while the switch is on. Separate layout edits such as drawing a new patch, moving a bench or deleting a bed stay in the design.

## Try a layout

1. Choose a site and a local plant community. The [catalog](plants.md) spans several Chilean habitats. Check local occurrence, sunlight, soil drainage and summer water availability before using any combination in the field.
2. Measure the planting bed, excluding paths and seating. Try **3 seedlings per square metre** as a design scenario from the Chilean guide. A 4 × 5 m bed would take 60 seedlings. This counts individuals across all layers combined. Actual spacing depends on the site.
3. Mix future canopy trees, smaller trees and shrubs in irregular groups. Try grasses and flowers on the sunny edge. Keep access for maintenance and plan irrigation during establishment. Reassess water needs each summer. A [Santiago urban planting experiment](https://pmc.ncbi.nlm.nih.gov/articles/PMC12526016/) found that species, season and irrigation affected growth.
4. Compare the planting at years 0, 3 and 10. Walk the route past a bench to look for obstructed views or branches extending over the path. Try a second, more widely spaced design with the same species.

## Reading the timeline

The app draws each plant's estimated height and spread independently. Overlapping crowns show where the estimates compete for space. Use the individual [Soil & water](establishment.md) tabs to test drought and soil preparation while holding the planting layout fixed. The preview assumes survival and omits shading responses, competition and pruning. Year 10 is a design checkpoint, with no assumption of forest maturity.

Keep planting density separate from growth rate. A [systematic review by Morales and colleagues](https://doi.org/10.1111/1365-2664.70242) found that only 7 of 51 documents included a control. Evidence for accelerated growth and self-sufficiency was limited. Applying a blanket growth multiplier would misrepresent that evidence.

To improve the estimates, record planting date, initial height, two perpendicular crown diameters, density and irrigation by plot. Repeat measurements in the same season each year, track survival separately and compare similar sites. Use the mean of the two diameters for spread. Document the site and measurements behind each [catalog edit](plants.md).
