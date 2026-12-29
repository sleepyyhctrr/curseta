# La familia Nirela en pantalla

Cromaleta y Curseta son dos aplicaciones de la misma suite. Quien usa una tiene que reconocer la otra sin leer el nombre. Esta página recoge lo que comparten. La referencia es Cromaleta: `src/Studio.App/Appearance.cs`, `App.xaml` y Atelier. En Curseta está en `crates/cursor-ui/src/look.rs` y `view.rs`.

## Lo que es igual

| Pieza | Regla |
|---|---|
| Fondo | El carril es lo más oscuro (o lo más tostado) y encima flotan islas con borde fino y esquinas de 14 a 16 |
| Barra lateral | Marca arriba, páginas con icono agrupadas en secciones, zona para soltar y Ajustes abajo |
| Centro | Título grande con su recuento, acciones neutras a la derecha, una línea de ayuda y la cuadrícula |
| Piezas de la biblioteca | Sin caja hasta que se señalan. La elegida lleva borde del color del texto |
| Inspector | A la derecha: nombre, muestra, datos y, tras una línea, la acción principal |
| Selección | Siempre neutra. Nunca se tiñe con el acento |
| Opciones | Control segmentado dentro de un surco |
| Acento | Solo en la acción principal, en los enlaces y en el recorrido de los deslizadores |
| Temas | Carbón, Alabastro, Arena Nirela, Noche Índigo y Bosque, con los mismos valores |
| Letra | Segoe UI en Windows y Cromaleta Sans en los demás. 13 para el texto, 12 para lo secundario, 24 para el título |
| Iconos | Los de Segoe Fluent, dibujados en `CromaletaIcons.ttf` |
| Medidas | Múltiplos de 4. Botón 9 de esquina, surco 9, tarjeta 10 |
| Voz | Frases cortas, qué pasa y cómo volver atrás. Sin tecnicismos |
| Promesas | Sin cuenta, sin telemetría, nada en segundo plano, todo se puede deshacer |

## Lo que es de cada una

| | Cromaleta | Curseta (nombre provisional) |
|---|---|---|
| Marca | Carpeta con paleta, violeta | Flecha con su punto de clic, cian |
| Acento | A elegir; monocromo de serie | Cian `#2AD9C5`, y `#006E65` en temas claros |
| Biblioteca | Diseños de carpeta | Packs de cursores de sus autores |
| Lema | Your folders, your way. | Your cursors, to the pixel. |

## La marca de Nirela

`assets/nirela-mark.svg`: tinta `#1D1A27`, papel `#FDFBF7` y un punto coral `#F97066`. Firma en Ajustes («Hecho con calma por Nirela») y al pie de las webs. No sustituye al icono de cada aplicación ni aparece en la barra lateral. El coral es de la firma: no se usa como acento de Curseta.

## Al cambiar algo

Un cambio en los valores de `SurfaceFor` de Cromaleta se copia en `Look::of` de Curseta, y al revés. Una prueba de Curseta comprueba el tema Arena; las demás diferencias se ven comparando capturas.
