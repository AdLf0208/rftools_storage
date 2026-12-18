# RFTools Storage for Horizon

A clean-room Rust port of **RFTools Storage 1.21-6.0.5** (`McJtyMods/RFToolsStorage`,
MIT) for [Horizon](https://github.com/horizon-rust/horizon) (Minecraft 26.3),
packaged in the SDK layout (`api = "0.2"`): one flat `.hmod` carrying the code in
`src/`, the content in `assets/` and `data/`, built by the launcher against the
game build `horizon-mod.toml` pins.

**The modular storage block.** `rftoolsstorage:modular_storage` stores items with
the jar's own per-tier capacity: a `storage_module0` in its card slot gives **100
slots, one item kind per slot, up to 64 each** (6,400 of a 64-stack item —
`StorageModuleItem.MAXSIZE[0]` and `GlobalStorageItemWrapper.getSlotLimit()`). A
fresh block stores nothing: as upstream's `insertItem`/`extractItem` do, it needs
a module *and* the lock. A right click opens its **menu** — a 10 x 10 grid of the
storage slots, the player's inventory beside it, the card slot that holds the
module and a padlock; the grid takes a stack only while locked and only in a slot
of its own kind. While sneaking, a click is the quick path instead: a module in
hand installs, a held stack inserts, an empty hand seals or gives a stack back.
A broken block's **contents travel on its own item** (`minecraft:block_entity_data`)
with the lock and the module, and come back when it is placed.

**The storage scanner.** `rftoolsstorage:storage_scanner` is the mod's second
machine: a 50,000 FE buffer and `/rftoolsstorage scan <x> <y> <z> [query]`, which
reads the item capability of every inventory in the `pos ± radius` box and answers
one entry a kind (`rftoolsstorage:storage_scanner: minecraft:stone 64 (4800/50000 FE)`).
The optional `query` is the GUI list's **search box** (`getMatcher`): every word
must match — `@modid` as a namespace prefix, anything else a case-insensitive
contains on the item's name — so `scan … @minecraft` lists both kinds while
`scan … dirt` lists only the dirt. A scan costs 100 FE (`rfPerRequest`, filtered
or not); below that it answers `no power`. The radius
is the jar's GUI slider (1..20, default 1) as `/rftoolsstorage radius <x> <y> <z> <n>`.
Its **tick** pushes the stack in its in slot (and the one automation puts in the
auto slot) into the inventories that box finds, a stack a tick for 20 FE
(`rfPerInsert`) — also when none of them takes it, as the jar charges.
`/rftoolsstorage request <x> <y> <z> <item> [n]` pulls a kind out of those
inventories into the player for `rfPerRequest` (a tenth of it for an explicit
count), and `/rftoolsstorage give <x> <y> <z> <item> [single]` hands one item or
a whole stack straight to the player for the **whole** price — the jar's
give-from-screen path, which never uses the out slot. `/rftoolsstorage insert
<x> <y> <z> <item> [n]` is the screen's insert button: it pushes a stack out of
the player's inventory into those inventories and charges one `rfPerInsert`, but
**only when the stack went in whole** — a partial insert is free.

**The scanner's config.** `rftoolsstorage-server.toml` (the pin's
`ConfigKind::Server` file, upstream's `[storagescanner]` section) carries the
three keys this port acts on: `rfPerRequest` (default 100), `rfPerInsert` (20)
and `requestStraightToInventory` (true). The game writes the defaults when the
file is missing and re-reads it when it changes, so an edit reaches the next
command; with the last set to false a request's stack goes to the scanner's out
slot instead of the player. The rest of the jar's options are recorded in
`notes.md` as not carried: the buffer's maximum and receive rate are fixed when
the block registers, the Screen modules are not ported, and the client GUI
options have no GUI here.
`/rftoolsstorage sort <x> <y> <z> <mode>` is the GUI list's order (`Amount+`,
`Amount-`, `Mod`, `Tag`, `Name`; `Tag` orders by each kind's largest tag, the
tag with the most members), saved with the block. `/rftoolsstorage routable <x> <y> <z> <tx> <ty> <tz>
<on|off>` is the list's per-inventory **star**: only a starred inventory is routed
into — the tick, a request, a give or an insert — while `scan` still lists every
inventory in the box. A fresh scanner starts with **nothing** starred (as the jar's
empty `HashSet` does), so star the inventories you want it to use; the set is saved
with the block and survives a relaunch. `/rftoolsstorage export <x> <y> <z>
<current|first>` is the list's **export choice** (`StorageScannerData.exportC`):
`current` pushes the tick's in-slot stack only into the inventory the list's selected
row names — `/rftoolsstorage select <x> <y> <z> <tx> <ty> <tz>` — and a container
that refuses leaves the stack in the slot instead of falling through to the walk,
while `first` (the default) is the starred walk. Both the choice and the selection
are saved with the block; the selection is this port's own key (the jar keeps it in a
transient field), so a relaunch does not silently change where items go.

`/rftoolsstorage contents <x> <y> <z> <tx> <ty> <tz>` is the list's **row contents
view** (`getInventoryForBlock`): it lists that one inventory's contents, whether or
not it is starred. `/rftoolsstorage contents <x> <y> <z> all` is the list's first
line, **All routable**, which lists only the **starred** inventories — the other
half of the star. A listing is **not a request**, so neither form costs FE (the
jar's `getInventoryForBlock` never spends the buffer); a cell the scan did not find —
outside the box, the scanner itself, another scanner or an empty cell — is refused
with `… is not an inventory in the scan box`.

`/rftoolsstorage order <x> <y> <z> <tx> <ty> <tz> <up|top|down|bottom|remove>` is the list's
**ordering buttons** over the scanner's saved inventory list (upstream's `inventories`, saved
in the same `{c: [I; x, y, z]}` shape as the star list). The scan refreshes the list —
still-valid rows keep their saved order, new finds append — and so do a star, a selection and
a move; the tick and the routing walks then follow the saved order without refreshing, so a
`remove`d row stays out until the next scan re-finds it at the end. A move at either end
changes nothing (upstream's buttons clamp there and never wrap), and the order is saved with
the block, so it survives a relaunch.

**The tablet (the scanner's remote screen).** `rftoolsstorage:tablet_scanner` is
the jar's handheld remote. A right click resolves a scanner — the one linked in
the item's `minecraft:custom_data` (`rftoolsstorage.scanner = [x, y, z]`), else the
nearest one in reach — checks the same owner/reach rule a command does, and runs
the **same** scan helper a `/rftoolsstorage scan` runs: one `rfPerRequest`, the
same reply and the same `no power` refusal. It then opens a blockless mod menu
(`PlayerRef::open_mod_menu`, the pin's item-keyed screen surface) whose title is
that reply and whose nine slots show its item rows; the typed menu `extra` carries
the scanner cell, the FE left and the reply. With no scanner in reach the tablet
refuses instead of opening an empty screen. `/rftoolsstorage tablet <x> <y> <z>`
links the held tablet to that scanner, so a right click scans the linked cell
even from far away; a link whose scanner has gone refuses instead of falling
back to another scanner. Linking a second scanner keeps the first in the
tablet's saved link list (`rftoolsstorage.scanners` plus the active index),
and `/rftoolsstorage cycle` (the jar's `IItemCycler` hotbar cycle, `cycle prev`
to go back) walks that list wrapping at both ends, so the next right click
scans the cycled-to scanner. Clicking an item row pulls from the scanner
(a plain click a whole stack at the full price, a shift-click one item at a
tenth). Below the item rows, the menu's second row is the scanner GUI's
storage list: a star slot for All routable and one slot a shown inventory
(its block stack, first eight in walk order); clicking a list slot lists
that row's contents for free (the sentinel lists only the starred
inventories) and shows them in the item rows, and an item-row click then
pulls from the selected inventory alone instead of the starred walk.

**The storage's crafting grid.** The jar's side panel (`CraftingGridInventory`,
`GuiCraftingGrid`) is a nine-cell recipe **memory** — its ghost cells hold items and
never take them — plus four craft buttons (`1`, `4`, `8`, `*`) that craft out of the
player's inventory and then the **locked** storage's contents, handing the result
straight to the player. The pin has no ghost slot kind (a mod menu declares slots,
data slots and take-only `results`, and nothing tells a mod that a result was
taken), so the memory is the block's saved `grid` key and the buttons are
`/rftoolsstorage craft <x> <y> <z> <1|4|8|stack>`;
`/rftoolsstorage grid <x> <y> <z>` reads the pattern and what the recipe table makes
of it, `grid … <cell 1..9> <item>` fills a cell (a cell is only editable while the
storage is locked, as the jar's ghost cells are) and `grid … clear` empties them. A
batch the sources cannot cover takes nothing and answers what is missing per cell.

The side panel's **six saved recipes** (`CraftingGrid.recipes`, `storeRecipe`/`selectRecipe`) are
the block's `recipes` key: `save <x> <y> <z> <1..6>` overwrites one slot with the current nine
cells and derived output, `load <x> <y> <z> <1..6>` copies a saved recipe back into the live
pattern (an empty slot refuses and leaves the pattern alone), and `recipes <x> <y> <z>` lists
the six results. As with the pattern's cells, a slot is writable only while the storage is
locked. The visual ghost panel itself is not ported — the pin has no ghost slot kind.

## Commands

| Command | What it does |
|---|---|
| `/rftoolsstorage info <x> <y> <z>` | a storage's readout: `stored/capacity item state` |
| `/rftoolsstorage lock <x> <y> <z>` | toggles a storage's lock (the GUI's padlock) |
| `/rftoolsstorage scan <x> <y> <z> [query]` | what the inventories in the scanner's box hold (the search box's filter when a query is given), and the FE left |
| `/rftoolsstorage radius <x> <y> <z> <n>` | sets the scanner's radius (1..20) |
| `/rftoolsstorage sort <x> <y> <z> <mode>` | the scan list's order: `Amount+`, `Amount-`, `Mod`, `Tag` (by each kind's largest tag), `Name`, saved with the block |
| `/rftoolsstorage routable <x> <y> <z> <tx> <ty> <tz> <on\|off>` | stars (or un-stars) an inventory in the box: only starred inventories are routed into |
| `/rftoolsstorage export <x> <y> <z> <current\|first>` | the list's export choice: `current` exports only into the selected inventory (refusing, not falling through), `first` is the starred walk; saved with the block |
| `/rftoolsstorage select <x> <y> <z> <tx> <ty> <tz>` | the list's selected row, which `export … current` exports into; saved with the block |
| `/rftoolsstorage order <x> <y> <z> <tx> <ty> <tz> <up\|top\|down\|bottom\|remove>` | reorders the scanner's saved inventory list (the GUI's U/T/D/B/R buttons); every walk follows it, saved with the block |
| `/rftoolsstorage contents <x> <y> <z> <tx> <ty> <tz>` | one list row's contents — that inventory, starred or not; free (a listing is not a request) |
| `/rftoolsstorage contents <x> <y> <z> all` | the list's "All routable" row: only the **starred** inventories' contents; free |
| `/rftoolsstorage request <x> <y> <z> <item> [n]` | pulls a kind out of the scanned inventories into the player (a tenth price for an explicit count) |
| `/rftoolsstorage give <x> <y> <z> <item> [single]` | hands a whole stack (or one item with `single`) straight to the player for the full price; no out slot |
| `/rftoolsstorage insert <x> <y> <z> <item> [n]` | pushes the player's stack (or `n` of it) into the scanned inventories; one `rfPerInsert`, charged only when the stack emptied |
| `/rftoolsstorage grid <x> <y> <z>` | the storage's crafting pattern and what the recipe table makes of it |
| `/rftoolsstorage grid <x> <y> <z> <cell 1..9> <item>` | fills a pattern cell (the jar's ghost cells; locked storage only; `minecraft:air` empties one) |
| `/rftoolsstorage grid <x> <y> <z> clear` | empties the whole pattern |
| `/rftoolsstorage craft <x> <y> <z> <1\|4\|8\|stack>` | the GUI's four craft buttons: crafts the pattern out of the player's inventory and then the locked storage, handing the result over |
| `/rftoolsstorage recipes <x> <y> <z>` | the side panel's six saved recipe slots and what each makes |
| `/rftoolsstorage save <x> <y> <z> <slot 1..6>` | stores the current pattern over that slot (the jar's `Store` button); locked storage only |
| `/rftoolsstorage load <x> <y> <z> <slot 1..6>` | copies a saved recipe's nine cells back into the live pattern (double-clicking a list row); an empty slot refuses |
| `/rftoolsstorage tablet <x> <y> <z>` | links the held tablet to that scanner (appended to its link list and made active) |
| `/rftoolsstorage cycle [prev]` | the tablet hotbar cycle: walks the held tablet's linked scanners forward (`prev` back), wrapping at both ends |
| `/rftoolsstorage compact <x> <y> <z>` | the modular storage GUI's compact button: a locked storage lifts every stack and re-inserts them, merging equal stacks; an unlocked one refuses and changes nothing |
| `/rftoolsstorage dump <cell 1..28> <item>` | one ghost cell of the held dump module (the jar's 28 shown stacks; `minecraft:air` clears) |
| `/rftoolsstorage dump tag <on\|off>` | the held dump module's matching-tag switch: shown stacks also match on a common item tag |
| `/rftoolsstorage dump` | the dump module's button: pushes every shown stack from the player's inventory into the linked scanner's routable inventories, one `rfPerInsert` per stack that emptied |

They need an operator or a player within 8 blocks of the block — except a
**scanner**, which belongs to the player who placed it (an operator may always
drive it; a scanner placed by anything but a player — by `setblock`, a piston,
or before owners were recorded in 0.2.16 — is ownerless and only an operator
may drive it). The scanner's walks also check every **cell** they touch: an
inventory is read, pulled from or pushed into only when the caller may act at
it (`Player.mayUseItemAt`: a spectator or an adventure player without a
matching `can_place_on` is refused), when the caller is authorized for that
target (an operator, or standing within 8 blocks of the cell itself), and when
it carries no vanilla **lock** — a locked container opens only for a matching
item in hand, which a remote machine cannot present, so it is skipped, listed
nowhere and never routed into. A delivery that fails (a refused give, a
refused out-slot write, a walk whose stack cannot be built) puts every item
back and charges no FE, and a player request receives exactly what was pulled
from the inventories — never the out slot's own contents.

## What is not ported

The crafting manager (a WIP in the jar itself), the storage scanner's GUI **list
widget** (its search is carried as `scan`'s query, its sort as `sort`, its
per-inventory star as `routable`, its export choice as `export`/`select`, its
per-row contents as `contents` and its ordering buttons as `order` over the
saved inventory list; compact, cycle and visible size are not — slice 22
derived that none of the three is a scanner control) and the
out slot's fill for the
no-player fallback, the XNet access settings (per-path input/output permissions), the storage control screen module (the give path's own
caller; its behaviour is carried as `/rftoolsstorage give`),
the claimed-land check as upstream asks it
(`canEntityDestroy` with a fake player: the pin has no claim query — the scan is
guarded by the scanner's owner and by the cell's own `mayUseItemAt`/vanilla lock
instead, which is all the pin exposes), storage tiers 2-4, the remote module and block, the
type/filter/control modules and the Screen block the dump module installs in (its link, ghost
list, tag switch and dump button are carried as the held-item `dump` commands above), the tablet's linked-block GUI list and menu-slot
clicks (the tablet itself is carried as a remote scan screen), and the crafting
grid's **visual ghost panel**
(the pattern, its four craft buttons and its six saved recipes are carried as data and
commands; the pin has no ghost slot kind, so there is no panel to show them in), the
comparator
output, the compat layers (JEI, TOP, XNet, RFToolsUtility), the `list`/`restore`
commands and the config. The fill-level overlay (`amount`, `type`) is declared and
carried but never written — exactly as in 1.21.1, where `getRenderLevel()` is a
commented `// @todo 1.14` stub. The `storage_scanner` recipe needs
`rftoolsbase:machine_frame` and RFToolsBase is not in this build. Full list and the
reasons: [`notes.md`](notes.md) and [`FINDINGS.md`](FINDINGS.md).

## Building

The package pins Horizon (the SDK nightly)
`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` and horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` in [`horizon-mod.toml`](horizon-mod.toml);
the old `.hnmod` pin (`1d63e0a5…` / `5a64af93…`) is retired with the format.

```sh
cd ports/rftoolsstorage
cargo test                                    # the pure rules: 90 runtime tests + 11 glue tests (101)
cargo clippy --all-targets -- -D warnings
rustfmt --edition 2024 --check src/lib.rs src/support.rs src/runtime.rs
cargo horizon-mod check                       # the SDK gate: format, manifest, code, API usage
rm -f Cargo.lock                              # never pack a lock (notes.md, trap 3)
cargo horizon-mod build                       # -> target/horizon-mod/rftoolsstorage.hmod
cargo horizon-mod check rftoolsstorage.hmod    # validates the delivered file
cargo horizon-mod fits rftoolsstorage.hmod --build nightly
```

`.horizon/sdk/` is fetched per clone and never packed. Run the cargo steps through
the campaign's build-slot runner (see `../_shared/build-slots-usage.md`).

The in-game legs need a **launcher-built** game carrying the package
(`horizon-launcher native-build ports/rftoolsstorage --instance <i> --trust-native-code`),
then `GAME=<that horizon-client> tools/e2e.sh`. The scenario has its
counterfactual (`COUNTERFACTUAL=1`, a vanilla barrel) and its selftest
(`SELFTEST=1`, `REQUEST_SELFTEST=1`, `GIVE_SELFTEST=1`, `INSERT_SELFTEST=1`,
`SCAN_SELFTEST=1`, `SORT_SELFTEST=1`, `ROUTABLE_SELFTEST=1`,
`EXPORT_SELFTEST=1`, `CONTENTS_SELFTEST=1` and `CRAFT_SELFTEST=1`, must fail).

Evidence and the exact commands: [`VALIDATION.md`](VALIDATION.md).

## Layout

```
horizon-mod.toml        the only manifest: id, version 0.2.29, api "0.2", side "both",
                        capabilities, [native] game/horizon/mixins
Cargo.toml              one crate; horizon-mod-api from .horizon/sdk
src/lib.rs              the one #[mod_api::horizon_mod] impl Hooks (register, right_click_block,
                        block_drops, register_commands, run_mod_command, player_container_open)
src/runtime.rs          the pure rules (the storage's, the menu's, the carried payload's, the
                        scanner's and the crafting pattern's, with their tests)
src/support.rs          the game glue: the block-entity Parts, the container, the menu, the
                        click, the carried payload and the commands (readout, scan, contents,
                        radius, sort, routable, export, select, request, give, insert, grid, craft)
assets/rftoolsstorage/  blockstates, models, textures and lang, carried from the jar
data/rftoolsstorage/    the block and item declarations, the creative tab, loot tables, recipes, tags
data/minecraft/         the pickaxe/iron-tool tags the blocks join
rftoolsstorage.hmod     the deliverable: one file, code and content together
LICENSE                 the upstream MIT notice (Copyright (c) 2019 McJtyMods)
LICENSE-NOTICE.md       provenance, including the RFToolsBase casing textures
```

## Licence

MIT, upstream's own. This port is **local-only** until the maintainer approves
publishing (the campaign's ARCHITECTURE.md §8); it carries the upstream
copyright and permission notice in every artifact.
