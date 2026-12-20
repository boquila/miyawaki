# Editor performance

Keep eframe's Glow renderer for this desktop build. In the demo, regenerating
the year initially took 22 ms on the CPU. Drawing a resident scene took less
than 1 ms. The high-impact changes were parallel geometry generation, keeping
the visible set across ages and reducing the bytes sent to the GPU. These
measurements cover Glow only. A wgpu port would need a separate comparison.

## Measurements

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

## Current growth models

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

## Laptop mode measurements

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
foreach ($view in '6', 'walk', 'dense', 'trail') {
    $env:MIYAWAKI_VIEW = $view
    cargo test --release --lib timing::rebuild_year -- --ignored --nocapture
}
Remove-Item Env:MIYAWAKI_VIEW
```

## Graphics and frame pacing

The local graphics preference lives under the park name. Auto starts at Detail. If 12 of 20 consecutive motion intervals exceed 22 ms it switches to Laptop until restart. This avoids changing the crown detail back and forth during a walk. To override the choice, select either mode directly.

- Laptop draws into a 1024² shadow map with one filtered comparison per fragment. Detail uses 2048² and nine comparisons. Both draw sky behind the opaque geometry and reuse the shadow map while the geometry is unchanged.
- Walk keeps a 100 m neighbourhood ready to turn in any direction. The camera and sun each test the actual bounds of each model against their own viewing volume. Geometry behind the visitor can still cast a shadow. This is frustum culling. The depth buffer handles objects hidden by nearer plants.
- At eye level the renderer changes detail continuously with distance, using complementary sample coverage on multisampled displays and a fixed screen pattern otherwise. The branch layout, leader counts, seasonal timing and bark markings inform the foreground tree. Individual twigs and leaf sprays are simplified for large stands. Patch density sets the transition distances. Laptop limits foreground and middle patch models to the nearest 39 and 460. Detail allows 75 and 1,200. The far sampling budgets are about 14,000 and 40,000. Exported inventories include all positions.
- Walk requests a new neighbourhood after 2.25 m of travel, with 3 m of overlap around transitions. The worker checks which vertex runs match the previous snapshot byte for byte. When enough geometry matches, the driver copies those ranges directly between GPU buffers and the CPU sends only the gaps. The renderer reuses two vertex buffers as the walker moves. A different resident scene falls back to a complete upload. Starting a mouse drag in Walk can turn the camera while a new neighbourhood is still being built.
- On larger sites, Walk also simplifies hand-placed plants with a separate budget for each vegetation layer. Benches keep their complete geometry. Open a plant study for the full model.
- At playback speed the camera can move at display rate while geometry advances in steps of 1/30 or 1/60 of a simulated year. This limits the rate to approximately 25 or 50 geometry uploads per second at normal playback speed. Camera changes, edits and the final exact age can require separate updates. Clean PNG exports use Detail in both modes.

### Pond rendering

The existing ground pass blends shallow edges with deeper water. The shader approximates reflections from the seasonal sky, mountain silhouettes and one extra lookup in the existing shadow map. Nearby plants contribute shade. Individual branches are not mirrored. The shoreline gradient is visual and does not model bathymetry or affect irrigation.

Laptop skips the smallest ripples and simplifies the reflected skyline. When nearby water is in view and the window has focus, idle animation requests up to 20 redraws per second in Laptop and 30 in Detail. Camera input can redraw sooner. PNG exports and profiles use a fixed wave pattern.

On the same Windows GPU, synchronized median park draw times over the 34 camera samples in `walk:lagoon` went from 0.18 to 0.20 ms in Laptop and 0.19 to 0.22 ms in Detail. This view has a small pond in the middle of the frame. Water covering more pixels will cost more. The measurements exclude window presentation and battery use.

### Hover previews

The editor keeps picking, autosave, undo and export on the committed scene. A hover requests a temporary scene for one frame. A single background job builds it using the same planting, crown and mesh code as a committed edit. A result is displayed only while both the source scene and proposed change still match. Holding still reuses it. Ordinary watering choices keep their lightweight blue overlay.

For a new control in `src/gui`, use `self.preview.choice(&response, || Change::Season(s))` as in `seasons.rs`. It returns true on click. Put the candidate and its label in `preview.rs` and share the edit operation with the click handler. For a display flag, draw the value returned by `self.preview.toggle(&response, &mut flag)`. Only a click writes the flag. The GUI test helper `hover_preview` waits for the real worker so tests can compare preview geometry with the resulting edit.

## Repeat the native test

Use the release executable and leave the window visible. This example writes a new CSV in the working directory. Change `trail` to `walk`, `6` or `dense` for the other fixtures. Set `MIYAWAKI_GRAPHICS` to `detail` for comparison.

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

For a separate synchronized draw test set `MIYAWAKI_SYNC_GL=1` in the environment. This shortens each phase to 40 frames, discards six and records 34. In this mode only, `park_ms` measures the park draw callback with forced GL completion, including uploads and shadow generation when present. Its value is zero during the ordinary test. The additional waits change pacing. Use the ordinary run for interactive frame intervals.

## Large park walk

In the extracted folder, run `.\miyawaki.exe --check-walk | Out-Host` in PowerShell or `./miyawaki --check-walk` on Linux and macOS. Let the app move and turn without touching the keyboard or mouse. The command runs the quick route in Laptop mode. It requests a small window (980 × 650 logical pixels) without multisampling via `MIYAWAKI_COMPACT=1`. The app closes after 100 measured frames. The command prints the slowest draws with and without scenery updates and the CSV path in your temporary folder. Every ten measured frames the app flushes the file so a partial run can still be useful.

A spike in `park_ms` on rows with `changed=1` points to extra work during a scenery update. In synchronized tests, `first_gl_error` holds the first nonzero OpenGL error code observed after a park draw, including warm-up. Zero means no error was observed. Ordinary profiles leave it blank. A clean run cannot rule out driver issues or identify the source of a Windows sound.

Set these variables for a 48 m walk with a slow turn through the central boardwalk and into the trees. The route holds the scenario at year 16 in autumn. It overrides the default two phases and records 400 frames after 80 warm-up frames. Set `MIYAWAKI_TRAVERSE` to `quick` to take longer steps over the same distance and record 100 frames. The `submitted` column counts vertices sent to the main park pass after culling. It excludes the separate sun pass and interface.

```powershell
$env:MIYAWAKI_VIEW = 'walk:arrayanes'
$env:MIYAWAKI_TRAVERSE = '1'
$env:MIYAWAKI_SYNC_GL = '1'
$env:MIYAWAKI_GRAPHICS = 'detail'
$env:MIYAWAKI_PROFILE = "boardwalk-$([guid]::NewGuid()).csv"
& .\target\release\miyawaki.exe | Out-Null
Remove-Item Env:MIYAWAKI_VIEW, Env:MIYAWAKI_TRAVERSE, Env:MIYAWAKI_SYNC_GL, Env:MIYAWAKI_GRAPHICS, Env:MIYAWAKI_PROFILE
```

Local release measurements on Windows used the same revised plant mix in both builds. The preceding renderer had the same route instrumentation. The test environment delivered UI callbacks about 111 ms apart even for a static scene, so these numbers describe synchronized park drawing only. Display frame rates require an interactive test. Laptop is a graphics preset measured on the same machine.

| Preset and renderer | Median vertices submitted | Median draw | 99th percentile | Median on a scene refresh | Refreshes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Detail before | 7,759,542 | 7.42 ms | 89.09 ms | 81.75 ms | 24 |
| Detail after | 472,410 | 0.39 ms | 13.74 ms | 11.29 ms | 17 |
| Laptop before | 2,921,886 | 3.03 ms | 30.58 ms | 26.80 ms | 24 |
| Laptop after | 333,876 | 0.30 ms | 6.83 ms | 6.62 ms | 17 |

Moving between neighbourhoods still costs more than turning in place. A new shadow map, geometry transfers, and driver synchronisation contribute to these peaks. A very dense bed can exhaust the local detail budget before its transition ends.

## Behavior and limits

- Playback and camera navigation can show the last complete scene while a single
  replacement builds. Obsolete ticks are skipped. Pausing, picking, edits
  and export synchronize with the requested year. A new park, catalog,
  season or camera scope invalidates earlier work.
- Rayon batches are merged in input order for deterministic picking. The
  renderer retains a weak identity for the uploaded scene and caches the
  shadow pass. Geometry for hand-placed items is staged in groups of up to
  192. Previous vertex allocations over 64 MiB are released on replacement.
  Final mesh storage still scales with every manually placed item.
- Each vertex now uses 16 bytes, down from 24. Positions keep full precision.
  RGB uses ten bits per channel with headroom for sunlit colors. Portraits
  decode the same values. The maximum packing error is below one 8-bit step.
- Camera workers share a read-only planting list and compute visibility once per scope. Large site edits still regenerate the planting list synchronously. New years
  still upload the scene and rebuild shadows. Before changing backends,
  profile these paths on the target hardware. If transfer dominates,
  instancing distant crowns or updating only changed buffers would be
  useful candidates for a controlled prototype.
