# Curseta — Especificación de identidad visual (propuesta)

> **Aviso de estado:** Toda la identidad de **Curseta** es una **propuesta** de diseño para la app hermana de cursores de **Cromaleta**. **No se ha comprobado la disponibilidad registral, de marca comercial, dominios ni nombres en repositorios/tiendas** (GitHub, crates.io, Microsoft Store, Flathub) para ninguno de los cinco nombres propuestos. **No se afirma que estén libres.** (En el propio repositorio de Cromaleta existe un aviso equivalente en `docs/DECISIONS.md`, 2026-12-13, sobre revisar colisiones de nombre antes de publicar.)

---

## 1. Auditoría de la identidad real de Cromaleta (fuentes en el repo)

Antes de diseñar se extrajeron los rasgos reales del repositorio actual (rama `t3/cursor-studio-brand`, base `0ebcb7f`):

| Rasgo | Valor / evidencia real | Archivo fuente exacto |
|---|---|---|
| Nombre y posicionamiento | **Cromaleta**, editor gratuito y open-source offline de iconos de carpeta para Windows (MIT). | `README.md:20`, `README.es.md:18` |
| Tagline principal (EN / ES) | *"Your folders, your way."* / *"Tus carpetas, a tu manera."* | `README.md:2`, `README.es.md:2` |
| Filosofía offline / privacidad | *"No account, telemetry or background service."* / *"Sin cuenta, telemetría ni servicio en segundo plano."* | `README.md:20`, `README.es.md:18` |
| *Time Machine* | En la versión publicada 1.3.0 se llama **History / Historial**; en 2.0.0 en desarrollo se llama **Time Machine / Máquina del tiempo** para carpetas. | `README.md:32`, `README.es.md:30`, `docs/STATUS.md:18` |
| *Community packs* | Galería pública de `.cromapack` enlazada desde README (`Community packs` / `Packs comunitarios`). | `README.md:118`, `README.es.md:116` |
| *Live demo* | Enlace `Try the live demo` → `https://sleepyyhctrr.github.io/cromaleta/` (`README.md:10`). **Nota:** la mención a *live demo* **vía WASM** del encargo es solo para la futura app de cursores; no existe código ni demo WASM en este repositorio. | `README.md:10`, búsqueda sin resultados de `wasm`/`WebAssembly` en `README*.md` y `docs/*.md` |
| Superficies oscuras y claras | AMOLED (`#09090B` lienzo, `#101012` panel, `#000000` rail, `#18181B` tarjeta, `#1C1C1F` campo, `#29292D` línea, `#F6F6F8` texto, `#B4B4BD` muted, `#9999A3` quiet, `#303034` grid), Light (`#FFFFFF`, `#FAFAFC`, `#EFEFF2`, `#F5F5F7`, `#DEDEE3`, `#19191D`, `#56565F`, `#656570`, `#E1E1E6`), Nirela Sand (`#FCFAF6`, `#F8F5EE`, `#F1ECE2`), Midnight (`#0B0D18`) y Forest (`#0B120E`). | `src/Studio.App/Appearance.cs:18-30` |
| Acentos de interfaz | 7 acentos con variante oscura y clara: Monocromo (`#F4F4F6`/`#202024`), Azul (`#62B1FF`/`#0057BA`), Esmeralda (`#48DBA3`/`#00684A`), Ámbar (`#FFBB44`/`#8B4900`), Coral (`#FF7889`/`#B01943`), Violeta (`#B7A0FF`/`#6334BC`) y Rojo (`#FF6961`/`#B9211B`). En `1.2-design-library-en.png` se usa AMOLED + Coral; en `1.2-atelier-light-en.png`, Light + Azul. | `src/Studio.App/Appearance.cs:37-45`, `docs/images/1.2-design-library-en.png`, `docs/images/1.2-atelier-light-en.png` |
| Semánticos y tinta CTA | `Danger` `#FF9A9E` / `#B82944`, `Good` `#62DFB4` / `#08694B`, `CtaFg` oscuro `#101012` y claro `#FFFFFF`. | `src/Studio.App/Appearance.cs:62,78-79` |
| Hero icon / squircle | Squircle oscuro (`#4A4760 → #201E32 → #100F20`) con carpeta frontal azul-violeta (`#B7E3FF → #9187FF → #6248F1 → #4221CE`), borde especular `#C7FFFFFF`, paleta crema (`#FFFCF5 → #FFECE7 → #EABFCD`) y 4 puntos de color (`#FFAA22`, `#3886FF`, `#FC538B`, `#9539EE`). | `src/Studio.App/BrandCompact.xaml:5-53`, `docs/images/logo.png` (512×512 PNG) |
| Banner de README | Dimensiones reales `1680 × 484` px. Fondo índigo-obsidiana (`#14101F`, muestreado), resplandor ciruela (`#1C142D` / `#342140`), wordmark sans-serif geométrico blanco en negrita, tagline en serif itálica lavanda (`~#C7AEFF`, muestreado) y rejilla inclinada de carpetas 3D táctiles a la derecha. | `docs/images/banner-en.png`, `docs/images/banner-es.png` |
| Estética de UI y controles | Radios: Button `9`, TextBox `7`, CheckBox `5`, PreferenceSwitch `10`, Box/Card `10`, StudioCanvas `16`, AtelierDock `16`. Vista previa de tamaños reales (`32` y `16` px) y selector de fondo del Explorador (`#19191B` oscuro / `#F5F6F8` claro / patrón de puntos). | `src/Studio.App/App.xaml:60-156`, `src/Studio.App/Components.cs:56`, `src/Studio.App/StudioLayout.cs:204,294,321`, `src/Studio.App/Atelier.cs:35` |
| Tipografía | En Windows 11 usa `Segoe UI Variable Text, Segoe UI` y `Segoe Fluent Icons, Segoe MDL2 Assets`; en Windows 10, `Segoe UI` y `Segoe MDL2 Assets`. **No hay archivos de fuentes propios empaquetados en el repo.** | `src/Studio.App/Platform/UiFonts.cs:8-13` |
| Estética táctil / materias | 9 materias iluminadas (`Satin`, `Glass`, `Steel`, `Leather`, `Magma`, `Wax`, `Wood`, `Porcelain`, `Paper`) y 13 materiales clásicos con sombra suave e iluminación CPU en vivo. | `README.md:26,101`, `docs/images/1.2-design-library-en.png` |
| **Elementos ausentes / matices respecto al encargo** | 1. **No existe logo SVG de la marca actual** (solo `docs/images/logo.png`, `src/Studio.App/Brand.ico` y el vector XAML `src/Studio.App/BrandCompact.xaml`; en `docs/concepts/*.svg` solo hay bocetos antiguos de exploración). 2. **No existe fuente personalizada declarada para el wordmark/tagline del banner** (el banner es un PNG rasterizado). 3. **No existe demo WASM** en el repositorio de Cromaleta. 4. El CLI actual se llama `cromactl` (`README.md:26`), sin equivalente de cursores aún. | Inspección de repo y `docs/images/`, `src/Studio.App/`, `docs/concepts/` |

---

## 2. Naming (propuesta)

Objetivo: 5 nombres memorables, fáciles de pronunciar en inglés y español, que convivan con naturalidad junto a **Cromaleta**.

| # | Nombre | Etimología / idea | Pronunciación EN / ES | Fortalezas | Riesgos / límites |
|---|---|---|---|---|---|
| 1 | **Curseta** *(ganador)* | *Cursor* + *-eta* (eco morfológico directo de *Cromaleta*) | `kur-SEH-tuh` / `cur-SE-ta` | Hermandad inmediata con Cromaleta (`-eta`), 7 letras, 3 sílabas, raíz `curs-` transparente en EN/ES/PT/FR/IT. Permite CLI paralela `cursetactl` *(propuesta)*. | Puede sonar ligeramente amigable/diminutivo para perfiles muy técnicos; requiere revisión de marca. |
| 2 | **Cursorio** | *Cursor* + *-orio* (como *escritorio*, *laboratorio*) | `kur-SOR-ee-oh` / `cur-SO-rio` | Evoca estudio/instrumento de precisión, cero ambigüedad en EN y ES, tono sobrio. | Pierde la cadencia `-eta` que une visual y verbalmente a la familia. |
| 3 | **Punteria** | *Puntero* + *puntería* (precisión de *hotspot*) | `poon-te-REE-uh` / `pun-te-RÍ-a` | Juego de palabras brillante en español (cursor + exactitud milimétrica). | La tilde complica dominios/CLI y la pronunciación es opaca para anglohablantes. |
| 4 | **Puntora** | *Punta* + *-ora* (forma / herramienta) | `poon-TOR-uh` / `pun-TO-ra` | Breve, elegante, casi idéntica en EN y ES. | No revela por sí sola que se trata de cursores sin la tagline. |
| 5 | **Cursoforma** | *Cursor* + *forma* (geometría paramétrica) | `kur-so-FOR-muh` / `cur-so-FOR-ma` | Descriptivo al 100 % para un editor paramétrico de cursores. | Más largo (10 letras) y menos memorable como marca indie que Curseta. |

### Recomendación ganadora: **Curseta** *(propuesta)*
**Curseta** crea el puente de familia más limpio: **Cromaleta** (*color + paleta*, carpetas) y **Curseta** (*cursor + -eta*, punteros). Mantiene la personalidad cercana y artesanal del ecosistema sin sonar corporativa ni genérica, funciona igual de bien escrita junto a un icono de 16 px que en un banner de GitHub y encaja con la nomenclatura `cursetactl` *(propuesta)* frente a `cromactl`.

> **Recordatorio legal:** No se ha comprobado registro de marca, dominio ni disponibilidad en GitHub/crates.io/tiendas para ninguno de los cinco nombres. Verifíquese antes de publicar.

---

## 3. Posicionamiento y copy bilingüe (propuesta)

### Tagline paralela
- **Cromaleta (real):** `Your folders, your way.` / `Tus carpetas, a tu manera.`
- **Curseta (propuesta principal):** **`Your cursors, to the pixel.`** / **`Tus cursores, al píxel.`**
  - Conserva la cadencia *"Your X, Y."* y el estilo serif itálica del banner de Cromaleta, añadiendo el rasgo propio de precisión del `hotspot` y render nítido por píxel.
- **Alternativa literal *(propuesta)*:** `Your cursors, your way.` / `Tus cursores, a tu manera.`

### Descripción corta de 2 frases para GitHub

> Rumbo fijado el 29-12-2026: Curseta es primero una centralita de packs conocidos. Los cursores dibujados con parámetros son conceptos.

- **EN:**
  > **Curseta** puts the pointer packs you already like in one place: drop the download, see all 17 pointers moving, and wear them with one click. Free, open source and native in Rust — no WebView, no telemetry, nothing left running, and every change can be taken back.
- **ES:**
  > **Curseta** reúne en un sitio los packs de cursores que ya te gustan: suelta la descarga, mira los 17 cursores en movimiento y póntelos con un clic. Gratis, de código abierto y nativa en Rust: sin WebView, sin telemetría, sin nada en segundo plano y con vuelta atrás en cada cambio.

### Pilares del producto (copy listo para landing / README)
1. **100 % nativo, cero WebView** (*100% native, zero WebView*): compilado en Rust + Iced con núcleo determinista en CPU, arranque rápido y bajo consumo de RAM.
2. **Cero procesos en segundo plano** (*Zero background services*): sin cuenta, sin telemetría, sin demonios residentes; tus cursores siguen activos tras cerrar la app.
3. **Vista previa clara, oscura y a tamaño real** (*Light, dark & true-size preview*): evalúa contorno, contraste y `hotspot` en 16, 24, 32, 48, 64 y 96 px sobre fondo oscuro, claro y cuadrícula de transparencia antes de exportar.
4. **Máquina del tiempo** (*Time Machine*): instantáneas locales y reversión segura inspiradas en el flujo reversible de Cromaleta.
5. **Packs de otros, con su nombre** (*Other people's packs, credited*): abre `.zip`, `.tar`, `install.inf` y temas de Linux, y muestra autor y licencia. No reparte obras ajenas: enlaza a su autor.
6. **Demo interactiva vía WASM *(planificada)*** (*Live WASM demo, planned*): el mismo núcleo puro (`cursor-core`, sin GUI ni Win32) pensado para compilarse a WebAssembly y probar presets directamente en el navegador.

### Estructura recomendada del `README.md` de Curseta *(propuesta)*
1. Cabecera con `assets/readme-banner.svg` (`1680 × 484`), selector de idioma (`English · Español`) y enlaces rápidos (`Download · Live demo (WASM) · Community packs · Build from source`).
2. Párrafo de 2 frases (filosofía offline + Rust/Iced sin WebView).
3. Captura real del estudio (modo oscuro y claro mediante `<picture>` como en Cromaleta `README.md:14-17`).
4. Sección *Why Curseta* (los 6 pilares anteriores en viñetas directas).
5. Sección *Try it with one pack* (4 pasos: descarga un pack de su autor, suéltalo, míralo en claro y oscuro, úsalo y vuelve atrás).
6. Muestra de conceptos `assets/cursor-set-preview.svg`, presentada como idea para más adelante.
7. *Community packs* y *Build from source* (`cargo test --workspace`, `cargo build --release`).
8. Licencia MIT, avisos de terceros y enlace hermano a **Cromaleta**.

---

## 4. Sistema visual y contraste WCAG

Todos los valores **OKLCH** y ratios de contraste **WCAG 2.1** han sido calculados por script (matrices exactas de Björn Ottosson sRGB ↔ OKLab/OKLCH con verificación de ida y vuelta `≤ 1` nivel por canal y luminancia relativa sRGB). Los datos completos en formato `f32` para Rust/Iced viven en [tokens.json](tokens.json).

### 4.1 Diferenciación de familia de un vistazo
- **Cromaleta (real):** Héroe **Azul-Violeta** (`#6248F1`, `oklch(53.81% 0.2387 281.8)`), fondo banner `#14101F`, tagline `#C7AEFF`.
- **Curseta (propuesta):** Héroe **Cian Láser / Teal** (`#2AD9C5`, `oklch(79.82% 0.1354 182.8)`), fondo banner `#0A1114`, tagline `#8BF5E6`.
- **Separación de matiz:** **~99°** en OKLCH (`281.8°` → `182.8°`), además de diferenciarse claramente del acento Esmeralda (`163.6°`) y Azul (`249.9°`) de Cromaleta.
- **Color de señalización de `hotspot` (propuesta):** **Ámbar Retícula** (`#FFB347` en oscuro / `#B55200` en claro) para que la cruz de coordenadas destaque incluso sobre cursores cian, blancos o negros.

### 4.2 Superficies (heredadas y propuesta)

| Superficie | Origen | `canvas` | `panel` | `card` | `field` | `line` | `text` (ratio / grado) | `muted` (ratio / grado) | `quiet` (ratio / grado) |
|---|---|---|---|---|---|---|---|---|---|
| **AMOLED** | Heredado (`Appearance.cs`) | `#09090B` `oklch(14.08% 0.0044 285.8)` | `#101012` | `#18181B` | `#1C1C1F` | `#29292D` | `#F6F6F8` (`18.43:1` AAA) | `#B4B4BD` (`9.67:1` AAA) | `#9999A3` (`7.05:1` AAA) |
| **Abyssal Teal** | **Propuesta** | `#080F12` `oklch(16.25% 0.0127 225.8)` | `#0E171B` | `#142126` | `#19292F` | `#253941` | `#EFF8F9` (`17.90:1` AAA) | `#A9C1C7` (`10.24:1` AAA) | `#8EA9B0` (`7.77:1` AAA) |
| **Light** | Heredado (`Appearance.cs`) | `#FFFFFF` `oklch(100.00% 0.0000 0.0)` | `#FAFAFC` | `#F5F5F7` | `#EFEFF2` | `#DEDEE3` | `#19191D` (`17.53:1` AAA) | `#56565F` (`7.26:1` AAA) | `#656570` (`5.76:1` AA) |
| **Nirela Sand** | Heredado (`Appearance.cs`) | `#FCFAF6` `oklch(98.55% 0.0057 84.6)` | `#F8F5EE` | `#F2EEE6` | `#EEE8DD` | `#DDD5C8` | `#241F18` (`15.69:1` AAA) | `#60584C` (`6.72:1` AA) | `#6E6254` (`5.69:1` AA) |

### 4.3 Acentos y semánticos *(tinta CTA oscura `#071414`, clara `#FFFFFF`)*

| Token | Origen | Oscuro (HEX / OKLCH) | Contraste vs `#09090B` / CTA | Claro (HEX / OKLCH) | Contraste vs `#FFFFFF` / CTA |
|---|---|---|---|---|---|
| **Laser Teal** *(por defecto)* | **Propuesta** | `#2AD9C5` `oklch(79.82% 0.1354 182.8)` | `11.21:1` AAA / `10.57:1` AAA | `#006E65` `oklch(48.40% 0.0853 185.0)` | `6.14:1` AA / `6.14:1` AA |
| **Reticle Amber** | **Propuesta** | `#FFB347` `oklch(82.08% 0.1486 72.1)` | `11.17:1` AAA / `10.54:1` AAA | `#9B4800` `oklch(49.94% 0.1304 50.9)` | `6.32:1` AA / `6.32:1` AA |
| **Glacier** | **Propuesta** | `#6BC4FF` `oklch(78.82% 0.1202 239.8)` | `10.39:1` AAA / `9.80:1` AAA | `#0058A8` `oklch(46.36% 0.1470 253.9)` | `7.09:1` AAA / `7.09:1` AAA |
| **Coral** | Heredado | `#FF7889` `oklch(73.51% 0.1646 14.2)` | `7.86:1` AAA / `7.42:1` AAA | `#B01943` `oklch(49.26% 0.1826 12.8)` | `6.85:1` AA / `6.85:1` AA |
| **Violet (Cromaleta)** | Heredado | `#B7A0FF` `oklch(76.26% 0.1351 294.1)` | `8.99:1` AAA / `8.48:1` AAA | `#6334BC` `oklch(46.64% 0.1988 292.8)` | `7.64:1` AAA / `7.64:1` AAA |
| **Monochrome** | Heredado | `#F4F4F6` `oklch(96.77% 0.0027 286.4)` | `18.11:1` AAA / `17.08:1` AAA | `#202024` `oklch(24.52% 0.0075 285.8)` | `16.24:1` AAA / `16.24:1` AAA |
| **Hotspot** | **Propuesta** | `#FFB347` `oklch(82.08% 0.1486 72.1)` | `11.17:1` AAA | `#B55200` `oklch(55.50% 0.1485 49.2)` | `5.03:1` AA (`4.62:1` vs card) |
| **Danger** | Heredado | `#FF9A9E` `oklch(79.12% 0.1211 17.6)` | `9.82:1` AAA | `#B82944` `oklch(51.83% 0.1779 16.0)` | `6.11:1` AA |
| **Good** | Heredado | `#62DFB4` `oklch(82.11% 0.1285 167.7)` | `12.06:1` AAA | `#08694B` `oklch(46.25% 0.0950 164.8)` | `6.70:1` AA |

### 4.4 Degradado héroe y marca *(propuesta)*
- **Flecha héroe:** `#9FFBF0` `oklch(92.74% 0.0895 186.2)` → `#2AD9C5` `oklch(79.82% 0.1354 182.8)` → `#0FA39B` `oklch(64.60% 0.1100 188.6)` → `#0A646B` `oklch(45.98% 0.0757 203.5)`.
- **Squircle oscuro:** `#3C535C` `oklch(42.70% 0.0318 224.0)` → `#182429` `oklch(25.14% 0.0192 225.6)` → `#0A1114` `oklch(17.19% 0.0124 226.2)`.
- **Banner:** fondo `#0A1114`, resplandor `#173D42` `oklch(33.50% 0.0436 207.0)`, tagline `#8BF5E6` `oklch(90.20% 0.1014 183.9)`.

---

## 5. Reglas de materiales, sombras y contraste para cursores

1. **Contorno obligatorio de alto contraste:** Todo cursor debe llevar un trazo exterior opaco (por defecto `2.5 px` en rejilla `32×32`) de luminancia opuesta al relleno (p. ej. `#071414` rodeando rellenos luminosos cian/perla; `#F6F6F8` rodeando cursores obsidiana). Es lo que evita que desaparezca al pasar sobre ventanas blancas o negras.
2. **Sombra suave direccional (nunca mancha dura):** Desplazamiento `dx = 0`, `dy = 1–2 px` (en `32 px`), difusión corta, opacidad `0.45–0.58`. Ayuda a separar el puntero del texto de fondo sin ensuciar el contorno.
3. **Bisel especular superior izquierdo:** Un hilo sutil blanco (`0.55–0.72` de opacidad) en el borde superior de la flecha o mano conecta la estética táctil 3D de Cromaleta con los punteros de escritorio.
4. **Legibilidad a 16 px y `hotspot` exacto:** Las coordenadas de `hotspot` se anclan a píxeles enteros del grid `32×32` (`pointer (4,2)`, `hand (13,3)`, `ibeam (16,16)`, `wait (16,16)`, `move (16,16)`). Las microguías decorativas del icono de app nunca se exportan dentro del `.cur`.
5. **Reversión y separación UI/arte:** Igual que en Cromaleta (`Appearance.cs:11`: *"The tint of an icon is artwork. It may illuminate its preview, never a control."*), el color de un cursor solo colorea el lienzo y su aura sutil, nunca los controles de Iced.

---

## 6. Mapeo de tokens a Rust / Iced *(propuesta)*

Los valores normalizados `srgb_f32` de [tokens.json](tokens.json) se cargan directamente en `iced::theme::Palette` sin conversiones extra:

```rust
// Ejemplo conceptual para crates/cursor-ui (usando tokens.json)
iced::theme::Palette {
    background: iced::Color::from_rgb(0.0353, 0.0353, 0.0431), // #09090B amoled.canvas
    text:       iced::Color::from_rgb(0.9647, 0.9647, 0.9725), // #F6F6F8 amoled.text
    primary:    iced::Color::from_rgb(0.1647, 0.8510, 0.7725), // #2AD9C5 accents.teal.on_dark
    success:    iced::Color::from_rgb(0.3843, 0.8745, 0.7059), // #62DFB4 semantic.good_dark
    warning:    iced::Color::from_rgb(1.0000, 0.7020, 0.2784), // #FFB347 semantic.hotspot_dark
    danger:     iced::Color::from_rgb(1.0000, 0.6039, 0.6196), // #FF9A9E semantic.danger_dark
}
```

Radios y espaciado compartidos con Cromaleta: `button = 9 px`, `field = 7 px`, `card = 10 px`, `canvas_stage = 16 px`, `floating_dock = 16 px`, unidad base `4 px`, rail `52 px`, inspector `296 px`.

---

## 7. Inventario de entregables

- [tokens.json](tokens.json) — tokens completos en HEX, OKLCH, `srgb_f32`, radios, espaciado y defaults de cursor.
- [BRAND_PREVIEW.html](BRAND_PREVIEW.html) — archivo único autocontenido sin peticiones de red (comparativa Cromaleta vs. Curseta, muestras clicables con copia HEX, los 3 logos en claro/oscuro/16 px/32 px, banner README y banco interactivo de cursores).
- [assets/logo-concept-1.svg](assets/logo-concept-1.svg) — *Tactile Arrow & Reticle* (squircle oscuro hermano del icono de Cromaleta).
- [assets/logo-concept-2.svg](assets/logo-concept-2.svg) — *Optical Reticle & Cutout Arrow* (disco circular de calibración con flecha en negativo y nodo ámbar).
- [assets/logo-concept-3.svg](assets/logo-concept-3.svg) — *Layered Frames* (tres capas de cursor escalonadas evocando `.ani` y multirresolución con contorno de alto contraste).
- [assets/readme-banner.svg](assets/readme-banner.svg) — cabecera `1680 × 484` con wordmark `Curseta` trazado como `<path>` vectorial (sin dependencias de fuentes).
- [assets/cursor-set-preview.svg](assets/cursor-set-preview.svg) — muestra de los 5 estados paramétricos (`pointer`, `hand`, `ibeam`, `wait`, `move`) con coordenadas de `hotspot`.
