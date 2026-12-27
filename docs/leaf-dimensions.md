# Plant leaf dimensions

In [the plant library](../data/plants), 66 of 67 trees have a representative leaf length and 54 have a matching full width. The table below covers the original 34 trees. For the other 33 see the [regional guide](native-flora.md) or the [field audit](plant-audit.md). Filter for `growth.leaf_length_cm` or `growth.leaf_width_cm` to see the source and calculation for each measurement. The figures describe individual leaves, separate from the [height and crown curves](growth-research.md).

## Shrubs

Of the 33 leafy shrubs, 31 have a documented leaf length and 24 have a full width. Palo rosado and canelo enano lack a representative length. In close views, paired dimensions determine the proportions of the blade after removing the petiole. Shrub foliage still scales with crown size for visibility. A single length cannot determine the aspect ratio.

The other five members of the shrub layer are cacti. A column diameter such as the 13.5 cm used for [quisco](../data/plants/quisco/sources.json) belongs in `stem_diameter_cm`. The curve for `spread_m` includes the whole plant and all arms.

## Ground layer

Of the 45 ground-layer species, 21 have a representative leaf or frond length and 13 also have a width. Whole frond dimensions and individual pinna dimensions describe different scales. Fern silhouettes follow the size of the clump, the frond type and the number of divisions. Arching leaves can exceed the vertical height of the clump. In flowering herbs, the height curve includes the flowering stem.

## Correct a measurement

Edit `growth.leaf_length_cm` and `growth.leaf_width_cm` in the species’ `growth.json`. Measure the expanded blade along its main axis, excluding the petiole, and use the widest distance across it. For compound leaves, use the whole expanded leaf, including its leaflets. Omit the width if only the length is known. Keep any unrelated growth settings. Update the matching evidence in `sources.json` and reload the catalog with **F5**.

For example, the published range for frangel gives a length of 6.5 cm and a full width of 0.75 cm at the midpoints.

```json
{
  "growth": {"leaf_length_cm": 6.5, "leaf_width_cm": 0.75}
}
```

## Published tree ranges and catalog inputs

Each pair is **length × full width**. The first pair retains the source units. The second uses centimetres. For each dimension independently, take the midpoint of the ordinary range, or use the single reported value. Divide millimetres by ten and multiply inches by 2.54. Inch conversions are rounded to two decimal places. Midpoints are design choices. They need not equal population means or dimensions of a single specimen. Some field guides report the entire leaf without specifying whether the petiole was included. The renderer can shorten blades on short shoots and group leaves in distant crowns.

| ID | Species | Published | Catalog, cm | Source |
|---|---|---|---|---|
| `arrayan` | *Luma apiculata* | 1.2–3.5 × 1–2.3 cm | 2.35 × 1.65 | [Flora arbórea de Chile](https://www.chilebosque.cl/fac/fac_luma_apiculata.html) |
| `quillay` | *Quillaja saponaria* | 2–4 × 1–2.5 cm | 3 × 1.75 | [Flora arbórea de Chile](https://www.chilebosque.cl/fac/fac_quillaja_saponaria.html) |
| `peumo` | *Cryptocarya alba* | 3–8 × 1.8–4 cm | 5.5 × 2.9 | [Museo Nacional de Historia Natural, p. 36](https://publicaciones.mnhn.gob.cl/668/articles-64980_archivo_01.pdf#page=8) |
| `boldo` | *Peumus boldus* | 2.5–5 × 2–2.5 cm | 3.75 × 2.25 | [Flora arbórea de Chile](https://chilebosque.cl/fac/fac_peumus_boldus.html) |
| `maiten` | *Maytenus boaria* | 2–6 × 0.5–2 cm | 4 × 1.25 | [Flora arbórea de Chile](https://www.chilebosque.cl/fac/fac_maytenus_boaria.html) |
| `canelo` | *Drimys winteri* | 6–15 × 2–6 cm | 10.5 × 4 | [Flora arbórea de Chile](https://www.chilebosque.cl/fac/fac_drimys_winteri.html) |
| `araucaria` | *Araucaria araucana* | 3–4 × 1.5–2 cm | 3.5 × 1.75 | [Chilebosque](https://www.chilebosque.cl/tree/araucaria_araucana.html) |
| `palma-chilena` | *Jubaea chilensis* | 15–20 × ≈1 cm | 17.5 × 1 | [Guzmán et al. 2017, p. 189](https://revistas.unal.edu.co/index.php/cal/article/view/68728) |
| `coigue` | *Nothofagus dombeyi* | 2–3 × 1–1.5 cm | 2.5 × 1.25 | [Árboles urbanos de Chile](https://cifag.cl/wp-content/uploads/2022/10/ARBOLES_URBANOS_DE_CHILE.pdf#page=252) |
| `roble` | *Nothofagus obliqua* | 2–8 × 1–3 cm | 5 × 2 | [Árboles urbanos de Chile](https://cifag.cl/wp-content/uploads/2022/10/ARBOLES_URBANOS_DE_CHILE.pdf#page=258) |
| `lenga` | *Nothofagus pumilio* | 2–4 × 1.4–3 cm | 3 × 2.2 | [Flora arbórea de Chile](https://chilebosque.cl/fac/fac_nothofagus_pumilio.html) |
| `nirre` | *Nothofagus antarctica* | 1–3.5 × 2 cm | 2.25 × 2 | [Parques Nacionales, Argentina](https://sib.gob.ar/especies/nothofagus-antarctica) |
| `rauli` | *Nothofagus alpina* | 4–12 × 2.5–5 cm | 8 × 3.75 | [Guía de flora de Caramávida](https://repositorioambiental.mma.gob.cl/wp-content/uploads/2019/09/Gui%CC%81a-Flora-Carama%CC%81vida-1.pdf#page=16) |
| `hualo` | *Nothofagus glauca* | 3–7.5 × 2–4.5 cm | 5.25 × 3.25 | [Trees and Shrubs Online](https://www.treesandshrubsonline.org/articles/nothofagus/nothofagus-glauca/) |
| `notro` | *Embothrium coccineum* | 4–12 × 1.5–2.5 cm | 8 × 2 | [Árboles urbanos de Chile](https://bibliotecadigital.ciren.cl/bitstream/20.500.13082/29450/5/arboles%20urbanos%20chile%202013.pdf#page=138) |
| `ulmo` | *Eucryphia cordifolia* | 2–6 × 2.5–3.5 cm | 4 × 3 | [Flora arbórea de Chile](https://www.chilebosque.cl/fac/fac_eucryphia_cordifolia.html) |
| `avellano` | *Gevuina avellana* | 6–16 × 4–10 in | 27.94 × 17.78 | [Trees and Shrubs Online](https://www.treesandshrubsonline.org/articles/gevuina/gevuina-avellana/) |
| `espino` | *Vachellia caven* | 2–4.5 × — cm | 3.25 × — | [Árboles urbanos de Chile](https://cifag.cl/wp-content/uploads/2022/10/ARBOLES_URBANOS_DE_CHILE.pdf#page=24) |
| `alerce` | *Fitzroya cupressoides* | 4 × 1–1.5 mm | 0.4 × 0.125 | [CIEFAP, p. 23](https://www.ciefap.org.ar/digitalizado/Publ_tec_18_Estudio.pdf#page=31) |
| `fuinque` | *Lomatia ferruginea* | 10–20 × 8–12 cm | 15 × 10 | [Flora arbórea de Chile](https://www.chilebosque.cl/fac/fac_lomatia_ferruginea.html) |
| `litre` | *Lithrea caustica* | 4–7.5 × 1.8–3.6 cm | 5.75 × 2.7 | [Fundo Escuadrón, Concepción](https://bibliotecadigital.infor.cl/bitstream/handle/20.500.12220/10830/18528.pdf?sequence=1#page=32) |
| `algarrobo` | *Prosopis chilensis* | 10–15 × — cm | 12.5 × — | [CONAF, Coquimbo, pp. 20–21](https://investigacion.conaf.cl/archivos/repositorio_documento/2021/08/Coquimbo.pdf#page=12) |
| `belloto-del-norte` | *Beilschmiedia miersii* | 4–10 × 1.5–5 cm | 7 × 3.25 | [Flora arbórea de Chile](https://www.chilebosque.cl/fac/fac_beilschmiedia_miersii.html) |
| `bollen` | *Kageneckia oblonga* | 3–10 × 1–5 cm | 6.5 × 3 | [Flora arbórea de Chile](https://www.chilebosque.cl/fac/fac_kageneckia_oblonga.html) |
| `molle` | *Schinus latifolia* | 3–5 × 1–2.5 cm | 4 × 1.75 | [Flora arbórea de Chile](https://chilebosque.cl/fac/fac_schinus_latifolia.html) |
| `huingan` | *Schinus polygama* | 5/8–2 × 3/16–9/16 in | 3.33 × 0.95 | [Trees and Shrubs Online](https://www.treesandshrubsonline.org/articles/schinus/schinus-polygama/) |
| `guayacan` | *Porlieria chilensis* | 1.5–3.5 × — cm | 2.5 × — | [Red Precordillera](https://redprecordillera.cl/?catid=26&id=6%3Aguayacan&view=article) |
| `naranjillo` | *Citronella mucronata* | 4.5–6 × 2.5–4 cm | 5.25 × 3.25 | [Flora arbórea de Chile](https://chilebosque.cl/fac/fac_citronella_mucronata.html) |
| `patagua` | *Crinodendron patagua* | 22–72 × 6–34 mm | 4.7 × 2 | [MMA, 18th assessment](https://clasificacionespecies.mma.gob.cl/wp-content/uploads/2022/09/Crinodendron_patagua_18RCE_PAC.pdf#page=1) |
| `lingue` | *Persea lingue* | 6–12 × 4–6 cm | 9 × 5 | [Flora arbórea de Chile](https://www.chilebosque.cl/fac/fac_persea_lingue.html) |
| `maqui` | *Aristotelia chilensis* | 3–8 × 1.5–3.5 cm | 5.5 × 2.5 | [Flora arbórea de Chile](https://www.chilebosque.cl/fac/fac_aristotelia_chilensis.html) |
| `chequen` | *Luma chequen* | 0.5–2.5 × 0.4–1.5 cm | 1.5 × 0.95 | [Flora arbórea de Chile](https://www.chilebosque.cl/fac/fac_luma_chequen.html) |
| `frangel` | *Kageneckia angustifolia* | 4–9 × 0.5–1 cm | 6.5 × 0.75 | [Flora arbórea de Chile](https://www.chilebosque.cl/fac/fac_kageneckia_angustifolia.html) |
| `belloto-del-sur` | *Beilschmiedia berteroana* | 3–7.5 × 2–5.5 cm | 5.25 × 3.75 | [Flora arbórea de Chile](https://www.chilebosque.cl/fac/fac_beilschmiedia_berteroana.html) |

## Differences between sources and life stages

- **Chonta** has [mature fronds 1.3–1.5 m long and 50–60 cm wide](https://flora-arborea-chile.linnaeus.naturalis.nl/linnaeus_ng/app/views/species/nsr_taxon.php?cat=TAB_DESCRIPTION&id=122317). A defensible size for the simple juvenile blade is still missing, so both dimensions remain blank.
- **Palma chilena** uses the first simple juvenile leaves described by [Guzmán et al., figure 4a](https://www.researchgate.net/publication/322161583_A_review_of_the_massive_Chilean_palm_Jubaea_chilensis). Mature [pinnate fronds](https://www.chilebosque.cl/fac/fac_jubaea_chilensis.html) measure 2–4 m by 50–60 cm. Applying either pair throughout development would misrepresent the other stage.
- **Espino, algarrobo and guayacán** lack a verified width for the complete compound leaf. Accounts for [espino](https://www.chilebosque.cl/fac/fac_acacia_caven.html) and [algarrobo](https://www.chilebosque.cl/fac/fac_prosopis_chilensis.html) report dimensions of smaller divisions. These were excluded. The [CAPES guide](https://capes.cl/wp-content/uploads/2021/06/Manual-docente_WEB-3.pdf#page=94) independently gives 3.5 cm for a guayacán leaf. The app supplies default proportions where width is absent.
- **Alerce** uses the scale measurement reported for one Argentine specimen. [Older and newer shoots](https://www.treesandshrubsonline.org/articles/fitzroya/fitzroya-cupressoides/) can have leaves of 2.5–3 mm and 5–8 mm respectively. The single model value cannot show both.
- **Canelo** excludes occasional lengths of 4 and 17 cm and widths of 1.3 and 7 cm. **Huingán** excludes the exceptional width of 3/4 inch. **Roble** uses the general urban tree account. The larger leaves mentioned separately in [Flora arbórea de Chile](https://www.chilebosque.cl/fac/fac_nothofagus_obliqua.html) were excluded.
- **Peumo** uses both dimensions from the museum's account. [Flora arbórea de Chile](https://www.chilebosque.cl/fac/fac_cryptocarya_alba.html) gives 1–5 cm, occasionally 8 cm, by 1.5–4.5 cm. Taking independent ordinary midpoints from that range would produce a circular blade despite the described elliptical outline.
