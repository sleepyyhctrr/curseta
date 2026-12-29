# Catálogo de packs de Punterola

## Colección incluida

Los paquetes de Punterola distribuyen una colección de cursores en `packs/`. Cada tema conserva su licencia y sus créditos. La [receta](../presets/packs.json) fija la descarga y su SHA-256, el commit de las fuentes, los textos de licencia y la carpeta de la variante.

| Familia | Variantes | Licencia | Tamaños incluidos (px) |
| :--- | ---: | :--- | :--- |
| Bibata Modern | 3 | GPL-3.0-only | 32, 48, 64, 96 |
| Bibata Original | 1 | GPL-3.0-only | 32, 48, 64, 96 |
| BreezeX | 2 | GPL-3.0-only | 32, 48, 64, 96 |
| Rosé Pine | 2 | GPL-3.0-only | 32, 48, 64, 96 |
| Vimix | 2 | GPL-3.0-only | 32, 48, 64 |
| Capitaine | 1 | LGPL-3.0-or-later | 48, 96 |
| XCursor Pro | 2 | GPL-3.0-only | 32, 48, 64, 96 |
| Nordzy | 2 | GPL-3.0-only | 32, 48, 64 |
| Banana | 4 | GPL-3.0-only | 32, 48, 64, 96 |
| Phinger | 2 | CC-BY-SA-4.0 | 32, 48, 64, 96 |
| Catppuccin | 4 | GPL-2.0-only | 32, 48, 64, 96 |
| Dracula | 1 | GPL-3.0-only | 30, 45, 60 |
| Everforest | 2 | CC-BY-SA-4.0 | 32, 48, 64, 96 |
| Kanagawa | 3 | GPL-3.0-only | 32, 48, 64 |
| Layan | 2 | GPL-3.0-only | 32, 48, 64 |
| Graphite | 2 | GPL-3.0-only | 32, 48, 64 |
| Mocu | 2 | CC0-1.0 | 48, 96 |
| Retrosmart | 2 | GPL-3.0-only | 32, 64 |
| Oreo | 4 | GPL-2.0-only | 32, 64 |
| Notwaita | 1 | LGPL-3.0-or-later OR CC-BY-SA-3.0-US | 32, 48, 64, 96 |
| Sweet | 1 | GPL-3.0-only | 30, 45, 60 |
| Simp1e | 1 | GPL-3.0-only | 32, 48 |
| Hackneyed | 1 | X11 | 48, 96 |
| DMZ | 2 | CC-BY-SA-3.0 | 32, 48 |
| Adwaita | 1 | LGPL-3.0-only OR CC-BY-SA-3.0-US | 48, 96 |
| Yaru | 1 | CC-BY-SA-4.0 | 32, 48, 64, 96 |
| Colloid | 2 | GPL-3.0-only | 32, 48, 64 |
| Qogir | 2 | GPL-3.0-only | 32, 48, 64, 96 |
| Numix | 2 | GPL-3.0-or-later | 32, 64 |
| Oxygen | 2 | LGPL-3.0-only | según el puntero |
| Nordic | 1 | GPL-3.0-only | 30, 45, 60 |
| Comix | 1 | GPL-3.0-or-later | 32, 48, 64, 96 |

Los tamaños de la tabla están presentes en los nueve roles requeridos de todas las variantes de cada familia. La colección usa XCursor de Capitaine r4 compilado por Arch Linux ARM, que ofrece originales de hasta 144 px. Se conservan 48 y 96 px en los archivos convertidos. La versión oficial de Dracula comprobada trae originales de 30, 45 y 60 px. Se conservan los tres y la muestra usa el de 60 px. [Capitaine r4](https://github.com/keeferrourke/capitaine-cursors/releases/tag/r4) · [Dracula v4.0.0](https://github.com/dracula/gtk/releases/tag/v4.0.0)

Para preparar la colección:

```sh
python3 scripts/packs.py
PUNTEROLA_TEST_PACKS="$PWD/packs" cargo test -p cursor-core --test collection
```

El guion requiere Python 3.10 o posterior y Cargo. Si ya hay un binario de la CLI, se puede usar `--cli RUTA_A_PUNTEROLA`. La caché se guarda en `$XDG_CACHE_HOME/punterola/packs` (por defecto, `~/.cache/punterola/packs`) en Linux y en `%LOCALAPPDATA%\punterola\packs` en Windows. `PUNTEROLA_PACKS_CACHE` permite usar otra carpeta fuera del repositorio. Una descarga con una suma incorrecta detiene la generación aunque venga de la caché.

La CLI lee la carpeta de origen y convierte a CUR y ANI. Conserva los 32, 48, 64 y 96 píxeles que ya existen y, si un fotograma carece de los cuatro, conserva los tamaños nativos de ese fotograma. También prepara las cinco caras desde la imagen nativa más grande de cada puntero. Las reduce si no caben y el guion las guarda como PNG de 480 × 96. El guion guarda los cursores en TAR/XZ con metadatos fijos y añade la licencia y los avisos dentro de cada archivo. Distribuye la carpeta completa, incluidos `NOTICE` y `licenses/`.

Para BreezeX, Rosé Pine y Banana se emplean los archivos XCursor. En sus ediciones Windows vistas en la primera selección, la miniatura mostraba roles cruzados. Numix tuvo el mismo problema hasta que un nombre exacto pasó a ganar al que solo se parece. Las ediciones Retrosmart Cur-font provienen del [fork que publica archivos listos para usar](https://github.com/useless-anvil/retrosmart-cursor/tree/1bb39e8681afae659fc46a47a9a938de147b85b9).

## Catálogo de descargas

La lista está en `crates/cursor-core/src/catalogue.json`, ordenada por interés para quien usa Windows. Sirve para reconocer un pack por su nombre. La página **Descubrir** solo aparece si el programa se ejecuta sin la colección incluida.

Fuera de la colección quedan cinco: Posy y Breeze (sin licencia determinada), y Volantes, OpenZone y Xcapy (no hay una descarga ya compilada que el guion pueda usar). Whiteglass y Redglass tampoco entran porque les faltan los cursores de redimensionar en diagonal.


Comprobado el **2026-12-29**: se abrió el archivo de la columna «Texto leído» y todas las páginas respondieron 200. Se mira la licencia general; puede haber excepciones en archivos sueltos. «GPL-3.0», «GPL-2.0», «LGPL-3.0» sin sufijo: el archivo trae el texto y no se encontró dicho si vale «or later». No es asesoría legal.

37 packs, 11 con versión de Windows, 2 sin licencia determinada.

| Pack | Licencia | Texto leído | Windows |
| :--- | :--- | :--- | :--- |
| [Bibata](https://github.com/ful1e5/Bibata_Cursor) | GPL-3.0 | [LICENSE](https://github.com/ful1e5/Bibata_Cursor/blob/main/LICENSE) | sí |
| [Posy's Cursor](https://www.michieldb.nl/other/cursors/) | sin determinar | [página](https://www.michieldb.nl/other/cursors/) | sí |
| [BreezeX](https://github.com/ful1e5/BreezeX_Cursor) | GPL-3.0 | [LICENSE](https://github.com/ful1e5/BreezeX_Cursor/blob/main/LICENSE) | sí |
| [Rosé Pine](https://github.com/rose-pine/cursors) | GPL-3.0 | [LICENSE](https://github.com/rose-pine/cursors/blob/main/LICENSE) | sí |
| [Vimix Cursors](https://github.com/vinceliuice/Vimix-cursors) | GPL-3.0 | [LICENSE](https://github.com/vinceliuice/Vimix-cursors/blob/master/LICENSE) | sí |
| [Capitaine Cursors](https://github.com/keeferrourke/capitaine-cursors) | LGPL-3.0-or-later | [COPYING](https://github.com/keeferrourke/capitaine-cursors/blob/master/COPYING) | sí |
| [XCursor Pro](https://github.com/ful1e5/XCursor-pro) | GPL-3.0 | [LICENSE](https://github.com/ful1e5/XCursor-pro/blob/main/LICENSE) | sí |
| [Nordzy Cursors](https://github.com/guillaumeboehm/Nordzy-cursors) | GPL-3.0 | [COPYING](https://github.com/guillaumeboehm/Nordzy-cursors/blob/main/COPYING) | sí |
| [Comix Cursors for Windows](https://github.com/hervad/comix-cursors-w11-hidpi) | GPL-3.0-or-later | [COPYING](https://github.com/hervad/comix-cursors-w11-hidpi/blob/main/COPYING), [COPYING](https://gitlab.com/limitland/comixcursors/-/blob/master/COPYING) | sí |
| [Banana](https://github.com/ful1e5/banana-cursor) | GPL-3.0 | [LICENSE](https://github.com/ful1e5/banana-cursor/blob/main/LICENSE) | sí |
| [Notwaita](https://github.com/ful1e5/notwaita-cursor) | LGPL-3.0-or-later OR CC-BY-SA-3.0-US | [package.json](https://github.com/ful1e5/notwaita-cursor/blob/main/package.json), [COPYING](https://github.com/ful1e5/notwaita-cursor/blob/main/COPYING) | sí |
| [Phinger Cursors](https://github.com/phisch/phinger-cursors) | CC-BY-SA-4.0 | [LICENSE](https://github.com/phisch/phinger-cursors/blob/master/LICENSE) | no |
| [Hackneyed](https://gitlab.com/Enthymeme/hackneyed-x11-cursors) | X11 | [LICENSE](https://gitlab.com/Enthymeme/hackneyed-x11-cursors/-/blob/master/LICENSE) | no |
| [DMZ](https://tracker.debian.org/pkg/dmz-cursor-theme) | CC-BY-SA-3.0 | [copyright](https://sources.debian.org/data/main/d/dmz-cursor-theme/0.4.5/debian/copyright) | no |
| [Adwaita](https://gitlab.gnome.org/GNOME/adwaita-icon-theme) | LGPL-3.0 OR CC-BY-SA-3.0-US | [COPYING](https://github.com/GNOME/adwaita-icon-theme/blob/master/COPYING) | no |
| [Breeze](https://invent.kde.org/plasma/breeze) | sin determinar | [LICENSES](https://github.com/KDE/breeze/tree/master/LICENSES) | no |
| [Catppuccin Cursors](https://github.com/catppuccin/cursors) | GPL-2.0 | [LICENSE](https://github.com/catppuccin/cursors/blob/main/LICENSE) | no |
| [Dracula](https://github.com/dracula/gtk) | GPL-3.0 | [LICENSE](https://github.com/dracula/gtk/blob/master/LICENSE) | no |
| [Everforest Cursors](https://github.com/talwat/everforest-cursors) | CC-BY-SA-4.0 | [LICENSE](https://github.com/talwat/everforest-cursors/blob/master/LICENSE) | no |
| [Kanagawa Cursors](https://github.com/kanagawa-community/cursors) | GPL-3.0 | [LICENSE](https://github.com/kanagawa-community/cursors/blob/main/LICENSE) | no |
| [Volantes Cursors](https://github.com/varlesh/volantes-cursors) | GPL-2.0 | [LICENSE](https://github.com/varlesh/volantes-cursors/blob/master/LICENSE) | no |
| [Layan Cursors](https://github.com/vinceliuice/Layan-cursors) | GPL-3.0 | [LICENSE](https://github.com/vinceliuice/Layan-cursors/blob/master/LICENSE) | no |
| [Graphite Cursors](https://github.com/vinceliuice/Graphite-cursors) | GPL-3.0 | [LICENSE](https://github.com/vinceliuice/Graphite-cursors/blob/main/LICENSE) | no |
| [Colloid Cursors](https://github.com/vinceliuice/Colloid-icon-theme/tree/main/cursors) | GPL-3.0 | [LICENSE](https://github.com/vinceliuice/Colloid-icon-theme/blob/main/cursors/LICENSE) | no |
| [Qogir Cursors](https://github.com/vinceliuice/Qogir-icon-theme/tree/master/src/cursors) | GPL-3.0 | [LICENSE](https://github.com/vinceliuice/Qogir-icon-theme/blob/master/src/cursors/LICENSE) | no |
| [Oreo Cursors](https://github.com/varlesh/oreo-cursors) | GPL-2.0 | [LICENSE](https://github.com/varlesh/oreo-cursors/blob/master/LICENSE) | no |
| [Sweet Cursors](https://github.com/EliverLara/Sweet/tree/nova/kde/cursors) | GPL-3.0 | [LICENSE](https://github.com/EliverLara/Sweet/blob/nova/LICENSE) | no |
| [Nordic Cursors](https://github.com/EliverLara/Nordic/tree/master/kde/cursors) | GPL-3.0 | [LICENSE](https://github.com/EliverLara/Nordic/blob/master/LICENSE) | no |
| [Yaru](https://github.com/ubuntu/yaru) | CC-BY-SA-4.0 | [README.md](https://github.com/ubuntu/yaru/blob/master/README.md), [página](https://github.com/ubuntu/yaru/blob/master/icons/LICENSE_CCBYSA) | no |
| [Oxygen](https://invent.kde.org/plasma/oxygen) | LGPL-3.0 | [LICENSE](https://invent.kde.org/plasma/oxygen/-/blob/master/cursors/LICENSE) | no |
| [OpenZone](https://github.com/ducakar/openzone-cursors) | MIT | [COPYING](https://github.com/ducakar/openzone-cursors/blob/master/COPYING) | no |
| [Simp1e Cursors](https://gitlab.com/cursors/simp1e) | GPL-3.0 | [LICENSE](https://gitlab.com/cursors/simp1e/-/blob/master/LICENSE) | no |
| [Mocu](https://github.com/sevmeyer/mocu-xcursor) | CC0-1.0 | [LICENSE.txt](https://github.com/sevmeyer/mocu-xcursor/blob/main/LICENSE.txt) | no |
| [Numix Cursor](https://github.com/numixproject/numix-cursor-theme) | GPL-3.0-or-later | [README.md](https://github.com/numixproject/numix-cursor-theme/blob/master/README.md), [LICENSE](https://github.com/numixproject/numix-cursor-theme/blob/master/LICENSE) | no |
| [Whiteglass and Redglass](https://gitlab.freedesktop.org/xorg/data/cursors) | X11 | [COPYING](https://gitlab.freedesktop.org/xorg/data/cursors/-/blob/master/COPYING) | no |
| [Retrosmart](https://github.com/mdomlop/retrosmart-x11-cursors) | GPL-3.0 | [COPYING](https://github.com/mdomlop/retrosmart-x11-cursors/blob/master/COPYING) | no |
| [Xcapy](https://github.com/skippyr/xcapy) | BSD-3-Clause | [LICENSE](https://github.com/skippyr/xcapy/blob/master/LICENSE) | no |

## Sin licencia determinada

- **Posy's Cursor:** la página del autor no declara licencia. Un port de terceros dice CC BY-NC, pero no es el autor.
- **Breeze:** la carpeta `LICENSES` tiene varias (GPL, BSD, MIT, CC0) y no vimos cuál cubre los dibujos.

## Descartados

| Pack | Motivo |
| :--- | :--- |
| `ful1e5/apple_cursor`, `vinceliuice/WhiteSur-cursors`, `vinceliuice/McMojave-cursors` | Imitan macOS (Apple). |
| `yeyushengfan258/Lyra-Cursors`, `Future-cursors`, `ArcStarry-Cursors` | Su README dice inspirarse en macOS. |
| `ful1e5/Google_Cursor`, `ful1e5/fuchsia-cursor`, `Tech-Tac/aosp-cursors` | Imitan o copian diseños de Google (Google, Fuchsia, Android). |
| `vinceliuice/Fluent-icon-theme`, We10X, `windows-cursors-modern`, `modern_inverted_mouse_cursors`, `Modern-Cursors-v2` | Siguen el diseño de Microsoft o redibujan los cursores de Windows. |
| `BlueArchive-Cursors`, `NieR-Cursors`, Miku, WarCraft III, `hand-of-evil` | Personajes o juegos ajenos. |
| `ful1e5/Bibata_Extra_Cursor`, `sainnhe/capitaine-cursors` | Variantes de Bibata y Capitaine; sus nombres chocan. |
| `0x414c/OpenZone` (port de Windows) | Archivos numerados y sin `.inf`: no se sabe qué puntero es cada uno. |

La licencia de un repositorio no da derechos sobre marcas ni personajes. Capitaine, Hackneyed y Retrosmart se quedan aunque sus autores hablan de inspiración en macOS (Capitaine, Retrosmart) o de un leve parecido con Windows antiguos (Hackneyed, Retrosmart). Son de dibujo propio hasta donde se ha leído, pero no se han comparado imagen a imagen: decisión revisable. Vimix, Layan, Kanagawa y Everforest parten de Capitaine o de Phinger, que a su vez se inspira en él.

## Prueba con archivos reales

Descargados en memoria, leídos con `punterola pack` y borrados. Se leen: Bibata (Windows y Linux), BreezeX, Banana, XCursor Pro, Notwaita, Rosé Pine, Capitaine y Comix (ports de Windows), Nordzy (Windows y Linux), Vimix, Phinger, Catppuccin, Dracula, Posy, Mocu y Sweet. Los temas Linux y los packs de Windows de 15 punteros no traen Pin ni Person.

Fallo corregido: los `.ani` de Vimix (y del port de OpenZone) declaran un tamaño que incluye la cabecera y se rechazaban.

No sirven tal cual: la descarga de publicación de Nordic (es el tema GTK, sin cursores) y el repositorio de Xcapy (solo fuentes).
