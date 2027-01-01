<p align="center">
  <img src="icon.png" alt="JEI para Horizon" width="140">
</p>

<h1 align="center">JEI para Horizon</h1>

<p align="center">
  <b>Just Enough Items, ahora en Horizon. · Just Enough Items, now on Horizon.</b>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/versi%C3%B3n-0.5.4-3b82f6?style=for-the-badge" alt="0.5.4">
  <img src="https://img.shields.io/badge/Horizon-Nightly%202026--12--31-8b5cf6?style=for-the-badge" alt="Horizon Nightly 2026-12-31">
  <img src="https://img.shields.io/badge/Minecraft-26.4.1-22c55e?style=for-the-badge" alt="Minecraft 26.4.1">
  <img src="https://img.shields.io/badge/licencia-MIT-f59e0b?style=for-the-badge" alt="MIT">
</p>

<p align="center"><a href="#-español">🇪🇸 Español</a> · <a href="#-english">🇺🇸 English</a></p>

---

## 🇪🇸 Español

Port de **Just Enough Items** (JEI) a Horizon: la lista de todos los ítems junto al inventario, con buscador, recetas y usos.

### ✨ Funciones

| Tecla / acción | Qué hace |
|---|---|
| 🔎 Buscador | Filtra por nombre, `@mod`, `$tooltip`, `#etiqueta`, con autocompletado |
| **R** | Recetas del ítem |
| **U** | Usos del ítem |
| **A** | Añadir a marcadores (con vista previa de la receta) |
| ➡️ Transferir | Pasa los ingredientes de una receta a la mesa |
| ✋ Arrastrar | Arrastra ingredientes a los huecos |
| 🧪 Modo trampa | Clic izquierdo = stack, derecho = uno, central = stack |

Páginas de crafteo, hornos, cortapiedras, herrería, combustible, compostaje, yunque, información e **Item Tags**. 40+ idiomas.

### Transferencia a menús de otros mods

JEI incluye el registro de `ae2:crafting_terminal` para recetas de crafteo.
La terminal necesita una versión de AE2 Horizon con el manejador de transferencia
en el servidor; JEI no lo instala por sí solo. Otros mods pueden registrar sus
propios menús mediante un recurso JSON: consulta [Recipe transfer targets for mod
authors](#recipe-transfer-targets-for-mod-authors).

### 📥 Instalar

1. Usa **Horizon Nightly 2026-12-31** (build `b7fad5b`).
2. Descarga `jei_horizon-0.5.4.hmod` desde [Releases](https://github.com/redere1234/jei-horizon/releases).
3. Ponlo en tu carpeta de mods y abre el juego.

### 🛠️ Compilar

```sh
cargo horizon-mod build --wasm
```

### 📜 Cambios

**0.5.4**
- La llama del horno y el tirador de la barra de desplazamiento se dibujan con los sprites del propio juego (`minecraft:container/smoker/lit_progress` y `minecraft:container/stonecutter/scroller`), de la copia del jugador, en vez de con copias incluidas en el mod: se quitaron `flame.png`, `flame_empty.png` y `scrollbar_marker.png`, como pidió el revisor del registro. La llama apagada es la misma llama del juego, tenue.
- Código muerto quitado o dejado solo para los tests: la compilación ya no da avisos. Sin cambios de funciones.

**0.5.3**
- Las recetas de mesa de crafteo se leen por partes en varios ticks (una lectura y luego unas 256 recetas o 4 ms por tick), en vez de decodificarlas todas en un solo tick: con muchos mods eso congelaba el juego al entrar al mundo. Gracias a **@allenplay7** (PR #2).
- El nombre del mod ya no sale dos veces en los tooltips de JEI, y respeta la opción «Nombre del mod en los tooltips»: si la apagas, no aparece.

**0.5.2**
- Para Horizon Nightly 2026-12-31 (`b7fad5b`, Minecraft 26.4.1); antes era para `ee172b7`. Empaquetado con el `cargo-horizon-mod` actual: el `.hmod` lleva su tabla de usos de la API, así `cargo horizon-mod fits` puede decir en qué otras builds funciona. Nuevo:
- La lista de ítems se lee por partes desde que entras al mundo (8 ms por tick, 20 ms por frame si abres el inventario antes), en vez de todo de golpe en el primer frame: con muchos mods esa llamada pasaba de 80 ms y Horizon para un mod a los 100 ms. Gracias a **@igoriv91** (PR #3).
- Comandos `/jei recipe <ítem>`, `/jei uses <ítem>` y `/jei bookmark <ítem>` (p. ej. `minecraft:crafting_table`) para que otros mods (libros de misiones, guías, terminales) abran recetas/usos de JEI o fijen marcadores del jugador que los ejecuta; la vista de recetas se abre sobre cualquier pantalla. Gracias a **@Simopich** (PR #4).

**0.5.1**
- Créditos: el port a Horizon ahora firma como **Dinorap4009** / Hark (autores: mezz, Dinorap4009, Hark). Es la misma persona antes acreditada como «ckris Gamer» (cuenta redere1234).
- `LICENSE`: dice explícitamente que `icon.png` es el logo de JEI, de mezz (MIT).

**0.5.0**
- Para Horizon Nightly 2026-12-24 (`ee172b7`, Minecraft 26.4.1); antes era para la build `c666da0`.
- Teclas de JEI con las reglas del juego (`key_mapping_matches`): las teclas cambiadas en Opciones > Controles (R, U, A, etc.) se reconocen como el juego las define, con sus modificadores.
- Teclas de JEI en botones del ratón: si asignas una acción de JEI (recetas, usos, marcador, transferir…) al botón central o a un botón lateral del ratón, ahora funciona.
- Mando: la lista de ítems, los marcadores, los botones, las ranuras de las recetas y el + se pueden recorrer con la cruceta y pulsar con A; los botones LB/RB cambian de pestaña de categoría.
- Al arrastrar un ingrediente ya no sale el resaltado blanco de vanilla sobre la ranura: solo el verde de JEI cuando soltarlo da el ítem (modo trampa).
- `LICENSE`: nombra `icon.png` (logo de JEI) en la atribución, como pidió el revisor del registro.

**0.4.10**
- Para Horizon Nightly 2026-12-20 (`c666da0`); antes era para la build `7ec3f5b`. Sin cambios de funciones.

**0.4.9**
- Transferencia a menús de otros mods: un mod declara su menú y las categorías que acepta en `assets/<namespace>/jei_horizon/transfer_targets.json`, y JEI muestra el + y manda el ID de la receta (con Shift) por `transfer_recipe_id`. El servidor del mod revisa los ingredientes y llena la cuadrícula.
- Incluye el registro de `ae2:crafting_terminal` (crafteo) para la Terminal de Crafteo ME de AE2 Horizon.

**0.4.8**
- Para Horizon Nightly 2026-12-13 (`7ec3f5b`); antes era para la build `f1bb66f`.
- Quitadas las tablas de datos vanilla copiadas (mezclas de pociones y efectos del estofado sospechoso): el SDK no tiene API para leerlas del juego, así que ya no hay página de pociones (soporte de elaboración) ni subtipos del estofado sospechoso.
- El SDK ya no da portapapeles a los mods Wasm: Ctrl+V en el buscador no pega y «Copiar ID de receta» pone el ID en el chat para copiarlo desde ahí. 57/57 tests pasan.

**0.4.7**
- Para Horizon Nightly 2026-11-22 (`f1bb66f`); antes era para la build `11cd443`.
- Descripción del mod limpia (ya no empieza con «0.4.3:»).
- Tests al día: clic central en modo trampa y la página Item Tags. 58/58 pasan.

Historial anterior en los archivos `README_0.4.x.md`.

### 🙌 Créditos

JEI original de [mezz](https://github.com/mezz/JustEnoughItems) (MIT). Port a Horizon por **Dinorap4009** / Hark.

> Dinorap4009 (antes acreditado como «ckris Gamer») es la misma persona que la cuenta de GitHub [redere1234](https://github.com/redere1234), que mantiene este port.

---

## 🇺🇸 English

A port of **Just Enough Items** (JEI) to Horizon: every item listed next to your inventory, with search, recipes and uses.

### ✨ Features

| Key / action | What it does |
|---|---|
| 🔎 Search | Filter by name, `@mod`, `$tooltip`, `#tag`, with autocomplete |
| **R** | Show recipes |
| **U** | Show uses |
| **A** | Bookmark (with recipe preview) |
| ➡️ Transfer | Moves a recipe's ingredients into the grid |
| ✋ Drag | Drag ingredients into slots |
| 🧪 Cheat mode | Left click = stack, right = one, middle = stack |

Crafting, furnaces, stonecutter, smithing, fuel, composting, anvil, information and **Item Tags** pages. 40+ languages.

### 📥 Install

1. Run **Horizon Nightly 2026-12-31** (build `b7fad5b`).
2. Download `jei_horizon-0.5.4.hmod` from [Releases](https://github.com/redere1234/jei-horizon/releases).
3. Drop it in your mods folder and launch.

### 🛠️ Build

```sh
cargo horizon-mod build --wasm
```

### 📜 Changelog

**0.5.4**
- The furnace flame and the scrollbar marker are drawn from the game's own sprites (`minecraft:container/smoker/lit_progress` and `minecraft:container/stonecutter/scroller`), from the player's copy, instead of copies bundled in the mod: `flame.png`, `flame_empty.png` and `scrollbar_marker.png` are gone, as the registry reviewer asked. The unlit flame is the same game flame, faint.
- Dead code removed or kept for the tests only: the build has no warnings. No feature changes.

**0.5.3**
- Crafting recipes are read in slices across ticks (one read, then about 256 recipes or 4 ms per tick) instead of decoding them all in a single tick: with many mods that froze the game on entering a world. Thanks to **@allenplay7** (PR #2).
- The mod name no longer shows twice in JEI tooltips, and it respects the "Mod name in tooltips" option: turn it off and it's gone.

**0.5.2**
- Built for Horizon Nightly 2026-12-31 (`b7fad5b`, Minecraft 26.4.1); previously for `ee172b7`. Packaged with the current `cargo-horizon-mod`, so the `.hmod` carries its API-uses table and `cargo horizon-mod fits` can tell which other builds it works on. New:
- The item list is read in slices from the moment you enter a world (8 ms per tick, 20 ms per frame if a screen opens first) instead of all at once on the first frame: with many mods that call went past 80 ms, and Horizon stops a mod at 100 ms. Thanks to **@igoriv91** (PR #3).
- `/jei recipe <item>`, `/jei uses <item>` and `/jei bookmark <item>` commands (e.g. `minecraft:crafting_table`) so other mods (quest books, guides, terminals) can open JEI recipes/uses or toggle bookmarks for the player running them; the recipe view opens over any screen. Thanks to **@Simopich** (PR #4).

**0.5.1**
- Credits: the Horizon port is now credited to **Dinorap4009** / Hark (authors: mezz, Dinorap4009, Hark), the same person formerly credited as "ckris Gamer" (account redere1234).
- `LICENSE` states explicitly that `icon.png` is JEI's logo by mezz (MIT).

**0.5.0**
- Built for Horizon Nightly 2026-12-24 (`ee172b7`, Minecraft 26.4.1); previously for build `c666da0`.
- JEI keys follow the game's own rules (`key_mapping_matches`): bindings changed on Options > Controls are matched as the game defines them, modifiers included.
- JEI keys on mouse buttons: bind a JEI action (recipes, uses, bookmark, transfer…) to the middle or a side mouse button and it now works.
- Controller: the item list, bookmarks, buttons, recipe slots and the + are D-pad focus targets that A clicks; the bumpers switch category tabs.
- While dragging an ingredient, vanilla's white slot hover is hidden: only JEI's green highlight shows where a drop gives the item (cheat mode).
- `LICENSE` names `icon.png` (JEI's logo) in the attribution, as the registry reviewer asked.

**0.4.10**
- Built for Horizon Nightly 2026-12-20 (`c666da0`); previously for build `7ec3f5b`. No feature changes.

**0.4.9**
- Recipe transfer into other mods' menus: a mod declares its menu and accepted categories in `assets/<namespace>/jei_horizon/transfer_targets.json`, and JEI shows + and sends the recipe ID (with Shift) through `transfer_recipe_id`. The mod's server checks ingredients and fills the grid.
- Ships a declaration for `ae2:crafting_terminal` (crafting) for AE2 Horizon's ME Crafting Terminal.

**0.4.8**
- Built for Horizon Nightly 2026-12-13 (`7ec3f5b`); previously for build `f1bb66f`.
- Removed the copied vanilla data tables (potion brewing mixes and suspicious stew effects): the SDK has no API to read them from the game, so there is no brewing page and no suspicious stew subtypes anymore.
- The SDK no longer gives Wasm mods a clipboard: Ctrl+V in the search box doesn't paste, and "Copy Recipe ID" puts the id in the chat box to copy from there. 57/57 tests pass.

**0.4.7**
- Built for Horizon Nightly 2026-11-22 (`f1bb66f`); previously for build `11cd443`.
- Clean mod description (no longer starts with "0.4.3:").
- Tests updated for middle-click cheat and the Item Tags page. 58/58 pass.

Earlier history in the `README_0.4.x.md` files.

### 🙌 Credits

Original JEI by [mezz](https://github.com/mezz/JustEnoughItems) (MIT). Horizon port by **Dinorap4009** / Hark.

> Dinorap4009 (formerly credited as "ckris Gamer") is the same person as the GitHub account [redere1234](https://github.com/redere1234), which maintains this port.

---

<p align="center">
  Original JEI by <a href="https://github.com/mezz/JustEnoughItems">mezz</a> (MIT) · Horizon port by <b>Dinorap4009 / Hark</b><br>
  <sub>Not affiliated with mezz or the JEI team.</sub>
</p>

### Recipe transfer targets for mod authors

JEI includes a declaration for `ae2:crafting_terminal` and
`minecraft:crafting`, so it can work immediately with an AE2 Horizon version
whose server implements that menu's transfer handler. JEI does not add that
handler to AE2.

A mod can opt its menus into JEI's server-handled recipe transfer without a JEI
patch. Package a client resource at
`assets/<your-namespace>/jei_horizon/transfer_targets.json` (the namespace
must be declared by a loaded Horizon mod):

```json
{
  "targets": [
    { "menu": "ae2:crafting_terminal", "categories": ["minecraft:crafting"] }
  ]
}
```

Use the **menu type ID** reported by the screen, not the screen or block ID.
Categories are JEI category IDs, not recipe types. Entries from different mod
namespaces are combined, including categories for the same menu. JEI’s bundled declaration is in
`assets/jei_horizon/jei_horizon/transfer_targets.json`; a resource pack can
replace that file if needed. Each file is a
normal client resource: resource packs can override it, and successful resource
reloads refresh the declarations. Invalid JSON and invalid entries are ignored.
Vanilla menu handlers retain precedence; declarations cannot replace them.

For an accepted category JEI shows `+` for real recipes it displays, including
recipe types without a built-in JEI transfer handler. Synthetic display pages
without a real recipe ID are excluded. JEI can only offer recipes and categories
it already displays; this registration does not add new recipe categories. Clicking it sends
the recipe ID and the Shift/max flag through Horizon's `transfer_recipe_id`.
JEI cannot inspect a mod's storage, so it does not disable the button or sort
by craftability based on the player's inventory for these targets. The menu's
**server-side `menu_transfer` handler must validate the open menu, recipe,
category, grid fit, permissions and ingredient availability**, and perform the
transfer, including its own max-transfer behavior. Registration alone does not
implement a handler or synchronize storage; the server must have the appropriate
mod installed. An unhandled or rejected request may do nothing. This mechanism
uses client resources, not server datapacks, and only affects JEI's UI.
