# What Nanite teaches us about foliage

A tree can pop into view when the camera outruns the loader. It can also change shape while every branch is already in memory. Those problems need different tests. Miyawaki uses its own Rust and OpenGL 3.3 renderer. The comparisons below draw on Epic’s research.

## Keep a usable view ready

Nanite estimates how far a simplified surface could shift on screen, measured in pixels. It uses that estimate to [select groups of triangles](https://advances.realtimerendering.com/s2021/Karis_Nanite_SIGGRAPH_Advances_2021_final.pdf#page=63) and [prioritise requests for more detail](https://advances.realtimerendering.com/s2021/Karis_Nanite_SIGGRAPH_Advances_2021_final.pdf#page=127). Karis, Stubbe and Wihlidal’s SIGGRAPH presentation explains how the [root page](https://advances.realtimerendering.com/s2021/Karis_Nanite_SIGGRAPH_Advances_2021_final.pdf#page=124) keeps coarse geometry available while finer detail loads. Epic’s [Minimum Residency setting](https://dev.epicgames.com/documentation/en-us/unreal-engine/nanite-technical-details) trades memory for fewer visible delays.

Miyawaki’s [loader](https://github.com/boquila/miyawaki/blob/main/src/landscape/builder.rs) prepares a neighbourhood of procedural plant models. Near a detail boundary it can keep two models of the same plant ready. The [renderer](https://github.com/boquila/miyawaki/blob/main/src/landscape/draw.rs) shares coverage between them according to the live camera. Walking uses ground distance. The overhead view also considers how much ground fits on screen.

Try scrolling over a tree near the corner of the map. The tree stays under the pointer while the centre of the view travels across the park. In a 20 ha test forest that motion covered more than 90 m in one zoom. The loader now follows the line traced by the centre. It keeps a little extra distant canopy ready, then prepares branches only along the part of the line where they could be visible. If the camera overtakes the worker, the renderer temporarily limits how far the blend between models can advance. The camera keeps following the pointer. The [zoom tests](performance.md#zooming-towards-the-pointer) include [deliberately delayed uploads](performance.md#when-a-zoom-overtakes-the-worker).

To isolate a loading problem, freeze the camera, wind and water at a scenery change. Draw the same view with the outgoing and incoming models. Look for a cluster of changed pixels along a branch or at the edge of the forest. The [recorded tests](performance.md#walking-and-zoom-transitions) use this method.

## Culling parts of a tree

Stand under a tree in Walk and look along a path. The trunk may fill one side of the screen while the crown is entirely above it. A visibility test on the whole tree still sends all those leaves to the GPU.

In Low and Minimum the [draw list](https://github.com/boquila/miyawaki/blob/main/src/landscape/draw.rs) also checks groups of 64 consecutive triangles. If their bounding box is entirely outside one plane of the camera view, the renderer can skip that group. The bounds include room for wind. A group can cross the boundary between two plants, so each draw keeps its original range and blend weight. Short gaps stay in the draw and at most eight extra splits are allowed per vegetation pass. The [timings](performance.md#reducing-the-cost-of-a-walk) show the trade between fewer triangles and extra submissions.

## Keep the crown recognisable

Epic’s [Preserve Area](https://dev.epicgames.com/documentation/en-us/unreal-engine/working-with-naniteenabled-content) expands surviving leaf edges to compensate for surface lost during simplification. Screen coverage is a separate measurement. Leaves can overlap, and a branch seen edge-on covers fewer pixels.

For Miyawaki’s [simplified plants](https://github.com/boquila/miyawaki/blob/main/src/models/distance.rs), compare the same seed, year and season from several angles. Check both the area of each silhouette and where they overlap. Two crowns can cover equal areas while one sits much higher on the trunk. Keep genuine seasonal leaf loss visible.

For example, the distant araucaria has at most seven tiers of branches. As the tree grows, each remaining tier represents more of the middle model. Widening those branches and keeping the tips turned up reduced the average difference in area from 39.9% to 13.5% across 128 views. In grasses the distant model keeps the angles of alternating blades in the original tuft.

### Measuring the silhouette

A local CPU test projected the middle and far models onto the same 156 × 156 grid, including the holes the shader cuts in foliage. Each set covered all 150 species, four age and season combinations, two seeds, overhead and walking models, and four angles. The second set used different ages, seeds and camera positions.

| Views | Mean difference in area, before → after | Mean overlap, before → after |
|---|---:|---:|
| First 9,600 | 18.9% → 11.5% | 55.4% → 59.3% |
| Second 9,600 | 19.5% → 12.2% | 55.4% → 59.2% |

The difference is the absolute gap between the two pixel counts divided by the larger count. Overlap is the intersection divided by the union. Across both sets the far models averaged 10.50 triangles, up from 10.03. The maximum stayed at 16. These figures describe an individual plant’s shape. The moving camera tests also account for other plants, shadows and the timing of scenery changes.

## Where the analogy ends

[Nanite Foliage](https://dev.epicgames.com/documentation/en-us/unreal-engine/nanite-foliage) can reuse branch assemblies, represent distant leaves with voxels and animate a skeleton. Adopting that pipeline here would require new geometry storage, visibility tests and animation code. Miyawaki currently generates triangles and moves nearby foliage in its [vertex shader](https://github.com/boquila/miyawaki/blob/main/src/render/park.vert).
