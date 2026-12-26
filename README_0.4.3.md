# JEI para Horizon 0.4.3

**Sin probar en el juego.** Compila y empaqueta, pero nadie lo ha abierto todavía en Horizon.

Port de Just Enough Items (JEI) a Horizon. Toma como referencia JEI 26.3 (NeoForge 31.24.0.132).

## Qué arregla

En la 0.4.2, JEI no aparecía y en su lugar salía «Cargando JEI… N%». Eso no pasaba en la 0.4.0. Ahora:

- **La lista de ítems sale en cuanto abres el inventario, como en la 0.4.0.** Se arma de una vez en el primer fotograma, igual que entonces. La 0.4.2 la repartía entre fotogramas y no dibujaba nada hasta terminar.
- **Ya no hay pantalla ni texto de «Cargando JEI».** El texto, su traducción y el porcentaje desaparecen. JEI real no muestra nada de eso.
- **Las recetas se leen solo para el ítem que consultas.** La 0.4.2 leía todo el índice (todas las recetas, todas las páginas Item Tags, anvil, combustibles…) en cuanto entrabas al mundo, en cada tick y en cada fotograma. Ahora, al pulsar R o U:
  1. se buscan las recetas que nombran ese ítem dentro de las listas del juego, que ya están en la memoria del mod (no hay que pedirle nada al juego por cada receta);
  2. solo se construyen las que coinciden;
  3. se añaden las páginas de ese ítem: yunque, información, combustible, compostaje, soporte para pociones si interviene, y las páginas Item Tags de las etiquetas que lo contienen (una comprobación barata por etiqueta).
- **Nada recorre todas las recetas ni todos los ítems dentro de una sola llamada**, salvo lo que la 0.4.0 ya hacía (armar la lista y rellenar las etiquetas en una búsqueda `$`). Si una consulta grande no cabe en el tiempo de una llamada (por ejemplo los usos de la mesa de crafteo, o Ctrl+clic en el título para ver todas las categorías), la ventana se abre con lo que ya hay y el resto llega en los siguientes fotogramas, sin aviso. Si todavía no había nada que mostrar, se abre sola en cuanto lo hay.
- Al entrar al mundo se leen en segundo plano las listas de recetas del juego, un tipo por tick, y luego los nombres de etiqueta. Así las primeras consultas son rápidas. Es lo que hace JEI al cargar, pero sin bloquear el juego.

## Lo que se conserva (todo activado como en JEI)

- Páginas **Item Tags** (`showTagRecipesEnabled`, activadas por defecto).
- Orden de recetas: primero las que puedes **fabricar con lo que tienes**, y después las marcadas.
- Categorías que la pantalla abierta puede fabricar, primero.
- Ventana de recetas de JEI 26.3, autocompletado del buscador, vista previa de receta en los marcadores, dar al cursor en modo trampa.
- Arreglo del libro de recetas vanilla: los marcadores ya no tapan sus pestañas.
- Tooltips y pestañas de creativo para la búsqueda: se siguen leyendo poco a poco, sin aviso. La lista se filtra por nombre al instante y se completa sola.

## Límite de Horizon

Horizon detiene un mod si una sola llamada pasa de unos 100 ms. Las únicas piezas grandes que quedan son las que la 0.4.0 ya tenía y aguantaba:

- leer de una vez la lista de un tipo de receta del juego (`recipes_of_type`);
- armar la lista de ítems.

Hasta donde se ve, ninguna función de JEI 26.3 de este port se ha tenido que quitar.

## Licencia y créditos

MIT. Just Enough Items original por **mezz** (MIT). Port a Horizon por Dinorap4009 / Hark.
