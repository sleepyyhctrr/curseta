# Catálogo y auditoría de licencias de packs de cursores para Curseta

Fecha de consulta: **2026-12-29**

> **Nota sobre verificación:** En este entorno no se pudo descargar ni abrir directamente el texto íntegro en crudo de los archivos `LICENSE` / `COPYING` (solo se verificaron metadatos, repositorios oficiales y páginas de licencia mediante búsqueda web). Por el criterio de aceptación, cualquier pack cuyo texto íntegro de licencia no haya sido leído directamente se marca como **«sin comprobar»** y **su recomendación no puede ser «incluir»** hasta completar la lectura directa del archivo.

## Comprobación posterior del archivo de licencia (2026-12-29)

Abierto el archivo de la rama principal de cada repositorio en `raw.githubusercontent.com`. Identifica la licencia general; no descarta excepciones en archivos concretos. Prevalece sobre los «sin comprobar» de abajo.

| Repositorio | Archivo | Licencia leída |
| :--- | :--- | :--- |
| `ful1e5/Bibata_Cursor` | `LICENSE` | GPL 3 |
| `vinceliuice/Vimix-cursors` | `LICENSE` | GPL 3 (su README dice basarse en Capitaine) |
| `phisch/phinger-cursors` | `LICENSE` | CC BY-SA 4.0 (el README la extiende a todos los recursos) |
| `keeferrourke/capitaine-cursors` | `COPYING` | Aviso propio: se basa en KDE Breeze y hereda su licencia. El README dice inspirarse en macOS |
| `guillaumeboehm/Nordzy-cursors` | `COPYING` | GPL 3 |
| `varlesh/volantes-cursors`, `varlesh/oreo-cursors`, `catppuccin/cursors` | `LICENSE` | GPL 2 |
| `ful1e5/Google_Cursor`, `ful1e5/apple_cursor`, `vinceliuice/WhiteSur-cursors` | `LICENSE` | GPL 3, pero imitan diseños de Google o Apple |

Siguen sin comprobar: Breeze, Adwaita, Oxygen, Simp1e y Posy's Cursor.

**Propuesta para la primera versión:** no incluir ningún pack dentro de la app. El catálogo muestra autor, licencia y enlace oficial; el usuario descarga el pack y lo suelta en Curseta. Así funcionan todos por igual, sin repartir obras ajenas. Incluir Bibata o Phinger de serie es posible más adelante si se cumplen sus condiciones: texto de la licencia, atribución y, en la GPL, las fuentes.

## Orientación técnica sobre licencias (NO es asesoría legal)

Esta nota es únicamente **orientación técnica, no asesoría legal**. Distribuir un pack **GPL** (v2/v3) o **LGPL** dentro del mismo instalador que una app **MIT** exige cumplir sus obligaciones (incluir el texto de la licencia, avisos de copyright y, en GPL, ofrecer acceso al código/fuentes SVG y scripts de compilación) manteniendo los packs como archivos/componentes separados (no enlazados ni fusionados como obra derivada del binario MIT). Distribuir packs **CC BY-SA** permite redistribuir y modificar con atribución y compartiendo cualquier modificación del pack bajo la misma licencia, mientras que **CC BY-NC** prohíbe cualquier uso comercial (incluida una futura monetización o distribución comercial de la app), por lo que en una app MIT se recomienda enlazar en lugar de empaquetar.

---

## Resumen de recomendaciones

| Pack | Recomendación | Motivo principal |
| :--- | :--- | :--- |
| Bibata Cursor | **Enlazar** (pendiente lectura directa para *incluir*) | GPL-3.0; muy activo y multiplataforma, pero falta abrir el texto íntegro de `LICENSE`. |
| Capitaine Cursors | **Enlazar** (pendiente lectura directa) | LGPL-3.0 con excepción para arte GUI; inspirado en macOS/Breeze; foco en XCursor. |
| Phinger Cursors | **Enlazar** (pendiente lectura directa) | CC-BY-SA-4.0; muy cuidado, requiere atribución y ShareAlike en derivados. |
| Breeze (KDE) | **Enlazar** (pendiente lectura directa) | LGPL (principalmente LGPL-3.0-or-later / mixto en repo); sin paquete Windows oficial estándar. |
| Adwaita (GNOME) | **Enlazar** (pendiente lectura directa) | Dual LGPL-3.0-or-later / CC-BY-SA-3.0; orientado a GTK/Linux. |
| Volantes Cursors | **Enlazar** (pendiente lectura directa) | GPL-2.0; foco en XCursor; puertos a Windows hechos por terceros. |
| Vimix Cursors | **Enlazar** (pendiente lectura directa) | GPL-3.0; incluye carpeta `.windows/` y `.inf`. |
| Nordzy Cursors | **Enlazar** (pendiente lectura directa) | GPL-3.0; fork/mantenimiento repartido (`alvatip` / `guillaumeboehm`). |
| Catppuccin Cursors | **Enlazar** (pendiente lectura directa) | GPL-2.0 (heredada de Volantes, no MIT como otros repos de Catppuccin). |
| Simp1e Cursors | **Enlazar** (pendiente lectura directa) | GPL-3.0-only; sin confirmación directa del archivo `LICENSE` en GitLab. |
| Google Dot (`Google_Cursor`) | **Enlazar / precaución de marca** | GPL-3.0, pero imita el diseño/marca **Google**; riesgo de marca registrada. |
| Posy's Cursor | **Solo enlazar / importar copia del usuario** | Gratuito pero sin licencia estándar explícita en la página original; tratado habitualmente como CC BY-NC. |
| Oxygen (KDE) | **Enlazar** (pendiente lectura directa) | LGPL-3.0; histórico de KDE, sin paquete Windows oficial estándar. |
| Oreo Cursors | **Enlazar** (pendiente lectura directa) | GPL-2.0; similar a Volantes. |
| Apple Cursor (`ful1e5/apple_cursor`) | **Evitar / solo importar copia del usuario** | Aunque el repo es GPL-3.0, imita los cursores de **macOS (Apple)**; la licencia del repo no cubre derechos del diseño original. |
| WhiteSur Cursors (`vinceliuice/WhiteSur-cursors`) | **Evitar / solo importar copia del usuario** | Aunque el repo es GPL-3.0, imita **macOS (Apple)**; riesgo de marca y diseño original ajeno. |

---

## Ficha detallada por pack

### 1. Bibata Cursor
- **Autor:** Abdulkaiz Khatri (`ful1e5`).
- **URL oficial:** https://github.com/ful1e5/Bibata_Cursor (web: https://bibata.live)
- **Licencia:** GPL-3.0 (URL del archivo: https://github.com/ful1e5/Bibata_Cursor/blob/main/LICENSE) — **sin comprobar** texto íntegro (2026-12-29).
- **Redistribuir / modificar:** Sí, bajo GPL-3.0 (conservando licencia, copyright y acceso a fuentes).
- **Atribución exigida:** Aviso de copyright y texto de GPL-3.0.
- **Formatos:** Windows (`.cur`, `.ani`, `.inf` en `.zip`), Linux (`XCursor` en `.tar.xz`/`.tar.gz`), fuentes `SVG`.
- **Estado:** Activo.
- **Riesgo de marca/diseño:** Bajo (diseño Material original de Bibata).
- **Recomendación:** **Enlazar** (candidato principal a **incluir** si se lee y archiva el texto exacto de `LICENSE` y se cumple GPL-3.0).

### 2. Capitaine Cursors
- **Autor:** Keefer Rourke (`keeferrourke`).
- **URL oficial:** https://github.com/keeferrourke/capitaine-cursors
- **Licencia:** LGPL-3.0 con aclaración/excepción para arte GUI en `COPYING` (URL: https://github.com/keeferrourke/capitaine-cursors/blob/master/COPYING) — **sin comprobar** texto íntegro (2026-12-29).
- **Redistribuir / modificar:** Sí, bajo LGPL-3.0.
- **Atribución exigida:** Aviso de copyright y licencia LGPL-3.0.
- **Formatos:** `SVG` (fuentes), `XCursor` (principal), carpeta `.windows/` con `.cur` heredados.
- **Estado:** Maduro / poco activo (última release principal `r4`).
- **Riesgo de marca/diseño:** Medio (inspirado en macOS y KDE Breeze).
- **Recomendación:** **Enlazar**.

### 3. Phinger Cursors
- **Autor:** Philipp Schaffrath (`phisch`).
- **URL oficial:** https://github.com/phisch/phinger-cursors
- **Licencia:** CC-BY-SA-4.0 (incluye el documento Figma; URL: https://creativecommons.org/licenses/by-sa/4.0/) — **sin comprobar** texto íntegro del repo (2026-12-29).
- **Redistribuir / modificar:** Sí, con atribución y ShareAlike (derivados bajo CC-BY-SA-4.0).
- **Atribución exigida:** Atribución obligatoria al autor y licencia.
- **Formatos:** Diseño en Figma / `SVG`, `XCursor`; existen puertos comunitarios a `.cur`.
- **Estado:** Activo / mantenido.
- **Riesgo de marca/diseño:** Bajo (diseño original).
- **Recomendación:** **Enlazar**.

### 4. Breeze (KDE)
- **Autor:** Proyecto KDE.
- **URL oficial:** https://invent.kde.org/plasma/breeze (espejo: https://github.com/KDE/breeze)
- **Licencia:** Principalmente LGPL-3.0-or-later / LGPL-2.1-or-later (mixto con GPL-2.0-or-later, BSD-3-Clause, CC0-1.0 en archivos del repo; revisar `COPYING`/`LICENSES/`) — **sin comprobar** texto íntegro (2026-12-29).
- **Redistribuir / modificar:** Sí, según el archivo concreto.
- **Atribución exigida:** Aviso de copyright KDE y licencias aplicables.
- **Formatos:** `SVG` y `XCursor` en Linux; sin paquete `.cur`/`.inf` oficial estándar.
- **Estado:** Muy activo.
- **Riesgo de marca/diseño:** Bajo (cursores oficiales de escritorio libre KDE).
- **Recomendación:** **Enlazar**.

### 5. Adwaita (GNOME)
- **Autor:** Proyecto GNOME.
- **URL oficial:** https://gitlab.gnome.org/GNOME/adwaita-icon-theme
- **Licencia:** Dual LGPL-3.0-or-later **o** CC-BY-SA-3.0 (`COPYING`, `COPYING_CCBYSA3`, `COPYING_LGPL`) — **sin comprobar** texto íntegro (2026-12-29).
- **Redistribuir / modificar:** Sí, eligiendo una de las dos licencias.
- **Atribución exigida:** Mencionar a «GNOME Project» y enlace a `https://www.gnome.org` cuando sea posible.
- **Formatos:** `SVG` / `XCursor` en Linux; sin paquete Windows oficial estándar.
- **Estado:** Muy activo.
- **Riesgo de marca/diseño:** Bajo (cursores oficiales de GNOME).
- **Recomendación:** **Enlazar**.

### 6. Volantes Cursors
- **Autor:** `varlesh`.
- **URL oficial:** https://github.com/varlesh/volantes-cursors
- **Licencia:** GPL-2.0 (URL del repo: https://github.com/varlesh/volantes-cursors) — **sin comprobar** texto íntegro de `LICENSE` (2026-12-29).
- **Redistribuir / modificar:** Sí, bajo GPL-2.0.
- **Atribución exigida:** Aviso de copyright y licencia GPL-2.0.
- **Formatos:** `SVG` (Inkscape), `XCursor`. Versiones Windows (`.cur`/`.ani`) mantenidas por terceros.
- **Estado:** Poco activo / estable.
- **Riesgo de marca/diseño:** Bajo.
- **Recomendación:** **Enlazar**.

### 7. Vimix Cursors
- **Autor:** `vinceliuice`.
- **URL oficial:** https://github.com/vinceliuice/Vimix-cursors
- **Licencia:** GPL-3.0 (URL del repo: https://github.com/vinceliuice/Vimix-cursors) — **sin comprobar** texto íntegro de `LICENSE` (2026-12-29).
- **Redistribuir / modificar:** Sí, bajo GPL-3.0.
- **Atribución exigida:** Aviso de copyright y licencia GPL-3.0.
- **Formatos:** `SVG` (`src/`), `XCursor`, Windows (`.cur` e `install.inf` en `.windows/`).
- **Estado:** Estable / mantenido puntualmente.
- **Riesgo de marca/diseño:** Bajo.
- **Recomendación:** **Enlazar** (candidato a **incluir** tras lectura directa de `LICENSE`).

### 8. Nordzy Cursors
- **Autor:** `alvatip` (continuaciones/espejos en `guillaumeboehm/Nordzy-cursors`).
- **URL oficial:** https://github.com/alvatip/Nordzy-cursors
- **Licencia:** GPL-3.0 — **sin comprobar** texto íntegro de `LICENSE` (2026-12-29).
- **Redistribuir / modificar:** Sí, bajo GPL-3.0.
- **Atribución exigida:** Aviso de copyright y licencia GPL-3.0.
- **Formatos:** `SVG`, `XCursor` (y variantes/puertos según rama).
- **Estado:** Moderado (forks comunitarios activos).
- **Riesgo de marca/diseño:** Bajo (paleta Nord).
- **Recomendación:** **Enlazar**.

### 9. Catppuccin Cursors
- **Autor:** Organización Catppuccin (derivado de Volantes Cursors).
- **URL oficial:** https://github.com/catppuccin/cursors
- **Licencia:** **GPL-2.0** (heredada de Volantes, *no* MIT) — **sin comprobar** texto íntegro de `LICENSE` (2026-12-29).
- **Redistribuir / modificar:** Sí, bajo GPL-2.0.
- **Atribución exigida:** Aviso de copyright y licencia GPL-2.0.
- **Formatos:** `SVG` / plantillas `whiskers`, `XCursor`, `Hyprcursor`. Puertos Windows (`.cur`/`.inf`) por la comunidad (p. ej., DeviantArt).
- **Estado:** Activo.
- **Riesgo de marca/diseño:** Bajo.
- **Recomendación:** **Enlazar**.

### 10. Simp1e Cursors
- **Autor:** `zoli111` / grupo `cursors`.
- **URL oficial:** https://gitlab.com/cursors/simp1e (también referenciado en `gitlab.com/zoli111/simp1e`)
- **Licencia:** GPL-3.0-only (según empaquetados de Alpine, Arch AUR y NixOS) — **sin comprobar** texto íntegro en el repo (2026-12-29).
- **Redistribuir / modificar:** Sí, bajo GPL-3.0-only.
- **Atribución exigida:** Aviso de copyright y licencia GPL-3.0.
- **Formatos:** `SVG` / `XCursor`.
- **Estado:** Poco activo / estable.
- **Riesgo de marca/diseño:** Bajo.
- **Recomendación:** **Enlazar**.

### 11. Google Dot (`Google_Cursor`)
- **Autor:** Abdulkaiz Khatri (`ful1e5`).
- **URL oficial:** https://github.com/ful1e5/Google_Cursor
- **Licencia:** GPL-3.0 — **sin comprobar** texto íntegro de `LICENSE` (2026-12-29).
- **Redistribuir / modificar:** El código/tema está bajo GPL-3.0, pero la marca/estilo **Google** es ajena.
- **Atribución exigida:** Aviso de copyright y licencia GPL-3.0.
- **Formatos:** `SVG`, `XCursor`, Windows (`.cur`, `.inf`).
- **Estado:** Estable / mantenido.
- **Riesgo de marca/diseño:** **Alto** (nombre y lenguaje de diseño inspirados en **Google**).
- **Recomendación:** **Solo enlazar** (o dejar que el usuario importe su copia). No incluir dentro de la app.

### 12. Posy's Cursor
- **Autor:** Michiel de Boer (Posy).
- **URL oficial:** https://www.michieldb.nl/other/cursors/
- **Licencia:** Sin archivo de licencia open-source estándar en la página original; la comunidad y derivados lo tratan habitualmente como **CC BY-NC** (uso no comercial, copyright retenido por el autor) — **sin comprobar** autorización expresa para redistribución comercial/empaquetada (2026-12-29).
- **Redistribuir / modificar:** Solo no comercial según se suele interpretar; no seguro para empaquetar en una app MIT sin permiso escrito.
- **Atribución exigida:** Atribución a Michiel de Boer (Posy).
- **Formatos:** Windows (`.cur`/`.ani`/`.inf`), fuentes de diseño según paquete.
- **Estado:** Muy popular y de referencia en Windows.
- **Riesgo de marca/diseño:** Bajo en marca, **alto en licencia** para redistribución integrada.
- **Recomendación:** **Solo enlazar** (o que el usuario importe su copia).

### 13. Oxygen (KDE)
- **Autor:** Proyecto KDE.
- **URL oficial:** https://invent.kde.org/plasma/oxygen/-/blob/master/cursors/LICENSE (espejo: https://github.com/KDE/oxygen)
- **Licencia:** LGPL-3.0 — **sin comprobar** texto íntegro (2026-12-29).
- **Redistribuir / modificar:** Sí, bajo LGPL-3.0.
- **Atribución exigida:** Aviso de copyright KDE y licencia LGPL-3.0.
- **Formatos:** `SVG` y `XCursor` en Linux; sin paquete Windows oficial estándar.
- **Estado:** En mantenimiento (tema clásico de KDE).
- **Riesgo de marca/diseño:** Bajo.
- **Recomendación:** **Enlazar**.

### 14. Oreo Cursors
- **Autor:** `varlesh`.
- **URL oficial:** https://github.com/varlesh/oreo-cursors
- **Licencia:** GPL-2.0 — **sin comprobar** texto íntegro de `LICENSE` (2026-12-29).
- **Redistribuir / modificar:** Sí, bajo GPL-2.0.
- **Atribución exigida:** Aviso de copyright y licencia GPL-2.0.
- **Formatos:** `SVG`, `XCursor`.
- **Estado:** Poco activo / estable.
- **Riesgo de marca/diseño:** Bajo.
- **Recomendación:** **Enlazar**.

---

## Packs a **evitar** (imitación de macOS, marcas o personajes ajenos)

> La licencia de un repositorio en GitHub (p. ej. GPL-3.0) **no** otorga derechos sobre el diseño original, logotipos, marcas registradas o personajes de terceros.

### 15. Apple Cursor (`ful1e5/apple_cursor`)
- **Autor:** Abdulkaiz Khatri (`ful1e5`).
- **URL oficial:** https://github.com/ful1e5/apple_cursor
- **Licencia del repo:** GPL-3.0 (URL: https://github.com/ful1e5/apple_cursor/blob/main/LICENSE) — **sin comprobar** texto íntegro (2026-12-29).
- **Riesgo de marca/diseño:** **Muy alto** (nombre «Apple» e imitación directa de los cursores de **macOS**).
- **Recomendación:** **Evitar** incluir o destacar; si el usuario quiere usarlo, que **importe su propia copia**.

### 16. WhiteSur Cursors (`vinceliuice/WhiteSur-cursors`)
- **Autor:** `vinceliuice`.
- **URL oficial:** https://github.com/vinceliuice/WhiteSur-cursors
- **Licencia del repo:** GPL-3.0 (URL: https://github.com/vinceliuice/WhiteSur-cursors/blob/master/LICENSE) — **sin comprobar** texto íntegro (2026-12-29).
- **Riesgo de marca/diseño:** **Muy alto** (imitación de **macOS**).
- **Recomendación:** **Evitar** incluir; solo importación local por el usuario si lo desea.

---

## Lo que queda sin comprobar

- No se pudo descargar ni abrir directamente el texto íntegro en crudo de ninguno de los archivos `LICENSE` / `COPYING` (por limitación de herramientas en este entorno, solo búsqueda web).
- Antes de pasar cualquier candidato (**Bibata**, **Vimix**, **Phinger**, **Capitaine**, **Breeze**, **Adwaita**, **Oxygen**) a **«incluir»**, es necesario leer el archivo `LICENSE` / `COPYING` exacto de su repositorio, comprobar la versión/excepciones y guardar el aviso correspondiente en `THIRD_PARTY.md`.
- Tampoco se pudo confirmar una licencia abierta explícita de **Posy's Cursor** en su página oficial, por lo que no debe redistribuirse sin permiso del autor.
