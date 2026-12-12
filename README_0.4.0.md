# JEI para Horizon 0.4.0

Port de Just Enough Items (JEI, MIT, por mezz) a Horizon. Original JEI by mezz; Horizon port by ckris Gamer / Hark.
Ver `LICENSE` (MIT). Las texturas de la GUI y las traducciones vienen del JEI 26.3 (neoforge 31.24.0.132), también MIT.

**Sin probar en el juego.** Compila (Rust 1.99.1, `wasm32-unknown-unknown`, SDK f1bb66f), pero nadie lo ha abierto todavía en Horizon.

Instalación: copiar `jei_horizon-0.4.0.hmod` a `horizon-mods/` y dejar `mod.jei_horizon:true` en `horizon-mods.txt`
(o instalarlo desde la página Mods del launcher). Reiniciar el juego.

## Qué cambia en la 0.4.0: más igual al JEI real

### Teclas (Opciones > Controles, con los mismos nombres, categorías y valores por defecto que JEI 26.3)
Ahora salen en Controles bajo «JEI (Overlays)», «JEI (Recipes)», «JEI (Search Filter)», etc., y se pueden cambiar allí.

| Acción (JEI) | Por defecto | Antes (0.3.4) |
|---|---|---|
| Mostrar/ocultar las listas de JEI | Ctrl+O | Ctrl+O |
| Seleccionar el buscador | Ctrl+F | Ctrl+F |
| Página anterior / siguiente de la lista | sin asignar | (solo botones/rueda) |
| Mostrar/ocultar marcadores | sin asignar | — |
| Añadir/quitar marcador | A | A |
| Mostrar receta / usos | R / U | R / U |
| Búsqueda anterior / siguiente (historial) | **Alt+↑ / Alt+↓** | ↑ / ↓ |
| Activar/desactivar modo trampa | **sin asignar** (como JEI) | Ctrl+Y |
| Modo de ocultar ingredientes | **sin asignar** (como JEI) | botón «H» |
| Receta anterior (volver) | Retroceso | Retroceso |
| Página de recetas anterior / siguiente | **RePág / AvPág** | ←/→ y RePág/AvPág |
| Categoría anterior / siguiente | **Mayús+RePág / Mayús+AvPág** | ↑/↓ |
| Cerrar la vista de recetas | **Esc: vuelve a la pantalla anterior** (el inventario sigue abierto) | Esc cerraba todo |
| Fabricar la receta señalada (una / muchas) | sin asignar | — |
| Copiar el ID de la receta | sin asignar (con mensaje de JEI) | — |

Ratón, igual que JEI (fijo, no aparece en Controles): clic = receta, clic derecho = usos; clic derecho en el buscador lo borra;
**Mayús+clic en un marcador de receta la fabrica una vez y Ctrl+clic las máximas posibles**; en modo trampa clic = 1 objeto
(antes una pila), Mayús+clic o clic central = una pila; Ctrl+clic en el botón de configuración = modo trampa;
Ctrl+clic derecho en el botón de configuración = «ocultar ingredientes si no se busca»; en modo de ocultar, Ctrl+clic oculta.

### Botones y aspecto
- **Botón de configuración de JEI**: un clic abre el **menú rápido de JEI** («JEI Quick Menu») con «Mostrar las listas de JEI»,
  «Mostrar los marcadores», «Activar el modo trampa» y «Activar el modo de ocultar ingredientes». Tooltip con los textos de JEI
  («JEI Config», «Click for the JEI Quick Config Menu.», «Cheat mode enabled.», «Press "CTRL + CLICK" here to toggle it.»).
- Con las listas ocultas (Ctrl+O) queda **solo el botón de configuración**, que dice cómo volver a mostrarlas (como JEI).
- **Botón de marcadores** de JEI abajo a la izquierda (iconos de JEI): muestra/oculta la lista de marcadores (por sesión, como JEI).
- Desaparece el botón «H» (no existe en JEI): el modo de ocultar está en el menú rápido y en su tecla.
- La lista mide como mucho **9 columnas × 16 filas** (valores de JEI) y se pega al borde derecho; el buscador ocupa la fila
  salvo el botón de configuración. El buscador vacío ya no muestra texto de ayuda (JEI no lo muestra).
- Botones «+» (transferir) y de marcar receta con los **sprites de JEI 26** (`recipe_transfer`, `recipe_bookmark`, botón deshabilitado/pulsado).
- Todas las texturas de la GUI de JEI 26.3 incluidas (fondos de lista, ranuras, barras, insignias, iconos de historial…).
- Los tooltips de la lista ya no añaden líneas que JEI no tiene (pistas de A/arrastrar, de modo trampa). En modo de ocultar
  salen las líneas de JEI («JEI Hide Ingredients Mode:», «Press "CTRL + CLICK" to hide.»). Los marcadores de receta muestran
  las pistas de JEI «[SHIFT + CLICK to craft one]» / «[CTRL + CLICK to craft many]».

### Búsqueda
- **Prefijos como JEI**: `#` busca **etiquetas** y `$` busca **texto del tooltip** (en la 0.3.4 estaban al revés). `@` mod,
  `&` ID, `%` pestaña creativa, `^` color, `-` excluir, `|` o.
- **Modos de búsqueda de JEI** por prefijo (Activado / Requiere prefijo / Desactivado), con los valores por defecto de JEI:
  mod y etiquetas requieren prefijo, **el tooltip también se busca sin prefijo**, y color, ID y pestaña creativa vienen
  **desactivados** (actívalos en Opciones > Mods > JEI si los usabas).

### Opciones (Opciones > Mods > JEI) con los nombres y descripciones de JEI
Mostrar las listas de JEI · Ocultar ingredientes si no se busca · Máximo de filas / columnas de la lista · Estilo de fondo
(Ninguno, Fondo, Solo borde, Fondo con cuadrícula) · Visibilidad de la navegación (Mostrar siempre, Ocultar automáticamente,
Ocultar) · Orden de la lista · Lista a la izquierda (propia del port) · Posición de los nuevos marcadores (final/principio) ·
los seis modos de búsqueda · Estilo del nombre del mod en tooltips · Modo trampa: un clic da una pila (ahora apagado por defecto, como JEI).
«Mostrar las listas de JEI» se guarda al pulsar Ctrl+O, como JEI guarda `overlaysEnabled`.

### Textos y traducciones
- Los archivos de idioma traen **todas las traducciones de JEI 26.3** (30 idiomas: de_de, fr_fr, ru_ru, pt_br, ja_jp, zh_cn…)
  y los textos del port se leen primero con la clave de JEI cuando existe (categorías, «Move Items», «Missing Items»,
  «Shapeless Recipe», «%s XP», «Smelts %s items», «Bookmark this recipe.»…). Español en es_es, es_mx, es_ar, es_cl, es_ec,
  es_uy, es_ve (lo que JEI no tiene traducido al español, traducido a mano).
- Admite `%1$s` en las traducciones (algunos idiomas de JEI lo usan).

## Lo que aún es distinto de JEI y por qué
- **Pantalla de configuración propia de JEI** (categorías, listas editables, descripción por valor): Horizon solo ofrece su página
  Opciones > Mods con interruptores, elecciones y deslizadores, sin categorías. Por eso «clic otra vez para abrir la configuración» no abre nada.
- **Teclas de ratón en Controles** (showRecipe2, cheatOneItem…): se dejan fijas en el código; no se registran en Controles.
- **Historial de búsquedas recientes (Lookup History)**, **autocompletado del buscador**, **recetas de etiquetas**, **insignias de
  etiqueta/lista**, **orden por artesanía o marcadores primero**, **modo de navegación por desplazamiento**, **redimensionar la GUI de
  recetas**, **varias columnas de recetas**, **vista previa de recetas en marcadores**, **receta siguiente (forward)**,
  **compartir en el chat**, **pausar el ciclo de ingredientes**, **destino del modo trampa (inventario/cursor)**, **ocultar con comodín**,
  **orden por etapas configurable**, **lista negra y alineaciones**: no implementados todavía (mucho trabajo de interfaz; la API sí
  permitiría parte).
- **Fluidos, alias de búsqueda y plugins de otros mods**: la API de Horizon no expone el sistema de plugins de JEI.
- **Permisos del servidor (op/creativo/give)** como opciones del servidor: el servidor del port decide con sus propias reglas.
- La ventana de recetas mantiene el diseño del port (no es una copia píxel a píxel de la de JEI 26).
