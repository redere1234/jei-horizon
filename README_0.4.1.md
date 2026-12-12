# JEI para Horizon 0.4.1

Port de Just Enough Items (JEI, licencia MIT, por **mezz**) a Horizon. Original JEI by mezz; Horizon port by ckris Gamer / Hark.
Licencia **MIT** (ver `LICENSE`). Las texturas de la GUI y las traducciones vienen del JEI 26.3 (NeoForge 31.24.0.132), también MIT,
© mezz y colaboradores de JEI. Todo el mérito del diseño y del comportamiento es de mezz; este port solo lo copia en Horizon.

**Sin probar en el juego.** Compila (Rust 1.99.1, `wasm32-unknown-unknown`, SDK f1bb66f), pero nadie lo ha abierto todavía en Horizon.

Instalación: copiar `jei_horizon-0.4.1.hmod` a `horizon-mods/` y dejar `mod.jei_horizon:true` en `horizon-mods.txt`
(o instalarlo desde la página Mods del launcher). Reiniciar el juego. Es `side = "both"`: en un servidor, instalar la misma
versión en el servidor y en el cliente (el modo trampa «al cursor» necesita el servidor 0.4.1; ver abajo).

## Qué cambia en la 0.4.1: aún más igual al JEI 26.3

### Ventana de recetas como la de JEI 26.3
- Misma geometría que `RecipesGui` de JEI 26.3: fondo `gui_background`, cada receta sobre su propio `single_recipe_background`,
  pestañas de categoría con flechas cuando no caben, título, contador de páginas y botones de página de JEI.
- Opciones nuevas en Opciones > Mods (las de JEI): **ancho de la GUI de recetas** (198 por defecto), **alto máximo** (350) y
  **columnas máximas de recetas** (2). Caben varias recetas por página en rejilla, como en JEI.
- Con la ventana de recetas abierta, la lista de ingredientes y los marcadores se colocan **a su lado** (como JEI), no detrás.
- Botones laterales de cada receta: «+» (mover ingredientes) y marcar receta, con sus estados de JEI.

### Orden de recetas
- Los dos botones de orden de JEI (abajo a la izquierda): **fabricables primero** (las que puedes hacer ya; luego por cuánto
  tienes) y **marcadas primero** (recetas en marcadores). Opciones `recipeSortingCraftable` y `recipeSortingBookmarks`, activas por defecto.

### Páginas «Item Tags» (etiquetas de ítems)
- Nueva categoría «Item Tags» (`showTagRecipesEnabled`, activa por defecto): una página por etiqueta de ítems con su nombre e id
  arriba y sus ítems en una rejilla de 7×5 con barra de desplazamiento (la rueda la mueve).
- En las recetas, una casilla que acepta una etiqueta entera muestra la línea de JEI «Etiqueta: #…» en su tooltip.

### Buscador
- **Autocompletado** de JEI 26.3 (`searchCompletionEnabled`, activo por defecto; `maxSearchCompletionRows` = 9): sugiere los
  prefijos (`@` mod, `#` etiqueta, `$` tooltip, `%` pestaña creativa, `^` color, `&` id) con su descripción, los operadores `-` y `|`,
  y tras un prefijo, sus valores (mods, etiquetas, ids…); sin prefijo, nombres de ítems. ↑/↓ eligen, Tab o Intro (o clic) la ponen, Esc la oculta.

### Teclas nuevas (Opciones > Controles, igual que JEI)
- **Pausar el ciclo de ingredientes**: Mayús izquierda (mantener) congela los ingredientes que van rotando.
- **Receta siguiente** (`recipeForward`, sin asignar como en JEI): vuelve hacia delante tras retroceder.
- **Compartir ítem en el chat** (`shareToChat`, sin asignar como en JEI): abre el chat con `[nombre del ítem]` señalado.
  (Horizon no permite enviar el componente de ítem con tooltip, solo el texto.)
- Esc en la ventana de recetas: retrocede por las recetas vistas y cierra en la primera (pedido para este port; JEI real cierra directamente).

### Vista previa de receta en marcadores (nuevo en esta entrega)
- Al pasar el ratón por un **marcador de receta**, se dibuja la receta completa (no interactiva) sobre el fondo
  `recipe_preview_background` de JEI, junto al tooltip, como el `PreviewTooltipComponent` de JEI.
- Opción de JEI «Vista previa de recetas en marcadores» (`bookmarkPreviewMode`): **Desactivada / Visible con Mayús / Siempre visible**;
  por defecto **con Mayús**, como JEI. Sin Mayús, el tooltip dice «Mantén SHIFT para ver la receta».

### Modo trampa: al cursor o al inventario (nuevo en esta entrega)
- Opción de JEI «Destino de los ingredientes» (`giveMode`): **Al cursor** (por defecto, como JEI: el ítem queda en el ratón como si lo
  cogieras de una casilla) o **Inventario**.
- Cómo se hace: la API de Horizon lee el ítem del cursor pero no lo escribe, así que el servidor del mod usa el comando vanilla
  `item replace entity <jugador> player.cursor with <ítem> <n>` (solo si el cursor está vacío; si falla, va al inventario).
  En un servidor sin el mod se envía el mismo comando por chat (necesita ser operador, como `/give`).
  Un servidor con la 0.4.0 no entiende el modo «al cursor»: actualizar también el servidor, o elegir «Inventario».

### Textos
- Textos nuevos en `en_us` y en español (es_es, es_mx, es_ar, es_cl, es_ec, es_uy, es_ve, traducidos a mano): opciones
  `jei_horizon.givemode.*`, la vista previa de marcadores y el título «Item Tags» («Etiquetas de ítems»), también con texto de
  reserva en inglés si no se cargan los archivos de idioma. Los demás idiomas usan el inglés para estos textos.

## Lo que aún es distinto de JEI y por qué
- **Vista previa fijable** (mantener una tecla para fijarla y hacer clic en sus ingredientes) y **botón «+» dentro de la vista previa**:
  no implementados; la vista previa es solo para mirar.
- **Compartir en el chat**: solo el nombre en texto (sin tooltip del ítem), por la API.
- **Pantalla de configuración propia de JEI**, **teclas de ratón en Controles**, **fluidos, alias y plugins de otros mods**, **permisos
  del servidor como opciones**: igual que en la 0.4.0, la API de Horizon no lo permite.
- Pendiente: historial de búsquedas recientes (Lookup History), insignias de etiqueta/lista, modo de navegación por desplazamiento,
  ocultar con comodín, orden por etapas configurable, lista negra.

## Créditos y licencia
- **Just Enough Items (JEI)** © mezz y colaboradores — https://github.com/mezz/JustEnoughItems — licencia MIT.
- Port a Horizon: ckris Gamer / Hark. Licencia MIT (`LICENSE`).
