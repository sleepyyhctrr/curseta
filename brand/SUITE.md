# La familia Nirela en pantalla

Cromaleta y Curseta son dos aplicaciones de la misma suite. Quien usa una tiene que reconocer la otra sin leer el nombre. Esta página recoge lo que comparten. La referencia es Cromaleta: `src/Studio.App/Appearance.cs`, `App.xaml` y Atelier. En Curseta está en `crates/cursor-ui/src/look.rs` y `view/`.

## Lo que es igual

| Pieza | Regla |
|---|---|
| Fondo | El carril es lo más oscuro (o lo más tostado) y encima flotan islas con borde fino y esquinas de 14 a 16 |
| Barra lateral | Marca arriba, páginas con icono, zona para soltar y Ajustes abajo. Con pocas páginas no hacen falta títulos de sección. Ctrl+B la deja en solo iconos, con su nombre al señalarlos, y se recuerda. En ventanas estrechas se pliega sola |
| Centro | Título grande con su recuento, la búsqueda o las acciones neutras a la derecha y la cuadrícula. Una línea de ayuda solo si dice algo que no se ve |
| Piezas de la biblioteca | Sin caja hasta que se señalan. La elegida lleva borde del acento y un fondo apenas teñido |
| Inspector | A la derecha: nombre, muestra, solo los datos que se saben y, tras una línea, la acción principal. En lo que ya está en uso, su sitio es para la vuelta atrás |
| Selección | La superficie con un 13 % del acento en temas oscuros y un 8 o 9 % en claros (`ActivePill` y `Tint`), y el texto o el icono en el acento. Con Monocromo queda neutra |
| Opciones | Control segmentado dentro de un surco |
| Acento | Los siete de Cromaleta, con un valor para temas oscuros y otro para claros. Va en la acción principal, la selección, los enlaces, los interruptores y el recorrido de los deslizadores. Tinta `#101012` encima en oscuro y blanca en claro, siempre con 4,5:1 o más |
| Temas | Sistema (Alabastro o Carbón, según el escritorio), Carbón, Alabastro, Arena Nirela, Noche Índigo y Bosque, con los mismos valores |
| Lugares vacíos | Un dibujo propio en el color del acento, una frase y, si hace falta, cómo empezar |
| Movimiento | Solo lo que se señala o se elige. En reposo no se mueve nada |
| Letra | Segoe UI en Windows y Cromaleta Sans en los demás. 13 para el texto, 12 para lo secundario, 24 para el título |
| Iconos | Los de Segoe Fluent, dibujados en `CromaletaIcons.ttf` |
| Medidas | Múltiplos de 4. Botón 9 de esquina, surco 9, tarjeta 10 |
| Voz | Frases cortas, qué pasa y cómo volver atrás. Sin tecnicismos |
| Promesas | Sin cuenta, sin telemetría, nada en segundo plano, todo se puede deshacer |

## Lo que es de cada una

| | Cromaleta | Curseta (nombre provisional) |
|---|---|---|
| Marca | Carpeta con paleta, violeta | Flecha con su punto de clic, cian |
| Acento de serie | Monocromo | Cian `#2AD9C5`, y `#006E65` en temas claros. Es el octavo de su lista |
| Biblioteca | Diseños de carpeta | Packs de cursores de sus autores |
| Lema | Your folders, your way. | Your cursors, to the pixel. |

## La marca de Nirela

`assets/nirela-mark.svg`: tinta `#1D1A27`, papel `#FDFBF7` y un punto coral `#F97066`. Firma en Ajustes («Hecho con calma por Nirela») y al pie de las webs. No sustituye al icono de cada aplicación ni aparece en la barra lateral. El coral de la firma, `#F97066`, no es el acento Coral que se puede elegir.

## Al cambiar algo

Un cambio en los valores de `SurfaceFor` de Cromaleta se copia en `Look::of` de Curseta, y al revés. Lo mismo con `Accents` y `Accent::colour`. Las pruebas de Curseta calculan el contraste de cada acento en cada tema; las demás diferencias se ven comparando capturas.
