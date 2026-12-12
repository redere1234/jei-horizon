# JEI para Horizon 0.4.2

Port de Just Enough Items (JEI) a Horizon. Esta versión solo trae arreglos de dos fallos de la 0.4.1.

**Sin probar en el juego.** Compila y pasan las pruebas de geometría, pero nadie lo ha probado todavía dentro de Minecraft.

## Arreglos

### 1. Ver cualquier receta apagaba JEI (y el botón de trampa dejaba de responder)

- **Qué pasaba:** al pedir la primera receta (R, U, clic en un ítem, el huevo de spawn de panda o cualquier otro), el mod leía en ese mismo momento todo el índice de recetas del juego: todas las recetas de fabricación, hornos, cortapiedras, herrería, pociones, ejemplos de yunque, páginas de información, combustibles, compostaje y las páginas «Item Tags» que añadió la 0.4.1. Eso son miles de llamadas al juego dentro de una sola pulsación de tecla. Horizon le da a cada llamada de un mod unos 100 ms. Si se pasa, **detiene el mod para el resto de la partida**. Por eso desaparecía todo lo de JEI y no se podía hacer clic en nada, ni siquiera en el botón de trampa: el mod ya estaba detenido. No era culpa del huevo de panda; pasaba con cualquier ítem.
- **Arreglo:** la lista de ítems y el índice de recetas se construyen ahora **por partes**: un poco en cada fotograma (12 ms como máximo) y en cada tick del cliente (25 ms como máximo), muy por debajo del límite. JEI empieza a leer las recetas en cuanto se abre el primer inventario, como hace JEI al cargar. Si pides una receta antes de que termine, aparece «Cargando JEI… N%» encima del buscador y la receta se abre sola cuando está lista.
- Lo mismo se hacía de golpe en otros dos casos que también podían detener el mod, y ahora van por partes:
  - **Buscar una palabra.** JEI busca también en los tooltips, y eso pedía al juego el tooltip de todos los ítems de una vez.
  - **Ordenar por tipo** (y el prefijo `%`). Pedía la pestaña creativa de cada ítem de una vez.

  Mientras se leen, la búsqueda usa lo que ya está leído y se actualiza sola al terminar. Los nombres de pestaña del autocompletado con `%` se piden una vez por pestaña, no por ítem.
- **Defensas añadidas:**
  - Si una búsqueda de recetas o usos no da nada, no se abre ninguna ventana, como en JEI.
  - Si una pestaña queda vacía o fuera de rango, la ventana se cierra en vez de dibujarse vacía. Antes se leía `groups[tab]` directamente.
  - Las categorías se leen con comprobación de rango.
  - Se descartan los grupos vacíos.
  - Se añadió una prueba de la geometría de la ventana de recetas con ventanas diminutas y enormes, sin categorías y con categorías de tamaño 0, para comprobar que no hay divisiones por cero.

### 2. Los marcadores (tecla A) tapaban el libro de recetas vanilla

- **Qué pasaba:** con marcadores de recetas en el panel izquierdo, al abrir el libro de recetas de Minecraft el panel tapaba las pestañas del libro (búsqueda, herramientas, construcción, varios, redstone) y se quedaba con sus clics. Horizon informa del panel del libro (147×166) como zona excluida, pero no de sus pestañas, que sobresalen 30 píxeles a la izquierda. Además, cualquier clic en la columna de marcadores, aunque fuera en un hueco vacío, se lo quedaba JEI.
- **Arreglo:** igual que JEI, que suma a las zonas excluidas el libro **y** sus botones de pestaña (`RecipeBookGuiHandler`):
  - Con el libro abierto, la zona del libro se amplía con sus pestañas. Ni la lista ni los marcadores ponen casillas ahí, y los clics y la rueda del ratón llegan al libro.
  - Los clics en huecos de nuestras columnas solo se aprovechan donde de verdad hay casillas o barras de página de JEI. El resto pasa a la pantalla.
  - Al abrirse el libro, el inventario se desplaza a la derecha y la lista se recoloca a partir de la nueva posición, como antes.

## Archivos

- `jei_horizon-0.4.2.hmod`: el mod.

## Licencia y créditos

MIT. Just Enough Items es obra original de **mezz** (MIT). Port a Horizon: ckris Gamer / Hark.
