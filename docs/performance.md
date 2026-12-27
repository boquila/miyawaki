# Editor performance

The desktop editor uses eframe and Glow. To check a particular machine, run `miyawaki.exe --check-walk low` from the extracted folder. The command accepts any of the five [fixed presets](guide.md#graphics). See the [walk check](#large-park-walk) for a description of the output.

## Choosing a preset

On the first launch, Auto measures a short walk through the bundled Sendero del Tineo garden in spring of year 14. It uses the actual graphics context and the window’s physical pixel dimensions. It starts with Laptop. If that passes, it tries Detail or Balanced. If Laptop misses the budget, it tries Low and then Minimum. Known software rasterizers start at Minimum. The check never loads a test design over the current park.

A normal round discards three warm-up draws and takes the 75th percentile of the next nine. It waits for the GPU only in this test and in explicit synchronous profiles. At 60 Hz each frame has about 16.67 ms available. The park budget is **12 ms** to leave headroom for the interface, simulation and presentation. Two consecutive measured draws over 35 ms can end a round early. An overall 900 ms drawing allowance excludes the first upload of each setting. If it runs out, Auto uses the last successful Laptop result or Minimum. An individual slow draw can still overrun the allowance.

The saved recommendation is specific to the local renderer and window sample count. On the next launch, an adapter change or a change in pixel count by a factor above 1.5 prompts a new check in Auto. Press **F8** to run it again or set a fixed quality. A temporary `MIYAWAKI_GRAPHICS` preset leaves the saved preference intact. A scripted capture or profile always bypasses the check.

In motion, Auto also watches the intervals between delivered editor frames. It ignores idle animation, time spent in menus, stationary drags, scrolling a sidebar and duplicate layout passes. In a typical 0.6 s window, repeated frames over 18.5 ms can lower quality for the session. Sustained intervals over 40 ms can skip a preset. On displays below 60 Hz these thresholds increase in proportion to the refresh interval. For example, a steady 30 fps on a 30 Hz display keeps its current quality. There is a 2.5 s pause between changes and no automatic step back up during the walk. Fixed settings, including Custom, stay fixed. The optional frame counter measures delivered frames during continuous motion. It includes other work on the machine.

Low and Minimum use the same reduced foliage budget. A local one-worker test at 1280 × 720 compared Laptop and Low on a 600,000-plant site. At mid zoom the resident plant geometry fell from 969,162 to 340,223 vertices and the median CPU rebuild time fell from 13.38 to 4.65 ms. In Walk, rebuilding took 20.98 and 10.90 ms respectively. These are medians across three runs of six warm reloads per configuration. The Tineo overview made more draw calls with reduced detail, even though it submitted fewer vertices. None of these CPU timings predicts display frame rate.

### Comparing the five presets

A Windows release build took the same 48 m walk through Arrayanes four times per preset. The 1920 × 918 view used a single-sample window and two CPU workers. Detail used four samples per pixel inside the park. Each pass recorded 84 draws reusing scenery and 16 replacing it. The preset order ran forwards, backwards, backwards and forwards with other programs open. All 2,000 draws returned a GPU timer result and no OpenGL errors.

| Preset | 3D pixels | Samples | Reusing scenery, median / p95 ms | Replacing scenery, median / p95 ms | GPU median on reuse, ms |
|---|---:|---:|---:|---:|---:|
| Detail | 1920 × 918 | 4 | 6.29 / 7.18 | 12.57 / 17.09 | 5.55 |
| Balanced | 1632 × 780 | 1 | 1.03 / 1.24 | 4.47 / 9.85 | 0.44 |
| Laptop | 1920 × 918 | 1 | 0.82 / 1.00 | 4.42 / 8.51 | 0.37 |
| Low | 1286 × 615 | 1 | 0.43 / 0.60 | 3.45 / 6.55 | 0.15 |
| Minimum | 960 × 459 | 1 | 0.38 / 0.56 | 3.27 / 6.31 | 0.10 |

Each figure is the median of the four per-run statistics. The draw columns time the synchronized park pass. They exclude geometry preparation, menus and presentation. The GPU column measures work between OpenGL timer queries. Reducing the resolution helps pixel processing more than it helps geometry transfers. This was the same Ryzen 9 9950X3D and RTX 5080 desktop throughout. A low preset on this machine cannot establish a laptop frame rate.

### Reducing the cost of a walk

Two later changes target Low and Minimum. First, a smaller shader draws stationary vegetation when wind, shadows, multisampling and HDR are off. It keeps the same light, leaf cutouts and fades. The driver compiles it on first use and falls back to the general shader on a compile or link error. Second, [small groups of triangles](nanite.md#culling-parts-of-a-tree) let the renderer skip branches outside the view even when the tree itself is visible.

Four alternating pairs on Windows repeated the Arrayanes route above in Minimum. Mean submitted vertices per frame fell from 204,757 to 161,475. On frames that reused scenery the median GPU time fell from 0.101 to 0.083 ms. The median synchronized draw rose from 0.381 to 0.392 ms. The CPU does extra work to submit fewer triangles. At two window sizes, all 32 matching frames across eight parks and both presets had identical RGB pixels.

An independent test used Mesa llvmpipe in Ubuntu 24.04 under WSL with four software rendering threads, two scene workers and a 980 × 488 park view. Eight runs per version compared the same route in Minimum, rotating all three builds through the running order. On frames that reused scenery, the median synchronized draw took 11.72 ms before these changes, 10.29 ms with the smaller shader and 10.16 ms with both changes. Eight matching frames across four gardens and both presets were identical. The Windows and Linux comparisons each use an earlier build on the same platform as the reference. Software rendering on a desktop exercises a slow graphics path. It leaves out the power limits and memory bandwidth of a real laptop.

## Walking and zoom transitions

[What Nanite teaches us about foliage](nanite.md) explains the difference between a late scenery update and a crown that changes shape when simplified.

The [side-by-side walk](https://github.com/boquila/miyawaki/raw/refs/heads/main/assets/demos/Miyawaki-LOD.mp4) shows the same camera crossing a scenery boundary in three parks. Watch the flowering shrub across the pond, the bed beside the bench and the chilcos on the garden path. The earlier renderer chose a model when it loaded a neighbourhood. The current one keeps neighbouring levels available and uses the live camera to blend them.

### Measuring a pop

Two pictures taken a step apart include ordinary camera motion. To isolate changes from loading scenery, a local test build held the lens, wind and water still and rendered the same 1920 × 1080 view with different sets of resident meshes. A pixel counted as changed if **any RGB channel differed by more than 15 on the 0–255 scale**. These comparisons used the Detail and Laptop presets.

| Test | Pairs | Earlier build | Updated build |
|---|---:|---|---|
| Shift the centre of the walk by 2.251 m at ten positions in each of eight parks | 160 | Median 50,313 changed pixels, maximum 294,466 | Zero above threshold in all pairs |
| Follow a 9.2 m path, turn around and return, then replay the same camera poses in reverse in four parks | 952 | Maximum 272,748 changed pixels | Zero above threshold in all pairs |
| Load scenes around 15 zoom settings and 12 pan boundaries in five parks | 270 | No baseline | 264 unchanged at this threshold. At most four changed pixels in the other six |
| Repeat at 18 zoom settings and 12 pan boundaries over the 20 ha reserve and a 600,000-plant test site | 120 | No baseline | 103 unchanged at this threshold. At most eight changed pixels in the other 17 |

These tests isolate the effect of replacing a scene. During movement you can still see a crown acquire branches, particularly at low resolution. Rapid movement can outrun the background worker. The [landscape tests](https://github.com/boquila/miyawaki/tree/main/src/landscape) cover adjacent snapshots, reverse travel, crowded placements, asynchronous reuse and continuous blend weights.

### Keeping up with movement

The worker starts a replacement after 2.25 m of travel. Both sides of a transition remain available for 3 m from the centre of the current scene. To see whether that leaves enough time, a local test build measured the distance from the walker to the centre of the scene **actually on screen** after each update.

At 2560 × 1278 on the Arrayanes boardwalk, six runs covered 5,110 measured frames and 104 scenery changes. The largest distance was **2.33 m**, leaving about 67 cm of the margin. The test used both presets, camera steps for walking at 2.6 m/s and running at 5 m/s at a target of 60 Hz, plus running at a target of 144 Hz. It kept the normal background worker, paced callbacks in a hidden window and skipped the forced GL wait. The target rates controlled the simulated movement and cannot establish a display frame rate.

On the same PC, five runs of the [CPU benchmark](#repeat-the-cpu-benchmark) measured the time to prepare a new year at a fixed camera. The table gives the median of each run's median and p95 in Detail. Geometry includes the levels needed on both sides of a transition.

| View | Resident vertices | CPU median, ms | CPU p95, ms |
|---|---:|---:|---:|
| Native walk | 2,277,096 | 5.29 | 9.80 |
| Tineo walk | 2,232,219 | 5.36 | 5.78 |
| Quisco walk | 1,467,156 | 3.80 | 4.26 |
| Chañar walk | 1,028,832 | 3.32 | 5.50 |
| Arrayanes boardwalk | 780,960 | 2.41 | 2.74 |
| Lagoon walk | 450,663 | 1.26 | 1.44 |
| Dense site overhead | 1,121,790 | 1.56 | 1.80 |

Two further checks kept the background worker active. In six more parks, sprint inputs on both presets produced 19,584 recorded frames and 236 scene changes. The largest distance to the loaded centre was 2.50 m. The smaller gardens limited travel at their edges. Another 7,068 frames covered a woodland trail and the dense 20 ha site at walking and running speeds. This time the step length used elapsed time, capped at 60 ms as in the editor. The largest offset was 2.63 m on the dense site with one worker in Detail. Reducing the worker count leaves the rest of the PC free to use its other cores.

### Fast pans and zooms

The overhead view estimates where the camera will be in three frames. It requests a new area early only if that area still covers the current view. It also loads close foliage together with the first zoom range that can show it. This avoids starting a second job for the same trees in the middle of a fast scroll. The camera, plant selection and blend weights still follow the live view.

To check the effect of this prediction separately from blending, a local test recorded the scenery actually displayed during 24 runs. Each build covered 5,898 frames at a target of 60 Hz with six workers. The tests panned in both directions and zoomed between 0.15× and 3.2× in Tineo, the Quillay grove and the dense test site. Both presets were tested. The fastest pan covered 48 m in one second on the dense site. The fastest zoom took about 1.5 seconds in each direction.

At every scenery change, the renderer drew the new camera position with both the outgoing and incoming scenery at 2244 × 1278. The table reports the **largest number of pixels above the same 15/255 threshold**. Both builds already blended plant models. The number of scene changes differs because prediction can combine requests.

| Detail test | Before prediction | With prediction |
|---|---:|---:|
| Dense site, fast pan | 15,109 | 5 |
| Dense site, fast zoom | 5,138 | 5 |
| Tineo, fast zoom | 3,248 | 0 |

Across both presets, 31 of 558 changes exceeded 15 affected pixels before prediction. With prediction, the largest difference across 528 changes was 12 pixels, with at most two in one 60 × 60 test cell. On the fast dense pan the peak resident vertex count rose from 4.13 to 4.30 million. These figures describe a single pass through each route. Worker scheduling and the design can change the results.

### When only one worker is free

The [half-speed stress test](https://github.com/boquila/miyawaki/raw/refs/heads/main/assets/demos/Miyawaki-loading.mp4) replays two runs with one scenery worker. Look at the right edge of the left pane just before 2 seconds. The bare strip is part of the forest. The camera has outrun the trees available to draw it. The orange label flags any frame outside the position or zoom margin of the displayed scenery, even if the missing models are out of sight.

The earlier build already predicted motion and blended models. If several requests arrived during one build, the worker could finish a useful section of forest and discard it because the next request had arrived. On a continuous drag, that could repeat for almost the entire trip.

The editor now accepts an intermediate view if it advances the pan or zoom without taking the other one backwards. It still keeps only one build in flight. In large Detail overviews, the worker can also copy a plant from the previous view, including the less detailed model used in a fade. It checks the entire plant, detail level, stand, year and season. Editing the park or changing its growing conditions requires a fresh build.

To isolate the effect of worker availability, the same desktop ran with `RAYON_NUM_THREADS=1` on the dense 20 ha site in Detail. Four pairs ran per route with the build order reversed each time. Each build covered 4,408 measured frames. The camera crossed 48 m in one second or zoomed from 0.15× to 3.2× in about 1.5 seconds, then reversed. The frame targets set the camera steps. The table counts the largest change at a fixed camera over all four pairs using the same 15/255 threshold.

| Route | Earlier build, pixels | Updated build, pixels |
|---|---:|---:|
| Pan at 60 Hz | 1,056,155 | 5 |
| Pan at 144 Hz | 6,187 | 5 |
| Zoom at 60 Hz | 2,100,324 | 5 |
| Zoom at 144 Hz | 5 | 6 |

The earlier build crossed its preload margin on 813 frames. The updated build stayed inside it in this test and presented 376 changes instead of 247. No change affected more than two pixels in a 60 × 60 cell. These figures measure discontinuities when switching scenery. They cannot rule out visible changes during motion on another site or under heavier load.

### Zooming towards the pointer

When the pointer sits near the edge of the view, scrolling can also move the centre of the map by more than 90 m. The [loader](nanite.md#keep-a-usable-view-ready) estimates the line the centre will follow as the scale changes. It keeps distant crowns available over a slightly wider zoom range and skips stems too small to draw before sorting the rest. The camera still follows the pointer immediately.

To test this case, a local build zoomed in and out on the 600,000-plant site. It covered 0.15× to 3.2× at the upper right and lower left, then 0.55× to 9× above a closer patch. Each speed had 24 runs per build across Detail and Laptop, one and six workers, and 60 and 144 Hz movement targets. Every time the background worker supplied new scenery, both scenes were drawn at the same camera at 2244 × 1278. The earlier build already had blending, ordinary pan prediction and plant reuse.

The table counts changes above the same 15/255 threshold at a fixed camera. Each speed used the same frame sequence on both builds. A scenery change only counts when a different scene actually reached the screen.

| Time each way | Frames per build | Scenery changes, before → after | Largest change in pixels, before → after |
|---|---:|---:|---:|
| 1.49 s | 8,160 | 1,061 → 760 | 22,984 → 22 |
| 1.00 s | 5,760 | 976 → 733 | 224,857 → 20 |

The largest local change in the updated runs was four pixels in one 60 × 60 cell. The extra margin needs memory. On the one-second routes the mean of the per-run average resident vertex counts rose from 2.38 to 2.84 million. Peak submitted geometry stayed at 1.25 million. These single passes include background scheduling noise and cannot guarantee a maximum on another machine.

### When a zoom overtakes the worker

One fast scroll over a nearby patch exposed a sudden change on a busy machine. A repeatable test held the first background build back by 35, 60, 90, 120 or 150 ms. In the 120 ms case, the visible span had already fallen below 55 m, and the camera centre had travelled almost 10 m since the start of the scroll. The outgoing models were prepared down to 64 m and about 4.7 m of sideways travel.

The camera and pointer still move immediately. During a late upload the renderer limits the position and scale **used to blend models** to the area already in memory. When more detail arrives it starts in the overlap and catches up over several draws. The same choice drives plant selection, reflections and shadows. For wide scrolling views the outer ring of coarse crowns also extends 9% farther to cover the corners when zooming out.

In five runs per version, one worker followed the 0.55× to 9× route in Detail at a 60 Hz movement target. A control build with the same wider ring and no delay compensation changed up to 156,009 pixels on a handoff. The updated build changed at most two across 123 handoffs. Each pair holds the camera and blend position fixed, at the same 15/255 threshold as above. The test isolates continuity across a scenery replacement. The camera can still outrun an entire neighbourhood, and neither the number of handoffs nor the largest delay is guaranteed.

A further 120 runs on the 600,000-plant site repeated the three pointer routes at both speeds, with all five presets, one or six workers and 60 or 144 Hz movement targets. They covered 34,800 measured frames and 3,772 scenery replacements. The worst pair changed 12 pixels in Detail, 28 in Balanced, 13 in Laptop, 32 in Low and 48 in Minimum. Each comparison uses the 2244 × 1278 output after scaling. Minimum renders at half resolution along each axis, so one scene pixel can affect several output pixels.

### Reusing tree competition calculations

Two neighbouring trees can push each other’s branches apart. A new camera position used to repeat that calculation even when neither tree had grown. The worker now keeps the result for visited cells while the same stand, age and tree dimensions remain in use. The stored clipping planes have a 64 MiB limit plus the cell index. A crowded cell falls back to recalculating the extra trees. One spare vertex buffer can also be reused up to 128 MiB for Detail overviews or 64 MiB for other views, provided it is no more than twice the active size.

To isolate the tree calculations, a CPU test replayed the same sequence of views with and without this reuse. Both runs had the same buffer limits. Two pairs reversed the build order. Each launch discarded one warm-up pass and measured two further passes. The numbers are mean milliseconds to prepare scenery on the desktop, including the layout, mesh and draw list.

| Preset | Reloads per configuration | One worker, before → after | Six workers, before → after |
|---|---:|---:|---:|
| Laptop | 272 | 32.98 → 14.40 | 9.31 → 6.44 |
| Detail | 256 | 38.75 → 30.61 | 20.01 → 20.05 |

The six-worker Detail run showed no overall speedup. Separate comparisons checked that the generated vertices, selection ranges, bounds and drawing indices matched byte for byte.

### Drawing cost on a shared PC

Before and after here both include the updated lighting and Chilean plant library. Windows, Ryzen 9 9950X3D, GeForce RTX 5080, driver 610.88. Each row used eight paired runs with other applications open, reversing build order on alternate runs. These are **median / p95 milliseconds** for a synchronized park draw. The table uses the median of each per-run statistic. Camera draws reuse the scenery. Updates upload a new section of the 48 m boardwalk or a new age of the same park. Geometry construction, interface work and presentation fall outside this timer.

| Park and preset | Park pixels | Camera before | Camera after | Update before | Update after |
|---|---:|---:|---:|---:|---:|
| Arrayanes boardwalk · Detail | 1024 × 606 | 0.677 / 0.748 | 1.235 / 1.329 | 2.308 / 3.683 | 2.500 / 3.936 |
| Arrayanes boardwalk · Detail | 2560 × 1278 | 1.659 / 1.809 | 2.324 / 2.502 | 3.303 / 4.412 | 3.526 / 4.925 |
| Arrayanes boardwalk · Laptop | 1024 × 606 | 0.299 / 0.345 | 0.467 / 0.536 | 1.213 / 2.266 | 1.167 / 2.607 |
| Native walk · Detail | 1024 × 606 | 0.471 / 0.550 | 0.586 / 0.689 | 4.575 / 4.918 | 4.513 / 4.982 |
| Native walk · Detail | 3840 × 1998 | 2.325 / 2.454 | 2.484 / 2.579 | 6.545 / 7.003 | 6.651 / 7.326 |
| Native walk · Laptop | 1024 × 606 | 0.188 / 0.235 | 0.238 / 0.303 | 1.595 / 2.303 | 1.421 / 1.978 |
| Laguna del Sur walk · Detail | 1024 × 606 | 0.438 / 0.530 | 0.520 / 0.611 | 1.474 / 1.644 | 1.522 / 1.797 |
| Tineo walk · Detail | 1920 × 918 | 1.010 / 1.108 | 1.514 / 1.657 | 4.905 / 5.497 | 6.125 / 6.591 |
| Tineo overhead · Detail | 748 × 606 | 0.257 / 0.299 | 0.270 / 0.346 | 1.080 / 1.219 | 1.079 / 1.242 |
| Quisco overhead · Detail | 748 × 606 | 0.161 / 0.216 | 0.165 / 0.217 | 0.781 / 1.031 | 2.050 / 2.797 |
| Quillay grove overhead · Detail | 748 × 606 | 0.461 / 0.537 | 0.370 / 0.456 | 13.472 / 14.247 | 5.359 / 5.646 |
| Dense site overhead · Detail | 748 × 606 | 0.242 / 0.298 | 0.240 / 0.320 | 2.726 / 3.099 | 2.658 / 2.868 |

The full comparison used 17 fixtures, 272 launches and 20,032 measured draws, with no recorded GL errors. It used the sustained test method below. Each boardwalk run included 84 draws with existing scenery and 16 refreshes, so the refresh p95 is that run's maximum. In the 2560 × 1278 Detail test the updated camera medians ranged from 2.31 to 2.37 ms. The slowest refresh was 5.56 ms. These measurements do not predict frame rates on other hardware.

As you advance, the light pass follows the blend and the moving shadow map. Turning in place can reuse it. Loading a second model near a transition adds work during growth, especially in the Quisco overview. In the grove, the smaller set of full trees more than offsets that cost. Aligning the zoom bands with the preload margin cut the Tineo overview from 2,479,644 to 416,136 resident vertices on the final growth step during development, with 415,596 submitted in both runs. The eight overhead fixtures were retested with the final zoom ranges and six workers. The synchronized timing test disables camera prediction so both builds follow identical poses.

The Windows release executable also ran the [compact diagnostic](#large-park-walk) twice per preset in opposite orders, with normal window pacing and one sample per pixel at 980 × 488. All 400 draws returned a GPU timing and no GL errors. With existing scenery the two Detail runs had median GPU times of 0.71 and 0.83 ms. Both Laptop runs measured 0.21 ms. One Laptop draw took 47.78 ms of wall time while the GPU query measured 0.21 ms. That discrepancy illustrates why a single slow frame on a shared machine cannot identify a rendering bottleneck.

## Earlier lighting and vegetation measurements

The following results predate the continuous level-of-detail transitions above.

The comparison used Windows, a Ryzen 9 9950X3D, a GeForce RTX 5080, driver 610.88 and desktop OpenGL 3.3. Other applications stayed open. The numbers cover only drawing the park. Building the geometry on the CPU, drawing the interface, presenting the frame and waiting for the next refresh are separate costs. Laptop is a preset on this desktop GPU. A mobile GPU may perform quite differently.

### Before and after

Each cell gives the median and 95th percentile in milliseconds, separated by a slash. Times include a wait for GL completion. The same parks, camera paths and presets ran on the earlier build (`4314799`) and the updated build. Changes to geometry, culling and uploaded vertices are part of the comparison. The first pair of columns covers movement with the existing scene. The second covers uploading a new year of growth or a new section of the boardwalk.

| View and graphics | Park pixels | Camera before | Camera after | Update before | Update after |
|---|---:|---:|---:|---:|---:|
| Native walk · Detail | 1024 × 606 | 0.177 / 0.223 | 0.476 / 0.549 | 4.822 / 5.486 | 4.745 / 5.213 |
| Native walk · Detail | 1920 × 918 | 0.304 / 0.343 | 0.886 / 0.980 | 4.808 / 5.429 | 5.071 / 5.510 |
| Native walk · Detail | 3840 × 1998 | 0.786 / 0.834 | 2.338 / 2.468 | 5.343 / 6.326 | 6.739 / 7.332 |
| Lagoon · Detail | 1024 × 606 | 0.169 / 0.208 | 0.447 / 0.538 | 1.275 / 1.655 | 1.509 / 1.643 |
| Lagoon · Detail | 2560 × 1278 | 0.484 / 0.539 | 1.473 / 1.571 | 1.628 / 1.976 | 2.412 / 2.619 |
| Native overhead · Detail | 748 × 606 | 0.139 / 0.172 | 0.277 / 0.334 | 3.010 / 3.635 | 3.171 / 3.561 |
| Arrayanes boardwalk · Detail | 1024 × 606 | 0.316 / 0.392 | 0.694 / 0.776 | 2.493 / 3.670 | 2.409 / 3.470 |
| Arrayanes boardwalk · Detail | 2560 × 1278 | 0.536 / 0.625 | 1.683 / 1.829 | 2.764 / 4.127 | 3.508 / 4.764 |
| Native walk · Laptop | 1024 × 606 | 0.126 / 0.158 | 0.184 / 0.225 | 1.538 / 2.328 | 1.563 / 2.321 |
| Native walk · Laptop | 1920 × 918 | 0.215 / 0.249 | 0.333 / 0.374 | 1.635 / 2.320 | 1.745 / 2.582 |
| Arrayanes boardwalk · Laptop | 1024 × 606 | 0.228 / 0.266 | 0.304 / 0.349 | 1.872 / 2.515 | 1.236 / 2.399 |

Ten paired runs per view alternated which build went first. The table reports the median of the ten run medians and the median of the ten nearest-rank p95 values. No slow frames were discarded after warm-up. For example, the new 3840 × 1998 growth medians varied from 6.47 to 11.85 ms with a single draw as slow as 16.95 ms. On the same view the camera medians ranged from 2.32 to 2.37 ms. Averages from a single run can hide this difference.

- There were 16,880 measured draws across 220 launches. Each camera and growth phase had six warm-up frames and 34 measured frames. The boardwalk used 20 warm-up frames and 100 measured frames. Each of its 60 runs recorded 84 draws with existing scenery and 16 with a refresh. All runs completed without a recorded GL error.
- The tests used release builds, disabled vsync and hidden windows. A private benchmark copy of eframe removed the two hidden-window delays of 100 ms and 10 ms for both builds. Both waited for requested geometry before each synchronized draw, including identical-range reuse on walks. The package uses the original eframe dependency. The ordinary editor continues building scenery in the background.
- Each viewport excludes the toolbar and timeline. Windows used four samples per pixel. The new 3840 × 1998 Detail surface exceeded the 192 MiB multisample budget and used the filtered single-sample path. The smaller Detail surfaces used four samples. The timer query was disabled in this comparison.

### New gardens

A separate run of the updated renderer enabled the GL timer. Seven runs of ten fixtures recorded 5,208 draws. The table shows the new gardens in Detail using the same median / p95 convention. The camera moves through each park at its saved age. The growth test switches to the same year-six sequence for each garden.

| Garden | Park pixels | Camera draw | GL camera | Growth draw | GL growth |
|---|---:|---:|---:|---:|---:|
| Sendero del Tineo · year 14 | 1024 × 606 | 0.536 / 0.625 | 0.430 / 0.443 | 4.451 / 4.903 | 1.713 / 1.896 |
| Sendero del Tineo · year 14 | 1920 × 918 | 1.003 / 1.086 | 0.891 / 0.914 | 4.856 / 5.529 | 2.113 / 2.407 |
| Sendero del Tineo · year 14 | 3840 × 1998 | 2.641 / 2.756 | 2.478 / 2.493 | 6.374 / 6.895 | 3.638 / 3.920 |
| Mirador del Quisco · year 15 | 1024 × 606 | 0.358 / 0.400 | 0.279 / 0.282 | 3.303 / 3.598 | 1.221 / 1.426 |
| Mirador del Quisco · year 15 | 3840 × 1998 | 2.052 / 2.127 | 1.929 / 1.969 | 4.851 / 5.234 | 2.844 / 3.043 |
| Oasis del Chañar · year 9 | 1024 × 606 | 0.436 / 0.543 | 0.343 / 0.352 | 2.416 / 2.997 | 0.896 / 1.079 |
| Oasis del Chañar · year 9 | 2560 × 1278 | 1.372 / 1.452 | 1.269 / 1.289 | 3.196 / 3.863 | 1.771 / 1.913 |

The GL query measures elapsed time on the GPU timeline. It overlaps the CPU wall timer and can include waits and interruptions from other programs. Do not add these columns together or convert them into a frame rate. The extra samples for clean PNG exports are off in these tests.

### Packaged Windows diagnostic

The release executable with fat LTO ran the compact `--check-walk` route four times per graphics preset in alternating pair order. Each run drew 84 frames with existing scenery and 16 with a refresh. All 800 samples had a GL timer result and no recorded GL error. The park viewport was 980 × 488 pixels with one sample per pixel. Unlike the sustained test, this check used the standard eframe pacing, with over 100 ms between callbacks on this desktop. These are medians of the four per-run results in milliseconds.

| Preset | Existing scenery, draw | Existing scenery, GL | Refresh, draw | Refresh, GL |
|---|---:|---:|---:|---:|
| Detail | 0.88 / 1.14 | 0.31 / 0.34 | 7.68 / 11.70 | 5.97 / 9.13 |
| Laptop | 0.34 / 0.47 | 0.14 / 0.15 | 2.73 / 5.42 | 1.82 / 4.59 |

Each cell gives the median / p95. The p95 of a 16-frame refresh group is the largest of the 16 draws. One Laptop run spent a median 3.34 ms in the callback for existing scenery while the GL timer measured only 0.14 ms. A Detail run had a 61.50 ms wall-time outlier while reusing scenery and a 35.87 ms wall-time p95, with a GL p95 of 0.34 ms. Repeating the test matters when CPU scheduling, driver waits or other applications may affect elapsed time.

### CPU rebuilds

The [rebuild test](#repeat-the-cpu-benchmark) used a 1085 × 718 park viewport and five runs per fixture with the order reversed on alternating runs. Each run advanced from year 6 through 6.60, discarded the first three steps and measured 28. Each column gives the median of the five results. These costs occur when the geometry changes. Turning in place can reuse the same scene.

| Detail view | Final vertices | CPU median, ms | CPU p95, ms |
|---|---:|---:|---:|
| Native overhead | 1,187,676 | 1.69 | 2.00 |
| Native walk | 1,984,701 | 4.55 | 8.25 |
| Sendero del Tineo | 1,783,002 | 4.28 | 5.06 |
| Mirador del Quisco | 1,272,027 | 3.44 | 4.20 |
| Oasis del Chañar | 837,726 | 2.89 | 3.48 |
| Parque Los Arrayanes | 769,116 | 2.28 | 2.43 |
| Laguna del Sur | 464,319 | 1.36 | 1.53 |
| Dense site overhead | 1,116,024 | 2.06 | 2.21 |
| Example site trail | 1,424,724 | 2.89 | 3.35 |

## Earlier measurements

Windows, Ryzen 9 9950X3D, GeForce RTX 5080, optimized builds. The comparison
used the same earlier plant models, seeds and data in both runs to isolate
the rendering changes from concurrent botanical revisions. Vertex counts
matched in each pair. The current catalog and geometry can give different
counts. These are local timings, with no frame rate guarantee.

Synchronous CPU scene rebuilds in milliseconds at a fixed camera, including
geometry and item ranges. The test used a 1085 × 718 viewport, spring,
31 steps from year 6 through 6.60 and discarded the first three steps.

| View | Final vertices | Median before | Median after | p95 before | p95 after |
|---|---:|---:|---:|---:|---:|
| Demo overhead | 1,090,797 | 22.26 | 3.22 | 23.76 | 3.43 |
| Demo walking | 1,668,237 | 32.68 | 7.33 | 34.90 | 8.28 |
| Dense site overhead | 1,116,024 | 35.30 | 1.94 | 38.82 | 2.27 |
| Example site trail | 1,960,749 | 38.79 | 16.23 | 44.03 | 17.43 |

The dense fixture applies a single 3 plants/m² patch across the 20 ha site.
The measurements include the existing distance sampling policy. The initial
planting plan and the initial layout had already been computed.

A separate instrumented native run started playback, paused at frame 64
and moved the walking camera by 8 cm per frame. Median times in milliseconds
for frames 4–74 are grouped by whether geometry changed. The GL timer
bracketed the park draw callback with a forced completion at the end,
including any upload and shadow pass. The production renderer avoids this
forced wait.

| View | Changed GL before | Changed GL after | Resident GL after | Viewport CPU after |
|---|---:|---:|---:|---:|
| Demo overhead | 6.40 | 4.28 | 0.81 | 0.19 |
| Demo walking | 16.03 | 6.25 | 0.86 | 0.13 |
| Dense site overhead | 8.08 | 6.03 | 0.76 | 0.31 |
| Example site trail | 20.05 | 7.91 | 0.96 | 0.13 |

Viewport CPU time covers UI submission and excludes background mesh work,
GPU rendering and presentation. It cannot be used to calculate FPS.

## Earlier growth model benchmarks

With the revised branching, leaves and age-aware distant models, scheduling nearby plants individually and reserving room for new shoots reduced the cost of the longest batches. These are fresh release measurements on the same host. The fixture, camera and timeline match the tests above, but the additional botanical changes affect geometry counts.

| View | Final vertices | Median CPU rebuild, ms | p95, ms |
|---|---:|---:|---:|
| Demo overhead | 1,165,179 | 2.55 | 2.81 |
| Demo walking | 1,780,683 | 6.45 | 9.71 |
| Dense site overhead | 1,116,024 | 2.00 | 2.24 |
| Example site trail | 2,231,058 | 7.06 | 12.31 |

These timings exclude presentation and GPU work. Walking results refer to rebuilding a year's geometry from an eye-level viewpoint. The idle camera does not repeat those builds.

### Allocation profile

An instrumented build counted system allocator calls (allocations plus reallocations) during each synchronous rebuild. These medians exclude setup, UI, driver work and profiling output. The earlier snapshot used the preceding tree shapes. The counts measure calls, not bytes allocated.

| View | Earlier snapshot | Current |
|---|---:|---:|
| Demo overhead | 3,233 | 5 |
| Demo walking | 3,253 | 11 |
| Dense site overhead | 793 | 4 |
| Example site trail | 795 | 4 |

The largest remaining source after removing per-instance copies was the final short batch. Truncating the buffer pool discarded the allocations needed for the start of the next frame. In an isolated comparison with matching vertex and pick-range hashes, retaining inactive slots reduced the demo from 1,477 calls to 5. Other changes include aligned vector math for normals and placement, direct writes to disjoint picking ranges, borrowing seasonal traits, sharing visible positions and using stack storage for the leaders.

## Earlier Laptop mode measurements

The following CPU comparison limits Rayon to four workers on the same desktop. This isolates the change in geometry cost. It does not simulate a mobile CPU, shared graphics memory or battery power limits. Times are milliseconds.

| View | Laptop vertices | Detail median | Laptop median | Detail p95 | Laptop p95 |
|---|---:|---:|---:|---:|---:|
| Demo overhead | 528,306 | 4.46 | 2.43 | 4.85 | 3.53 |
| Demo walking | 626,331 | 8.46 | 2.73 | 11.60 | 4.16 |
| Dense site overhead | 413,118 | 4.00 | 1.64 | 4.27 | 1.69 |
| Example site trail | 942,105 | 14.77 | 3.94 | 20.17 | 4.39 |

The synchronized native draw test used the same desktop GPU for both modes, before the latest crown and flower stalk refinements. The CPU tables include those changes. The hidden window here was throttled by eframe, adding about 100 ms of idle time between frames. The table measures the park draw callback in milliseconds, excluding that idle time, UI and presentation. Each cell gives median / p95 across 34 samples. The growth run changes the scene in 33 or 34 of those samples. A camera run can include an occasional upload on crossing a visibility boundary. These timings do not establish laptop frame rates.

| View | Camera, Detail | Camera, Laptop | Growth, Detail | Growth, Laptop |
|---|---:|---:|---:|---:|
| Demo overhead | 0.18 / 0.26 | 0.13 / 0.20 | 9.05 / 11.02 | 3.41 / 5.04 |
| Demo walking | 0.25 / 0.30 | 0.19 / 0.23 | 14.06 / 16.10 | 5.63 / 6.81 |
| Dense site overhead | 0.19 / 0.24 | 0.12 / 0.18 | 7.65 / 9.46 | 2.99 / 4.11 |
| Example site trail | 0.23 / 0.29 | 0.18 / 0.22 | 15.14 / 16.96 | 6.82 / 8.78 |

## Repeat the CPU benchmark

Run in PowerShell from the repository root with the default season. To reproduce the four-worker run, first set `$env:RAYON_NUM_THREADS='4'` and `$env:MIYAWAKI_GRAPHICS='laptop'` or `'detail'` in a fresh shell.

```powershell
foreach ($view in '6', 'walk', 'walk:tineo', 'walk:quisco', 'walk:chanar', 'walk:arrayanes', 'walk:lagoon', 'dense', 'trail') {
    $env:MIYAWAKI_VIEW = $view
    cargo test --release --lib timing::rebuild_year -- --ignored --nocapture
}
Remove-Item Env:MIYAWAKI_VIEW
```

## Graphics and frame pacing

Press **F8** for [graphics settings](guide.md#graphics). The earlier benchmarks below compare Detail and Laptop. For consistent results, select a fixed preset and keep the window size and site unchanged.

- Laptop uses a 1024² shadow map with one filtered depth comparison. Detail uses 3072², subject to the device limit. Six depth samples estimate the distance to the blocker. Fully lit pixels need just one filtered comparison. Shaded pixels use twelve taps with a radius that increases with the gap to the caster. The main view, mirror and shadow map use the same world-space pattern for gaps in simplified crowns. Multisampled walks convert the edge of each gap into partial sample coverage. Changing light regenerates shadows without rebuilding plants.
- The Detail pass lights surfaces in linear color and stores them in a floating-point target. Sixteen depth samples estimate local occlusion. In Walk, twelve samples along each viewing ray accumulate sunlight. A quarter-resolution bloom pass, a depth-aware filter and a film curve finish the frame. The lens gathers up to 40 samples per defocused pixel only while **F** focus is on. The interface stays sharp. Clean PNGs average four subpixel camera positions, varying the occlusion, scattering and lens samples while reusing geometry, sunlight and reflections. Interactive views render once per frame.
- Multisampling uses up to four samples with a 192 MiB cap for the extra color and depth buffers. This cap excludes the single-sample targets, shadow map, scene geometry and window. Large surfaces or drivers without multisampling get a single-sample filter. An incomplete offscreen framebuffer retries without multisampling, then falls back to direct lighting. The window requests a single sample. Detail and custom multisampling allocate extra samples for the park alone. Laptop uses the direct path on a single-sample window. Low and Minimum use a reduced, single-sample RGBA8 target, then expand it to the full window before drawing menus and labels. They also skip groups of path, pond and terrain triangles outside the walking view, retaining original vertex indices to keep boardwalk grain stable.
- Detail walks add grass within 12 m. One 16-byte instance produces twelve blades. A 3 m margin around the visible area allows movement between snapshots. Grass seeds depend on the ground cell and stay fixed across changes in year. Woodland uses shorter, sparser tufts. Dry ground replaces them with rock and fine gravel. The outer slopes are scenery beyond the editable site. None of this terrain enters the plant list or changes irrigation.
- Walk keeps a 100 m neighbourhood ready to turn in any direction. The camera and sun each test the actual bounds of each model against their own viewing volume. Geometry behind the visitor can still cast a shadow. This is frustum culling. The depth buffer handles objects hidden by nearer plants.
- Each plant's seed staggers its transitions. The two meshes share complementary samples when multisampling and [ARB_sample_shading](https://registry.khronos.org/OpenGL/extensions/ARB/ARB_sample_shading.txt) are available. Other surfaces use a fixed screen pattern. The sun and mirror use the same weights. In God view the visible ground span and centre determine detail. The renderer prepares meshes in quarter-octave zoom steps, with an overlap across each boundary. An off-centre scroll extends both ends of the predicted path by a factor of 1.20.
- For planted patches in Walk, density sets the transition distances. The foreground and middle targets are 24 and 220 in Low and Minimum, 39 and 460 in Laptop and Balanced, and 75 and 1,200 in Detail. Their far sampling budgets are about 4,800, 14,000 and 40,000 respectively. Local crowding and overlap can change the number resident. A newly visible plant cannot displace another simply by becoming closer to the camera. Exported inventories include all positions.
- Walk requests a new neighbourhood after 2.25 m of travel, with 3 m of overlap around transitions. The worker checks which vertex runs match the previous snapshot byte for byte. When enough geometry matches, the driver copies those ranges directly between GPU buffers and the CPU sends only the gaps, in chunks of up to 4 MiB. A different resident scene falls back to a complete upload. Detail alternates two buffers during movement and growth, with up to 12 MiB of room for new shoots per buffer. Laptop releases the spare on full rebuilds. Starting a mouse drag in Walk can turn the camera while a new neighbourhood is still being built.
- On larger sites, Walk also simplifies hand-placed plants with a separate budget for each vegetation layer. In Detail, parks with a diagonal up to 70 m and at most 24 manual placements keep those plants at full detail. Benches keep their complete geometry. Open a plant study for the full model.
- At playback speed the camera can move at display rate while geometry advances in steps of 1/30 or 1/60 of a simulated year. This limits the rate to approximately 25 or 50 geometry uploads per second at normal playback speed. Camera changes, edits and the final exact age can require separate updates. Clean PNG exports use Detail in both modes.

### Pond rendering

The material blends shallow edges with deeper water. Wave detail fades as the footprint of a pixel grows. Reflections increase at grazing angles. In Detail, a reflected camera draws plants and furniture to a half-resolution texture only when the camera, viewport, lighting or scene changes and water can be visible. The animated ripples distort that image and the procedural skyline. Shadow maps and mirrored silhouettes use the still plant pose. The shoreline gradient has no effect on water depth or irrigation.

Laptop skips the smallest ripples and uses a simpler reflected skyline with a shadow-map lookup. In a focused window, idle animation schedules up to 20 redraws per second for nearby water in Laptop and 30 in Detail for water or wind. Low and Minimum freeze waves and wind so an idle pond needs no extra animation frames. Camera input can redraw sooner. Profile runs fix the waves and advance the Detail wind pose by one sixtieth of a second per sample. Ordinary PNG exports freeze both effects.

### Hover previews

The editor keeps picking, autosave, undo and export on the committed scene. A hover requests a temporary scene for one frame. A single background job builds it using the same planting, crown and mesh code as a committed edit. A result is displayed only while both the source scene and proposed change still match. Holding still reuses it. Ordinary watering choices keep their lightweight blue overlay.

For a new control in `src/gui`, use `self.preview.choice(&response, || Change::Season(s))` as in `seasons.rs`. It returns true on click. Put the candidate and its label in `preview.rs` and share the edit operation with the click handler. For a display flag, draw the value returned by `self.preview.toggle(&response, &mut flag)`. Only a click writes the flag. The GUI test helper `hover_preview` waits for the real worker so tests can compare preview geometry with the resulting edit.

## Repeat the native test

Use the release executable and leave the window visible. For a larger test window choose a [scripted size](development.md#wide-captures). Check the reported viewport in pixels when comparing results. This example writes a new CSV in the working directory. Change `trail` to `walk`, `6` or `dense` for the other fixtures. Set `MIYAWAKI_GRAPHICS` to `detail` for comparison.

```powershell
$env:MIYAWAKI_VIEW = 'trail'
$env:MIYAWAKI_GRAPHICS = 'laptop'
$env:MIYAWAKI_PROFILE = "run-$([guid]::NewGuid()).csv"
& .\target\release\miyawaki.exe | Out-Null
Import-Csv $env:MIYAWAKI_PROFILE | Group-Object phase | ForEach-Object {
    $dt = $_.Group | ForEach-Object { [double]$_.interval_ms } | Sort-Object
    "$($_.Name) median $($dt[50]) ms, p95 $($dt[94]) ms"
}
Remove-Item Env:MIYAWAKI_VIEW, Env:MIYAWAKI_GRAPHICS, Env:MIYAWAKI_PROFILE
```

The test requests vsync off and leaves autosave untouched. It first moves the camera, then advances the requested age on every frame during motion to stress geometry updates. Each phase discards 20 warm-up frames and records 100. `interval_ms` measures wall time between UI calls, including OS scheduling. `ui_ms` covers UI submission. `changed` indicates a new mesh was submitted. Check it alongside the displayed year to distinguish smooth camera movement from growth throughput.

For a separate synchronized draw test set `MIYAWAKI_SYNC_GL=1` in the environment. This shortens each phase to 40 frames, discards six and records 34. The app waits for each requested scene before drawing it. A fast run therefore cannot finish a trip while skipping scenery updates. The CPU build stays outside the park timer. In this mode only, `park_ms` measures the park draw callback with forced GL completion, including uploads and shadow generation when present. Its value is zero during the ordinary test. The additional waits change pacing. Use the ordinary run for interactive frame intervals.

To add `gpu_ms` to a synchronized run, set `MIYAWAKI_GPU_TIMER=1`. The [OpenGL elapsed-time query](https://registry.khronos.org/OpenGL/specs/gl/glspec33.core.pdf#page=265) brackets the same park draw. The result stays blank when timing is off or unavailable. Neither timer isolates the app from other clients of the GPU. Use repeated runs with alternating build order, the same view and a fixed preset. Keep slow draws in the sample and report the spread of the results.

## Large park walk

In the extracted folder, run `.\miyawaki.exe --check-walk | Out-Host` in PowerShell or `./miyawaki --check-walk` on Linux and macOS. Let the app move and turn without touching the keyboard or mouse. The default for this diagnostic is Laptop. Use `--check-walk detail` for the same route with full lighting. It requests a small window (980 × 650 logical pixels) without multisampling via `MIYAWAKI_COMPACT=1`. The app closes after 100 measured frames. The command reports the renderer, CSV path, median, 95th percentile and slowest park draw separately for reused and refreshed scenery. It also reports the actual park viewport, rendering path and GL timer measurements when available. It rejects a run with no scenery updates or no reused frames. Every ten measured frames the app flushes the file so a partial run can still be useful.

A spike in `park_ms` on rows with `changed=1` points to extra work during a scenery update. In synchronized tests, `first_gl_error` holds the first nonzero OpenGL error code observed after a park draw, including warm-up. Zero means no error was observed. Ordinary profiles leave it blank. A clean run cannot rule out driver issues or identify the source of a Windows sound.

Set these variables for a 48 m walk with a slow turn through the central boardwalk and into the trees. The route holds the scenario at year 16 in autumn. It overrides the default two phases and records 400 frames after 80 warm-up frames. Set `MIYAWAKI_TRAVERSE` to `quick` to take longer steps over the same distance and record 100 frames. The `submitted` column counts vertices sent to the main park pass after culling. It includes all instanced grass blades before vertex-shader rejection. It excludes the separate sun pass, reflection pass and interface.

```powershell
$env:MIYAWAKI_VIEW = 'walk:arrayanes'
$env:MIYAWAKI_TRAVERSE = '1'
$env:MIYAWAKI_SYNC_GL = '1'
$env:MIYAWAKI_GRAPHICS = 'detail'
$env:MIYAWAKI_PROFILE = "boardwalk-$([guid]::NewGuid()).csv"
& .\target\release\miyawaki.exe | Out-Null
Remove-Item Env:MIYAWAKI_VIEW, Env:MIYAWAKI_TRAVERSE, Env:MIYAWAKI_SYNC_GL, Env:MIYAWAKI_GRAPHICS, Env:MIYAWAKI_PROFILE
```

Earlier local release measurements on Windows used the same revised plant mix in both builds. The preceding renderer had the same route instrumentation. The test environment delivered UI callbacks about 111 ms apart even for a static scene, so these numbers describe synchronized park drawing only. Display frame rates require an interactive test. Laptop is a graphics preset measured on the same machine.

| Preset and renderer | Median vertices submitted | Median draw | 99th percentile | Median on a scene refresh | Refreshes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Detail before | 7,759,542 | 7.42 ms | 89.09 ms | 81.75 ms | 24 |
| Detail after | 472,410 | 0.39 ms | 13.74 ms | 11.29 ms | 17 |
| Laptop before | 2,921,886 | 3.03 ms | 30.58 ms | 26.80 ms | 24 |
| Laptop after | 333,876 | 0.30 ms | 6.83 ms | 6.62 ms | 17 |

Moving between neighbourhoods still costs more than turning in place. A new shadow map, geometry transfers and driver synchronisation contribute to these peaks. In dense beds, some plants stay simplified even at close range.

## Behavior and limits

- Playback and camera navigation can show the last complete scene while a single
  replacement builds. Obsolete ticks are skipped. Pausing, picking, edits
  and export synchronize with the requested year. A new park, catalog,
  season or camera scope invalidates earlier work.
- Rayon batches are merged in input order for deterministic picking. The
  renderer retains a weak identity for the uploaded scene and caches the
  shadow pass. Geometry for hand-placed items is staged in groups of up to
  192. On resizing a Detail buffer the renderer trims more than 64 MiB of unused capacity.
  Final mesh storage still scales with every manually placed item.
- Each vertex now uses 16 bytes, down from 24. Positions keep full precision.
  The last word uses RGB10_A2. Two bits distinguish rigid objects, vegetation
  and simplified crowns, leaving nine red bits and ten green and blue bits.
  The GPU lights the original colors for the selected sun. Portraits apply
  their own lighting to the same packed data.
- Camera workers share a read-only planting list and compute visibility once per scope. Large site edits still regenerate the planting list synchronously. New years
  still upload the scene and rebuild shadows. Before changing backends,
  profile these paths on the target hardware. If transfer dominates,
  instancing distant crowns or updating only changed buffers would be
  useful candidates for a controlled prototype.
