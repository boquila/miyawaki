# Walk through three Chilean gardens

[![Ferns at sunset, quiscos in morning light and a riverside crossing](gardens.webp)](https://github.com/boquila/miyawaki/raw/refs/heads/main/assets/demos/Miyawaki-walk.mp4)

For an offline tour, [download the project ZIP](https://github.com/boquila/miyawaki/archive/refs/heads/main.zip), extract it and open `assets/demos/index.html`. The player includes eleven chapters, a slow-motion setting, the plant guide and the 4K gallery. Under **Detail transitions** or **Stress test**, select a chapter and use **Pause at** to inspect the scene one frame at a time.

**[Download the walkthrough](https://github.com/boquila/miyawaki/raw/refs/heads/main/assets/demos/Miyawaki-walk.mp4)** · 30 seconds · 1920 × 1080 · 60 fps · H.264 · 36.6 MiB

The film follows a scripted camera through Miyawaki's native renderer. Each frame uses the clean export settings. The clip is silent and has six chapters. To explore the same parks, open **Scenarios**, choose a garden and select **Walk**. Press **H** to hide the controls, **L** to change the light and **F** to focus on a plant in Detail mode.

| Start | Scene | Look for |
|---|---|---|
| 0 s | Sendero del Tineo | Evening light on the boardwalk in year 14 |
| 5.5 s | Ampe · *Lophosoria quadripinnata* | Young fern fronds among the larger leaves |
| 9.5 s | Mirador del Quisco | A rocky slope in morning light in year 15 |
| 14.5 s | Quisco · *Echinopsis chiloensis* | Rows of spines running up the ribs |
| 18.5 s | Oasis del Chañar | A river crossing beneath the willows in year 9 |
| 24 s | Chilco · *Fuchsia magellanica* | Focus moving from the flowers to the far bank |

## Compare the renderers

**[Watch the walking comparison](https://github.com/boquila/miyawaki/raw/refs/heads/main/assets/demos/Miyawaki-LOD.mp4)** · 10.8 seconds · 1440 × 750 · 60 fps · H.264 · 10.7 MiB

The left and right cameras take identical steps. Wind and ripples are paused so you can see the effect of replacing nearby scenery. Watch the flowering shrub across the pond at **2.0 s**, the leaves beside the plaza bench at **5.6 s** and the chilcos on the garden path at **9.2 s**. Both builds use the new lighting. The right side blends plant detail as you approach. See the [measurements](../../docs/performance.md#walking-and-zoom-transitions).

**[Watch the 600,000-plant stress test](https://github.com/boquila/miyawaki/raw/refs/heads/main/assets/demos/Miyawaki-loading.mp4)** · 11.4 seconds · 1440 × 554 · 30 fps · H.264

This half-speed replay uses the camera moves and loaded areas recorded with only one scenery worker. Look for the bare strip at the right edge of the left pane just before **2 s** and the abrupt change in tree crowns at **6.23 s**. Orange means the camera has left the position or zoom range the worker prepared. Both builds already blend plant models. The updated loader on the right reuses unchanged plants and can display useful work while you keep dragging. See the [test conditions and results](../../docs/performance.md#when-only-one-worker-is-free).

**[Download the interactive comparison](Miyawaki-comparison.html)** · Standalone HTML · 3.2 MiB

On the file page, choose **Download raw file** and open the saved HTML in a browser. Drag the divider or use the arrow keys to compare five matching views from the original desktop build and the updated renderer. Four more views show the new gardens. All pictures are embedded and work offline.

## Graphics presets

**[Download the graphics comparison](Miyawaki-graphics.html)** · Standalone HTML · 8.5 MiB

Choose **Download raw file** on GitHub, then open the saved file in a browser. Switch between Tineo, Quisco and Chañar. Pick a preset on each side and move the divider. All 15 images are single Walk frames captured at 1920 × 1080 with the controls hidden. The gallery stores them as WebP files.

In the app, press **F8** for [graphics settings](../../docs/guide.md#graphics). Auto times a walk on your computer. You can also set plant detail, 3D resolution, shadows, water and other effects independently. The [performance tests](../../docs/performance.md#choosing-a-preset) show which parts of a frame each setting changes.

## Flora of Chile

**[Download the field guide](Miyawaki-flora.html)** · Standalone HTML · 9.2 MiB

[![The field guide shows a lirio morado in spring alongside a selection of trees, ferns, cacti and flowers](flora.png)](Miyawaki-flora.html)

Choose **Download raw file** on GitHub, then open the saved HTML in a browser. All 150 plants and 612 views work offline. Select **76 additions**, try the **Fern garden** mix or search for a place such as Chiloé. On a keyboard, use the arrow keys on a plant to browse the index.

The editor drew each plant at years two and ten and in winter at year ten. The portraits use individual framing. Compare the estimated dimensions below each plant to judge scale. The guide also includes 112 flower studies and 50 fruit studies. The habitat and model references open online. See the [regional notes](../../docs/native-flora.md) for the sources and [evidence audit](../../docs/plant-audit.md) for the limits of the growth projections.

## 4K gallery

Select an image for the full 3840 × 2160 export. The WebP images below were encoded from clean PNG captures.

| [Sendero del Tineo](tineo.webp) | [Chilco in bloom](tineo-focus.webp) |
|---|---|
| [![Boardwalk through ferns and reflected sunlight](tineo.webp)](tineo.webp) | [![Chilco flowers in focus above the water](tineo-focus.webp)](tineo-focus.webp) |
| **[Mirador del Quisco](quisco.webp)** | **[Oasis del Chañar](chanar.webp)** |
| [![Columnar cacti, puyas and long morning shadows](quisco.webp)](quisco.webp) | [![Riverside trees and a low timber bridge](chanar.webp)](chanar.webp) |

Explore [Chilean plants by habitat](../../docs/native-flora.md) or [make your own park](../../docs/guide.md).
