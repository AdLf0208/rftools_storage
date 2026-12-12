# RFTools Storage → Horizon

Ported from **RFTools Storage 1.21-6.0.5** (`McJtyMods/RFToolsStorage`, **MIT**),
Minecraft Java 1.21.1 NeoForge. The jar is
`ports/_shared/licence-cache/rftoolsstorage-1.21-6.0.5.jar` (301 entries); the
behaviour was read from branch `1.21_neo` at commit
`fc1b18a7f070d0030671e1db1d3aab90699fd160` (`gradle.properties`
`version=1.21-6.0.5`, the jar's own version) — analysis only, this is a
clean-room Rust rewrite. Everything cited, and the brief-versus-artefact
differences, are in [`FINDINGS.md`](FINDINGS.md).

**Licence: MIT → rank 0 (permissive).** Local-only until the maintainer approves
publishing (ARCHITECTURE.md §8); the port carries the upstream MIT notice in
[`LICENSE`](LICENSE) and its provenance in [`LICENSE-NOTICE.md`](LICENSE-NOTICE.md).

**Format: the SDK package (2026-11-18), version 0.2.27.** One flat `.hmod` —
`horizon-mod.toml` + `Cargo.toml` + `src/` + `assets/` + `data/` — built by the
launcher against SDK nightly **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** with
horizon-mixins **`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (see
[`## Migration to the SDK format`](#migration-to-the-sdk-format--version-020) and
[`## Slice 2`](#slice-2--the-storages-menu-version-022),
[`## Slice 3`](#slice-3--the-module-s-card-slot-version-023),
[`## Slice 4`](#slice-4--the-contents-travel-on-the-item-version-024),
[`## Slice 5`](#slice-5--the-storage-scanner-version-025),
[`## Slice 6`](#slice-6--the-scanners-item-slots-and-the-inject-tick-version-026),
[`## Slice 7`](#slice-7--the-scanners-request-path-version-027),
[`## Slice 8`](#slice-8--the-scanners-give-from-screen-path-version-028),
[`## Slice 9`](#slice-9--the-scanners-insert-from-screen-path-version-029),
[`## Slice 10`](#slice-10--the-scans-search-filter-version-0210),
[`## Slice 11`](#slice-11--the-scanner-lists-sort-choice-version-0211),
[`## Slice 12`](#slice-12--the-scanners-routable-star-list-version-0212),
[`## Slice 13`](#slice-13--the-scanners-export-choice-version-0213),
[`## Slice 14`](#slice-14--the-lists-row-contents-view-version-0214),
[`## Slice 15`](#slice-15--the-crafting-grids-pattern-and-craft-from-storage-version-0215),
[`## Slice 16`](#slice-16--the-access-fix-authorization-on-the-scanned-inventories-version-0216),
[`## Slice 17`](#slice-17--the-six-saved-recipes-version-0217),
[`## Slice 18`](#slice-18--the-handheld-tablet-version-0218),
[`## Slice 19`](#slice-19--the-ownerless-and-target-authorization-fix-version-0219),
[`## Slice 20`](#slice-20--the-tablets-linked-block-readback-version-0220),
[`## Slice 21`](#slice-21--the-tablet-hotbar-cycle-version-0221),
[`## Slice 22`](#slice-22--the-scanner-gui-list-controls-re-derived-no-version-change),
[`## Slice 23`](#slice-23--the-scanner-lists-ordering-controls-version-0222),
[`## Slice 24`](#slice-24--the-modular-storages-compact-version-0223),
[`## Slice 25`](#slice-25--the-storage-tiers-2--4-and-the-remote-module-re-derived-no-version-change),
[`## Slice 26`](#slice-26--the-dump-module-version-0224),
[`## Slice 27`](#slice-27--the-tag-scan-sort-version-0225),
[`## Slice 28`](#slice-28--the-tablets-screen-clicks-version-0226),
[`## Slice 29`](#slice-29--the-tablets-storage-list-version-0227)).
The retired `.hnmod` container pinned Horizon `1d63e0a5…` / mixins `5a64af93…`;
`src/runtime.rs` was byte-identical to the retired
`mixins/rftoolsstorage/runtime.rs` until the 2026-11-18 review fixes gave it the
reach rule, and slice 2 added the menu's two rules.

Status: **ported-partial** — slice 1 (the modular storage block with a tier-1
storage module), slice 2 (its **menu**: a 100-slot grid opened by a right click,
its slot rules and the padlock), slice 3 (the menu's **card slot**, where the
module itself lives, so it can be taken back out), slice 4 (**a broken block's
contents travel on its own item**, with the lock and the module, and come back on
placement), slice 5 (the **storage scanner**: its block, its block entity, its
50,000 FE buffer and the inventory scan behind `/rftoolsstorage scan`), slice 6
(the scanner's **item slots and inject tick**: the GUI's in slot, the automation
slot and the out slot, and the tick that pushes the first two into the scanned
inventories for `rfPerInsert` each) and slice 7 (the scanner's **request path**:
`/rftoolsstorage request <pos> <item> [<count>]` pulls a kind out of the scanned
inventories, prices it as the GUI does and gives it to the player, or leaves it in
the out slot when there is no player to give it to) and slice 8 (the scanner's
**give-from-screen path**: `/rftoolsstorage give <pos> <item> [single]` hands one
item or a whole stack straight to the player for the full `rfPerRequest`, with no
out slot at all) and slice 9 (the scanner's **insert-from-screen path**:
`/rftoolsstorage insert <pos> <item> [count]` pushes a stack out of the player's
inventory into the scanned inventories and charges one `rfPerInsert`, but only when
the stack went in whole) and slice 10 (the scan's **search filter**: the GUI list's
search box as `scan`'s optional term — every word a case-insensitive name contains
or `@modid` a namespace prefix) and slice 11 (the scan list's **sort choice**:
`/rftoolsstorage sort <pos> <mode>` sets the GUI list's order — `Amount+`, `Amount-`,
`Mod`, `Tag` (slice 27) or `Name`, saved with the block so it survives a relaunch; slice 11
left `Tag` as `blocked(no item-tag enumeration)` at its pin, re-derived at `11cd443` in slice 27) and slice 12 (the scanner's **routable star
list**: `/rftoolsstorage routable <pos> <target> <on|off>` saves the GUI's
per-inventory star, and only a starred inventory is routed into while the scan
still lists every inventory in the box; a fresh scanner starts with nothing
starred, exactly as upstream's empty `HashSet` does) and slice 13 (the scanner's
**export choice**: `/rftoolsstorage export <pos> <current|first>` sets the GUI's
"Export to current container" choice — `StorageScannerData.exportC` — so the
tick's GUI-slot stack goes only into the inventory the list's selected row names
(`/rftoolsstorage select <pos> <target>`), and refuses rather than falling
through to the starred walk; the mode is saved under upstream's `exportc` key,
and the selection — upstream's transient `lastSelectedInventory` — is saved too,
so a relaunch does not silently change where items go) and slice 14 (the scanner
list's **row contents view**: `/rftoolsstorage contents <pos> <target|all>` lists
one row's inventory — starred or not — while `all`, the list's first "All routable"
line, lists only the **starred** inventories, and neither costs FE because a
listing is not a request) and slice 15 (the storage's **crafting grid**: the jar's
nine-cell ghost pattern as the block's saved `grid` key (`/rftoolsstorage grid`),
matched by the game's recipe table and crafted out of the player's inventory and then
the locked storage by the GUI's four buttons (`/rftoolsstorage craft <1|4|8|stack>`))
are implemented and
verified in a launcher-built game at the pin (the legs are listed per slice
below; `ports/_shared/evidence/rftoolsstorage-e2e/`), and slice 16 is the
**reviewer's blocked finding** fixed: the scanner belongs to its placer, every
cell a walk touches must be one the caller may act at and must carry no vanilla
lock, and a delivery that fails keeps its items and its FE (see
[`## Slice 16`](#slice-16--the-access-fix-authorization-on-the-scanned-inventories-version-0216)),
and slice 17 adds the **six saved recipes** of the crafting grid's side panel as the
block's `recipes` key, read and written by `/rftoolsstorage recipes|save|load` (the
visual ghost panel stays out — see
[`## Slice 17`](#slice-17--the-six-saved-recipes-version-0217)).
Slice 20 adds the **tablet's linked-block readback**: `/rftoolsstorage
tablet <pos>` writes the link into the held tablet's `custom_data`, a right
click far from the scanner scans the linked cell for one `rfPerRequest`, and
a stale link (the linked scanner gone) refuses with no scan and no fallback
(see [`## Slice 20`](#slice-20--the-tablets-linked-block-readback-version-0220)),
and slice 23 adds the scanner list's **ordering controls**:
`/rftoolsstorage order <pos> <target> <up|top|down|bottom|remove>` over the
scanner's saved `inventories` list — a refresh on the list-surface commands
keeps still-valid rows in their saved order and appends new finds, every
walk (the tick, request, give, insert, contents) follows that order, and the
order survives a relaunch (see
[`## Slice 23`](#slice-23--the-scanner-lists-ordering-controls-version-0222)),
and slice 24 adds the **modular storage's compact**: `/rftoolsstorage compact
<pos>` lifts a locked storage's stacks and re-inserts them first-fit,
merging equal stacks into fewer fuller slots (see
[`## Slice 24`](#slice-24--the-modular-storages-compact-version-0223)).
The gap list below is the rest of the mod.

## Class + tier and the approach

- **Class:** `content`; **tier:** `machines` (`ports/ledger.csv`,
  `ports/_shared/source-map/atm10-sources.csv`).
- **Approach** (`horizon/docs/modpacks.md`, "What packs need, and what runs
  today"): a **machines** shape — a block entity with a container and its
  rules — plus the carried block, items, models and data. Not a data-only block
  (it stores items) and nothing here is `deep` (no entity, renderer or new
  vanilla hook).
- **Carry-over vs agent port:** the blockstate, the 21 block models, the front
  and overlay textures, the module texture, the item/block models, the lang
  lines, the loot table and the two recipes are carried from the jar; the three
  machine casing textures come from RFToolsBase 1.21-6.0.11 (MIT, same author)
  so the block renders without that mod. The storage rules, the block entity,
  the container, the interaction, the readout and the tests are the agent port.
- **Parents:** `rftoolsbase` (a required dependency upstream, and ours:
  `ports/rftoolsbase`, `ported-partial`) and `mcjtylib` (a library, mapped, not
  ported). The port's Rust calls neither: it only needs RFToolsBase for the
  `rftoolsbase:machine_frame` ingredient of one recipe (recorded as a gap).

## What the slice does

- **The block.** `rftoolsstorage:modular_storage`, on the **`minecraft:end_rod`**
  template (the vanilla six-way `facing` the jar's blockstate rotates the main
  model by, with no tick, no redstone and no block entity of its own), full-cube
  shapes, hardness 2.0 / blast resistance 2.0 / correct tool / metal sound
  (McJtyLib's `defaultProperties()`, the same numbers the campaign measured for
  `rftoolsbase:machine_infuser`), and the jar's own three state properties:
  `facing` (6), `type` (3) and `amount` (18).
- **The storage.** A storage module in the block's slot sets the capacity:
  `StorageModuleItem.MAXSIZE = {100, 200, 300, 500, 0, 0, -1}` **slots**, each
  holding one item kind up to `GlobalStorageItemWrapper.getSlotLimit()` = 64
  (and never more than the item's own stack size). Tier 1 (`storage_module0`,
  the only one carried) is **100 slots = 6,400 items of a 64-stack item**. One
  kind per slot, `ItemStack` components included; inserted in slot order, the
  way `ItemHandlerHelper.insertItem` walks them.
- **The lock.** Upstream's `insertItem`/`extractItem` both start with
  `if (!isLocked()) return …`, and the module slot's `mayPlace` is
  `if (isLocked()) return false`: a fresh block stores nothing, and only a
  locked one with a module does. Both states are the block entity's saved
  compound, so they survive a relaunch.
- **The container.** `native_block_entity_container` (API 16) declares all 100
  slots on every face, inputs and outputs, so hoppers move items both ways and a
  broken block spills its contents (`PreRemove::Contents` for a mod container).
- **The player surface.** Slice 1's substitute is gone: a plain right click now
  opens the storage's **menu** (slice 2 below). A **sneak** click keeps the quick
  path — a storage module in hand installs it, a held stack inserts as much as
  fits, an empty hand **seals** an unlocked block or **withdraws** a stack from a
  locked one — and every gesture answers on the action bar with
  `stored/capacity item`. `/rftoolsstorage lock <x> <y> <z>` is the same padlock
  from chat (how a player unlocks to swap the module), and
  `/rftoolsstorage info <x> <y> <z>` is the readout the harness reads.

## Deliberate deviations

1. **The storage is the block entity's own slots**, not upstream's world-level
   `StorageHolder` map keyed by the module item's UUID. The observable behaviour
   of this slice is the same (contents survive a relaunch and outlive a module
   swap) and it needs no world file; the difference is that one module item
   cannot serve two blocks at once, which upstream's UUID model allows.
2. **The menu is a slot grid, not upstream's scrollable item list.** Slice 2
   gives the block its own menu — the 100 storage slots in a 10 x 10 grid, the
   player's inventory beside it and the padlock on the panel — but the list
   widget's search, sort, compact, cycle and visible-size controls are not there:
   the pin's screen is a fixed slot layout, and those controls are the next
   slice's rules. A plain right click opens it; the quick gestures (module in
   hand installs, a held stack inserts, an empty hand seals or gives a stack
   back) are still there but **behind sneak**, as `functionalstorage`'s
   sneak-click is. The padlock button is the GUI's own lock.
3. **The `type`/`amount` overlays are declared but never written.** Upstream
   1.21.1 declares them and ships 19 overlay models but never sets either
   (`getRenderLevel()` is a commented-out `// @todo 1.14` stub), so the fill
   bar never shows. The port keeps the states and the models (the jar's
   blockstate must bind) and leaves them at their defaults, `none`/`none`.
   Restoring the 1.12 formula would be inventing a mechanic; it is a gap, not a
   defect fixed.
4. **The container declares the tier-1 slot count** (100). The pin declares a
   block's container once per block, not per instance, so tiers 2-4 (200/300/500
   slots) cannot be wired through the container path — and a menu type holds at
   most 256 slots, so tiers 2 and 3 would not fit beside the player's 36 either.
   The runtime carries the whole table and its tests.
   **Re-derived at `11cd443` (slice 25): both limits stand.** `Registrar::
   block_container(&BlockKey, ModContainer)` is keyed by the block alone and
   the ticking table reads that per-block declaration (at most 256 slots);
   a menu type declares 1..256 own slots (then the player's 36) and names
   the one menu its container opens. No surface in `surface.json` varies a
   container or menu per block entity/module — `can_place_item` and
   `menu_slot_rules` gate admission only. Tier 2's 201 own slots would fit
   the 256 count but only by declaring 201 for the tier-1 block too (a
   lookalike beside it); tiers 3/4 exceed the cap outright, and saved
   `Items` slot numbers are a byte below 256. The tier recipes name the
   foreign `mcjtylib:copy_components` serializer, which the pin's
   `recipe_type` leaves unread (our-namespace `CraftingRecipeKind`
   registration exists but cannot carry inert tier items). See Slice 25.
5. ~~A break spills the contents as loose drops instead of carrying them in the
   item.~~ **Fixed in slice 4** (0.2.4): a player's break that drops the block moves
   the container's stacks aside before the removal and puts them on the block's own
   item as `minecraft:block_entity_data`; a level-side break (piston, water,
   explosion, `/setblock … destroy`) still spills them, as vanilla does when its block
   entity gets no say. See [`## Slice 4`](#slice-4--the-contents-travel-on-the-item-version-024).
6. The `facing` comes from the template's rule (the face you click) rather than
   McJtyLib's "face the placer": the port does not inject `state_for_placement`,
   so the front is the clicked face. The block accepts a click on any face.
7. **The card slot's rule cannot be per-slot** (slice 3): the engine consults the
   card slot's `menu_slot_rules` answer while it plans a click on **another** slot,
   and a refusal there blocks that click (measured: with the card's rule strict, a
   click on a locked storage's grid was refused). So the card slot answers "a
   storage module, or anything once it holds one" — `runtime::card_accepts` — and
   only an *empty* card slot says "module only". Upstream says "module only" and
   "nothing while locked"; the two cases the port differs in are ones the engine's
   own slot caps already cover (a second module cannot stack) or that cannot arise
   (a locked storage always holds its module, because taking it out is what leaves
   the storage unlocked).
8. **A non-module in the card slot sets no capacity**, and a module is what makes
   the storage work: put a stone there and the readout is `0/0 empty no module`;
   the stone is an ordinary item slot's, returned by a click. Upstream refuses the
   stone at `mayPlace` time; see deviation 7 for why the port cannot.
9. **The block's lock byte outlives the module.** A storage whose card slot is
   emptied reads "no module" and takes a module (the pin has no `may_pickup` rule,
   so the module's own removal cannot be refused while locked); the byte stays
   where it is, so the lock returns with the module. A module-less storage is never
   *shown* locked and never guards anything (`Storage::accepts` needs the module).
10. **A refused click in the card slot can show on the client until the menu is
    opened again.** The engine's client-side prediction applies a click on the card
    slot without asking the mod's rule, and a server refusal sends no correction,
    so `ctl screen` (and a player's own screen) shows the stack there until the
    next menu open re-syncs it. The server never takes it: `/rftoolsstorage info`
    and the reopened grid are the truth, and the e2e asserts both. Grid slots do
    not do this (their refusals are predicted).
11. **The scanner's selected inventory is saved with the block** (slice 13).
    Upstream's `lastSelectedInventory` is a transient field: nothing saves it, so a
    relaunch makes a `current`-export scanner fall back to its (empty) selection and
    a player's items would silently go nowhere — or, under the walk, somewhere else.
    This port writes the cell into the scanner's compound under `selected` (one
    `{c: [I; x, y, z]}` compound, the shape a `routable` entry has), so the mode and
    the selection both survive a relaunch. `export first` is the way back to the walk
    (upstream's "All routable" list row, which sets the `(-1, -1, -1)` sentinel), so no
    "clear the selection" form is needed. The selection's *contents view* **is** carried
    (slice 14, `/rftoolsstorage contents <pos> <target|all>`); what `scan` still does
    is list the whole box, slice 5's deviation 1, and it stays that way so the priced
    readout and the free row view are two different surfaces.
12. **The crafting pattern is a saved key and a command, not a visible ghost panel**
    (slice 15). The pin has no ghost slot kind — a mod menu declares slots, data slots
    and take-only `results`, `ModContainer` has no slot kinds, `menu_slot_rules` only
    answers `may_place`/`max_stack` on a **real** backing slot, and a mod's
    `screen_draw` sees only `data: &[i32]` — so the jar's nine memory cells and its
    output cell have no on-screen form. They are the block's saved `grid` list
    (upstream's own key), read and written by `/rftoolsstorage grid`, with the output
    derived through `LevelRef::recipe_for`; the four buttons are
    `/rftoolsstorage craft <1|4|8|stack>`. The mechanic is upstream's; the surface is
    this port's command convention, as every scanner GUI control is.
13. **A pattern cell is paid with its own stack, not the recipe's tag** (slice 15).
    A cell names an item (and its components) and a batch needs `sets` of exactly that
    stack, so a pattern of `oak_planks` cannot be paid with `birch_planks` although the
    stick recipe's `#planks` ingredient would accept them. Upstream tests the
    ingredient; `RecipeMatch` carries the output and the remainders, not the per-cell
    ingredients, so the tag path would need a second `recipes_of_type` pass. The
    exact-item rule is what the player sees in the memory, and it is recorded rather
    than guessed at.
14. **The player's inventory is a source without its armour slots** (slice 15).
    Upstream's `new InvWrapper(player.getInventory())` walks all 41 slots, so its craft
    can take a player's boots off; this port's source is the main inventory (0–35) and
    the off hand (40). A library default, not a defect the jar means, so it is recorded
    rather than "fixed" in the jar's terms.

## Upstream defects fixed

- **`GuiStorageScanner.findLargestTag` returns the first tag, not the
  largest** (slice 27). At `fc1b18a7` the loop's `break`
  (`GuiStorageScanner.java:415`) sits inside `if (size > s)`, and `s` starts
  at `-1`, so the first tag of `TagTools.getTags(item)` — a `HashSet`
  (`Collectors.toSet()`), unspecified order — always wins and the size
  comparison is dead code after it. The older branch's same function has no
  `break` and computes the true maximum, and `SortingMode.TAG`'s tooltip
  says "Sort by most common tag": this port fixes the `break` (largest =
  most members, strict `>` first maximum) instead of reproducing an
  arbitrary-tag order. Evidence: `tagsort-11cd443/verify-first.log`; the
  in-game rig includes `minecraft:iron_pickaxe`, whose first-by-name tag
  (`breaks_decorated_pots`, 37) differs from its largest
  (`enchantable/vanishing`, 92), so the game leg distinguishes the fix from
  the shipped loop. Worth an upstream report if asked; none filed.

The other two candidates were checked and left alone, on purpose:

- the **dead fill overlay** (§3 above) is a commented `@todo 1.14` deferral, not
  a broken behaviour, so it is a deviation/gap;
- `ModularStorageContainer.clicked` carries a `// @todo 1.14` for the module
  copy, and `cycle()`/`getRenderLevel()` are stubs — all deferred features of
  the GUI this slice does not carry.

## Gaps (the rest of the mod)

- `crafting_manager` (the jar's own lang calls it "WIP! … not functional yet") and
  the **storage scanner's remaining half**: the GUI list widget's **compact, cycle
  and visible-size controls** — re-derived in slice 22 as
  `blocked(no list widget)` (none of the three is a `GuiStorageScanner` control:
  compact is the modular storage's merge op, its cycle is a commented-out stub,
  and visible-size is the client-only `wideview` layout toggle; the scanner list's
  real remaining controls, the up/top/down/bottom/remove ordering over a saved
  `inventories` list, are slice 23, carried as `/rftoolsstorage order`) (its **search** is slice 10, carried as `scan`'s
  optional query, its **sort** is slice 11, carried as `sort`'s saved mode and
  `scan`'s order, and its **routable star list** is slice 12, carried as
  `/rftoolsstorage routable <pos> <target> <on|off>` — the set is saved and filters
  every routing walk, while the scan still lists every inventory; its **export
  choice** is slice 13, carried as `export`'s saved mode and `select`'s saved cell,
  and its per-row contents view is slice 14, carried as `contents <pos> <target|all>`
  — one row's inventory, or the starred ones for the list's "All routable" line,
  for free), the XNet access settings (slice 12 carries the star
  list but not `InventoryAccessSettings`' per-inventory input/output permissions,
  which need the XNet side), and the claimed-land check
  (`scannerNoRestrictions`; `can_entity_destroy` is a cancellable game event at the
  pin, not a query a mod can ask for a fake player — `blocked(no permission query)`.
  Slice 16 fixes the reported hole with what the pin does expose: the scanner's
  placer is its owner, and a cell must pass `Player.mayUseItemAt` and carry no
  vanilla lock). The **request path** is slice 7, the
  give-from-screen path is slice 8, the insert-from-screen path is slice 9, the
  search filter is slice 10, the sort is slice 11 and the star list is slice 12;
  `Tag` sorting is slice 27 (re-derived at `11cd443`: `Tags::item_tags`/`items`/`name`).
- Storage tiers 2-4 (`storage_module1..3`) and the remote module
  (`storage_module6`, "DO NOT USE" in the jar's lang): **re-derived at
  `11cd443` in slice 25** — `blocked(container per block)` (tier 2's 201
  slots fit the 256 count only as a per-block declaration, which would
  falsify tier 1), `blocked(256-slot menu/container cap)` for tiers 3/4,
  `blocked(mcjtylib:copy_components recipe serializer)` for their jar
  recipes (foreign namespace, unread at the pin), and
  `blocked(no remote module link)` for `storage_module6` (no recipe, no
  remote-storage block id, no pin link surface). The remote storage block
  likewise stays out. See Slice 25.
- The type modules (`generic`/`oredict`), the filter module and the
  storage control module. (The **dump module** is slice 26: item, recipe,
  link, ghost list, tag switch and dump button carried; the Screen block it
  installs in upstream stays `blocked(no Screen module block)` — Slice 26.) The **tablet's remote scan screen** is slice 18 (the item opens
  a real menu with the paid scan reply in its title and rows) and its **linked-block
  readback** is slice 20 (`/rftoolsstorage tablet <pos>` writes the link; a far right
  click scans the linked cell once, a stale link refuses); what stays out is its own
  GUI list, its `IItemCycler` hotbar list and menu-slot clicks. (The **crafting grid** is slice 15: its
  nine-cell pattern, its readback and the four craft buttons are carried as `grid`
  and `craft`; what stays out is the jar's **six saved recipes** —
  `CraftingGrid`'s `store`/`select` list, memory with no consumer here — and the
  visual ghost panel, which the pin cannot express: no ghost slot kind exists, so
  there is no slot an item could be *shown* in without being stored. See slice 15's
  dev. 1.)
- The GUI's **list controls** (compact, cycle, visible-size — slice 22's
  `blocked(no list widget)`; its search is slice 10, its sort is slice 11 and
  its ordering slice 23, all carried) and the **two card slots beside the module's** (the type module is `@todo 1.14` upstream,
  and the filter slot takes RFToolsBase's `FilterModuleItem`, which this port does
  not have), the module tooltip, JEI/TOP/XNet/RFToolsUtility compat, the
  `/rftoolsstorage list|restore` commands and the config. (The padlock and the
  storage grid are slice 2; the **module slot** is slice 3. `list`/`restore` are
  keyed by upstream's world-level `StorageHolder` UUID map, which this port
  replaced — deviation 1 — so they have nothing to list.)
- The `rftoolsbase:machine_frame` ingredient and `rftoolsbase`'s casing textures
  in the model chain (the port copied the textures into its own namespace, so
  only the recipe needs RFToolsBase installed).

## Hook table

The SDK form (this package) — one `impl Hooks` and one `BlockEntityPart`; the
retired helper files and their mapping are in
[`## Migration to the SDK format`](#migration-to-the-sdk-format--version-020).

| Hook (SDK 0.2) | What it does |
|---|---|
| `register` → `Registrar` | declares the block-entity type `rftoolsstorage:storage_block_entity` over the block, attaches its `BlockEntityPart`, declares the menu's `MenuPart`, and declares the block's container (100 slots, every face, inputs and outputs) with its menu; **also** the scanner's type `rftoolsstorage:storage_scanner_block_entity` with its Part and `block_energy` (50,000 FE, 500 a move, no external drain) — and the scanner's saved `inventories` list (slice 23, upstream's key and `{c: [I; x, y, z]}` shape, absent until a refresh materialises it) |
| `BlockEntityPart::block_entity` | gives `rftoolsstorage:modular_storage` a block entity with empty saved data (the module tier and the lock live in its compound; `Items` are the container's), and `rftoolsstorage:storage_scanner` one whose compound holds `energy`, `radius`, the list's `sortMode` and the `routable` star list (slice 12: one `{c: [I; x, y, z]}` compound a starred cell, upstream's shape; the key is absent until the first star); the storage's compound also carries the crafting pattern under `grid` (slice 15: nine stacks, cell 1 the top left, the output not saved) |
| `right_click_block` (cancel) | install / insert / seal / withdraw, and the action-bar readout |
| `register_commands` | `/rftoolsstorage info <pos>`, `lock <pos>`, `compact <pos>` (`block_pos`), `scan <pos> [query]`, `contents <pos> <target>` and `contents <pos> all` (two usages: a row's cell, and the list's "All routable" line as a literal), `radius <pos> <radius>`, `sort <pos> <mode>`, `routable <pos> <target> <on\|off>` (`block_pos`, `block_pos`, `word`), `export <pos> <current\|first>` (`block_pos`, `word`), `select <pos> <target>` (`block_pos`, `block_pos`), `order <pos> <target> <mode>` (`block_pos`, `block_pos`, `word`), `request <pos> <item> [<count>]` (`block_pos`, `item`, `integer`), `give <pos> <item> [single]` (`block_pos`, `item`, `word`) `insert <pos> <item> [<count>]` (`block_pos`, `item`, `integer`), `grid <pos>` / `grid <pos> clear` / `grid <pos> <cell> <item>` (three usages: the readback, the literal `clear`, and `integer` + `item`) and `craft <pos> <1\|4\|8\|stack>` (`block_pos`, `word`), `tablet <pos>` (`block_pos`) |
| `run_mod_command` | their answers (the scan costs `rfPerRequest`; its optional `query` is the GUI list's search box — every word a case-insensitive name contains or `@modid` a namespace prefix, `getMatcher`; the radius is the GUI slider's 1..20; the request prices an explicit count at a tenth of `rfPerRequest`, checks the out slot and the buffer, pulls from the scanned inventories and gives the stack to the player, or leaves it in the out slot when there is no player; the give prices one item or a stack at the whole `rfPerRequest`, has **no** out slot, and pulls straight into the player in one transaction; the insert pushes the player's stack out, pricing the walk at one `rfPerInsert` and charging it **only when the stack emptied**; `routable` is the GUI's per-inventory star, saved under upstream's `routable` key — it starts empty, and only a starred cell is routed into; `contents` is the list's row contents view, `getInventoryForBlock`'s single-row branch for a cell and its `(-1, -1, -1)` "All routable" branch for `all` — the starred rows — over the saved sort, and **free**: a listing is not a request, so it never reads or spends the buffer; `grid` is the jar's ghost crafting pattern, saved under upstream's `grid` key and read back with the result `LevelRef::recipe_for` makes of it, its cells only writable while locked; `craft` is `StorageCraftingTools.craftItems` — the batch's count maths, the engine's recipe match, the player's inventory then the locked storage as sources (`InventoriesItemSource`'s order), every take and the give in one transaction, and a short cell refusing the whole batch with what is missing; `tablet` writes the scanner cell into the held tablet's `minecraft:custom_data` (`rftoolsstorage.scanner`, the shape `tablet_link` reads) after the dispatcher's `may_touch` gate at that cell, refusing a non-scanner cell or a held non-tablet) |
| `block_entity_ticks` / `block_entity_tick` (BlockEntityPart) | the scanner ticks: the GUI input, then the automation input, each an `rfPerInsert` attempt into the **starred** scanned inventories (slice 6; the star filter is slice 12; the GUI slot's **export choice** is slice 13 — `current` sends it only into the selected inventory and does not fall through, `first` is the walk) |
| `Registrar::block_container` | the scanner's three slots (`SLOT_IN` 0, `SLOT_OUT` 1, `SLOT_IN_AUTO` 2): automation inserts into the auto slot only, every slot extractable, no menu |
| `screen` / `screen_draw` / `screen_click` (BlockEntityPart, API 19/20) | the menu's 366 x 210 layout, the title, the inventory label and the padlock; a press on the padlock's rectangle answers button 0 |
| `menu_button` (BlockEntityPart, API 20) | the padlock: flip the lock of a storage that has a module, answer on the action bar, push the state into the menu's data slot |
| `menu_slot_rules` (MenuPart, API 130) | a grid slot takes a stack only while locked, and only when it is empty or holds that same kind; the card slot takes a storage module (and, once it holds one, anything — deviation 7) |
| `player_container_open` (API 152) | our menu's open fills the data slot with the block's real lock state (data slots are not saved) |
| `PlayerRef::open_menu` | the plain click opens the menu itself: the block's `end_rod` template has no use of its own, so the mod asks for it as `BlockMenuProvider` would |
| ~~`server_tick`~~ | **retired**: it existed only to resend a LAN guest's inventory after the old `native_give_stack`, which bypassed the inventory sync. `PlayerRef::give_stack` is `/give` with the vanilla sync, so the workaround (and its `Mutex` state) is gone, not a gap |

## Upstream source files read

`ModularStorageBlock.java`, `ModularStorageTileEntity.java`,
`ModularStorageContainer.java`, `ModularAmountOverlay.java`,
`ModularTypeModule.java`, `StorageModuleItem.java`, `StorageModuleData.java`,
`ModularStorageData.java`, `ModularStorageModule.java`,
`storage/GlobalStorageItemWrapper.java`, `storage/StorageEntry.java`,
`storage/StorageInfo.java`, `setup/Registration.java`, `setup/ModSetup.java`.
Slice 5: `modules/scanner/blocks/StorageScannerTileEntity.java` (the scan walk
`findInventories`/`inRange`, `countItems`, the energy fields),
`blocks/StorageScannerBlock.java`, `modules/scanner/StorageScannerConfiguration.java`
(`scannerMaxRF` 50,000, `scannerRFPerTick` 500, `rfPerRequest` 100, `rfPerInsert` 20,
`scannerNoRestrictions`), `modules/scanner/data/StorageScannerData.java` (radius 1,
`SortingMode.NAME`), `modules/scanner/StorageScannerModule.java`, and
`modules/scanner/client/GuiStorageScanner.java` (the radius slider 1..20).
Slice 6: the same `StorageScannerTileEntity.java` (`tickServer`, `injectStackInternal`,
`getInputMatcher`, `isInputFromAuto`, `isRoutable`, the `routable` set),
`blocks/StorageScannerContainer.java` (`SLOT_IN`/`SLOT_OUT`/`SLOT_IN_AUTO`, `SLOTS`),
`client/GuiStorageScanner.java` (the star toggle that fills `routable`), and
**McJtyLib** `1.21_neo` @ `ef393e608eebc188a6e1decbf110506a55cc0725`
(`container/GenericItemHandler.java`: the `Builder.insertable`/`extractable` defaults the
container's policy is read from — a library read, not a port).
Slice 8: `StorageScannerTileEntity.java` again (`giveToPlayerFromScreen`, `giveItemToPlayer`,
`giveToPlayer`, `isItemEqual`, `isOutputFromScreen`, `findInventories`' own-cell/other-scanner
filter), `modules/scanner/items/StorageControlScreenModule.java` (the click that calls it, with
`player.isShiftKeyDown()` as `single`) and `GuiStorageScanner.java`'s `requestItem` (the sibling
path, for contrast). The clone (`/tmp/opencode/rftoolsstorage-up`, never in the tree) was deleted
after these findings were recorded.
Slice 7: the same `StorageScannerTileEntity.java` (`requestStack`, `requestStackFromInv`,
`requestItem`, `giveToPlayerFromScreen`, the `isOutputFromGui`/`isRoutable` filters, the
out-slot guard and `requestStraightToInventory`), `PacketRequestItem.java` (the GUI's click
sends `amount` 1 with shift and -1 without), `GuiStorageScanner.java` (`requestItem`) and
`StorageScannerConfiguration.java` (`requestStraightToInventory` default **true**).
Slice 9: `StorageScannerTileEntity.java` again (`injectStackFromScreen`,
`checkForRoutableInventories`, `isInputFromScreen`, `findInventories`' item-capability
filter, `injectStackInternal`) and `StorageControlScreenModule.java`'s `mouseClick` (the
insert button hands `player.getItemInHand(MAIN_HAND)` over, and "insert all" loops the
inventory slots; each call writes the remainder back into that slot).
The clones (`ports/_shared/upstream/rftoolsstorage`, `…/mcjtylib`) were deleted after
these findings were recorded; slice 9's four files were read from the repository's raw
URLs at the same commit into `/tmp/opencode` and deleted after the findings were recorded.
Slice 10: `StorageScannerTileEntity.java` again (`getMatcher`, `makeSearchPredicate`,
`performSearch`) and `GuiStorageScanner.java` (`startSearch`, the search field's caller and
the client-side filter), read from the repository's raw URLs at the same commit into
`/tmp/opencode` and deleted after the findings were recorded.
Slice 11: the same `StorageScannerTileEntity.java` (`getSortMode`/`setSortMode`),
`SortingMode.java`, `StorageScannerData.java` (`DEFAULT.sortingMode`) and
`GuiStorageScanner.java` (`updateContentsList`, the comparators), read from the raw URLs
into `/tmp/opencode` and deleted after the findings were recorded.
Slice 12: `StorageScannerTileEntity.java` again (`routable`'s field, `isRoutable`,
`toggleRoutable`, the `isRoutable` filters in `injectStackInternal`/`requestItem`/
`checkForRoutableInventories`/`countItems`, and `saveAdditional`/`loadAdditional`),
`modules/scanner/tools/InventoryAccessSettings.java` (the XNet half, read to separate it
from the star), `GuiStorageScanner.java` (`addStorageLine`'s "Routable: Yes/No" choice and
the "All routable inventories" label), and **McJtyLib** `1.21_neo` @
`ef393e608eebc188a6e1decbf110506a55cc0725` `varia/BlockPosTools.java` (the `c` int-array
entry shape). Read from the raw URLs into `/tmp/opencode` and deleted after the findings
were recorded.
Slice 14: the same `StorageScannerTileEntity.java` (`getInventoryForBlock`'s two
branches and `lastSelectedInventory`, `addItemsFromInventory`/`addItemStack`'s
same-item-and-components merge, `countItems(…, starred)`'s `isRoutable` filter,
`findInventories`' row test — in range, not a `StorageScannerTileEntity`, an item
capability — and `isValid`), and `client/GuiStorageScanner.java`
(`updateContentsList`'s sort and search over whichever row is shown). Read with a
shallow clone into `/tmp/opencode/rfsprobe` at `fc1b18a7`, deleted after the
findings were recorded.
Slice 13: `StorageScannerTileEntity.java` again (`exportC`'s field and accessors,
`injectStackInternal`'s `toSelected` branch and its `return`, `tickServer`,
`getInventoryForBlock`, `lastSelectedInventory`, `getInputMatcher`/`isInputFromGui`),
`data/StorageScannerData.java` (the `exportc` codec key and `DEFAULT`),
`client/GuiStorageScanner.java` (`exportToStarred`'s two choices and their tooltips,
`getSelectedContainerPos`'s `(-1, -1, -1)` "All routable" row, `getInventoryOnServer`)
and `modules/scanner/tools/InventoryAccessSettings.java` (the XNet tests, read to confirm
they are true without XNet). Read from the raw URLs into `/tmp/opencode` and deleted
after the findings were recorded.
Slice 23: `StorageScannerTileEntity.java` again (`moveUp`/`moveTop`/`moveDown`/
`moveBottom`/`removeInventory` :619-690, `findInventories` :704-766 and its
`inventoryAddNew`/`inRange`, the saved `inventories` load/save :1181-1216, the
`scanner.up/top/down/bottom/remove` commands :1264-1278, and every walk that
streams the list), `client/GuiStorageScanner.java` (the U/T/D/B/R buttons
:131-135 and the `selected - 1` handlers :291-323) and
`network/PacketGetInventoryInfo.java` (the only `findInventories` caller,
`doscan`). Read with a shallow clone into `/tmp/opencode/rfsorder-up` at
`fc1b18a7`, deleted after the findings were recorded; jar class-string
cross-check in `scannerorder-11cd443/verify-first.log`.
Slice 15: `modules/modularstorage/blocks/ModularStorageContainer.java` (the
`.box(ghost(), CONTAINER_GRID, …)` / `.range(ghostOut(), …)` declaration and the
ghost slots' locked-only `mayPickup`/`mayPlace`/`set`), `craftinggrid/CraftingGridInventory.java`
(ten stacks, the slot limit 0 and `isItemValid` false), `craftinggrid/CraftingGrid.java`
(the `grid` + six recipes NBT shape, `selectRecipe`), `craftinggrid/GuiCraftingGrid.java`
(the side panel: the `1`/`4`/`8`/`*` buttons, Store and the recipe list, the client-side
`testRecipe`), `craftinggrid/StorageCraftingTools.java` (`craftItems`' count maths,
`testAndConsumeCraftingItems`, `findMatchingItems`/`undo`, `tryRecipe`'s missing report),
`craftinggrid/{IItemSource,InventoriesItemSource}.java` (the ordered, per-slot source),
`craftinggrid/RFCraftingRecipe.java` (`getCachedRecipe` → `RecipeManager.getRecipeFor`)
and `modules/modularstorage/blocks/ModularStorageTileEntity.java` (`craft()`'s
`InventoriesItemSource().add(new InvWrapper(player.getInventory())).add(items.get())`,
`saveAdditional`/`loadAdditional`'s `grid`, `collectImplicitComponents`' lock + cards).
Read from the repository's raw URLs into `/tmp/opencode/rfsg` and deleted after the
findings were recorded.

## Migration to the SDK format — version 0.2.0

Horizon's mod-API merge (#16941, launcher ≥ 0.2.70) **retired `.hnmod`**; the
registry closed the 0.1.0 submission (#909) for it on 2026-11-18. This port is
now **one flat `.hmod`**: `horizon-mod.toml` + `Cargo.toml` + `src/` + `assets/`
+ `data/`, built by the launcher against the build `[native]` pins. The recipe
followed is `ports/imfast/notes.md` → `## Migration to the SDK format`; the
closest shape reference (block entity + container + commands) is
`ports/refinedstorage/notes.md` → its migration section.

- **SDK:** nightly `0b14f8acfd97fa2c750e42795249dcc981178ca4` (2026-11-18),
  mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, `cargo-horizon-mod` from
  `horizon-rust/horizon@main`, launcher 0.2.78. `.horizon/sdk/` is fetched per
  clone (byte-identical to `ports/_shared/sdk/0b14f8a/`) and never packed.
- **Class + tier unchanged:** `content` / `machines` (`ports/ledger.csv`,
  `horizon/docs/modpacks.md`). This migration changes the package format, not the
  slice: the block, the rules, the carried content and the gaps are the same.
- **`src/runtime.rs` is the retired `mixins/rftoolsstorage/runtime.rs`, byte for
  byte** (SHA-256 `01691fc18bd4…8615f4`, 13 tests), including the copy inside the
  built package — the campaign's rule made literal: only the glue, manifest and
  packaging were rewritten.

### File map

| retired `.hnmod` layout (0.1.0) | flat SDK package (0.2.0) |
|---|---|
| `mixins/rftoolsstorage/runtime.rs` | `src/runtime.rs` (byte-identical, `pub mod runtime;` so its items are not `dead_code`) |
| `mixins/rftoolsstorage/support.rs` (injected module) | `src/support.rs` (ordinary module) |
| `mixins/rftoolsstorage/{block_entity,block_entity_container,right_click_block,server_tick,register_commands,perform_command}.rs` (one helper per injection) | `register` + the `BlockEntityPart` + `Hooks` methods in `src/lib.rs`/`src/support.rs` (table below) |
| `mixins/rftoolsstorage/embedded_content.rs` + `data/rftoolsstorage-content.hmod` (the AE2 write-out trick) | **gone**: one package holds code and content together |
| `mixins/rftoolsstorage/horizon-mixin.toml` (7 injections, 2 modules) | no plan: `horizon-mod.toml` + the one `impl Hooks` |
| `mixins/rftoolsstorage/data/`, `content/horizon-mod.toml`, `content/rftoolsstorage.hmod` | root `horizon-mod.toml` + `assets/` + `data/` + one `rftoolsstorage.hmod` |
| `rftoolsstorage.hnmod` (29,549 B) | `rftoolsstorage.hmod` (45,351 B) — the only deliverable |
| `compatibility.json`, `rust-toolchain.toml`, `tools/{horizon.py,package.py,package.sh}`, old `Cargo.toml`/`Cargo.lock` | not part of the format; removed. Every retired file is preserved in `ports/_shared/evidence/rftoolsstorage/retired-hnmod-0.1.0/` |

**Kept:** `tools/e2e.sh` (the scenario and its assertions are format-independent;
the launch line is adapted, see gap 1), `notes.md`, `FINDINGS.md`, `VALIDATION.md`,
`LICENSE`, `LICENSE-NOTICE.md`.

### Helper → hook table (the whole glue, mapped)

| Old helper (old pin) | New form (SDK 0.2) | Verdict |
|---|---|---|
| `block_entity.rs` — `block_entity` (15) | `BlockEntityPart::block_entity(&self, LevelSide, &mut BlockEntityEvent) -> Option<Compound>` on the one Part | **kept** (returns the empty saved data) |
| `block_entity_container.rs` — `block_entity_container` (16) | **no hook at this pin**: `Registrar::block_container(&BlockKey, ModContainer)` in `register` (100 slots, six faces, inputs, outputs, no menu) | **kept, moved to registration** |
| `right_click_block.rs` — `right_click_block` (21), bindings `game`/`pos`/`face`/`canceled` | `Hooks::right_click_block(HostSide<'_>, &mut RightClickBlockEvent) -> Flow`; the block, position, hand and stack are `event.click` (`pos`, `hand`, `stack`, `player`), and the click is consumed with `*event.cancellation_result = InteractionResult::Success` + `Flow::Cancel` on the client's copy and on the server's (only the server writes) | **kept** |
| `server_tick.rs` — `server_tick` (8/21) + `support: Mutex<State>` | **retired by the API**: `PlayerRef::give_stack` is `/give` (it syncs the inventory itself), so no deferred guest sync is needed | **retired, not faked** |
| `register_commands.rs` — `register_commands` (8) | `Hooks::register_commands(&mut dyn ServerHost, &mut RegisterCommandsEvent)` pushes `Command`s | **kept** (typed `<pos:block_pos>`) |
| `perform_command.rs` — `perform_command` (8), words split by hand | `Hooks::run_mod_command(&mut dyn ServerHost, &mut RunModCommandEvent) -> Flow`; `event.command.argument("pos")` is `CommandArgumentValue::BlockPos` | **kept** (typed argument, no parsing) |
| `embedded_content.rs` + `content_root` HEAD injection | — | **retired by the format** (one package holds both halves) |
| `support.rs`: `read_storage`/`write_storage`/`mutate`/`read_at`/`kind_of`/`take_from_hand`/readout | `src/support.rs`, same functions over `Host`/`ServerHost`/`BlockEntityRef` instead of `Game` | **kept** |
| `support.rs`: `game.native_with_mod_block_entity`, `game.world.block_entities` | `host.block_entity(level, pos)` → `BlockEntityRef::{data, item_slot, merge_data, set_item_slot, set_changed}`, the writes inside `host.transaction` | **kept** |
| `support.rs`: `game.native_action_bar`/`native_feedback`/`native_give_stack`/`held`/`items().get` | `PlayerRef::{action_bar, give_stack, selected_slot}`, `Commands::feedback`, `event.click.stack`, `ItemsHost::max_stack_size` | **kept** |
| `support.rs`: `kind_of` (`"{item}\|{damage}\|{extra:?}"`) | same identity from `ItemKey::id(host)`, `ItemStack::damage()`, `ItemStack::components().as_nbt()` | **kept** |

`uses.json` in the package is the honest summary: **244 API items** — 6 hooks
(`block_entity`, `register_commands`, `right_click_block`, `run_mod_command`, plus
the groups the `#[horizon_part]` macro derives: `blocks`, `command`), 5 Part
kinds, 1 capability, 21 traits, 83 methods (`BlockEntityRef::{data, item_slot,
merge_data, set_item_slot, set_changed}`, `PlayerRef::{action_bar, give_stack,
selected_slot}`, `ItemsHost::max_stack_size`, `Registrar::{block_key,
block_entity_type, block_entity_part, block_container}` …).

### Manifests

- `horizon-mod.toml` — `id = "rftoolsstorage"` (the namespace), `version =
  "0.2.0"` (a **new** version: the form refuses a duplicate while an older
  version's PR is open), `api = "0.2"` (exact), `side = "both"` (an integrated
  server belongs to the client installation, so single player and a LAN host need
  it), `capabilities = ["registries"]` (the one shared value; the block, the
  module item, the tab and the recipes are content), `[native]` `game = "26.3"`,
  `horizon = "0b14f8a…"`, `mixins = "e59da909…"`, plus `license`, `homepage`,
  `issues`.
- `Cargo.toml` — one crate; `horizon-mod-api` **and** `horizon-core` from
  `.horizon/sdk/` (the API re-exports `Compound`/`Tag` but not `JavaString`, and a
  saved compound's key is a `JavaString`). Cargo's name/version are not the mod's
  identity.

### Build, check, package

`build-slot.sh` is still used as the **lease** (the campaign's hard rule), but its
step names speak the retired tool, so the SDK tool runs inside the lease rather
than through a staged ladder — no staging, no staged tree, no `--target-dir`:

```sh
BUILD_LOCAL=1 ports/tools/build-slot.sh run --job sdk-rfs --port ports/rftoolsstorage \
    --step check -- bash -c 'cd ports/rftoolsstorage && cargo horizon-mod check'
cd ports/rftoolsstorage
cargo test && cargo clippy --all-targets -- -D warnings
rustfmt --edition 2024 --check src/lib.rs src/support.rs src/runtime.rs
rm -f Cargo.lock && cargo horizon-mod build        # -> target/horizon-mod/rftoolsstorage.hmod
cp target/horizon-mod/rftoolsstorage.hmod ./rftoolsstorage.hmod
cargo horizon-mod check rftoolsstorage.hmod        # the registry's own check of the delivered file
cargo horizon-mod fits rftoolsstorage.hmod --build nightly
```

Measured: `14 passed` (13 runtime + 1 glue), clippy 0 warnings, `rustfmt` clean,
`cargo horizon-mod check` **EXIT 0** (*"RFTools Storage uses 244 items of the API
… Made for 0b14f8a."*), package **45,351 B**, SHA-256
`d3f57e1e2b7b728e6dedaacc2729704f107f54f106f1fcfbcb3b0ea62d65e1de`, **57
entries** (48 content files + `horizon-mod.toml`, `Cargo.toml`, `src/lib.rs`,
`src/runtime.rs`, `src/support.rs`, `uses.json`, `LICENSE`, `LICENSE-NOTICE.md`,
`README.md`), no `Cargo.lock` packed; a second build is byte-identical;
`check rftoolsstorage.hmod` **EXIT 0**; `fits --build nightly` → *"0b14f8a made
for"*, **EXIT 0**. Evidence: `ports/_shared/evidence/rftoolsstorage/sdk-*.log`.

### Gaps (this migration)

1. **The in-game e2e has not run at this pin.** This machine has no
   `horizon-launcher` (`which horizon-launcher` is empty), so nothing can build a
   game carrying the package and the scenario cannot execute. `tools/e2e.sh` is
   adapted (shared `horizon-ctl`, no `--dev-mod`, `GAME` from a launcher build)
   and is the first thing the next machine with a launcher does. The behaviour
   claims above stay the ones the 0.1.0 run measured, and `src/runtime.rs` — the
   rules behind them — is byte-identical.
2. **`ports/tools/upstream_ready.py rftoolsstorage` still reports `blocked`**
   because it checks the retired layout (`content/*.hmod`, `*.hnmod`,
   `compatibility.json`). It is a campaign tool, outside this port's write
   ownership; the SDK gate it should ask is `cargo horizon-mod check` plus
   `fits` (both green here).
3. **`block_entity_container` has no hook equivalent.** The container is a
   registration-time declaration, and the explicit "declare 100 slots per block"
   limit is unchanged (deviation 4): a per-instance container (the 200/300/500
   tiers) still has no path at this pin.
4. **A no-module block entity carries `module = -1`** in its saved compound,
   because `merge_data` sets a key but cannot remove one. It is internal: every
   value outside `0..=3` reads as "no module", no command or readout shows it, and
   the lock byte round-trips as before.
5. **The block's own use stays skipped, on both sides.** `Flow::Cancel` alone
   answers the click with the default `cancellation_result = Pass`, and `Pass`
   goes on to the held item's own use — a block in hand would have been placed
   behind the insert. The port sets `InteractionResult::Success` before cancelling
   (the click is the storage's, as the old `*canceled = true` made it), and it
   does so on the client's copy of the click too, while only the server writes.
   That is the SDK's shape of the old hook, not a deviation; it is recorded
   because getting it wrong is silent until an item with a use is in hand.

### Traps the next port must know

1. **A leftover old path refuses the package.** Delete/move `mixins/`, the
   `.hnmod`, `compatibility.json`, `rust-toolchain.toml` and the old
   `tools/{horizon,package}.py` *before* the first build, and copy `runtime.rs`
   to `src/` first (then `cmp` it).
2. **`cargo horizon-mod check` (no file) is the SDK gate here** — it compiled the
   crate, printed the 244-item usage summary and exited 0. The imfast trap about
   wasm was a tool bug, gone in this `cargo-horizon-mod`.
3. **A packed `Cargo.lock` changes the artifact and the hash.** `cargo
   test`/`clippy` write one; `rm -f Cargo.lock` immediately before every
   `horizon-mod build`, and keep `/Cargo.lock` in `.gitignore`. (Measured
   elsewhere: 7,570 B → 23,133 B for imfast.)
4. **`cargo fmt --all` reformats `.horizon/sdk`.** Use `rustfmt --edition 2024
   --check src/lib.rs src/support.rs src/runtime.rs`; never "fix" the fetched SDK.
5. **`runtime.rs` as a module.** `pub mod runtime;` — a private `mod runtime;`
   turns every `pub` item into `dead_code`, and adding an attribute to the file
   would break the byte-identical rule.
6. **`BlockEntityRef` writes are not the tick's view.** `data()` is the saved
   compound *without* `Items`; the slots are read one by one with `item_slot()`
   and written with `set_item_slot(host, tx, …)` inside `host.transaction`. The
   raw item write is silent — call `set_changed()` after it (merge_data already
   marks changed when the module/lock moved).
7. **`Flow::Cancel` is not "handled" by default.** The cancellation answers with
   `cancellation_result`, whose default is `Pass` — the block's use is skipped
   but the *item's* use still runs, so a block in hand is placed behind the
   interaction. Set `InteractionResult::Success` (or `Fail`) as well; do it on
   the client's copy of the click too, so the client does not predict the item
   use the server refuses (`extradisks`, `enderstorage` and `tiab` do the same).
8. **`right_click_block` fires on both sides and once per hand.** Guard the world
   writes with `HostSide::Server` and the gesture with `event.click.hand ==
   Hand::Main`, and read the block through the side's own host
   (`is_storage(&**host, pos)`) — a `match` that moves the `&mut dyn` out of
   `HostSide` cannot be reused, so take `&HostSide` and deref.
9. **`Host` methods are flat, not area accessors.** It is
   `host.max_stack_size(item)`, not `host.items().max_stack_size(item)`;
   `JavaString` needs the extra `horizon-core` dependency (`horizon-mod-api`
   re-exports `Compound`/`Tag`, not the key type).
10. **The block check is a `BlockKey` comparison.** A `BlockKey` cannot be built
   from a string without a host, so keep it in a `OnceLock` set in `register` and
   compare handles; `register` takes `&self`, so it cannot live in a `Mod` field.
11. **One Part per block-entity type.** The Part is attached to the declared type,
   not the block, and `BlockEntityPart` needs the empty `BlockPart` impl beside it.
12. **`ModContainer`/`Screen` literals should end with `..Default::default()`**:
    `check` prints a compatibility note when they are built field by field.
13. **`.horizon/sdk` is 21 MB and gitignored.** Copy it from a migrated port
    (`ports/refinedstorage/.horizon/sdk`, byte-identical by hash) instead of
    waiting for a fetch; never pack it.
14. **The delivered `.hmod` lives in the port root**, not `target/`. The build is
    deterministic (fixed zip mtimes), so the SHA-256 is stable across rebuilds.

### Changelog for the resubmission (supersedes #909)

> Supersedes #909, closed on 2026-11-18 because Horizon retired `.hnmod`
> (#17992). Changes: one flat SDK package (`api = "0.2"`, `[native]` pinned to
> `0b14f8a` / `e59da90`, version **0.2.0**); the retired plan/helpers are rewritten
> as `impl mod_api::Hooks` methods against typed hosts and events — 9 old glue
> pieces mapped: 8 kept (`block_entity` as a `BlockEntityPart`, the container moved
> to a registration-time `block_container`, `right_click_block`,
> `register_commands`, `perform_command` → typed `run_mod_command`, and the
> support helpers), 1 retired by the API (`server_tick`'s guest-inventory resync,
> now `/give` semantics), 0 faked; content and code are one package (the AE2
> embedded-content trick is gone); `src/runtime.rs` and its 13 tests unchanged,
> plus 1 glue test for the readout; `cargo horizon-mod check`/`build`/`fits` all
> exit 0, package 45,351 B, SHA-256 `d3f57e1e…`; the in-game e2e is adapted but
> **not yet run** on a launcher-built game (no `horizon-launcher` on the build
> machine).

## Slice 2 — the storage's menu (version 0.2.2)

The jar's GUI, as far as the pin expresses it: `ModularStorageContainer`'s grid and
its padlock, not its list widget.

- **The menu.** `data/rftoolsstorage/horizon/menu/modular_storage.json` declares the menu type
  `rftoolsstorage:modular_storage` (100 slots, 1 data slot, no `results`); the block's
  container names it, and the click opens it with `PlayerRef::open_menu` — the `end_rod`
  template has no use of its own, so nothing else would open it. The panel is 366 x 210: the
  100 slots in a 10 x 10 grid on the left, the player's inventory to its right, the title, the
  inventory label and a 46 x 16 padlock at the top left. It is under a double chest's 222 px,
  the tallest screen the smallest vanilla GUI (240 px) holds; the pin's screen layout is fixed
  when the menu opens, so a scroll could not move a slot — a grid is what fits.
- **The grid's rule** is upstream's `Slot.mayPlace`: `if (!isLocked()) return false;` then
  `getItemHandler().isItemValid(...)` — nothing while unlocked, and a slot is empty or already
  holds that kind (`runtime::slot_accepts`, pinned by a test). The engine's own stack limit
  (the item's size, never past 64 through the engine's 1..99 clamp) is the per-slot cap.
- **The padlock** is upstream's `lockButton`: `screen_click` on its rectangle answers button 0,
  `menu_button` flips the lock of a storage that has a module (`runtime::lock_press`), answers
  on the action bar, and pushes the state into the menu's one data slot so the button redraws;
  `player_container_open` fills that slot from the block when the menu opens (data slots are
  not saved).
- **The quick gestures stay**, behind sneak: the module install, the whole-stack insert and the
  seal/withdraw click are unchanged code, and the old e2e's assertions for them still hold.

### Red → green (the menu's rules)

The two rules were written first and stubbed (`slot_accepts` answered `false`, `lock_press`
always `NoModule`), and the suite was run **before** implementing them
(`ports/_shared/evidence/rftoolsstorage/slice2-red.log`, `TEST_EXIT:101`):

```
test runtime::tests::the_grid_takes_a_stack_only_when_locked_and_in_a_slot_of_its_own ... FAILED
test runtime::tests::the_padlock_needs_a_module_and_then_flips_the_lock ... FAILED
...
thread 'runtime::tests::the_grid_takes_a_stack_only_when_locked_and_in_a_slot_of_its_own' panicked at src/runtime.rs:560:9:
a locked, empty slot takes a stack
thread 'runtime::tests::the_padlock_needs_a_module_and_then_flips_the_lock' panicked at src/runtime.rs:584:9:
assertion `left == right` failed
  left: NoModule
 right: Locked
test result: FAILED. 15 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out
```

Implemented, then **17 passed, 0 failed** (`sdk-test.log`).

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built package | `e2e-menu.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-menu-control.log` | **PASS** + `EXIT:0` — `{"error":"unknown item rftoolsstorage:modular_storage"}` |
| counterfactual (a vanilla barrel in the same rig) | `e2e-menu-counterfactual.log` | **PASS** + `EXIT:0` — a 27-slot chest menu whose slot takes the stack the storage refuses |
| `SELFTEST=1` (asserts a 27-slot menu on the storage) | `e2e-menu-selftest.log` | **FAIL** + `EXIT:1` — *"the storage's menu shows 100 slots, not 27: the grid assertion is alive"* |

What `e2e-menu.log` asserts, in order: the block places; a fresh block reads `0/0 empty no
module`; **a plain click opens a 100-slot menu** (panel origin from `ctl ui`); with no module
the grid leaves slot 300 empty and the sneak gesture says `no storage module`; a module
installs on a sneak click (`0/6400 empty unlocked`); **unlocked, the grid still refuses**
(`slot 300: '0'`); the **padlock press** locks it (`0/6400 empty locked`); a locked storage
stores the stack clicked into slot 300 (`64/6400`); **dirt is refused by the stone's slot and
takes slot 399 — the grid's last one**; a click on slot 300 gives the stack back (`64/6400`);
`/rftoolsstorage lock` unlocks and re-locks; the harness fills 99 slots to `6400/6400` and a
further click moves nothing; **one stack withdrawn through the grid** (`6400 -> 6336`) is
taken back by the sneak gesture (`6400`); a relaunch keeps `6400`, `locked` and the reopened
grid's slot 300; **the carried `storage_module0` recipe crafts in a real crafting table** (the
result is the module ×1, in the inventory) while **a stick in the iron's cell and a stone block
where `rftoolsbase:machine_frame` belongs both craft nothing**; and the barrel leg closes the
differential.

### Coverage (every jar family in this port)

| Family | State |
|---|---|
| `modular_storage` block, its states/models/loot/tag | **tested** (place + read back, `e2e-menu.log`) |
| the storage slot rules (locked, one kind a slot, 64 a slot, 100 slots) | **tested** (grid clicks in `e2e-menu.log`, rules in `runtime` tests) |
| the menu: 100-slot grid, the padlock, the screen | **tested** (`e2e-menu.log`) |
| the quick gestures (module, insert, seal, withdraw) | **tested** (`e2e-menu.log`) |
| `storage_module0` recipe (chest, 2 gold nuggets, iron ingot, 2 quartz, 2 redstone) | **tested** — crafted in a real crafting table, the result is `rftoolsstorage:storage_module0` ×1 and it reaches the inventory; a stick in the iron's cell crafts nothing (`e2e-menu.log`) |
| `modular_storage` recipe | **blocked** on `rftoolsbase:machine_frame`: with a stone block in that cell the same pattern crafts nothing, so the frame is what the recipe needs and RFToolsBase is not in this game build (`e2e-menu.log` control) |
| tiers 2-4 (`storage_module1..3`) | **blocked**(container per block, menu ≤ 256 slots) |
| the remote module/block, `storage_scanner`, `crafting_manager` | **not ported** (later slices) |
| the list controls (search/sort/compact/cycle) and the module/card slots in the menu | **not ported** (next slice; the sneak click installs the module, and there is no way to take it out) |
| commands `info`/`lock` | **tested** (`e2e-menu.log`, parsed replies) |
| `/rftoolsstorage list|restore`, config, compat | **not ported** |

### Traps this slice paid for

1. **A template block with no use of its own does not open its container's menu.** The engine's
   block-use path only emits `OpenMenu` for the vanilla classes (`barrel`, `chest`, ..., a
   `MenuProvider` block); an `end_rod` template has none, so the mod must call
   `PlayerRef::open_menu` itself. `functionalstorage` hides this by using the `barrel` template.
2. **`ctl key shift down` needs a tick before `interact`.** Snapshotted in the same tick, the
   click still reads `is_secondary_use_active() == false` and the plain path runs. `ctl wait 6`
   between them is what makes the sneak gesture reach the mod (the first three probes missed it).
3. **A fresh mod block entity's item vector is empty**, not the container's slot count, until
   something writes through the menu (`put_back` grows it). `ctl container` therefore answers
   `container is full` on an untouched block; the e2e fills after a click, and the fill loop
   stops on the first error instead of trusting `script --keep-going`.
4. **`menu_slot_rules` asks per slot and stack** while a click plans: answer from the block
   entity's saved compound (one read per slot) and nothing else; a shift-click asks many.

## Slice 3 — the module's card slot (version 0.2.3)

The gap line slice 2 left: *"the **module slot and the three card slots** (upstream's GUI have
them; here the sneak click installs the module and nothing takes it out)"*. Upstream's
`ModularStorageContainer` keeps the module in a real card slot
(`SLOT_STORAGE_MODULE = 0`, `mayPlace` = `if (isLocked()) return false;` then
`stack.getItem() instanceof StorageModuleItem`), so a module can be swapped; the port only had
the sneak click, which is one-way.

- **The slot.** The block's container is **101 slots**: 0..99 the storage (tier 1's hundred) and
  100 the **card slot**, holding the module item itself. `faces`/`inputs`/`outputs` stay 0..99, so
  hoppers never reach the card (upstream's card handler is not the block's item capability). The
  menu type declares 101 slots and the screen places the card above the grid (8, 4), with the
  padlock moved to (32, 6).
- **The truth is the item.** The tier comes from the card slot's stack (`module_tier`), not from
  the saved compound, so taking the module out *is* the removal — the game's own item move, no
  command and no new hook. `write_storage` never writes the card slot, and writes no storage slot
  at all while no module is in.
- **The contents outlive the module.** A block with an empty card slot keeps its hundred slots
  (hidden: `0/0 empty no module`), and the module back in the slot finds them — upstream's own
  model (its contents live in a world-level map keyed by the module), with this port's one store
  per block (deviation 1).
- **The rule.** `runtime::card_accepts` (a storage module, or anything once it holds one — see
  deviation 7 for the measurement that forced the second half) and `runtime::slot_accepts` (the
  grid's, unchanged from slice 2).
- **A 0.2.2 block is migrated, not lost.** 0.2.2 recorded the tier in the compound's `module` key.
  A block found with that key and an empty card slot has the module item written into the slot
  (and the key cleared) the first time its menu opens, its padlock is pressed, a click reaches it
  or `/rftoolsstorage info` reads it — so no published world loses its module.
- **The sneak click still installs**, now *into the slot* (`put_card`), so both paths leave the
  module where the menu can take it back out.

### Red → green (the rules)

`slot_accepts`/`card_accepts` were stubbed to `false` and the suite run
(`ports/_shared/evidence/rftoolsstorage/slice3-red.log`, `TEST_EXIT:101`):

```
test runtime::tests::a_module_goes_in_only_while_unlocked_and_only_once ... FAILED
test runtime::tests::the_card_slot_takes_a_module_and_never_blocks_another_slot ... FAILED
test runtime::tests::the_grid_takes_a_stack_only_when_locked_and_in_a_slot_of_its_own ... FAILED
...
test result: FAILED. 18 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The slice's other new rules had their own red in the first design — `module_id`, the detach/hide
gate and the storage accessors — `slice3-red-first-design.log`, `16 passed; 5 failed`:

```
test runtime::tests::a_moduleless_storage_reads_as_empty_whatever_the_block_holds ... FAILED
test runtime::tests::a_module_id_round_trips_through_its_tier ... FAILED
test runtime::tests::a_removed_module_hides_the_contents_and_its_return_finds_them ... FAILED
...
test result: FAILED. 16 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Implemented, then **21 passed, 0 failed** (`sdk-test.log`).

### The card slot's answer: what the engine actually asks (measured)

The first design gave the card slot upstream's own per-slot rule. In game that *broke the grid*:
a click on a **locked** storage's first storage slot stored nothing. Instrumenting the hook (the
asked index and an answer encoded into `max_stack`, read back through the readout — the probe is
in this slice's history, not in the package) showed:

| click on | the ask the engine applies |
|---|---|
| the menu's first slot (300) | `slot = 0` |
| the menu's hundredth slot (399) | `slot = 99` |
| the card slot (400) | `slot = 100` |

so the index is honest — but the engine also consults the **card slot** while it plans a click on
another slot, and a `may_place = false` there blocks the click. That is why `card_accepts` answers
"anything" once the card holds the module: the alternative was a storage whose grid refused every
stack while locked. Recorded as deviation 7 and as an engine issue worth reporting: *a
`menu_slot_rules` refusal on one slot must not cancel a click on another*.

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built package | `e2e-cardslot.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-cardslot-control.log` | **PASS** + `EXIT:0` — `{"error":"unknown item rftoolsstorage:modular_storage"}` |
| counterfactual (a vanilla barrel in the same rig) | `e2e-cardslot-counterfactual.log` | **PASS** + `EXIT:0` — a 27-slot chest menu with no card slot at 400 |
| `SELFTEST=1` (asserts the barrel's 27-slot menu on the storage) | `e2e-cardslot-selftest.log` | **FAIL** + `EXIT:1` — *"the storage's menu shows 101 slots, not 27: the card-slot assertion is alive"* |
| `NEGATIVE=1` (asserts the card slot *took* the stone) | `e2e-cardslot-negative.log` | **FAIL** + `EXIT:1` — *"the card slot refused the stone … so this inverted assertion fails as it must"* |

What `e2e-cardslot.log` asserts, in order (every number before and after): the block places and
reads `0/0 empty no module`; **the menu shows 101 container slots** and the card slot is empty;
**a stone is refused by the card slot** — the server reads `0/0` and the stone is still in the
inventory, and the reopened menu's card slot is empty; **a `storage_module0` put into the card
slot sets the storage** (`0/6400 empty unlocked`, none left in the inventory, the reopened menu's
card slot holds it ×1); **it comes back out through the slot** (`0/0 empty no module`, the module
in the inventory) — the gap this slice closes; **the sneak click still installs it** (and leaves
it in the slot); unlocked, the grid still refuses a stack; the padlock locks; a locked storage
stores 64 through the grid (`64/6400`, the re-synced grid shows 64 in slot 300); while locked, the
sneak gesture refuses a module (`locked — unlock it first`); **the module comes out of the card
slot and the block keeps its contents** — `0/0 empty no module`, then the module back in the slot
reads **`64/6400 minecraft:stone locked`**: the 64 stone survived the module's removal; one kind a
slot (dirt refused by the stone's slot, then the grid's last slot, 399, takes it, `128/6400`); a
click on a filled slot gives the stack back; `/rftoolsstorage lock` toggles; **the storage fills to
6,400 with the card slot untouched** and a further click moves nothing; a withdrawal
(`6400 -> 6336`) is taken back; **a relaunch keeps the contents, the lock, the grid and the module
in the card slot**; the carried `storage_module0` recipe crafts in a real crafting table (and a
stick/a block where its keys go craft nothing).

### Coverage (every jar family in this port)

| Family | State |
|---|---|
| `modular_storage` block, its states/models/loot/tag | **tested** (place + read back, `e2e-cardslot.log`) |
| the storage slot rules (locked, one kind a slot, 64 a slot, 100 slots) | **tested** (grid clicks + the readout, `e2e-cardslot.log`; rules in `runtime` tests) |
| the menu: 100-slot grid, the card slot, the padlock, the screen | **tested** (`e2e-cardslot.log`) |
| the **module slot**: install, remove, the tier it sets, the contents it keeps | **tested** (`e2e-cardslot.log`: 0 → 6400 → 64 kept across a removal → 6400/6400) |
| the quick gestures (module, insert, seal, withdraw) | **tested** (`e2e-cardslot.log`) |
| the 0.2.2 module migration (compound `module` → the card slot's item) | **unit-tested** rule (`module_id` round trip); the glue path runs on the first menu open, padlock press, click or `/info` of an old block. **Not in game**: building a 0.2.2-saved block needs a world file this harness does not write |
| `storage_module0` recipe | **tested** — crafted in a real table, result ×1, reaches the inventory; a stick in the iron's cell crafts nothing |
| `modular_storage` recipe | **blocked** on `rftoolsbase:machine_frame` (a stone block in that cell crafts nothing; RFToolsBase is not in this build) |
| tiers 2-4 (`storage_module1..3`) | **blocked**(container per block, menu ≤ 256 slots) |
| the two card slots beside the module's (type module = `@todo 1.14`; filter = RFToolsBase's item) | **not ported** (upstream's type slot is dead code; the filter item belongs to a port this build does not carry) |
| the remote module/block, `storage_scanner`, `crafting_manager` | **not ported** (later slices) |
| the list controls (search/sort/compact/cycle/visible-size) | **not ported** (next slice; the pin's screen is a fixed slot layout) |
| commands `info`/`lock` | **tested** (`e2e-cardslot.log`, parsed replies) |
| `/rftoolsstorage list|restore`, config, compat | **not ported** (`list`/`restore` need upstream's UUID store) |

### Traps this slice paid for

1. **A mod menu's client copy is not the truth.** A click the server refuses in the *card* slot
   stays on the client's screen until the menu is reopened (no corrective packet is sent for a
   refusal), while a grid slot's refusal is predicted locally and shows at once. Every slot read
   in the e2e goes through `sync_menu` (close + reopen) and every state claim through
   `/rftoolsstorage info`.
2. **`ctl command "clear @s"` clears nothing from the console path.** It answers `ok:true`
   anyway (the campaign's known trap), so leftovers double the counts; `clear @a` is the form
   that works (`ctl command` runs as the console, which has no `@s`).
3. **`ctl container` writes the container's first empty slot, card slot included.** The fill loop
   stops at the storage's hundred slots and asserts the card slot still holds the module.
4. **A locked storage can be emptied of its module.** The pin's menu rules gate placement only
   (there is no `may_pickup` answer a mod can give), so the port lets the module come out and
   treats a module-less storage as unlocked and inert — the alternative would be a block whose
   module could never go back in.
5. **A storage slot's stack limit is the item's, not our rule's.** The engine clamps
   `max_stack` to 1..99 and then to the item's own size; a module is `stacksTo(1)`, so a click
   puts one in and leaves the rest on the cursor (the e2e gives exactly one).

## Slice 4 — the contents travel on the item (version 0.2.4)

The gap line slice 3 left, verbatim from [`## Deliberate deviations`](#deliberate-deviations) 5 and
[`FINDINGS.md`](FINDINGS.md) §4:

> **A break spills the contents** as loose drops instead of carrying them in the item.

Upstream keeps a broken storage's contents for the module (`StorageHolder`, keyed by the module's
UUID), so placing the block back with its module finds them; this port keeps one store per block
(deviation 1), so the equivalent is the block's **own item** carrying them. It fits the
**machines** tier: a block entity's saved data, an item component and the carried rules — no new
family, no renderer, no new vanilla hook.

**Pin:** Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, mod API `0.2`, game 26.3. **Version 0.2.4.**

### What it does

- **Break.** `BlockPart::on_destroyed_by_player` (`IBlockExtension.onDestroyedByPlayer`, asked
  before the removal) checks `will_harvest` — a creative break or a tool the block refuses drops
  nothing and keeps the vanilla spill — reads the container's 101 slots with
  `ItemStack::to_nbt` + `Slot`, writes them under the saved key `carried`, **empties the slots**
  and remembers the saved data for the drop. The engine's own container spill
  (`PreRemove::Contents`) then finds an empty container: nothing scatters.
- **The payload.** `Hooks::block_drops` reads the stash and puts the saved data on the block's own
  drop as `minecraft:block_entity_data` tagged
  `id = "rftoolsstorage:storage_block_entity"` (vanilla's `TypedEntityData.loadInto` loads a
  payload only when its `id` names the block entity). **`Items` is stripped**: the engine spills a
  mod container's stacks itself, so a payload that also carried them would duplicate every stack.
- **Place.** `ItemPart::on_block_placed_by` on `rftoolsstorage:modular_storage` restores the
  carried stacks — the card slot's module and the lock (both in the payload) with them — then
  clears the key so they travel once. `runtime::carried_slot_in` and `runtime::restored_count`
  clamp it: only the container's 100 slots and the card slot, each at most the item's own stack
  size (a `/give`n payload naming 200 stone places 64).
- **The block's own recovery.** The same `carried` key stays in the block entity's saved data
  until the removal, so a removal the level refuses (the block stays) loses nothing:
  `adopt_carried` puts the contents back on the next menu open, click, padlock or `/info`, the way
  `adopt_legacy_module` does for a 0.2.2 block.

### Red → green (the rules)

`carried_slot_in`/`restored_count` were stubbed (`false` / `count`) and the suite run
(`ports/_shared/evidence/rftoolsstorage/slice4-red.log`, `TEST_EXIT:101`):

```
---- runtime::tests::a_carried_slot_comes_back_clamped_and_only_where_the_block_has_one stdout ----

thread 'runtime::tests::a_carried_slot_comes_back_clamped_and_only_where_the_block_has_one' panicked at src/runtime.rs:663:9:
assertion failed: carried_slot_in(100, 100, 0)
...
test result: FAILED. 21 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
TEST_EXIT:101
```

Implemented, then **24 passed, 0 failed** (`sdk-test.log`): the runtime's 21 and three glue tests,
one of the runtime's and two of the glue's new — `a_carried_slot_comes_back_clamped_and_only_where_the_block_has_one`,
`the_payload_carries_the_contents_and_never_items` and `a_break_that_moved_nothing_aside_carries_nothing`.

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built package | `e2e-carried.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-carried-control.log` | **FAIL** + `EXIT:1` — `{"error":"unknown item rftoolsstorage:modular_storage"}` |
| counterfactual (a vanilla barrel in the same rig) | `e2e-carried-counterfactual.log` | **PASS** + `EXIT:0` — a 27-slot chest menu whose first slot takes the stack |
| `SELFTEST=1` (asserts the break *spilled* the contents) | `e2e-carried-selftest.log` | **FAIL** + `EXIT:1` — *"the survival break carried the storage's contents on the block's item (1 drop(s) on the ground, 0 stone spilled), so this inverted assertion fails as it must"* |

What `e2e-carried.log` asserts (every number before and after; the earlier phases are slice 2/3's
and still pass): a fresh storage at the rig's edge takes a module, locks and stores 64 stone; the
player switches to **survival** and mines it with a diamond pickaxe, and the break's own reply is
`{"drops":{"rftoolsstorage:modular_storage":1},"picked_up":{},"items_left_on_ground":1}` — **no
`minecraft:stone`**, one item on the ground; the picked-up item's `SelectedItem` is

```
{components: {"minecraft:block_entity_data": {carried: [{count: 64, Slot: 0b, id: "minecraft:stone"},
 {count: 1, Slot: 100b, id: "rftoolsstorage:storage_module0"}], module: -1,
 id: "rftoolsstorage:storage_block_entity", locked: 1b}}, count: 1, id: "rftoolsstorage:modular_storage"}
```

— the contents, the lock and the module, and **no `Items`**; placed back, the block's **own saved
data** (`/data get block`, no mod code in the path) reads `Items[0] = 64 x minecraft:stone`,
`Items[1]` slot `100` = the module, `carried = []`; `/rftoolsstorage info` reads
`64/6400 minecraft:stone locked` and the reopened menu's slot 300 holds 64 with the module in the
card slot; an item doctored to 200 stone places 64; and the **level-side counterfactual** — the
same block, `/setblock … destroy` — spills `stone 64, modules 1, storage items 1`, drops an item
with no payload, and the block placed back reads `0/0 empty no module` (`0/6400` with the module
put back).

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| a broken storage's contents on its item (`minecraft:block_entity_data`, no `Items`) | **tested** — break, payload, clamp, place-back (`e2e-carried.log`) |
| the lock and the card slot's module travelling with the contents | **tested** — `locked: 1b` and slot 100 in the payload; `Items[1]` slot 100 after placement |
| a doctored payload clamped to the slot | **tested in game** (200 → 64) and by `restored_count` |
| a level-side break (no player) | **tested (the opposite)** — spills the stacks, plain block item (`e2e-carried.log`) |
| a removal the level refuses | rule unit-tested (`carried_slot_in`), the `adopt_carried` path is the same one the 0.2.2 migration uses; not forced in game |

### Deviations this slice adds

1. **A transient break stash.** `block_drops` runs after the removal and the engine snapshots the
   block entity's saved data *before* it (measured), so the stash is a short-lived list in the mod
   keyed by `(dimension, pos)` and expiring after 2 s (functionalstorage's shape). It holds one
   break's data for the same tick; nothing survives a relaunch. The same data is also written into
   the block entity's saved data for the refused-removal recovery above.
2. **A level-side break does not carry the contents.** A piston, water, an explosion or
   `/setblock … destroy` gives no `onDestroyedByPlayer` moment, so the vanilla spill stands. That is
   the differential, and it matches vanilla: a block entity gets no say there either.
3. **The carried key is this port's, not `Items`.** The payload moves the container's stacks under
   `carried`, so vanilla's placement does not apply them itself; `on_block_placed_by` writes them
   with the clamp. The alternative — carrying `Items` — duplicates every stack (the engine spills
   them as well).
4. **`block_drops` never trusts the event's saved data.** The engine reads it before the removal
   (see the trap below); reading it would attach a *pre-break* copy (with `Items`) or nothing. The
   stash is the source, and the payload's `Items` stripping is a second guard.

### Traps this slice paid for

1. **`BlockEntityRef::data()` in `block_drops` is the pre-removal snapshot, not the stash.** The
   engine snapshots the block entity for `block_drops` **before** `onDestroyedByPlayer` runs
   (`live_block_entity` → `saved_block_entity_data` → `hold_broken`), so the event's saved data has
   the container's `Items` and none of the break's own writes. The first version trusted it and
   dropped a plain item while the stone vanished into the emptied container; the mod-side stash is
   the fix.
2. **One Part object answers both its halves.** `StorageBlock` implements `BlockPart` and
   `BlockEntityPart`, and `Registrar::block_entity_part` attaches it to the type: the break's
   `on_destroyed_by_player` fired from the first build (the container's spill stopped, which is how
   the "hook did not run" theory was disproved — the payload was missing for a different reason,
   trap 1). A separate `block_part(block, …)` call is only needed for a Part whose block is not its
   block-entity type.
3. **`ctl place` refuses a cell the player's box overlaps** ("the player is standing in that cell"),
   and after `ctl collect` walks the player onto the drop the box is in the block's own cell. The
   e2e stands two blocks clear and places in creative (the payload path is mode-independent); the
   retry prints the player's position when a placement is refused.
4. **A saved `Slot` is a byte** (`Slot: 0b`, `100b`), so `data get … Items[1].Slot` prints `100b`,
   not `100`; and an item NBT `count` must fit the writer: `count: 200b` is refused, `count: 200`
   is not.
5. **`ctl break`'s reply is the server's report** (`drops`, `picked_up`, `items_left_on_ground`):
   the spill check is `drops["minecraft:stone"] == 0`, not an entity count on the client.

## Slice 5 — the storage scanner (version 0.2.5)

The first gap line slice 1 left, verbatim from [`## Gaps`](#gaps-the-rest-of-the-mod):

> `storage_scanner` (inventory scan, search, FE use, remote/tablet variant)

The slice is the **block, its block entity, its FE buffer and the scan** — not the GUI list
(the jar's `GuiStorageScanner` widget), not the scanner's own item slots, not the remote/tablet
variant. It fits the **machines** tier: a second block entity with a saved compound, an FE buffer
and a machine's readout, no renderer and no new vanilla hook. Upstream source read at
`fc1b18a7f070d0030671e1db1d3aab90699fd160` (`StorageScannerTileEntity`, `StorageScannerBlock`,
`StorageScannerConfiguration`, `StorageScannerData`, `StorageScannerModule`); the clone was deleted
after the findings were recorded.

### What it does

- **The block.** `rftoolsstorage:storage_scanner`, on the **`minecraft:end_rod`** template like the
  storage (the jar's own blockstate is six `facing` variants), full-cube shapes, the same
  hardness/blast/tool/sound properties, its own item, model, texture, loot table, tags and the
  jar's recipe. It sits in the creative tab beside the storage.
- **The block entity.** `rftoolsstorage:storage_scanner_block_entity`, whose saved compound holds
  the two numbers the machine is: `energy` (the game's own energy buffer key) and `radius`.
- **The FE buffer.** `Registrar::block_energy` as upstream's
  `GenericEnergyStorage(this, true, MAXENERGY, RECEIVEPERTICK)`: capacity **50,000**,
  **500** the most one fill moves, **no** external drain (the machine spends its own buffer, as
  upstream's `consumeEnergy` does). The amount lives in the saved compound, so it survives a
  relaunch and `/data merge block … {energy: n}` is the vanilla path to it.
- **The scan.** `/rftoolsstorage scan <pos>` walks the cube `pos - radius ..= pos + radius`
  (upstream's `findInventories`, `SCANNER_DEFAULT_RADIUS` 1), reads every neighbour's **item
  capability** (the game's own answer for a chest, a barrel or a mod container, as
  `Capabilities.ItemHandler.BLOCK` with no side does) slot by slot, sums one entry a kind and prints
  them sorted by item id (upstream's default `SortingMode.NAME`), then the buffer left:
  `rftoolsstorage:storage_scanner: minecraft:stone 64 (4800/50000 FE)`. A scan costs
  `rfPerRequest` (**100**); below that the reply is `no power (n/50000 FE)` and nothing is read.
  The scanner's own cell and any other storage scanner are skipped, as upstream skips its own tile
  entity.
- **The radius.** `/rftoolsstorage radius <pos> <n>` is the GUI's radius slider
  (`GuiStorageScanner`: `.realMinimum(1)`, `.realMaximum(20)`, `StorageScannerData.DEFAULT.radius =
  1`) as a command, saved in the compound and clamped to 1..20.
- **The rest of the machine's numbers** — `rfPerInsert` 20 for the automation slice — are in
  `runtime` with the currency rule, so the next slice spends the same table.

### Deviations this slice adds

1. **The readout costs `rfPerRequest`.** Upstream lists the inventories for free and charges 100
   when the player pulls an item out. This port has no list widget (a gap), so the readout *is* the
   player surface: it answers what a pull would find and costs the pull's price. Without it the FE
   buffer would have no in-game consumer at all and the FE half of the family would be unobservable.
2. **`search` is not carried.** Upstream's `getMatcher` filters the list by item name or `@modid`;
   the port's readout is the unfiltered list, because the GUI that shows a filtered list is the gap
   below. The rule is recorded with the gap, not invented as a command argument.
   *(Slice 10 carries it: `scan`'s optional query — see
   [Slice 10](#slice-10--the-scans-search-filter-version-0210).)*
3. **The claimed-land check is not carried** (`blocked(no permission query)`): upstream asks
   `level.getBlockState(p).canEntityDestroy(level, p, fakePlayer)` and defaults
   `scannerNoRestrictions` to false. The pin's `can_entity_destroy` is a cancellable **hook** (a
   game event another mod can veto), not a query a mod can call with a fake player, and there is no
   claim-permission method in `host/levels.rs` or `host/block_states.rs`; so the scan reads any
   inventory in the box — which is what an unclaimed build does anyway.
4. **The scanner's own item slots are not declared.** `StorageScannerContainer` has an in, an
   auto-in and an out slot, used by the GUI's insert/request paths and the automation; those belong
   to the list slice, and a container with no consumer would be dead data. The block declares no
   container at all.
5. **The radius is a command, not a slider.** `radius` names the GUI's own control, so the value and
   its bounds are the jar's; only the surface differs.
6. **The loot table carries `copy_name`, not the jar's `copy_components`.** The jar copies
   `mcjtylib:item_energy`, `mcjtylib:item_inventory`, `rftoolsstorage:storage_scanner_data` and
   `rftoolsstorage:crafting_grid_data` on the drop; this port has none of those components (the
   radius and the buffer are the block entity's saved compound, and a broken scanner carries
   nothing), so the drop is the plain item. The modular storage's table is the same shape.
7. **The receipt is charged even when nothing is found**, as upstream charges a request only when it
   delivers: a scan of an empty box still cost 100. That is the price of the readout being the
   request's substitute (deviation 1), not a second rule.

### Red → green (the scanner's rules)

The slice's five new rules were written first and stubbed (`scan_positions` answered an empty list,
`clamp_radius`/`scanner_radius` returned the input, `spend_power` never charged, `merge_counts`
did not merge or sort, `scan_line`/`no_power_line` printed no energy), and the suite was run
**before** implementing them (`ports/_shared/evidence/rftoolsstorage/slice5-red.log`,
`TEST_EXIT:101`):

```
---- runtime::tests::the_scanner_scans_a_cube_of_its_radius_and_nothing_outside_it stdout ----

thread 'runtime::tests::the_scanner_scans_a_cube_of_its_radius_and_nothing_outside_it' panicked at src/runtime.rs:898:9:
assertion `left == right` failed: a 3 x 3 x 3 box at the default radius
  left: 0
 right: 27
...
test result: FAILED. 24 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out
TEST_EXIT:101
```

Implemented, then **29 passed, 0 failed** (`sdk-test.log`): the runtime's 26 (21 + 5 new) and the
three glue tests — `the_scanner_scans_a_cube_of_its_radius_and_nothing_outside_it`,
`the_scanners_radius_is_the_gui_sliders_one_to_twenty`,
`a_scan_costs_the_request_price_and_refuses_below_it`,
`the_scan_counts_each_kind_once_across_the_inventories_it_found`,
`the_scan_reply_names_the_items_and_the_energy_left_or_the_missing_power`.

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built package | `e2e-scanner.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-scanner-control.log` | **FAIL** + `EXIT:1` — `{"error":"unknown item rftoolsstorage:storage_scanner"}` |
| counterfactual (a vanilla barrel where the scanner would be) | `e2e-scanner-counterfactual.log` | **PASS** + `EXIT:0` — `scan`/`radius` answer `minecraft:barrel: not a storage scanner` |
| `SELFTEST=1` (asserts the scan did *not* find the stone) | `e2e-scanner-selftest.log` | **FAIL** + `EXIT:1` — *"the scan found minecraft:stone 64 in the chest two blocks away … so this inverted assertion fails as it must"* |

What `e2e-scanner.log` asserts, in order (every number before and after): the scanner places and
reads back with its `facing`; **a fresh one has no power** — `no power (0/50000 FE)`, nothing read;
charged to 5,000 FE (`/data merge block`), the **default radius 1** scan answers
`empty (4900/50000 FE)` although a chest two blocks away holds 64 stone (the 3 x 3 x 3 box);
`/rftoolsstorage radius … 2` answers `radius 2` and the saved compound reads 2; the scan now answers
**`minecraft:stone 64 (4800/50000 FE)`** and not the `minecraft:dirt 32` of the chest three away
(the counterfactual chest outside the box); radius 3 then lists **both**, one entry a kind, sorted;
**an emptied buffer** answers `no power (0/50000 FE)` and reads nothing, and charging it again makes
the same scan answer again at 4,900; `scan` of a chest answers `not a storage scanner` and so does
`scan` of the modular storage (which still reads `0/0 empty no module`); **a relaunch** keeps the
buffer (4,900) and the radius (3) and the scan still answers; the **loot table** drops
`rftoolsstorage:storage_scanner` ×1 on a survival break; the **recipe is loaded** (`recipe give`
answers `Unlocked 1 recipe(s)`) and its pattern with a stone block where
`rftoolsbase:machine_frame` belongs crafts nothing, while `/give rftoolsbase:machine_frame` is
refused — the frame is RFToolsBase's item and that mod is not in this build.

**The brief asked for a second leg that crafts the scanner's recipe. It cannot be met, and the
artefact is why:** the jar's recipe is `ToT / gFg / ToT` with `F = rftoolsbase:machine_frame`, and
this harness builds a game from the Nightly plus **one** package — the campaign's own `rftoolsbase`
port pins `0b14f8a`, so the launcher refuses to build both into a `0a875da` game. The leg proves the
recipe is loaded and parsed, and that the frame's cell is what blocks it; the coverage row is
`blocked(rftoolsbase:machine_frame)`, the same gap the modular storage's recipe has.

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| `storage_scanner` block, its states/models/loot/tags | **tested** (place + read back with `facing`; survival break drops the item, `e2e-scanner.log`) |
| the scanner's FE buffer (50,000; 100 a scan; saved compound) | **tested** — `no power` at 0, 5,000 → 4,900 → 4,800 → 4,700, refused at 0 and restored, and kept across a relaunch (`e2e-scanner.log`) |
| the scan box and the radius (default 1, 1..20) | **tested** — radius 1 finds nothing two away, 2 finds the stone, 3 adds the dirt; the radius survives a relaunch (`e2e-scanner.log`); the box and the slider in `runtime` tests |
| the scan's count and order (one entry a kind, by id) | **tested in game** (two chests, `minecraft:dirt 32, minecraft:stone 64`) and by `merge_counts` |
| the answer for a block that is not a scanner | **tested** — a chest and the modular storage answer `not a storage scanner`; a barrel in the counterfactual does too |
| commands `scan`/`radius` | **tested** (`e2e-scanner.log`, parsed replies) |
| `storage_scanner` recipe | **blocked**(`rftoolsbase:machine_frame`) — loaded and parsed, its pattern with a stone block in the frame's cell crafts nothing, and the frame item is refused by this build (`e2e-scanner.log`) |
| the GUI's list (search/sort/compact/cycle), the scanner's in/auto/out slots, the remote/tablet variant, XNet settings, the claimed-land check | **not ported** (later slices / `blocked(no permission query)`) |

### Traps this slice paid for

1. **A neighbour's items are its capability, not its saved data.** `BlockEntityRef::data` is a *mod*
   block entity's compound and holds no `Items` (slice 4's trap); the scan must ask
   `level.capability(host, &ITEMS, pos, None)`, which the game answers for a chest, a barrel and a
   mod container alike. A scan built on `data()` would find the storage's own `carried`/`locked`
   keys and nothing else.
2. **The energy is the game's key, not a mod one.** `ModEnergyBuffer` keeps its amount in the saved
   compound's `energy` int, so a mod that reads/writes another key would have two buffers. The e2e
   writes it with vanilla's `/data merge block` (the same path `block_entity_merge_data` documents),
   which is also the only way to charge a machine in a build with no FE generator.
3. **`ctl break` on an empty cell fails.** The loot leg first broke a scanner that had never been
   placed (only its support block was set) and `ctl break` answered an error; place the block, then
   break it.
4. **The crafting table's empty result slot can be listed with no item.** A result reader that
   takes `.item` unconditionally prints `null xnull`; filter the empty entry out (the old script's
   `// "empty"` fallback only fires when the slot is absent).
5. **A reply helper that greps the chat for `ns:path:` also matches the previous answer.** Each
   assertion here pins the whole line (`^<block>: … (NNNN/50000 FE)$`), so a stale line fails
   loudly instead of passing.

## Slice 6 — the scanner's item slots and the inject tick (version 0.2.6)

The gap line slice 5 left, verbatim from [`## Gaps`](#gaps-the-rest-of-the-mod) and its own
deviation 4:

> `storage_scanner` (inventory scan, search, FE use, remote/tablet variant)
> … **The scanner's own item slots are not declared.** `StorageScannerContainer` has an in, an
> auto-in and an out slot, used by the GUI's insert/request paths and the automation; those belong
> to the list slice, and a container with no consumer would be dead data.

This slice gives the slots their consumer, the **tick**, and leaves the GUI list widget and the
request path as the gap. It fits the **machines** tier: a block entity's saved data, a container
and its rule, no renderer and no new vanilla hook.

**Pin:** Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, mod API 0.2, game 26.3. **Version 0.2.6.**

### What it does

- **The container.** `register_scanner` declares three slots — `rftoolsstorage:storage_scanner`'s
  `SLOT_IN` **0** (the GUI's input), `SLOT_OUT` **1** (where a request puts what it pulled) and
  `SLOT_IN_AUTO` **2** (the automation slot the GUI does not show) — with the jar's own capability
  policy: `GenericItemHandler.create(…).insertable(slot(SLOT_IN_AUTO))`, so automation inserts into
  the auto slot only, and McJtyLib's `extractable` default `(slot, stack) -> true`, so every slot may
  be pulled from. Every face reaches the three; there is no menu (the list widget is the gap).
- **The tick.** `ScannerBlock` gains `block_entity_ticks` (`EntityBlock.getTicker` → true) and
  `block_entity_tick` (`TickingTileEntity.tickServer`): the GUI input first, then the automation
  input. Each non-empty slot is **one** `rfPerInsert` (20 FE) attempt: the stack leaves its slot,
  `injectStackInternal`'s walk pushes it into the scanned inventories in scan order, the remainder
  goes back into the slot, and the price is charged — **also when nothing accepted it**, as upstream
  charges. A buffer that cannot pay for a step returns from the whole tick, so a poor buffer holds
  the automation slot back too instead of borrowing.
- **The walk.** `scan_positions` over the saved radius, minus the scanner's own cell and any other
  storage scanner (upstream's `findInventories` keeps no `StorageScannerTileEntity`), each
  neighbour's `ITEMS` capability asked with no side; each handler takes what it will
  (`insert_any`) and the next one gets the rest while the stack is non-empty. Every neighbour write
  is one transaction: a refused write leaves each inventory as it was and the stack whole, and a
  partial remainder is built *inside* the transaction (an unbuildable remainder aborts the move
  instead of dropping items).
- **What the tick costs.** A scanner with empty input slots does no scan and no capability lookup at
  all; the walk runs only when there is a stack to route. The buffer is the saved compound's
  `energy` (the game's own key), written through the tick's payload.

### Red → green (the rules)

The two new rules were written first and stubbed (`inject_plan` answered an empty plan,
`injectable_at` answered `true`), and the suite was run **before** implementing them
(`ports/_shared/evidence/rftoolsstorage/slice6-red.log`, `TEST_EXIT:101`):

```
thread 'runtime::tests::a_tick_drains_the_gui_slot_first_and_the_automation_slot_second_at_a_price_each' (3089002) panicked at src/runtime.rs:1090:9:
assertion `left == right` failed: the GUI slot is the tick's first step
  left: []
 right: [In]
...
thread 'runtime::tests::the_inject_walk_skips_its_own_cell_and_another_scanner' (3089008) panicked at src/runtime.rs:1132:9:
the scanner never pushes into its own container
...
test result: FAILED. 29 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out
```

Implemented, then **32 passed, 0 failed** (`sdk-test.log`): the runtime's 28 (26 + the tick's plan
and the walk's skip) and the four glue tests, one of them new
(`the_scanners_container_is_the_jars_three_slots`).

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built package | `e2e-inject.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-inject-control.log` | **FAIL** + `EXIT:1` — `{"error":"unknown item rftoolsstorage:storage_scanner"}` |
| counterfactual (a vanilla barrel where the scanner would be) | `e2e-inject-counterfactual.log` | **PASS** + `EXIT:0` — `scan`/`radius` answer `not a storage scanner` |
| `SELFTEST=1` (asserts the tick did *not* move the stone) | `e2e-inject-selftest.log` | **FAIL** + `EXIT:1` — *"the tick moved 64 stone from the in-slot into the chest two blocks away (energy 4980), so this inverted assertion fails as it must"* |

What `e2e-inject.log` asserts, in order (every number before and after; the earlier phases are slice
5's and still pass): the scanner at radius **2** stands two blocks from an **empty** chest (two
adjacent chests would be one double chest, so the chest is alone); 64 stone is merged into the
in-slot (`Items[0]`, which read `Found no elements matching Items` before), and after **10 ticks**
the scanner's in-slot is empty, the **chest's** `Items[0]` reads `64 x minecraft:stone` and the
buffer reads **4980** — `5000 − rfPerInsert × 1`; with the buffer at **0** another 64 stone stays in
the in-slot and the chest keeps its **64**; recharged, the same stack goes and the chest reads
**128** — the stall was the power, not the walk; the **auto slot** (2) routes its 32 stone (chest
**160**, buffer 4960 = −2×20); three stone put in through the game's own container path
(`ctl container`, which the tick sees on its next pass) reach the chest (160 → **163**, buffer
−20); a **full barrel** (27 × 64 stone) refuses, so `energy: 20` pays exactly one attempt and
**0** is left while the dirt stays, and `energy: 19` pays **none** and stays 19; the walk passes
that refusing barrel for the chest behind it (barrel `64..64` unchanged, the chest gets the dirt);
and the **out slot** `Items[1]` is never written (`Found no elements matching Items`).

The hopper leg was designed and then **dropped, because the artefact refuses it**: a hopper inside
the scan box is itself an inventory in the box, so the walk pushes the item *into the hopper* and the
hopper pushes it back into the scanner's auto slot — a loop that cost five attempts per item in the
measurement. That is upstream's behaviour too (a hopper is a scanned inventory like any other); the
container's automation policy is what a hopper exercises and that is pinned by
`the_scanners_container_is_the_jars_three_slots` (`inputs == [SLOT_IN_AUTO]`), not by a scenario that
would fight the machine.

### Deviations this slice adds

1. ~~**Every scanned inventory is routable.**~~ **Closed by slice 12**, which carries the list's
   per-inventory star: the walk skips an inventory the player has not starred, and the set starts
   empty. The slice-6 text is kept for the record: *upstream filters the walk with `isRoutable(p)`,
   the GUI's star set (`GuiStorageScanner`'s "All routable inventories" toggle), which starts empty —
   so an upstream scanner pushes nothing until the player stars an inventory; with no list widget
   the slice-6 port treated every inventory the scan finds as starred, the only reading under which
   the family was observable at all.*
2. **The walk order is the scan's order** (`x`, then `y`, then `z`), not the GUI's reorderable list
   order (up/down/top/bottom are list commands). Without the list there is nothing to reorder.
3. **The GUI's insert/request paths are not carried**, only the tick. `injectStackFromScreen`,
   `requestStack`, `giveToPlayerFromScreen` and the out slot's fill belong to the list slice; the out
   slot is declared (the container must bind) and never written.
4. **No XNet access settings** (`isInputFromAuto`/`isOutputFrom…`), so the auto slot and the GUI slot
   route to the same inventories; and no claimed-land check (`blocked(no permission query)`, slice 5's
   deviation 3, unchanged).

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| the scanner's container: `SLOT_IN` 0, `SLOT_OUT` 1, `SLOT_IN_AUTO` 2 | **tested** — in game (the slots seed and read back, `e2e-inject.log`) and by `the_scanners_container_is_the_jars_three_slots` (inputs/outputs/faces/menu) |
| the inject tick: in-slot → the scanned inventories, one `rfPerInsert` an attempt | **tested** — 64 stone reaches the chest's `Items[0]`, buffer 5000 → 4980 (`e2e-inject.log`); the plan and its early stop in `runtime` tests |
| the automation slot (2) | **tested** — 32 stone routed, buffer −20; automation inserts there only (unit test) |
| the walk: scan order, own cell and another scanner skipped, a refusing inventory passed | **tested** — a full barrel untouched while the chest behind it takes the stack; `injectable_at` in a unit test |
| the price: charged per attempt, even when refused; 20 pays one, 19 none | **tested** — 20 → 0 with the dirt still in the slot, 19 → 19 (`e2e-inject.log`); `inject_plan` |
| the no-power stall and the resume | **tested** — buffer 0 keeps the stack and the chest at 64; recharging moves it (chest 128) |
| the out slot is never written by the tick | **tested** — `Items[1]` reads `Found no elements` after every phase |
| the GUI list (search/sort/compact/cycle), the request path, the remote/tablet variant, XNet settings, the claimed-land check | **not ported** (later slices / `blocked(no permission query)`) |

### Traps this slice paid for

1. **Two adjacent chests are one double chest.** The walk phase first placed its "full" and "accepting"
   chests side by side; the game answered a 54-slot double chest, the angles' counts crossed, and the
   numbers looked like a port bug. Use a **barrel** for the refusing container (barrels never join) or
   leave a gap.
2. **`/data merge block … {Items: […]}` replaces the whole list.** It is the cheapest way to seed a mod
   container's slot (the in-slot included) and to fill a barrel to 27 × 64, but every slot it does not
   name is emptied — so a phase that seeds one slot also clears the others.
3. **A hopper in the scan box is an inject target.** The walk treats it like any inventory; a hopper
   that feeds the scanner makes a loop (measured: five attempts per item). Keep hoppers out of the box,
   or expect the loop — upstream's star list is what would prevent it, and this port has none.
4. **Every `data get` costs ticks.** A read helper with a `ctl wait` after it runs six-odd ticks, so
   "wait 10 and expect ten charges" is wrong: assert tick-independent facts instead — `energy: 20`
   pays exactly one attempt (→ 0), `energy: 19` pays none (→ 19).
5. **A path that does not exist answers `Found no elements matching Items`**, and `ctl messages` lists
   the newest line first, so `jq -r '.chat[0]'` is the reply. A helper that greps the whole message
   list matches the *previous* command's answer (the first probe read the energy reply as the items
   reply).
6. **`ctl container` writes through the game's container path** and the tick routes what it lands
   (160 → 163 stone, −20 FE), which is a free second proof that the container is declared — the slot
   it picks is the engine's (`inputs`/first empty), not a mod decision.
7. **The block entity is out of the world in its own tick.** `host.block_entity(pos)` cannot read it
   there; the tick writes its slots and its buffer through `event.entity.items`/`nbt`, and the
   neighbours through `level.capability`.

## Slice 7 — the scanner's request path (version 0.2.7)

The gap line slice 6 left, verbatim from its deviation 3:

> **The GUI's insert/request paths are not carried**, only the tick.
> `injectStackFromScreen`, `requestStack`, `giveToPlayerFromScreen` and the out
> slot's fill belong to the list slice; the out slot is declared (the container
> must bind) and never written.

The GUI list itself stays a gap (the pin's screen is a fixed slot layout), but the
**request path** is the consumer of the out slot slice 6 declared:
`/rftoolsstorage request <pos> <item> [<count>]` does what
`StorageScannerTileEntity.requestStack` does, priced the way it prices it and
delivering where its default delivers. It fits the **machines** tier: a block
entity's saved buffer, the neighbours' item capability and the container's out
slot — no renderer and no new vanilla hook.

**Pin:** Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, mod API 0.2, game 26.3. **Version 0.2.7.**

### What it does

- **The price.** `requestStack`: `rf = rfPerRequest` (100), then `if (amount >= 0)
  rf /= 10` — an explicit count costs **10**, a request with no count (upstream's
  `amount == -1`, a whole stack) costs **100**.
- **The amount.** No count asks the item's own stack size (`amount = -1` becomes
  `getMaxStackSize()`); an explicit count is capped at one stack. A count of 0
  pulls nothing and charges nothing (upstream's `todo[0] == finalAmount`).
- **The out slot, first.** Before anything is pulled, a non-empty out slot of
  another item or components refuses the whole request, and so does a full one;
  the same kind leaves its free room (upstream's `return`s, in that order).
- **The walk.** The scanned inventories in scan order, the own cell and another
  scanner skipped as the inject tick skips them; each inventory's matching slots
  are extracted (`ItemResource::matches`, item and components) up to the wanted
  count, in **one transaction**.
- **The charge.** Only when something came out: the buffer is the saved `energy`
  and is written through `merge_data`, as the scan's price is.
- **The delivery.** `requestStraightToInventory` is **true** by default upstream,
  so a player's request goes straight into their inventory (`give_stack`, as
  `/give`, with the vanilla sync) and the out slot is left empty; with no player
  to give to, or a refused give, the pulled stack is written into the out slot
  (the reference's own fallback).
- **The command** keeps the port's reach/operator gate, like `scan` and `radius`.

### Red → green (the rules)

The three new rules were written first and stubbed (`request_price` answered 0,
`request_amount` and `out_slot_room` answered `None`, `request_charge` answered
`NoPower`, the lines `""`), and the suite was run **before** implementing them
(`ports/_shared/evidence/rftoolsstorage/slice7-red.log`, `TEST_EXIT:101`):

```
thread 'runtime::tests::a_request_with_a_count_costs_a_tenth_and_the_default_asks_a_whole_stack' (596079) panicked at src/runtime.rs:1226:9:
assertion `left == right` failed: an explicit count is cheaper
  left: 0
 right: 10
...
thread 'runtime::tests::a_request_refuses_an_out_slot_of_another_kind_or_a_full_one' (596078) panicked at src/runtime.rs:1251:9:
assertion `left == right` failed: an empty out slot has a stack of room
  left: None
 right: Some(64)
...
thread 'runtime::tests::a_request_charges_only_what_it_pulled_and_only_with_the_power_to_pay' (596077) panicked at src/runtime.rs:1275:9:
assertion `left == right` failed
  left: NoPower
 right: Paid(4990)
...
test result: FAILED. 32 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out
```

Implemented, then **35 passed, 0 failed** (`sdk-test.log`): the runtime's 31 (28 +
the request's price/amount, the out-slot guard and the charge) and the four glue
tests.

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built package | `e2e-request.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-request-control.log` | **FAIL** + `EXIT:1` — `{"error":"unknown item rftoolsstorage:storage_scanner"}` |
| `SELFTEST=1` (slice 6's inverted assertion) | `e2e-request-selftest.log` | **FAIL** + `EXIT:1` — the tick moved the stone |
| `REQUEST_SELFTEST=1` (this slice's inverted assertion) | `e2e-request-selftest-request.log` | **FAIL** + `EXIT:1` — *"the request pulled 32 stone out of the chest (128 -> 96) and charged 10 FE (5000 -> 4990), so this inverted assertion fails as it must"* |

What `e2e-request.log` asserts, in order (the earlier phases are slices 5–6's and
still pass): the scanner stands at radius **2** with one chest two blocks away
holding **128 stone** (slots 0 and 1, 64 each; the full barrel and the dirt chest
the inject phases left are removed, and two adjacent chests would merge, so the
chest is alone) and the buffer at **5,000**; `request <pos> minecraft:stone 32`
answers `pulled 32 minecraft:stone (4990/50000 FE)`, the **chest reads 96**, the
**buffer 4,990** (an explicit count is 10) and the **player's inventory holds
32 stone** — the reference's straight-to-inventory default. A request for
`minecraft:dirt` (nothing in the box holds it) answers `nothing to pull for
minecraft:dirt (4990/50000 FE)` and leaves the chest and the buffer unchanged. At
buffer **9** the same stone request answers `not enough power for 32
minecraft:stone: costs 10, have 9/50000 FE` — the price line — and pulls nothing.
The same request through `ctl command` (16 stone) also goes straight to the
player (his stone 32 → **48**), leaves the chest at **80** and the buffer at
**4,990**, and the out slot empty, as the reference's default does. The
**counterfactual** seeds the out slot with `minecraft:dirt`: the same stone
request answers `the out slot holds minecraft:dirt; request refused (5000/50000
FE)`, the chest stays at **80** and the buffer at **5,000**.

### Deviations this slice adds

1. **The out slot is a fallback, because the reference's default is.** Upstream's
   `requestStraightToInventory` defaults to true: a player's request goes into
   their inventory and the out slot is cleaned. The port follows that default
   (there is no config), so the out slot is written only when there is no player
   source or the give is refused. The harness's `ctl command` still carries the
   acting player, so the fallback write is not reachable in the leg; the guard
   (another kind or a full out slot) is, and is the counterfactual above.
2. **An explicit count is capped at one stack.** Upstream's `requestStack` is
   handed only 1 (shift) or -1 (default) by the GUI; the command surface has no
   shift, so a larger explicit count is clamped to the item's stack size rather
   than pulling several stacks into one out slot (which upstream's `grow` could
   not represent anyway).
3. **A full inventory throws the overflow** (`give_stack` is `/give`: what does
   not fit is thrown from the player's eyes), where upstream's
   `Inventory.add` returns false and keeps the whole stack in the out slot. The
   pin's give API does not report how much fit.
4. **No config**: `requestStraightToInventory`, `scannerNoRestrictions` and the
   rest are not carried; the port uses their defaults.

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| `/rftoolsstorage request <pos> <item> [<count>]`, its parsed reply | **tested** — `pulled 32 minecraft:stone (4990/50000 FE)`, `nothing to pull`, `not enough power … costs 10`, `the out slot holds …` (`e2e-request.log`) |
| the price: an explicit count 10, a whole stack 100 | **tested** — 10 in game; both and the amount rule in `a_request_with_a_count…` |
| the amount: default = the item's stack size, explicit capped, 0 pulls nothing | **tested** — `a_request_with_a_count…` (unit); the game's 32 is explicit |
| the out slot guard: another kind / a full slot refuses | **tested** — the dirt-seeded counterfactual leaves the chest untouched (`e2e-request.log`); `a_request_refuses_an_out_slot…` |
| the out slot fallback write (no player) | **not exercised** — the harness always has an acting player; `blocked(no console source)`, the reference's default makes it a fallback |
| the scanned-inventory pull (item and components, scan order, own cell skipped) | **tested** — the chest 128 → 96; the pull reuses `injectable_at` |
| charge only when something came out | **tested** — the dirt request leaves the buffer at 4,990; `a_request_charges…` |
| the buffer check before the walk | **tested** — buffer 9 refuses with the price line and pulls nothing; `a_request_charges…` |
| straight to the player (the reference's default) | **tested** — player 32 after the chat request, 48 after the command request |
| the GUI's insert-from-screen, give-from-screen, the list widget, the remote/tablet variant, XNet settings, the claimed-land check | **not ported** (later slices / `blocked(no permission query)`) |

### Traps this slice paid for

1. **`ctl command "/modcmd"` is not a console source.** The first leg expected the
   out slot to receive the 16 stone; the player got it instead (32 → 48) and the
   out slot stayed empty. The harness executes commands for the acting player even
   through `command`, so the reference's no-player fallback cannot be reached that
   way. Assert the default (inventory) instead of the fallback.
2. **`fits` source-scans `uses.json`, and a bare `CommandArgumentValue::Item(..)`
   pattern is read as building the SDK's `Item` type.** `fits --build 0b14f8a`
   refused with *"the type `Item` can no longer be built with a literal, and
   `src/support.rs:1914` builds it"* although the port never touches `Item`. The
   match lives in an `item_argument!` macro now (the `ports/toolbelt` precedent):
   the scan does not expand macros, and both builds fit.
3. **The request phases must keep the scanner's own slots empty.** The tick still
   runs during the `ctl wait`s; with a stack in the in or auto slot it would route
   it into the same chest the request is counting. `seed_slots "$SX" "$SY" "$SZ"
   ''` clears the container before each request phase.
4. **A `data merge block … {Items: […]}` replaces the whole list**, so seeding the
   out slot with dirt (the counterfactual) clears the in/auto slots too — harmless
   here, but it is why the phase reads the out slot after the merge, not before.

## Slice 8 — the scanner's give-from-screen path (version 0.2.8)

The gap line slice 7 left, verbatim from this file's gap list:

> the GUI's **insert-from-screen path** (`injectStackFromScreen`) and its
> **give-from-screen path** (`giveToPlayerFromScreen`, the list's click that hands
> a matching stack straight to the player without the out slot)

Slice 7's coverage table named it the last uncarried request-family method. The GUI list
stays a gap (the pin's screen is a fixed slot layout), but the **give** is a scanner
behaviour with no screen in it: `/rftoolsstorage give <pos> <item> [single]` does what
`StorageScannerTileEntity.giveToPlayerFromScreen` does — the click the storage control
screen module makes on a listed stack — priced the way it prices it, delivered where it
delivers, and **without the out slot** the request path has. It fits the **machines**
tier: a block entity's saved buffer, the neighbours' item capability and
`PlayerRef::give_stack` — no renderer and no new vanilla hook.

**Pin:** Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, mod API 0.2, game 26.3. **Version 0.2.8.**

### What it does

- **The price is the whole one.** `giveToPlayerFromScreen` checks
  `getStoredPower() < rfPerRequest` first and `consumeEnergy(rfPerRequest)` once after a
  give that took something: **100 FE for one item exactly as for a stack**. The
  tenth-price mode belongs to `requestStack` alone (`request_price`).
- **The amount.** `cnt = {single ? 1 : stack.getMaxStackSize()}`: `single` hands one
  item, no flag hands the item's own stack size (clamped at [`SLOT_LIMIT`] like every
  request).
- **No out slot at all.** No guard, no fallback write: the pulled stack goes straight into
  the player (`give_stack`, as `/give` — what does not fit is thrown from their eyes).
  A source with no player is refused **before** anything leaves an inventory, because
  there is no out slot to keep the stack in.
- **One transaction.** The walk extracts in scan order and the give happens inside the
  same transaction, so a give the game refuses aborts the walk instead of spending a
  chest's stone on nothing.
- **The walk** is the request path's: the scanned inventories in scan order, the own cell
  and another storage scanner skipped (upstream's `findInventories` never lists them),
  item and components matched as `ItemResource`. Upstream's `isItemEqual`
  (`ItemStack.isSameItem`) matches the item id only — see deviation 1.
- **The command** keeps the port's reach/operator gate, like `scan`, `radius` and
  `request`.

### Red → green (the rules)

The two new rules were written first and stubbed (`give_price` answered 0, `give_amount`
0, the lines `""`), and the suite was run **before** implementing them
(`ports/_shared/evidence/rftoolsstorage/slice8-red.log`, `TEST_EXIT:101`):

```
thread 'runtime::tests::a_give_is_the_full_price_whether_it_hands_over_one_item_or_a_stack' (3759699) panicked at src/runtime.rs:1380:9:
assertion `left == right` failed: a give is rfPerRequest
  left: 0
 right: 100
...
thread 'runtime::tests::the_give_reply_names_what_was_given_or_refuses_an_empty_walk' (3759716) panicked at src/runtime.rs:1417:9:
assertion `left == right` failed
  left: ""
 right: "gave 64 minecraft:stone (4900/50000 FE)"
...
test result: FAILED. 35 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out
```

Implemented, then **37 passed, 0 failed** (`sdk-test.log`): the runtime's 33 (31 + the
give's price/amount and its two reply lines) and the five glue tests. The charge reuses
slice 7's `request_charge`, so "paid only when something came out" is unchanged.

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built 0.2.8 package | `e2e-give.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-give-control.log` | **FAIL** + `EXIT:1` — `{"error":"unknown item rftoolsstorage:storage_scanner"}` |
| `GIVE_SELFTEST=1` (this slice's inverted assertion) | `e2e-give-selftest.log` | **FAIL** + `EXIT:1` — *"the give handed 64 stone to the player (chest 64 -> 0, player holds 64) and charged 100 FE (5000 -> 4900), so this inverted assertion fails as it must"* |

`e2e-give.log` re-runs every earlier phase (slices 1–7 still pass), then asserts:

```
before the give: chest 64 stone, energy 5000, player stone 0, out slot 'minecraft:dirt' (Slot 1b)
give stone: rftoolsstorage:storage_scanner: gave 64 minecraft:stone (4900/50000 FE)
after the give: chest 0 stone, energy 4900, player stone 64, out slot 'minecraft:dirt' (Slot 1b)
== a give with single hands one item and drains one ==
give single stone: rftoolsstorage:storage_scanner: gave 1 minecraft:stone (4800/50000 FE)
after the single give: chest 2 stone, energy 4800, player stone 65
== a give for a kind nothing holds refuses and charges nothing ==
give dirt: rftoolsstorage:storage_scanner: nothing to give for minecraft:dirt (4800/50000 FE)
after the refused dirt give: chest 2 stone, energy 4800, player dirt 0
== counterfactual: buffer 99 refuses the give with the price line and leaves the chest alone ==
give stone at 99 FE: rftoolsstorage:storage_scanner: not enough power for 64 minecraft:stone: costs 100, have 99/50000 FE
after the 99-FE refusal: chest 2 stone, energy 99, player stone 65
== a give on a block that is not a scanner is refused before anything is read ==
give on the chest: minecraft:chest: not a storage scanner
```

Two things make the transcript evidence rather than a print: the out slot still holds the
**request counterfactual's dirt** (slot `1b`) after the give — the same slot that refuses
a `request` is invisible to the give, which is the slice's whole point — and the chest's
reading moves 64 → **0** while the player's stone moves 0 → **64** for exactly **100** FE.
The single give then drains exactly one (chest 3 → 2, buffer 4,900 → 4,800, player 64 →
65), a kind nothing holds charges nothing, and the 99-FE leg is the fail-capable price
check (`costs 100`, chest untouched). `GIVE_SELFTEST=1` inverts the first assertion and
the run ends `FAIL:` + `EXIT:1`.

### Deviations this slice adds

1. **The match is item and components, not the item id alone.** Upstream's
   `isItemEqual` is `ItemStack.isSameItem`, so its give pulls *any* variant of the item
   (an enchanted book of any enchantment, a potion of any effect). The port keeps the
   request path's `ItemResource` match, so a click never hands back a different potion or
   enchantment than the one asked for; for the plain stacks the list is built from the two
   agree. A deliberate looseness upstream, not a defect: recorded as a deviation, not
   "fixed".
2. **A give with no player is refused.** Upstream's signature takes a `Player`; a command
   can come from the console. The port refuses that source before pulling, because the
   path has no out slot to keep the stack in — the alternative would destroy items.
   (Slice 7's out-slot fallback stays `blocked(no console source)`; the give has no
   fallback by design.)
3. **One transaction for walk + give.** Upstream extracts and gives slot by slot, so a
   give the player's inventory refuses could lose a stack. The port's give is
   all-or-nothing: a refused give aborts the walk.
4. **The overflow is thrown** (`give_stack` is `/give`: what does not fit is thrown from
   the player's eyes), where upstream's `giveToPlayer` does the same
   (`spawnAtLocation(stack, 1.05f)`) — the one place the two agree exactly.

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| `/rftoolsstorage give <pos> <item> [single]`, its parsed reply | **tested** — `gave 64 minecraft:stone (4900/50000 FE)`, `gave 1 … (4800/…)`, `nothing to give for …`, the price line `costs 100` (`e2e-give.log`) |
| the whole price: one item or a stack costs `rfPerRequest` | **tested** — 100 for the stack and 100 for `single` in game; `a_give_is_the_full_price…` |
| the amount: `single` → 1, no flag → the item's stack size | **tested** — chest 3 → 2 and player 64 → 65; `a_give_is_the_full_price…` |
| no out slot: the guard and the fallback are absent | **tested** — the dirt the request path refuses on is still there after the give, and the give still works (`e2e-give.log`) |
| straight into the player (no out slot write) | **tested** — player 0 → 64, chest 64 → 0, out slot unchanged |
| charge only when something came out | **tested** — the dirt give leaves the buffer at 4,800; the 99-FE give changes nothing |
| the buffer check before the walk, with the price | **tested** — `costs 100, have 99`, chest untouched |
| a non-scanner is refused | **tested** — `minecraft:chest: not a storage scanner` |
| a console source with no player | **not exercised** — the harness always has an acting player; refused by design (deviation 2) |
| the GUI list widget, its search/sort/compact/cycle, `injectStackFromScreen`, the storage control module, the remote/tablet variant, XNet settings, the claimed-land check | **not ported** (later slices / `blocked(no permission query)`) |

### Traps this slice paid for

1. **A `/data merge block … {Items: […]}` writes the list, not the slot.** Seeding one
   entry with `{Slot: 1b, …}` leaves it at **`Items[0]`** carrying `Slot: 1b`; reading
   `Items[1].id` finds nothing and the first run failed with *"the out slot holds '',
   expected the request counterfactual's dirt"* although the request guard could see it.
   Read the list position (and assert `Items[0].Slot` = `1b`), never the slot number as an
   index.
2. **The scanner's own slots must be empty while a give phase counts a chest.** The tick
   runs during every `ctl wait`; a stack in the in/auto slot would be routed into the same
   chest. `seed_slots "$SX" … ''` clears the container before the single-item phase.
3. **The give phase must not clear the out slot before the first give** — that dirt is the
   differential against the request path. It is cleared only after the stack give is
   asserted.
4. **`GIVE_SELFTEST` belongs right after the first assertion**, not at the end: the later
   phases need the state the give produced, and the inverted leg must fail on *this*
   slice's numbers (chest 64 → 0, 100 FE), not on a later phase's.
5. **The package version is what forces the launcher to recompile.** After the bump the
   launcher's `native-build` printed `Compiling rftoolsstorage (1 of 1)` and a new build
   tag; a leg without the bump can run the cached previous package (the slice 8 trap the
   brief named).

## Slice 9 — the scanner's insert-from-screen path (version 0.2.9)

The gap line slice 8 left, verbatim from this file's gap list:

> the GUI's **insert-from-screen path** (`injectStackFromScreen`; its
> give-from-screen path is slice 8, carried as `/rftoolsstorage give`)

It is the last of the scanner's screen-input methods. The GUI list stays a gap (the
pin's screen is a fixed slot layout), but the insert is a scanner behaviour with no
screen in it: `/rftoolsstorage insert <pos> <item> [count]` does what
`StorageScannerTileEntity.injectStackFromScreen` does — the screen control module's
insert button — priced the way it prices it, delivered where it delivers, and
without an out slot at all. It fits the **machines** tier: a block entity's saved
buffer, the neighbours' item capability and the player's inventory slot — no
renderer and no new vanilla hook.

**Pin:** Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, mod API 0.2, game 26.3. **Version 0.2.9.**

### What it does

- **The price is `rfPerInsert` (20), and only an emptied stack pays it.**
  `injectStackFromScreen` checks `getStoredPower() < rfPerInsert` first, walks the
  stack into the scanned inventories, and calls `consumeEnergy(rfPerInsert)` only
  `if (stack.isEmpty())`. A partial insert is **free**: what went in went in and the
  remainder stays with the player. (That is different from the tick, which charges
  each attempt even when nothing accepted it — slice 6.)
- **The order is the reference's.** Power first (below 20 refuses with the price
  line and nothing is read), then `checkForRoutableInventories` (the box must hold
  at least one inventory; upstream's `findInventories` records a cell only when its
  `ItemHandler.BLOCK` capability answers), then the walk.
- **The amount.** No count hands over the stack the player holds; an explicit count
  is capped at that stack (a count of 0 inserts nothing). `single`/shift do not
  exist here, unlike the give: the screen's insert always hands the stack over.
- **The hand.** The GUI's click is on `player.getItemInHand(MAIN_HAND)`, and its
  caller writes the remainder back into that slot. The command names an item, so it
  takes that item's matching stack from the player (the selected hotbar slot first,
  then the lowest slot), item and components as the request path matches, and writes
  the remainder back into the same slot.
- **One transaction.** The walk's writes and the player's remainder commit
  together: a refused write leaves every inventory and the player's stack as they
  were.
- **No out slot** and no out-slot guard: this path is the player's inventory, not
  the scanner container. A source with no player is refused before anything moves.
- **The command** keeps the port's reach/operator gate, like `scan`, `radius`,
  `request` and `give`.

### Red → green (the rules)

The two new rules were written first and stubbed (`insert_price` answered 0,
`insert_amount` `Some(0)`, `insert_charge` always `NoPower`, the lines `""`), and the
suite was run **before** implementing them
(`ports/_shared/evidence/rftoolsstorage/slice9-red.log`, `TEST_EXIT:101`):

```
thread 'runtime::tests::a_screen_insert_costs_one_rf_per_insert_and_only_when_the_stack_emptied' (475386) panicked at src/runtime.rs:1493:9:
assertion `left == right` failed: an insert is rfPerInsert
  left: 0
 right: 20
...
thread 'runtime::tests::the_insert_reply_names_what_went_in_and_what_did_not' (475396) panicked at src/runtime.rs:1538:9:
assertion `left == right` failed
  left: ""
 right: "inserted 64 minecraft:stone (4980/50000 FE)"
...
test result: FAILED. 37 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out
```

Implemented, then **39 passed, 0 failed** (`sdk-test.log`): the runtime's 35 (33 + the
insert's price/amount/charge and its four reply lines) and the four glue tests.

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built 0.2.9 package | `e2e-insert.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-insert-control.log` | **FAIL** + `EXIT:1` — `{"error":"unknown item rftoolsstorage:storage_scanner"}` |
| `INSERT_SELFTEST=1` (this slice's inverted assertion) | `e2e-insert-selftest.log` | **FAIL** + `EXIT:1` — *"the insert moved 64 stone from the player into the chest (player 64 -> 0, chest 0 -> 64) and charged one rfPerInsert (5000 -> 4980), so this inverted assertion fails as it must"* |

`e2e-insert.log` re-runs every earlier phase (slices 1–8 still pass), then asserts
(the log has every `ctl` reply):

```
== THE INSERT PATH: /rftoolsstorage insert <pos> minecraft:stone pushes the player's stack out, for one rfPerInsert when it emptied ==
before the insert: chest 0 stone, energy 5000, player stone 64
insert stone: rftoolsstorage:storage_scanner: inserted 64 minecraft:stone (4980/50000 FE)
after the insert: chest Items[0] = 64 x minecraft:stone, energy 4980, player stone 0
== an explicit count inserts that many: 10 of the player's 64, one rfPerInsert when they all went in ==
insert 10 stone: rftoolsstorage:storage_scanner: inserted 10 minecraft:stone (4960/50000 FE)
after the 10-stone insert: chest 74 stone, energy 4960, player stone 54
== counterfactual: a barrel with room for 32 takes 32 of the 64 and charges nothing (the stack did not empty) ==
insert stone into a barrel with room for 32: rftoolsstorage:storage_scanner: inserted 32 of 64 minecraft:stone; the rest stays with you, no charge (5000/50000 FE)
after the partial insert: barrel slot 26 = 64 stone, energy 5000, player stone 32
== counterfactual: a full barrel as the only inventory moves nothing, charges nothing and leaves the player's 64 stone ==
insert stone into a full barrel: rftoolsstorage:storage_scanner: inserted 0 of 64 minecraft:stone; the rest stays with you, no charge (5000/50000 FE)
after the full-barrel insert: barrel 64..64 stone, energy 5000, player stone 64
== a box with nothing routable refuses with 'there are no routable inventories' and charges nothing ==
insert stone into a scanner with no inventory in its box: rftoolsstorage:storage_scanner: there are no routable inventories (5000/50000 FE)
after the empty-box refusal: energy 5000, player stone 64
== an insert on a block that is not a scanner is refused before anything is read ==
insert on the chest: minecraft:chest: not a storage scanner
```

Three state transitions make the transcript evidence rather than a print: the
**chest's `Items[0]`** moves `none -> 64 x minecraft:stone` while the **player's**
stone moves `64 -> 0` for exactly **20** FE (one `rfPerInsert`); the partial barrel
takes **32 of 64** (its last slot `32 -> 64`) and the buffer does **not** move —
the free-on-partial rule, which is what distinguishes this path from the tick; and
the full barrel and the empty box both answer without a charge and leave the
player's 64 stone where it was. `INSERT_SELFTEST=1` inverts the first assertion and
the run ends `FAIL:` + `EXIT:1`.

### Deviations this slice adds

1. **The count is a command argument.** Upstream's click hands over the whole stack
   in the hand; the command takes an item (and optionally a count) from the
   player's inventory. The charge reads "the portion handed over emptied": with no
   count that is the whole stack (upstream's rule exactly); with a count it is the
   `n` items asked for, which is the only reading under which the count form has a
   price. The amount is capped at the stack the player actually holds.
2. **The stack is looked up, not read from the main hand.** The GUI's click always
   uses `getItemInHand(MAIN_HAND)`; a command names an item, so the port takes that
   item's matching stack (the selected hotbar slot first, then the lowest), which is
   the same stack whenever the player holds the item in hand. Item and components
   match, as the request path does (`ItemResource`); upstream's insert has no matcher
   at all — it inserts the very stack it was handed.
3. ~~**Every scanned inventory is routable**~~ — slice 6's deviation 1, closed by slice 12:
   `checkForRoutableInventories` now means "the box holds a **starred** inventory".
4. **A console source is refused** before anything is pulled: the path hands a
   player's stack over, and a console has no inventory. (The request path's out-slot
   fallback stays `blocked(no console source)`; the insert has no fallback by
   design.)

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| `/rftoolsstorage insert <pos> <item> [count]`, its parsed reply | **tested** — `inserted 64 … (4980/…)`, `inserted 10 … (4960/…)`, `inserted 32 of 64 … no charge`, `inserted 0 of 64 …`, `there are no routable inventories`, `nothing to insert` (unit), `not a storage scanner` (`e2e-insert.log`) |
| the price: one `rfPerInsert`, charged only when the stack emptied | **tested** — 5,000 → 4,980 for a full stack, 5,000 unchanged for 32-of-64 and 0-of-64; `a_screen_insert_costs…` |
| the amount: the held stack, an explicit count capped at it, 0 inserts nothing | **tested** — 64 and 10 in game; the cap and the 0 in `a_screen_insert_costs…` |
| power checked first | **tested** by `insert_charge` (19 → `NoPower`, 20 → `Paid(0)`); the command refuses with the price line before reading (the readout's order) |
| `checkForRoutableInventories` | **tested** — a box with only the scanner answers `there are no routable inventories` and charges nothing (`e2e-insert.log`) |
| the walk (scan order, own cell and another scanner skipped) | **tested by reuse** — the insert walk is the inject walk's (`scan_targets`); the game leg pushes into the chest two away and not into the scanner |
| the player's stack leaves the slot; the remainder stays | **tested** — player 64 → 0 after a full insert, 64 → 54 after 10, and 64 unchanged against a full barrel (`e2e-insert.log`) |
| one transaction (walk + the player's write) | unit-level by construction (`host.transaction`); not forced to abort in game |
| a console source with no player | **not exercised** — the harness always has an acting player; refused by design (deviation 4) |
| the GUI list widget and its controls, the storage control module, the remote/tablet variant, XNet settings, the claimed-land check | **not ported** (the list is the gap; `blocked(no permission query)`) |

### Traps this slice paid for

1. **The harness's `zero` is a paid reply too.** `inserted 0 of 64` is the full
   barrel's answer, and a grep for "inserted" alone would pass on it — every
   assertion here pins the whole line (count, wanted, item and the buffer).
2. **The partial case is the one that proves the rule.** A full barrel proves "a
   refused insert charges nothing", but only a barrel with **room for part** of the
   stack proves that a partial insert is free; seed 26 full slots and one with 32
   (`nearly_full_slots`), and the last slot's `32 -> 64` is the assertion.
3. **`/data merge block … {Items: […]}` replaces the whole list**, so the nearly-full
   and full barrels are each seeded from scratch, not grown from the previous phase.
4. **The scanner's own slots must be empty while the insert phase counts the
   chest** — the tick runs during every `ctl wait` and would route an in-slot stack
   into the same chest. `seed_slots "$SX" … ''` clears the container (the give
   phase's out-slot dirt with it) before the first insert.
5. **`INSERT_SELFTEST` belongs right after the first assertion**, on this slice's
   numbers (player 64 → 0, chest 0 → 64, 5,000 → 4,980), not at the end where a later
   phase's state would mask it.
6. **`launcher-game.sh env` exports `CONTROL_GAME`.** A default leg started from that
   env runs the *control* branch and fails with "there is no … storage_scanner to
   place" — run the default with `CONTROL_GAME=` (that log **is** the control leg;
   keep it as `e2e-insert-control.log`).

## Slice 10 — the scan's search filter (version 0.2.10)

The gap line slice 9 left, verbatim from this file's gap list:

> the GUI list widget's **sort, compact, cycle and visible-size controls** (its **search** is
> slice 10, carried as `scan`'s optional query)

and slice 5's deviation 2, which this slice closes:

> **`search` is not carried.** Upstream's `getMatcher` filters the list by item name or `@modid`;
> the port's readout is the unfiltered list, because the GUI that shows a filtered list is the gap
> below.

The slice is the **search half of the scanner's list widget**, carried as the readout's optional
term: `/rftoolsstorage scan <pos> [query]`. It fits the **machines** tier: the same block entity's
saved buffer and radius, the neighbours' item capability and the command the scan already is — no
renderer, no screen and no new vanilla hook. Upstream source read at
`fc1b18a7f070d0030671e1db1d3aab90699fd160`
(`StorageScannerTileEntity.getMatcher`/`makeSearchPredicate`, lines 475–499; the raw files were
read into `/tmp/opencode` and deleted after the findings were recorded).

**Pin:** Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, mod API 0.2, game 26.3. **Version 0.2.10.**

### What it does

- **The rule is `getMatcher`'s.** The query is lower-cased and split on whitespace; **every** word
  must match (upstream builds `matcher.and(...)`), and an empty query matches every kind
  (`if (matcher == null) matcher = s -> true`).
- **A word that starts with `@` is the namespace.** Upstream tests
  `Tools.getModid(s).toLowerCase().startsWith(split.substring(1))` — a **prefix**, not a contains, so
  `@min` matches `minecraft` and `@craft` does not.
- **Any other word is a contains on the item's name**, case-insensitively
  (`s.getHoverName().getString().toLowerCase().contains(split)`), so `dirt` matches *Dirt* and
  `ak lo` matches *Oak Log*.
- **The filter narrows the readout before the count is merged**, one entry a kind as before: a kind
  the query rejects is not listed, and when nothing matches the reply is `empty`.
- **The price does not change.** A filtered scan costs the same `rfPerRequest` (100 FE), charged
  before the walk and even when nothing matches: the readout *is* the list a request is made from
  (slice 5's deviation 1), and upstream's search narrows that same list.

### Red → green (the rule)

The three new rules (`matches_search`, `search_namespace`, `search_name`) and their four tests were
written first with the functions stubbed (the matcher `false`, the namespace `""`, the name `""`),
and the suite was run **before** implementing them
(`ports/_shared/evidence/rftoolsstorage/slice10-red.log`, `TEST_EXIT:101`):

```
thread 'runtime::tests::a_search_word_matches_the_name_case_insensitively' (37135) panicked at src/runtime.rs:1600:9:
the hover name is compared lower-cased
...
thread 'runtime::tests::the_search_name_comes_from_the_item_ids_path' (37153) panicked at src/runtime.rs:1664:9:
assertion `left == right` failed: the path's underscores are spaces
  left: ""
 right: "oak log"
...
test result: FAILED. 39 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
...
TEST_EXIT:101
```

Implemented, then **43 passed, 0 failed** (`sdk-test.log`): the runtime's 39 (35 + the four search
rules) and the four glue tests.

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built 0.2.10 package | `e2e-scanfilter.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-scanfilter-control.log` | **FAIL** + `EXIT:1` — `{"error":"unknown item rftoolsstorage:storage_scanner"}` |
| `SCAN_SELFTEST=1` (this slice's inverted assertion) | `e2e-scanfilter-selftest.log` | **FAIL** + `EXIT:1` — *"the 'dirt' query listed only minecraft:dirt 32 and not the stone 64 two blocks away …, so this inverted assertion fails as it must"* |

`e2e-scanfilter.log` re-runs every earlier phase (slices 1–9 still pass), then asserts the brief's
rig — scanner at S, radius 3, a chest at S+2 holding 64 stone, one at S+3 holding 32 dirt, the
buffer set back to 5,000 — with every `ctl` reply in the log:

```
== THE SCAN FILTER: the GUI list's search box — every word is '@modid' (a namespace prefix) or a case-insensitive name contains ==
scan @minecraft: rftoolsstorage:storage_scanner: minecraft:dirt 32, minecraft:stone 64 (4900/50000 FE); buffer now 4900
scan dirt: rftoolsstorage:storage_scanner: minecraft:dirt 32 (4800/50000 FE); buffer now 4800
scan stone: rftoolsstorage:storage_scanner: minecraft:stone 64 (4700/50000 FE); buffer now 4700
scan @nomatch: rftoolsstorage:storage_scanner: empty (4600/50000 FE); buffer now 4600
== the unfiltered scan still lists both — the differential for the filter ==
scan (no query): rftoolsstorage:storage_scanner: minecraft:dirt 32, minecraft:stone 64 (4500/50000 FE); buffer now 4500
```

Three facts make that more than a print: `@minecraft` lists **both** kinds while `dirt` and `stone`
each list **one** (the contains works on both names, and the namespace prefix keeps both); the buffer
walks **5,000 → 4,900 → 4,800 → 4,700 → 4,600 → 4,500**, so a filtered scan and the `empty` answer
each cost one `rfPerRequest`; and the unfiltered scan right after them lists both again — the
**differential** that proves the filter, not the rig, removed the stone from `dirt`. `SCAN_SELFTEST=1`
inverts the `dirt` assertion and the run ends `FAIL:` + `EXIT:1`.

### Deviations this slice adds

1. **The name is the item id's path, not `getHoverName()`.** Upstream compares the English hover name
   on the server (`Component.getString()` resolves the server's language map). The SDK exposes the
   hover name only on the client (`ItemsClientHost::hover_name` is `ClientSetup`; `Host` has no
   item-name read and `translate` is client-only), so the port compares the id's path with its
   underscores as spaces (`minecraft:oak_log` → `oak log`). That is identical for every item whose
   lang key is its path — all vanilla items and the modded items this build carries — and a mod item
   whose image is a hand-written name (`rftoolsstorage:storage_module0` → *Storage Module (T1)*) is
   found by its id's words rather than its display words.
2. **The query is a command term, not a text field.** Upstream's search is the GUI's `TextField`;
   the port has no screen for the list (still the gap), so the same rule is `scan`'s optional
   argument. The command word is a **greedy `text`**: Brigadier's `word` excludes `@`, so a `word`
   argument could not carry `@modid` at all (trap 1).

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| `/rftoolsstorage scan <pos> [query]`, its parsed reply | **tested** — `@minecraft` → both kinds, `dirt` → `minecraft:dirt 32`, `stone` → `minecraft:stone 64`, `@nomatch` → `empty`, each at its own buffer (`e2e-scanfilter.log`) |
| each word a case-insensitive contains on the name | **tested** — `dirt`/`stone` in game; `dirt`/`STONE`/`ak lo` and the negative in `a_search_word_matches_the_name_case_insensitively` |
| `@modid` a namespace **prefix** | **tested** — `@minecraft` in game; `@mine` true, `@craft` false, `@nomatch` false in `a_search_that_starts_with_at_matches_the_namespace_by_prefix` |
| every word ANDed; empty query matches all | **tested** — `@minecraft stone` true, `@minecraft dirt` false in `every_search_word_must_match_and_an_empty_search_matches_everything`; the in-game no-query differential |
| the price: one `rfPerRequest`, also for `empty` | **tested** — 4,900 → 4,600 → 4,500 in game (every query costs 100) |
| the name from the id path; the namespace | **tested** — `the_search_name_comes_from_the_item_ids_path` |
| the GUI's sort, compact, cycle and visible-size controls, the remote/tablet variant, XNet settings, the claimed-land check | **not ported** (the rest of the list; `blocked(no permission query)` for the claim) |

### Traps this slice paid for

1. **`@` is not in a Brigadier `word`.** The first usage sketch was `[query:word]`, and its character
   set (letters, digits, `_ - . +`) would have made `@minecraft` unparseable — the command would have
   refused the very assertion this slice rests on. The argument is the greedy `text` kind, which is
   the usage's last argument.
2. **Charge before the filter.** The price is spent before the walk (slice 5's order), so `@nomatch`
   costs 100 and answers `empty (…/50000 FE)`. A filter applied before `spend_power` would have made
   an unmatched scan free, which upstream's request path never does.
3. **The e2e's rig is the radius-3 one.** The brief's chests (S+2 stone 64, S+3 dirt 32) are the
   slice-5 rig; the filter phase reuses them at radius 3 rather than seeding new chests, and sets the
   buffer back to 5,000 first so its 4,900… is exact. Two adjacent chests are one double chest, so
   S+2 and S+3 stay two cells apart in a row.
4. **The unfiltered scan is the differential, not a cost.** Without it a filter that dropped
   *everything* would pass every per-query assertion; the last scan lists both kinds and proves the
   chests still hold them.
5. **`launcher-game.sh env` exports `CONTROL_GAME`** (slice 9's trap 6 still applies): the default
   leg runs with `CONTROL_GAME=` and the control leg with the export.

## Slice 11 — the scanner list's sort choice (version 0.2.11)

The gap line slice 10 left, verbatim from this file's gap list:

> the GUI list widget's **sort, compact, cycle and visible-size controls** (its **search** is
> slice 10, carried as `scan`'s optional query)

Slice 11 is the **sort** half, carried as the readout's saved choice:
`/rftoolsstorage sort <pos> <mode>` sets the GUI list's order and `scan` applies it. It fits the
**machines** tier: the same block entity's saved compound, the neighbours' item capability and the
readout the scan already is — no renderer, no screen, no new vanilla hook. Upstream read at
`fc1b18a7f070d0030671e1db1d3aab90699fd160`
(`modules/scanner/tools/SortingMode.java`, `modules/scanner/data/StorageScannerData.java`,
`modules/scanner/client/GuiStorageScanner.java` `updateContentsList`/`compareByMod`/`compareByTag`/
`findLargestTag`, `modules/scanner/blocks/StorageScannerTileEntity.java` `getSortMode`/`setSortMode`;
the raw files were read into `/tmp/opencode` and deleted after the findings were recorded).

**Pin:** Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, mod API 0.2, game 26.3. **Version 0.2.11.**

### The artefact's rules (read, not invented)

`SortingMode` is `AMOUNT_ASCENDING("Amount+")`, `AMOUNT_DESCENDING("Amount-")`, `MOD("Mod")`,
`TAG("Tag")`, `NAME("Name")`; `StorageScannerData.DEFAULT.sortingMode` is **`NAME`**, the order
every earlier slice printed. `GuiStorageScanner.updateContentsList`:

| mode | comparator | tie-break |
|---|---|---|
| `AMOUNT_ASCENDING` | `Comparator.comparing(ItemStack::getCount)` | none — `List.sort` is **stable**, so equal counts keep the server list's order |
| `AMOUNT_DESCENDING` | `Comparator.comparing(ItemStack::getCount).reversed()` | none — stable, same |
| `MOD` | `Tools.getId(s1).getNamespace().compareTo(…)` | then `getHoverName().getString().compareTo(…)` (raw, case-sensitive) |
| `TAG` | `findLargestTag(s1).compareTo(findLargestTag(s2))` | then the hover name (raw) |
| `NAME` | `Comparator.comparing(itemStack -> itemStack.getHoverName().getString())` | n/a |

The port reads the display name server-side as the item id (slice 10's deviation 1, the hover name
is client-only), so `Name` is the item id's order, `Mod` is the namespace then the id (the tie
upstream breaks on the hover name), and the amount sorts are stable over `merge_counts`' first-seen
order — the walk's order, the server list's analogue. `merge_counts` therefore no longer sorts by
id; it keeps the order the walk met each kind, and `sort_found` applies the mode (the default
`Name` still prints the id order, so every earlier leg is unchanged).

`TAG` is **`blocked(no item-tag enumeration)`**: upstream sorts by the "largest" tag an item is in
(`findLargestTag`), which needs the set of tags an item belongs to. The SDK's `Tags` service
(`crates/horizon-mod-vocab/src/world/tags.rs`) answers only `key`, `is_in_tag(item, TagKey)` and a
tag's members (`items`/`fluids`/`blocks`), and `surface.json` confirms there is no `Tags::names` or
item→tags read — forward membership only. The command refuses `Tag` with a line naming the gap, and
a saved `TAG` (only another build could write one) reads back as `NAME`.

The saved key is upstream's `sortMode` (`Value.createEnum("sortMode", …)`); the value is the enum's
serialized name (`AMOUNT_DESCENDING`), as `StorageScannerData.CODEC` writes it.

### Red → green (the rules)

The three sort rules were written first with the functions stubbed (`description`/`serialized_name`
returned `""`, `from_description` `None`, `from_saved` `Name`, `available` `false`, `sort_found`
returned its input), and the suite was run **before** implementing them
(`ports/_shared/evidence/rftoolsstorage/slice11-red.log`, `TEST_EXIT:101`):

```
thread 'runtime::tests::the_list_modes_are_the_gui_s_five_choices_and_default_to_name' (55349) panicked at src/runtime.rs:1770:9:
assertion `left == right` failed
  left: ""
 right: "Amount+"
...
thread 'runtime::tests::amount_sorting_is_stable_so_equal_counts_keep_the_walk_order' (55340) panicked at src/runtime.rs:1895:9:
assertion `left == right` failed: the ascending direction is stable too
  left: ["minecraft:dirt", "minecraft:sand", "minecraft:stone"]
 right: ["minecraft:stone", "minecraft:dirt", "minecraft:sand"]
...
thread 'runtime::tests::the_scan_counts_each_kind_once_across_the_inventories_it_found' (55352) panicked at src/runtime.rs:1351:9:
assertion `left == right` failed: the walk's first-seen order is the base the amount sort's stability keeps
  left: "minecraft:dirt"
 right: "minecraft:stone"
...
test result: FAILED. 42 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
TEST_EXIT:101
```

Implemented, then **46 passed, 0 failed** (`sdk-test.log`): the runtime's 42 (39 + the three sort
rules) and the four glue tests.

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built 0.2.11 package | `e2e-sort.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-sort-control.log` | **FAIL** + `EXIT:1` — `{"error":"unknown item rftoolsstorage:storage_scanner"}` |
| `SORT_SELFTEST=1` (the `Amount-` reply must not start with stone) | `e2e-sort-selftest.log` | **FAIL** + `EXIT:1` — *"the Amount- scan started with minecraft:dirt 64 and not the stone 32 …"* |

`e2e-sort.log` re-runs every earlier phase (slices 1–10 still pass), then asserts the brief's rig —
scanner at S, radius 3, chest S+2 = **32 stone**, chest S+3 = **64 dirt**, buffer 5,000 — with every
`ctl` reply in the log:

```
== THE SORT CHOICE: the GUI list's sort — Amount+, Amount-, Mod, Name (Tag is blocked at this pin) ==
sort Amount-: rftoolsstorage:storage_scanner: sort Amount-
saved sortMode: AMOUNT_DESCENDING
scan Amount-: rftoolsstorage:storage_scanner: minecraft:dirt 64, minecraft:stone 32 (4900/50000 FE); buffer now 4900
sort Amount+: rftoolsstorage:storage_scanner: sort Amount+
scan Amount+: rftoolsstorage:storage_scanner: minecraft:stone 32, minecraft:dirt 64 (4800/50000 FE)
sort Name: rftoolsstorage:storage_scanner: sort Name
scan Name: rftoolsstorage:storage_scanner: minecraft:dirt 64, minecraft:stone 32 (4700/50000 FE)
== the Mod order puts a rftoolsstorage stack after both minecraft kinds ==
sort Mod: rftoolsstorage:storage_scanner: sort Mod
scan Mod: rftoolsstorage:storage_scanner: minecraft:dirt 64, minecraft:stone 32, rftoolsstorage:storage_module0 1 (4600/50000 FE)
```

Three facts make that evidence rather than a print: the same two chests answer **dirt-first** under
`Amount-` and **stone-first** under `Amount+`, so the order is the mode, not the rig; `Name` answers
the dirt first again — the differential against `Amount+` — while the id order (`dirt` < `stone`)
agrees with `Amount-` on this rig by coincidence, which is why `Amount+` is the leg that moves; and
the third chest's `rftoolsstorage:storage_module0` lands **after both** `minecraft:` kinds under
`Mod` (`minecraft` < `rftoolsstorage`). The saved compound reads `AMOUNT_DESCENDING` after the
command, and the **relaunch** leg sets `Amount-` on the search phase's restored rig, quits, re-enters
and reads `minecraft:stone 64, minecraft:dirt 32` back with `sortMode` still `AMOUNT_DESCENDING`
(`relaunch: buffer 4800 -> 4800, radius 3, sort AMOUNT_DESCENDING; scan: … minecraft:stone 64,
minecraft:dirt 32 (4700/50000 FE)`). `SORT_SELFTEST=1` inverts the first `Amount-` assertion and the
run ends `FAIL:` + `EXIT:1`.

### Deviations this slice adds

1. **`TAG` is refused** (`blocked(no item-tag enumeration)`, above): the other four modes are carried.
2. **The tie-break is the item id, not the hover name**, for `Name` and for `Mod`'s same-namespace
   tie: upstream compares `getHoverName().getString()`, which the SDK exposes only on the client
   (slice 10's deviation 1). For every vanilla item and every carried mod item whose lang key is its
   path the two agree; a hand-named mod item sorts by its id's words.
3. **The amount sort's base order is the scan walk's** (`x`, then `y`, then `z`, then slot): upstream
   sorts the server's per-inventory list stably, which this port's merged readout replaces. Equal
   counts keep that first-seen order, which is the artefact's own tie rule (a stable sort with no
   secondary key), not a new one.

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| `/rftoolsstorage sort <pos> <mode>`, its parsed reply | **tested** — `sort Amount-`, `sort Amount+`, `sort Name`, `sort Mod` (`e2e-sort.log`) |
| the four carried orders | **tested** — dirt-first/stone-first/dirt-first/module-last in game; the unit rules in `the_scan_list_sorts_by_the_chosen_mode` |
| the saved choice (`sortMode`, serialized enum) | **tested** — `AMOUNT_DESCENDING` read after the command and after a relaunch, with the same order (`e2e-sort.log`) |
| the amount tie-break (stable) | **tested** — `amount_sorting_is_stable_so_equal_counts_keep_the_walk_order`; the in-game rig has no tie |
| `Mod` groups the namespace then the id | **tested** — the module after both `minecraft:` kinds; the unit rule |
| `Name` is the default and the id order | **tested** — the default scans of every earlier leg, plus `Name` in this one; the unit rule |
| `Tag` | **blocked(no item-tag enumeration)** — the command refuses it with a line naming the gap |
| the GUI list widget itself, compact/cycle/visible-size, the remote/tablet variant, XNet settings, the claimed-land check | **not ported** (the screen is a fixed slot layout; `blocked(no permission query)` for the claim) |

### Traps this slice paid for

1. **The brief's rig is not the search phase's rig.** The search phase's chests are 64 stone / 32
   dirt; the sort assertion needs 32 stone / 64 dirt, so the phase re-seeds both, then restores them
   (and `Name`) so the relaunch, inject, request, insert and give legs keep their numbers. Seeding a
   chest with `setblock` + `item replace` is the clean way; `data merge` would replace the whole list.
2. **The module chest must not be adjacent.** Two adjacent chests join (slice 6's trap); the module
   chest goes two blocks the **other** way on x and is removed after the `Mod` phase, so no later
   scan or inject walk sees it.
3. **`sort` is a `word`, and `+`/`-` are in Brigadier's word set.** `Amount+` and `Amount-` parse;
   a `text` would be greedier than a single word and swallow the next argument if one is added later.
4. **The saved key is a string.** `data get block … sortMode` prints the quoted enum name; the port
   stores `AMOUNT_DESCENDING`, not the label `Amount-`, so the command's vocabulary and the saved
   value stay separate (the label is the GUI's, the serialized name is the codec's).
5. **The version bump is what forces the launcher to recompile.** With `0.2.11` the build printed
   `Compiling rftoolsstorage (1 of 1)` and a new build tag; without it the cached 0.2.10 package runs.

## Slice 12 — the scanner's routable star list (version 0.2.12)

The gap line slice 11 left, verbatim from [`## Gaps`](#gaps-the-rest-of-the-mod) and slice 6's
deviation 1:

> the XNet access settings and its `routable` star list (the port treats every scanned
> inventory as routable — slice 6's deviation 1)

The slice is the **star half**: the GUI's per-inventory "Routable: Yes/No" choice
(`GuiStorageScanner.addStorageLine`, under the list's "All routable inventories" label), carried as
`/rftoolsstorage routable <pos> <target> <on|off>`. It fits the **machines** tier: one more key in
the scanner's saved compound, the same routing walks and the same item capability — no renderer, no
screen, no new vanilla hook. The XNet **access settings** (`InventoryAccessSettings`: per-inventory
input/output permissions per path) stay the gap: they are a different feature, fed by XNet, and no
part of the star list. Upstream read at `fc1b18a7f070d0030671e1db1d3aab90699fd160`
(`StorageScannerTileEntity.java`, `GuiStorageScanner.java`, `InventoryAccessSettings.java`) and
McJtyLib `ef393e60` `BlockPosTools.java`; the raw files were read into `/tmp/opencode` and deleted
after the findings were recorded.

**Pin:** Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, mod API 0.2, game 26.3. **Version 0.2.12.**

### The artefact's rules (read, not guessed)

- **The default is an empty set.** `private final Set<BlockPos> routable = new HashSet<>();` — a
  field, not part of `StorageScannerData` (which holds `radius`, `exportC`, `wideview` and
  `sortingMode` only). Nothing seeds it, so **a freshly scanned inventory is not routable**: an
  upstream scanner pushes nothing, requests nothing and refuses an insert with *"There are no
  routable inventories!"* until the player stars an inventory. The port starts the same way; a
  block saved with no `routable` key reads as the empty set.
- **The saved shape is a list of int-array compounds.** `saveAdditional` writes
  `tag.put("routable", list)` where each entry is `BlockPosTools.write(c)`:
  `{c: [I; x, y, z]}`. `loadAdditional` reads the same list, and `BlockPosTools.read` returns null
  for an empty array, so an unreadable entry is dropped; a `Set` also holds a position once. The
  port writes and reads exactly that (in game: `routable` reads back as
  `[{c: [I; 12, 102, 3]}]`, and the key is simply absent before the first star).
- **The star filters routing, not the list.** `injectStackInternal` (the tick and the screen insert),
  `requestItem` (the request/give pulls) and `checkForRoutableInventories` all test
  `isRoutable(p)`; `getInventoryForBlock`/`countItems(..., starred=false)` do **not** — the GUI's
  list shows every inventory in the box regardless of its star. The port's `scan_targets` (the one
  walk every routing path uses) filters by the set, and `scan_found` (the readout) does not.
- **The GUI's toggle is a set membership**, one inventory at a time ("Routable: Yes/No"), and
  `toggleRoutable` calls `setChanged()`. The port's `on`/`off` are idempotent and save the set with
  the block, so it survives a relaunch (`block_entity` saved compound).
- **A stale star is inert.** The set keeps a position whose inventory is gone; the walk tests the
  capability at the cell, so nothing happens until an inventory is back — `checkForRoutableInventories`
  too (upstream's `level.getBlockEntity(p) != null`).

### What the slice does

- **`runtime`** (pure, tested): [`is_routable`] (the set's `contains`), [`star`] (add/remove one cell,
  idempotent, other cells kept), [`routing_target`] (`injectable_at` **and** starred — upstream's
  `!p.equals(getBlockPos()) && isRoutable(p)`), [`routable_line`] (the reply).
- **`support`**: `KEY_ROUTABLE = "routable"`, `saved_routable` (the list → a de-duplicated set, the
  malformed entries dropped), `routable_tag` (the set → the same list), the command
  `routable <pos> <target> <on|off>` (the target must be a cell the GUI's list could show: in the
  scan box, with an item capability, never the scanner itself), and the `routable: &[[i32; 3]]`
  parameter on `scan_targets`, `pull_request`, `pull_to_player`, `insert_to_inventories`,
  `has_routable` and `inject_stack`.
- **Unchanged**: the readout (`scan`) lists every inventory in the box, the scan's price, the sort,
  the inject tick's per-attempt `rfPerInsert` (paid even when nothing is routable, as upstream's
  tick pays it), the request/give prices and the insert's pay-only-when-emptied rule.
- **The earlier legs keep their behaviour by starring their chests**: the inject/request/give/insert
  phases now call `routable … on` for the chest (and the refusing barrel) they route into, which is
  what a player does in the GUI. The star is a real behaviour change from 0.2.11 — a scanner with
  nothing starred routes nothing — and the e2e proves both sides.

### Red → green (the rules)

The three rules were written first with `is_routable`/`star`/`routable_line` stubbed
(`false`/`Vec::new()`/`""`) and `routing_target` ignoring the star, and the suite was run
**before** implementing them (`ports/_shared/evidence/rftoolsstorage/slice12-red.log`,
`TEST_EXIT:101`):

```
---- runtime::tests::a_fresh_scanners_star_list_is_empty_and_a_star_switches_one_cell stdout ----

thread 'runtime::tests::a_fresh_scanners_star_list_is_empty_and_a_star_switches_one_cell' (85089) panicked at src/runtime.rs:1979:9:
assertion `left == right` failed: a press adds the cell
  left: []
 right: [[8, 102, 3]]
...
thread 'runtime::tests::the_walk_skips_a_cell_that_is_not_starred' (85130) panicked at src/runtime.rs:2009:9:
an unstarred inventory is not routable even though the scan lists it
...
thread 'runtime::tests::the_star_reply_names_the_cell_and_its_state' (85127) panicked at src/runtime.rs:2025:9:
assertion `left == right` failed
  left: ""
 right: "routable 8 102 3 on"
...
test result: FAILED. 46 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out
TEST_EXIT:101
```

Implemented, then **50 passed, 0 failed** (`sdk-test.log`, `slice12-test.log`): the runtime's 45
(42 + the three star rules) and the five glue tests, one of them new
(`the_routable_set_is_upstreams_list_of_int_array_compounds` — the saved shape and its malformed
entries). `uses.json` grew from 537 to **540 API items** (the `BlockPos` argument's pattern, the
`Tag::IntArray` and one more method).

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built 0.2.12 package | `e2e-routable.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-routable-control.log` | **FAIL** + `EXIT:1` — `{"error":"unknown item rftoolsstorage:storage_scanner"}` |
| `ROUTABLE_SELFTEST=1` (the un-starred chest must *not* have taken the stack) | `e2e-routable-selftest.log` | **FAIL** + `EXIT:1` — *"the un-starred chest A stayed empty (0) and the starred B took the 64 stone (energy 4980), so the star filtered routing; this inverted assertion fails as it must"* |
| the first reaching run (kept: it found the tick-charge trap) | `e2e-routable-first-run.log` | **FAIL** + `EXIT:1` — *"the unstarred attempt left 0, expected one rfPerInsert off 5000 (4980)"* |

`e2e-routable.log` re-runs every earlier phase (slices 1–11 still pass, with the routing phases
starring their chests), then asserts the brief's rig — scanner at S, radius 2, two empty chests two
blocks away (A at S+2 on **x**, B at S+2 on **z**), sort `Name`, buffer 20 for the first attempt —
with every `ctl` reply in the log:

```
saved routable (default): Found no elements matching routable
no star: in-slot 64, A 0, B 0, energy 0
star B: rftoolsstorage:storage_scanner: routable 12 102 3 on
star A: rftoolsstorage:storage_scanner: routable 14 102 1 on
un-star A: rftoolsstorage:storage_scanner: routable 14 102 1 off
saved routable (B only): 12, 102, 1 has the following block data: [{c: [I; 12, 102, 3]}]
B starred, A unstarred: in-slot '', A 0, B 64, energy 4980
chest at 14,102,1: 32 x minecraft:dirt
scan with A unstarred: rftoolsstorage:storage_scanner: minecraft:dirt 32, minecraft:stone 64 (4900/50000 FE); buffer now 4900
star A again: rftoolsstorage:storage_scanner: routable 14 102 1 on
un-star B: rftoolsstorage:storage_scanner: routable 12 102 3 off
A re-starred, B unstarred: in-slot '', A 96, B 64, energy 4980
saved routable after the relaunch: 12, 102, 1 has the following block data: [{c: [I; 14, 102, 1]}]
after the relaunch: in-slot '', A 160, B 64, energy 4980
```

Five facts make that evidence rather than a print: **the default set is empty** — `data get` answers
`Found no elements matching routable`, and with `energy: 20` the tick pays exactly one attempt
(→ 0) while the 64 stone stays in the in-slot and **both** chests read 0; **the star is what lets
the same stack go** — after starring B and un-starring A the very stack that stayed is routed to B
(64) for one `rfPerInsert` (5,000 → 4,980), A still 0; **the scan still lists the un-starred
inventory** — A, seeded with 32 dirt after the walk, is in the reply
(`minecraft:dirt 32, minecraft:stone 64`), so the set filtered routing, not the list; **the
membership is the rule, not the walk order** (B is first in scan order, so re-starring A and
un-starring B makes A the recipient — the dirt chest's 96 is its 32 dirt plus the new 64 stone,
B unchanged); and **the saved list survives a relaunch** — the block reads back
`[{c: [I; 14, 102, 1]}]` (A only) after quit and re-entry, and the next stack still goes to A
(160) while the un-starred B stays at 64. The one paid attempt with nothing starred is the tick's
own rule (slice 6), not a gap: upstream charges `rfPerInsert` after `injectStackInternal` whatever
the walk did.

### Deviations this slice adds

1. **A command, not a screen.** Upstream's star is the list line's "Routable: Yes/No" choice
   (`GuiStorageScanner.addStorageLine`); the port's list is still a gap (slice 5's deviation 1), so
   the same set membership is `/rftoolsstorage routable <pos> <target> <on|off>`. The command takes
   `on`/`off` rather than toggling, because a command should be idempotent; `runtime::star` is the
   set operation either way.
2. **The target must be an inventory in the current box.** The GUI can only star a line its list
   shows, and the list is every inventory in the box: the command refuses the scanner's own cell, a
   cell outside the box and a cell with no item capability. Upstream's `toggleRoutable` itself would
   accept any position; the saved shape and the walk are the same, only the surface is narrower.
   A star whose inventory later goes away stays saved and is inert (the walk asks the capability).
3. **The star list is the only half of the XNet surface carried.** The per-inventory
   `InventoryAccessSettings` (an input/output permission for the GUI, the screen and automation,
   plus a matcher) arrives from XNet and is still a gap; with no settings the port's access tests
   are upstream's `!inventoriesFromXNet.contains(p)` (true), so every cell the star allows is open
   to every path. The scan's list and price are untouched by the star (upstream passes
   `starred=false` for the list).
4. **A stale star costs nothing.** Upstream's `findInventories` records the box's inventories each
   scan; the port walks the box each time and tests the capability, so a saved star on an empty
   cell is skipped exactly as an unstarred one (the e2e's empty-box insert reaches the refusal with
   CHEST_X still in the saved list).

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| `/rftoolsstorage routable <pos> <target> <on\|off>`, its parsed reply | **tested** — `routable 12 102 3 on`, `routable 14 102 1 on`, `routable 14 102 1 off` (`e2e-routable.log`) |
| the default: a fresh scanner routes nothing | **tested** — the saved key is absent (`Found no elements matching routable`), the tick pays one `rfPerInsert` and both chests stay empty (`e2e-routable.log`); `a_fresh_scanners_star_list_is_empty_and_a_star_switches_one_cell` |
| the star filters the routing walks (tick here; the request/give/insert walk uses the same `scan_targets`) | **tested** — only the starred B receives; A stays empty while unstarred (`e2e-routable.log`); `the_walk_skips_a_cell_that_is_not_starred`; the earlier routing phases now star their chests and still pass |
| the scan still lists an un-starred inventory | **tested** — A's 32 dirt appears beside B's 64 stone with A unstarred (`e2e-routable.log`) |
| the saved shape (`routable` = `[{c: [I; x, y, z]}]`) and its round trip | **tested** — in game the block reads `[{c: [I; 12, 102, 3]}]`, and after a relaunch `[{c: [I; 14, 102, 1]}]` (`e2e-routable.log`); `the_routable_set_is_upstreams_list_of_int_array_compounds` (malformed entries dropped) |
| re-starring restores the walk | **tested** — A unstarred → starred becomes the recipient (96), B unstarred (`e2e-routable.log`) |
| the set survives a relaunch | **tested** — the saved list and the routing both survive (`e2e-routable.log`) |
| `checkForRoutableInventories` = a **starred**, loaded inventory | **tested by reuse** — the insert's empty-box leg refuses with the saved star on the removed chest (`e2e-routable.log`, the insert phase) |
| XNet access settings (per-path permissions, the matcher) | **not ported** (needs XNet; the star list is separate — deviation 3) |
| the GUI list widget itself, compact/cycle/visible-size, the remote/tablet variant, the claimed-land check | **not ported** (the screen is a fixed slot layout; `blocked(no permission query)` for the claim) |

### Traps this slice paid for

1. **The tick charges on every tick while the stack stays.** An unstarred walk moves nothing, so the
   in-slot keeps its stack and the next tick pays another `rfPerInsert` — 5,000 FE is gone in 250
   ticks, and the "energy −20" assertion read 0 on the first run. A tick-independent assertion is
   slice 6's: set `energy: 20`, one attempt is paid (→ 0) and the stack is still there. The failed
   run is kept as `e2e-routable-first-run.log`.
2. **The walk is x-major, so the z chest comes first.** The scan order is x, then y, then z: a chest
   at S+(0, 0, +2) sorts before one at S+(+2, 0, 0). Star exactly one of them for every directed
   assertion; "both starred" would make every stack go to the z chest and look like a bug.
3. **`data get` of the key prints differently by state.** Absent: `Found no elements matching
   routable`. Present: `[{c: [I; 12, 102, 3]}]` (an int array, `I;`, spaces after the commas) —
   the saved-shape assertion parses exactly that, which is also the upstream `BlockPosTools` shape.
4. **`fill_chest` recreates the block but not the star.** The star is a position in the scanner's
   saved compound, so replacing a chest (or chest → barrel → chest) at the same cell keeps it
   starred — which is why the later inject/insert phases' barrels are still routable.
5. **The earlier routing legs are a real behaviour change.** With the empty default, every chest the
   inject/request/give/insert phases route into has to be starred first; the phase adds the calls
   (and the e2e's own star leg is between the relaunch and the inject phases). A leg that forgets
   one fails with the chest untouched and the stack still in the slot — not a port bug.

## Slice 13 — the scanner's export choice (version 0.2.13)

The gap line slice 12 left, verbatim from this file's gap list and slice 12's own
next-slice note:

> the storage scanner's remaining half: the GUI list widget's **compact, cycle and
> visible-size controls** (its **search** is slice 10, its **sort** is slice 11, its
> **routable star list** is slice 12)

The slice is the list's **export choice** and the **row selection** it uses:
`/rftoolsstorage export <pos> <current|first>` sets `StorageScannerData.exportC`
(the GUI's `exportToStarred` "Export to current container" choice) and
`/rftoolsstorage select <pos> <target>` names the row the list would select
(`getInventoryForBlock`'s `lastSelectedInventory`). Under `current` the tick's GUI-slot
stack goes **only** into that inventory and refuses rather than falling through to the
starred walk. It fits the **machines** tier: one saved flag and one saved cell in the
scanner's compound, the routing walk it already has, no renderer, no screen, no new
vanilla hook. Upstream read at `fc1b18a7f070d0030671e1db1d3aab90699fd160`
(`StorageScannerTileEntity.java`, `data/StorageScannerData.java`,
`client/GuiStorageScanner.java`; the raw files were read into `/tmp/opencode` and deleted
after the findings were recorded).

**Pin:** Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`, horizon-mixins
`e59da9094c0fc2fdda6c627fe9eff22dec6a906f0`, mod API 0.2, game 26.3. **Version 0.2.13.**

### The artefact's rules (read, not invented)

- **The choice is `exportC`.** `StorageScannerData` is `(radius, exportC, wideview,
  sortingMode)` with `DEFAULT` `(1, false, true, NAME)`, and the codec key is
  **`exportc`**. `GuiStorageScanner.exportToStarred` has two choices — "Export to current
  container" and "Export to first routable container" — and
  `setCurrentChoice(isExportToCurrent() ? 0 : 1)`: `exportC = true` is the **current**
  container, `false` (the default) the **first routable** one, the walk every slice since
  6 uses.
- **It affects the tick's GUI slot only.** `tickServer` passes `exportC` to
  `injectStackInternal` for `SLOT_IN` and `false` for `SLOT_IN_AUTO`;
  `injectStackFromScreen` also passes `false`. So the automation slot and the screen's
  insert always walk.
- **The selected attempt is the only attempt.** With `toSelected` and a real
  `lastSelectedInventory`, `injectStackInternal` tries that one block entity (not another
  scanner, not a null one), inserts what it will, and **returns** with the remainder: a
  selected container that refuses leaves the stack in the slot. It never falls through to
  the walk.
- **The selection is the list's row.** `getInventoryForBlock(cpos)` sets
  `lastSelectedInventory = cpos`, then lists that row's inventory — or, for the list's
  first "All routable" row, `(-1, -1, -1)`, every starred inventory. The selected attempt
  ignores that sentinel (`getY() != -1`) and does **not** test `isRoutable` (the list shows
  every inventory in the box); the star filters the walk alone.
- **Upstream's field is transient.** `lastSelectedInventory` is a plain field with no
  saved key, so a relaunch loses it and a `current` scanner with no selection falls back
  to the walk.

### What the slice does

- **`runtime`** (pure, tested): [`ExportMode`] — `word`/`from_word` (`current`,
  `first`), `saved`/`from_saved` (the `exportC` boolean, default `First`) —,
  [`ExportRoute`] and [`export_route`] (`Only(selected)` under `Current` with a
  selection, `Walk` otherwise), [`export_line`] and [`selection_line`].
- **`support`**: `KEY_EXPORT = "exportc"` and `KEY_SELECTED = "selected"`, the
  `saved_export`/`saved_selection`/`selection_tag` readers and writer, the two commands
  (their replies `export current|first` and `select x y z`), and the `route` parameter on
  `inject_stack`: `Only(at)` builds its target list from `injectable_at` alone — the own
  cell and another scanner skipped, no star and no radius, upstream's selected branch —
  and the tick asks for the route on the **In** step only.
- **The selection is saved** (deviation 11): upstream's transient field becomes a cell in
  the block's compound, so a relaunch keeps both the mode and the row.
- **Unchanged**: the scan readout (still the whole box), the star's filter on the walks,
  the inject/request/give/insert paths and their prices.

### Red → green (the rules)

The three rules were written first with `word`/`from_word`/`export_line`/`selection_line`
stubbed (`""`/`None`), `saved` `false`, `from_saved` always `First` and `export_route`
always `Walk`, and the suite was run **before** implementing them
(`ports/_shared/evidence/rftoolsstorage/slice13-red.log`, `TEST_EXIT:101`):

```
thread 'runtime::tests::the_current_choice_sends_the_stack_only_to_the_selected_inventory' (131071) panicked at src/runtime.rs:2139:9:
assertion `left == right` failed: the current-container choice exports into the selected inventory
  left: Walk
 right: Only([12, 102, 3])
...
thread 'runtime::tests::the_export_and_selection_replies_name_the_choice_and_the_cell' (131072) panicked at src/runtime.rs:2163:9:
assertion `left == right` failed
  left: ""
 right: "export current"
...
thread 'runtime::tests::the_export_choice_is_upstreams_exportc_flag_and_defaults_to_the_walk' (131073) panicked at src/runtime.rs:2109:9:
assertion `left == right` failed
  left: None
 right: Some(Current)
...
test result: FAILED. 50 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

Implemented, then **54 passed, 0 failed** (`sdk-test.log`, `slice13-test.log`): the
runtime's 48 (45 + the three export rules) and the six glue tests, one of them new
(`the_export_choice_and_the_selection_round_trip_through_the_saved_compound`).

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built 0.2.13 package | `e2e-export.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-export-control.log` | **FAIL** + `EXIT:1` — `{"error":"unknown item rftoolsstorage:storage_scanner"}` |
| `EXPORT_SELFTEST=1` (the selected chest must *not* have taken the stack) | `e2e-export-selftest.log` | **FAIL** + `EXIT:1` — *"the current-container export sent the 64 stone to the selected B (64) and left A empty (0) … so this inverted assertion fails as it must"* |
| the first reaching run (kept: it found the charge-trap in an extra assertion) | `e2e-export-first-run.log` | **FAIL** + `EXIT:1` — *"the walk left 5000, expected one rfPerInsert off 5000"* |

`e2e-export.log` re-runs every earlier phase (slices 1–12 still pass), then asserts the
brief's rig — scanner at S, radius 2, two empty chests two blocks away (A at S+2 on x,
B at S+2 on z, so B is first in the x-major walk), both starred — with every `ctl` reply
in the log:

```
saved exportc (default): Found no elements matching exportc
export current: rftoolsstorage:storage_scanner: export current
saved exportc: 1b
select B: rftoolsstorage:storage_scanner: select 16 102 12
saved selected (B): 16, 102, 10 has the following block data: {c: [I; 16, 102, 12]}
export current, B selected: in-slot '', A 0, B 64, energy 4980
select A: rftoolsstorage:storage_scanner: select 18 102 10
export current, A selected: in-slot '', A 64, B 64
saved exportc after the relaunch: 1b
saved selected after the relaunch: 16, 102, 10 has the following block data: {c: [I; 18, 102, 10]}
select the full barrel: rftoolsstorage:storage_scanner: select 16 102 11
selected full barrel: in-slot 64, barrel slot 26 64, A 64, B 64
export first: rftoolsstorage:storage_scanner: export first
saved exportc: 0b
export first: in-slot '', A 64, B 128, energy 5000
```

Five facts make that evidence rather than a print: the flag is **absent** on a fresh
scanner and reads `1b` after the command (the mode is the saved `exportc`); the very
first tick puts the 64 stone in the **selected B only** while the equally starred A stays
0, for exactly one `rfPerInsert`; `select A` moves the next stack to A while B keeps its
64 (the selection, not the walk order, decides); both keys survive quit + re-entry
(`exportc` 1b, `selected` = A) and the mode still works; a **selected full barrel**
leaves the 64 in the slot with A and B unchanged — the no-fall-through rule, which a
walk would have broken (both chests had room); and `export first` saves `0b` and routes
that same stack to the walk's first starred cell (B 128). `EXPORT_SELFTEST=1` inverts the
first assertion and the run ends `FAIL:` + `EXIT:1`.

### Deviations this slice adds

1. **The selection is saved with the block** (deviation 11 above): upstream's
   `lastSelectedInventory` is transient. The mode is upstream's own `exportc` key; the
   cell is this port's `selected` key, written in the `{c: [I; x, y, z]}` shape a star
   entry has.
2. **The selected row does not change the readout.** Upstream's `getInventoryForBlock`
   lists only the selected row's inventory; this port has no list widget, and `scan`
   lists the whole box (slice 5's deviation 1), so `select` only feeds the export. The
   row's contents view stays a gap with the widget.
3. **`export first` is the way back to the walk**, not a "clear the selection" form: the
   list's first row ("All routable") sets upstream's `(-1, -1, -1)` sentinel, which merely
   disables the selected branch; the port's `first` mode does the same thing explicitly.

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| `/rftoolsstorage export <pos> <current\|first>`, its parsed reply | **tested** — `export current` then `export first`, with `exportc` `1b` → `0b` (`e2e-export.log`) |
| the choice is saved with the block (`exportc`) and survives a relaunch | **tested** — absent on a fresh scanner, `1b` after the command, `1b` after quit + re-entry (`e2e-export.log`); `the_export_choice_is_upstreams_exportc_flag…`, the round-trip glue test |
| `/rftoolsstorage select <pos> <target>`, its parsed reply, and the saved cell | **tested** — `select B`, `select A`, `select <barrel>`; `{c: [I; …]}` read back, and after the relaunch (`e2e-export.log`); the glue test's malformed-entry cases |
| `current`: the tick's GUI-slot stack goes to the selected inventory only | **tested** — B 64 with A 0 for one `rfPerInsert` (`e2e-export.log`); `the_current_choice_sends_the_stack_only…` |
| the selection follows the list's row | **tested** — `select A` makes A 64 while B keeps 64 (`e2e-export.log`) |
| a selected container that refuses does not fall through to the walk | **tested** — a full selected barrel leaves the 64 in the slot while both starred chests had room (`e2e-export.log`) |
| `first` restores the starred walk | **tested** — the same stack goes to B (128) after `export first` (`e2e-export.log`) |
| the choice affects the GUI slot only (the automation slot always walks) | unit-level by construction (`InjectSlot::In` is the only step routed through `export_route`); the earlier auto-slot leg still passes |
| the selected row's contents view (`getInventoryForBlock`'s listing) | **not ported** (no list widget; `scan` lists the whole box — deviation 2) |
| the XNet access tests and matcher on the selected attempt | **not ported** (true without XNet; slice 12's deviation 3) |
| the GUI list widget itself, compact/cycle/visible-size, the remote/tablet variant, the claimed-land check | **not ported** (the screen is a fixed slot layout; `blocked(no permission query)` for the claim) |

### Traps this slice paid for

1. **The tick charges on every tick while a refused stack stays.** The barrel phase's
   buffer drains while the 64 stone sits there, so a later "energy −20" assertion is
   decided by how many ticks the chat round trip cost — the first reaching run failed on
   exactly that (`e2e-export-first-run.log`). Assert the stack, and pin a charge only in
   a phase whose stack leaves in one tick (the first export leg: 4,980).
2. **The selected cell is not filtered by the star.** Upstream's selected attempt tests
   `te != null`, "not a scanner", the XNet tests and the matcher — no `isRoutable`, no
   radius. The port keeps that: `select` validates the cell at command time (in the box,
   with an item capability, not the scanner), and the tick's `Only(at)` route uses
   `injectable_at` alone, so a stale selection is inert rather than silently rerouted.
3. **`data get` of `selected` prints one compound, not a list** — `{c: [I; 16, 102, 12]}`
   — while `routable` prints the list. The assertion parses the cell inside either shape.
4. **A relaunch mid-phase is what proves the deviation.** The star list's own relaunch
   leg cannot stand in for it: the mode and the selection are two different keys, and
   only a re-entry shows that a `current` scanner still knows where to export.
5. **Two adjacent chests are one double chest** (slice 6's trap): A is on x, B on z, and
   the full barrel is a barrel, so no pair joins.

## Slice 14 — the list's row contents view (version 0.2.14)

The gap line slice 13 left, verbatim from its coverage table and deviation 11:

> the selected row's contents view (`getInventoryForBlock`'s listing) | **not ported** (no list
> widget; `scan` lists the whole box — deviation 2)

The slice is that view: `/rftoolsstorage contents <pos> <target|all>`. It is the other half of
`getInventoryForBlock` — a cell lists **that** inventory's contents, and the list's first
"All routable" line (upstream's `(-1, -1, -1)` sentinel) lists **only the starred** inventories,
which is `countItems(…, starred = true)`'s half of the star, observable in this port for the first
time. It fits the **machines** tier: the same block entity's saved radius, sort and star set, the
neighbours' item capability and a readout — no renderer, no screen, no new vanilla hook. Upstream
read at `fc1b18a7f070d0030671e1db1d3aab90699fd160` (`StorageScannerTileEntity.java`,
`GuiStorageScanner.java`; the shallow clone was deleted after the findings were recorded).

**Pin:** Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, mod API 0.2, game 26.3. **Version 0.2.14.**

### The artefact's rules (read, not invented)

- **Two branches, one method.** `getInventoryForBlock(cpos, stacks, craftable)` sets
  `lastSelectedInventory = cpos` and then: for `cpos.getY() == -1` it walks `inventories` and calls
  `addItemsFromInventory` only for `routable.contains(blockPos)`; otherwise it calls
  `addItemsFromInventory(cpos)` — no `isRoutable`, no radius, no star. A single row is therefore
  listed whether or not the player starred it. (Slice 13's `select` writes the same field; this
  slice is its read.)
- **The rows are the scan's own list.** `inventories` is filled by `findInventories`: in range, not a
  `StorageScannerTileEntity`, not a `CraftingManagerTileEntity` (a family this port does not carry),
  and `getCapability(Capabilities.ItemHandler.BLOCK, …, null) != null`. A cell outside the box, the
  scanner's own cell, another scanner or an empty cell has no row, so the GUI cannot select it. The
  port's `contents_row` is exactly that test.
- **The merge is item + components.** `addItemStack` grows an entry only for
  `ItemStack.isSameItemSameComponents`. This port's readout is one entry a kind (`Found {item,
  count}`, the shape `scan` already prints), so the row view shares that model — deviation 2.
- **The listing is free.** `getInventoryForBlock` never calls `consumeEnergy`: the GUI lists for
  free and the buffer is spent on the request paths alone (`requestStack`,
  `giveToPlayerFromScreen`, `injectStackFromScreen`, the tick). **`contents` costs no FE** — not
  `rfPerRequest`, not a tenth — and a listing at a 0 buffer answers. `scan` stays priced: it is the
  *request substitute* readout of slice 5's deviation 1, a different surface, and every earlier
  leg's prices are unchanged.
- **The GUI sorts and filters whichever row it shows** (`updateContentsList`). The port applies the
  saved sort to `contents` (one saved mode, `sort`); the search stays `scan`'s typed argument
  (deviation 3).

### What the slice does

- **`runtime`** (pure, tested): `in_scan_box` (the cube `findInventories` walks), [`contents_row`]
  (in the box, not the scanner's cell, an inventory), `contents_line` (the row's kinds, or the all
  row's), `contents_refused_line`, and `found_list` — the listing lifted out of `scan_line` so the
  priced readout and the free row view print in one voice.
- **`support`**: `cell_entries` (one cell's capability slot by slot, extracted from `scan_found`),
  `contents_readout` (the two branches, the row test, the saved sort, no charge), the two usages
  `contents <pos> <target>` and `contents <pos> all`, and the dispatch arm. `all` is the second
  usage's literal, so the invocation's literal path is `[rftoolsstorage, contents, all]` and the
  **absent** `target` names that row; a cell is the `block_pos` argument.
- **Unchanged**: `scan` (the whole box, still 100 FE), the star's routing filter, the
  request/give/insert prices, the export route.

### Red → green (the rules)

The three rules were written first with the functions stubbed (`in_scan_box`/`contents_row` false,
`contents_line`/`contents_refused_line` empty) and the suite was run **before** implementing them
(`slice14-red.log`, `TEST_EXIT:101`):

```
thread 'runtime::tests::a_contents_row_is_an_inventory_the_scan_lists' panicked at src/runtime.rs:2252:9:
a chest in the box is a row
...
thread 'runtime::tests::the_contents_reply_names_the_row_or_the_all_row_and_its_kinds' panicked at src/runtime.rs:2290:9:
assertion `left == right` failed
  left: ""
 right: "contents 16 102 12: minecraft:stone 128"
...
thread 'runtime::tests::a_cell_the_scan_did_not_list_is_refused_with_the_box_reason' panicked at src/runtime.rs:2327:9:
assertion `left == right` failed
  left: ""
 right: "19 102 10 is not an inventory in the scan box"
...
test result: FAILED. 54 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out
TEST_EXIT:101
```

The next run found a **defect in the test**, not in the code: its "y is bounded" case named
`[18, 103, 10]` for a radius-2 box, which is *inside* it (`the box is a cube: y is bounded too`
failed because the cell was in the box). The rule was right; the case was corrected to
`[18, 105, 10]`. Implemented, then **57 passed, 0 failed** (`sdk-test.log`, `slice14-test.log`): the
runtime's 51 (48 + 3) and the six glue tests.

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built 0.2.14 package | `e2e-contents.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-contents-control.log` | **FAIL** + `EXIT:1` — `{"error":"unknown item rftoolsstorage:storage_scanner"}` |
| `CONTENTS_SELFTEST=1` (the row view of B must NOT have listed its 128) | `e2e-contents-selftest.log` | **FAIL** + `EXIT:1` — *"the row view of B answered 'rftoolsstorage:storage_scanner: contents 13 102 0: minecraft:stone 128' for the 128 stone it holds, so this inverted assertion fails as it must"* |

The rig — scanner at S = 13,102,10, radius 2, A at S+2 on **x** with 64 stone, B at S+2 on **z**
with 128 stone, both starred, buffer **0** — with every `ctl` reply in the log:

```
radius: rftoolsstorage:storage_scanner: radius 2
star A: rftoolsstorage:storage_scanner: routable 15 102 10 on
star B: rftoolsstorage:storage_scanner: routable 13 102 12 on
contents B: rftoolsstorage:storage_scanner: contents 13 102 12: minecraft:stone 128
contents A: rftoolsstorage:storage_scanner: contents 15 102 10: minecraft:stone 64
energy after two row listings: 0/50000
un-star B: rftoolsstorage:storage_scanner: routable 13 102 12 off
contents all (B unstarred): rftoolsstorage:storage_scanner: contents all: minecraft:stone 64
contents B (unstarred): rftoolsstorage:storage_scanner: contents 13 102 12: minecraft:stone 128
un-star A: rftoolsstorage:storage_scanner: routable 15 102 10 off
contents all (nothing starred): rftoolsstorage:storage_scanner: contents all: empty
star B again: rftoolsstorage:storage_scanner: routable 13 102 12 on
contents all (B only): rftoolsstorage:storage_scanner: contents all: minecraft:stone 128
contents at S+3 (outside radius 2): rftoolsstorage:storage_scanner: 16 102 10 is not an inventory in the scan box
contents of the scanner itself: rftoolsstorage:storage_scanner: 13 102 10 is not an inventory in the scan box
contents of an empty cell: rftoolsstorage:storage_scanner: 14 102 10 is not an inventory in the scan box
energy after three refusals: 0/50000
```

Five facts make that evidence rather than a print: **the two rows differ** (128 vs 64 from one
scanner, so the target is what selects the inventory); **the buffer is 0 before and after** every
listing and every refusal — a listing is not a request, and this is the assertion that would fail if
`contents` were priced (the earlier `scan` legs at 0 FE answer `no power`); **`all` is the starred
half** — un-starring B drops it from the all row (64) while **B's own row still lists its 128**,
which is the single-row branch's missing `isRoutable` test; with nothing starred the all row is
`empty`, and starring B alone lists its 128 (the membership is the rule, not the walk order); and
**the rows are the scan's list** — an outside cell, the scanner itself and an empty cell are each
refused with the same reason. `CONTENTS_SELFTEST=1` inverts the first assertion and the run ends
`FAIL:` + `EXIT:1`.

### Deviations this slice adds

1. **The commands are the list's two rows, not a widget.** Upstream's view is
   `GuiStorageScanner.updateContentsList` over `getInventoryForBlock`'s answer; this port has no list
   widget (still the gap), so the same answer is `contents <pos> <target|all>` — a cell for a row,
   `all` for the first line. The rows and the star filter are the same; only the surface differs.
2. **One entry a kind**, item id and count, as `scan` (slice 5's `Found`): upstream keeps two stacks
   of one item apart when their components differ. The collapse `scan` already makes; the row's and
   the star's behaviour are unaffected.
3. **The search is `scan`'s argument, not `contents`'s.** The GUI's search box narrows whichever row
   is shown; the port's search is a typed term (slice 10), so `contents` lists the row unfiltered and
   `scan <pos> <query>` is how a listing is narrowed. The saved sort *is* applied to `contents`,
   because it is saved state, as it is to `scan`.
4. **A row the scan did not find is refused** rather than answering `empty`: the GUI can only select
   a line its list shows. A cell that lost its inventory between the scan and the command is refused
   the same way (the port walks the box per command; there is no cached list).

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| `/rftoolsstorage contents <pos> <target\|all>`, its parsed reply | **tested** — `contents 13 102 12: minecraft:stone 128`, `contents all: minecraft:stone 64`, `… empty` (`e2e-contents.log`) |
| a row lists that inventory, starred or not | **tested** — B's row lists 128 while B is unstarred (`e2e-contents.log`); `a_contents_row_is_an_inventory_the_scan_lists` |
| `all` lists only the starred rows (`countItems(…, starred = true)`'s other half) | **tested** — the all row reads 128, then 64 when B is un-starred, `empty` with nothing starred, 128 with B alone (`e2e-contents.log`) |
| a row the scan did not find is refused | **tested** — outside the box, the scanner's cell and an empty cell (`e2e-contents.log`); `contents_refused_line` |
| the price: none, a listing is not a request | **tested** — every listing and refusal runs at buffer 0, which stays 0 (`e2e-contents.log`) |
| the saved sort orders the row | by construction (the same `sort_found` + `saved_sort` as `scan`); the rig holds one kind, so there is no in-game order assertion |
| the GUI list widget itself, compact/cycle/visible-size, the remote/tablet variant, XNet settings, the claimed-land check | **not ported** (the screen is a fixed slot layout; `blocked(no permission query)` for the claim) |

### Traps this slice paid for

1. **A literal may follow an argument in a usage** (`contents <pos:block_pos> all`): the pin's
   `usage_nodes` accepts a word after an argument (only a word after an *optional* argument, or after
   a greedy `text`, is refused) and merges the two usages into one tree. So the dispatch reads
   `literals` by index (not the old two-element destructure), and the `all` row is identified by the
   **absent** `target` argument — which doubles as proof the parse went down that branch.
2. **The buffer is the fail-capable half of "free".** Assert `energy` before and after, at 0: a
   priced `contents` answers `no power` and the assertion fails on the reply, not on a coincidence.
3. **Two adjacent chests are one double chest** (slice 6's trap): A is on x, B on z, two blocks out
   on different axes — the rig the star and export phases already use.
4. **The scanner's own slots must stay empty** while the phase counts a chest: the tick runs during
   every `ctl wait`, and a stack in the in/auto slot would be routed into A or B between two
   listings. `seed_slots "$SX" "$SY" "$SZ" ''` clears the container before the star calls.
5. **A doc edit after the build breaks `package matches the tree`.** The first delivered 0.2.14
   (101,395 B) was built, checked, fitted and played green — and then this README's "What is not
   ported" line was corrected, which the gate caught as `differs: README.md`. The honest route is a
   rebuild (101,409 B) and the three legs again on the delivered file, which is what the logs above
   are. Edit docs **before** the final build, every time.

## Slice 15 — the crafting grid's pattern and craft-from-storage (version 0.2.15)

The gap line this slice closes, verbatim from [`## Gaps`](#gaps-the-rest-of-the-mod):

> The type modules (`generic`/`oredict`), the filter module, the dump module, the storage control
> module, the tablet, and **the crafting grid**.

**The risk the brief named was settled before any code: upstream's cells are ghost slots.** The jar's
`ModularStorageContainer` declares `.box(ghost(), CONTAINER_GRID, SLOT_GHOSTINPUT, …, 3, 3)` and
`.range(ghostOut(), CONTAINER_GRID, SLOT_GHOSTOUTPUT, …, 1, 18)` over `CraftingGridInventory`, whose
`getSlotLimit()` is **0** and `isItemValid` is **false** — the nine cells and the output are a recipe
**memory**, never storage. Measured at the pin:

| surface | what it offers | ghost? |
|---|---|---|
| `data/<id>/horizon/menu/<name>.json` (`docs/mods.md` §Menu types) | `slots` (1..256), `data_slots`, `results` (take-only) | **no slot kinds at all** |
| `ModContainer` (`item/containers.rs:209`) | `slots`, `faces`, `inputs`, `outputs`, `menu` | no |
| `menu_slot_rules` (`MenuSlotRulesEvent`) | `may_place`/`max_stack` on a **real** backing slot; `container` is a *key* (`MenuContainer::{Main, Grid, Result, Player}`), and the engine's `SlotView::may_pickup` is not a mod answer | no |
| a take from a mod-menu slot | `menu_clicked` is **server menus** (`native_open_menu`) and fires only when **nothing moved**; `menu_quick_move` is shift-click routing | **no post-take hook** |
| `screen_draw` (`ScreenDrawEvent`) | a full `DrawContext`, but `data: &[i32]` is the only state | item state cannot be drawn |

So a "real grid whose result slot consumes the grid when taken" is not expressible either: nothing
tells the mod the result left the slot, so consumption would have to be inferred by polling the block
entity — an invented mechanic with a dupe window. **The slice carries upstream's actual mechanic**: a
saved nine-cell **pattern** plus the GUI's four craft buttons (`1`, `4`, `8`, `*`), over the surface
this port already uses for GUI controls the pin's fixed screen cannot express (slices 10–14 carried the
scanner's search, sort, star, export, select and row view that way). Nothing is faked and nothing is
invented: the cells are still a memory, and the craft still pulls out of the player's inventory and
then the locked storage.

### What it does

- **The pattern.** The block entity's saved compound keeps upstream's `grid` key: nine stacks, cell 1
  the top left (its `SLOT_GHOSTINPUT + 0..9`). The ghost output is **not** saved — it is what the
  engine makes of the cells, computed on every read, as `GuiCraftingGrid.testRecipe` computes it on the
  client.
- **`/rftoolsstorage grid <pos>`** — the readback: `pattern 1=minecraft:oak_planks,
  4=minecraft:oak_planks -> minecraft:stick x4`, or `-> no recipe`, or `pattern empty`. Free: a
  listing is not a craft.
- **`/rftoolsstorage grid <pos> <cell 1..9> <item>`** — fills one cell (one item, as a ghost cell
  holds one); `minecraft:air` empties it. **`grid <pos> clear`** empties all nine. Only a **locked**
  storage answers (`GhostSlot.mayPlace`/`mayPickup` refuse while unlocked) and an unlocked one says
  `lock the storage to change the pattern`.
- **`/rftoolsstorage craft <pos> <1|4|8|stack>`** — `StorageCraftingTools.craftItems`: the pattern is
  matched through `LevelRef::recipe_for(RecipeInput::Crafting { 3 x 3 })`, the count maths is upstream's (`-1` = a whole stack of results, whole sets, one fewer when the product would not
  fit), the ingredients come from the **player's main inventory and off hand first, then the locked
  storage's hundred slots** (`InventoriesItemSource`'s order; `GlobalStorageItemWrapper.extractItem`
  hands nothing out unlocked), every take and the give run in **one transaction**, the result and the
  recipe's remainders (one a set) go straight to the player, and a cell the sources cannot fill fails
  the whole batch — nothing is taken — with `missing cell 1: 16 minecraft:oak_planks, cell 4: 16 …`.
- **A broken block does not carry the pattern** (upstream's break carries the lock and the cards, not
  the grid): `carried_payload` strips the `grid` key beside `Items`.

### Red → green (the rules)

The rules were written first and stubbed (`craft_sets` → 0, `pattern_needs` → `[]`, `craft_plan` →
`Missing([])`, every line `""`), and the suite was run **before** implementing them
(`ports/_shared/evidence/rftoolsstorage/slice15-red.log`, `TEST_EXIT:101`):

```
thread 'runtime::tests::the_four_craft_buttons_are_the_guis_and_the_count_is_upstreams_maths' panicked at src/runtime.rs:2540:9:
assertion `left == right` failed: one craft of a 4-stick recipe is one set
  left: 0
 right: 1
...
thread 'runtime::tests::the_sources_are_walked_in_order_and_a_short_cell_fails_the_whole_plan' panicked at src/runtime.rs:2641:9:
assertion `left == right` failed: the player's plank goes first, the storage's three fill the rest
  left: Missing([])
 right: Ready([Draw { source: 0, slot: 5, count: 1 }, Draw { source: 1, slot: 1, count: 3 }])
...
test result: FAILED. 57 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out
```

Implemented, then **62 passed, 0 failed** (`sdk-test.log`): the runtime's 55 (51 + the four new:
`the_four_craft_buttons_are_the_guis_and_the_count_is_upstreams_maths`,
`the_pattern_asks_one_of_each_filled_cell_a_set`,
`the_sources_are_walked_in_order_and_a_short_cell_fails_the_whole_plan`,
`the_pattern_craft_and_missing_replies_name_what_happened`) and the glue's 7 (the payload test
plus `a_broken_storages_item_does_not_carry_the_crafting_pattern`).

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built package | `e2e-crafting.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-crafting-control.log` | **FAIL** + `EXIT:1` — `{"error":"unknown item rftoolsstorage:storage_scanner"}` |
| `CRAFT_SELFTEST=1` (asserts the craft did *not* make the sticks) | `e2e-crafting-selftest.log` | **FAIL** + `EXIT:1` — *"the craft made 4 minecraft:stick from the planks in the pattern's cells 1 and 4 (sticks 0 -> 4) and the storage fell to 6 planks …"* |

What the phase asserts, in order (every number before and after): a freshly seeded storage reads
`8/6400 minecraft:oak_planks locked`; its **pattern is empty** and a craft answers `the pattern is
empty`; a **cobblestone cell matches no recipe** (`-> no recipe`) and a craft answers `the pattern
crafts nothing` without taking a plank — the differential that the table does the matching; the same
cell with **one oak plank** is the **shapeless** oak button (`-> minecraft:oak_button x1`, so the
engine's matcher is doing this, not a hardcoded recipe); cells 1 and 4 with planks are
`-> minecraft:stick x4` and the block's saved **`grid`** key reads
`[{count: 1, id: "minecraft:oak_planks"}, {}, {}, {count: 1, id: "minecraft:oak_planks"}, …]`;
**`craft 1`** answers `crafted 4 minecraft:stick`, the player holds 4 and the storage fell 8 → 6 (one
plank a cell); **`craft 4`** is one set (4 → 2 planks, 8 sticks) and **`craft 8`** two (2 → 0, 16
sticks); an empty storage answers `missing cell 1: 16 minecraft:oak_planks, cell 4: 16
minecraft:oak_planks` and takes nothing, and `craft stack` from 32 planks crafts **64** sticks; **the
player's inventory is the first source** — 2 planks of the player's go first and the storage stays at
8; an **unlocked** storage hands nothing out (the same craft answers `missing cell 1: 1 …` and the
storage keeps its 8) and a cell write is refused with `lock the storage to change the pattern`, which
leaves the pattern as it was; the pattern **survives a relaunch** and crafts again (4 more sticks,
84 → 88); `grid … clear` empties it and a craft says `the pattern is empty` again; and a **barrel**
answers `not a modular storage`.

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| the crafting pattern: nine cells, the saved `grid` key, the readback and the derived result | **tested** — the readback at every stage and the `data get … grid` list (`e2e-crafting.log`); `pattern_line`/`pattern_needs` |
| the recipe match through the engine (`LevelRef::recipe_for`) | **tested** — a shaped recipe (`minecraft:stick x4`), a shapeless one (`minecraft:oak_button x1`) and no recipe (`cobblestone`) (`e2e-crafting.log`) |
| the four craft buttons and their count maths | **tested** — `1`/`4`/`8`/`stack` (4, 4, 8, 64 sticks) and the planks each took (`e2e-crafting.log`); `craft_sets` |
| the sources: the player's inventory first, then the locked storage | **tested** — the player's 2 planks go before the storage's 8, which stays at 8; an unlocked storage is inert (`e2e-crafting.log`); `craft_plan` |
| the missing report per cell, and that a short cell takes nothing | **tested** — `missing cell 1: 16 …, cell 4: 16 …` with the storage untouched (`e2e-crafting.log`); `craft_plan`'s `Missing` |
| the remainders (a crafting remainder reaches the player, one a set) | **unit-tested** by the plan and the give loop; the rig's recipes have no remainder |
| the pattern's cells refuse a write while unlocked, and the pattern survives a relaunch | **tested** — the refusal line and the unchanged readback; the pattern after quit + re-entry (`e2e-crafting.log`) |
| the pattern does not ride a broken block's item | **unit-tested** — `carried_payload` strips `grid` (`a_broken_storages_item_does_not_carry_the_crafting_pattern`) |
| the six saved recipes (`CraftingGrid`'s `store`/`select` list) | **tested in slice 17** — the block's `recipes` key, `recipes`/`save`/`load`, Store/Load/overwrite/relaunch and a craft from the loaded cells (`e2e-savedrecipe.log`) |
| the visual ghost panel | **not ported** — the panel needs ghost slots, which the pin has none of; the memory is the saved `grid`/`recipes` keys and the surface is commands |

### Deviations this slice adds

1. **(deviation 12) The pattern is a saved key and a command, not a visible ghost panel.** The pin
   has no ghost slot kind (the measurement above), so the jar's nine cells and its output cell have no
   on-screen form: the cells are the block's saved `grid` list, read and written by
   `/rftoolsstorage grid`, and the output is derived on read. The mechanic — a remembered pattern
   crafted out of the storage by four buttons — is upstream's; the *surface* is this port's command
   convention, as every scanner GUI control already is.
2. **(deviation 13) The ingredients are matched by the cell's own stack, not the recipe's tag.** The
   pattern cell
   names an item (and its components); a batch needs `sets` of exactly that stack, so a pattern of
   `oak_planks` cannot be paid with `birch_planks` even though the stick recipe's `#planks` tag would
   accept them. Upstream tests the recipe's `Ingredient`; the port tests the cell's stack, which is
   what the player sees in the memory. (`RecipeMatch` carries the output and the remainders, not the
   per-cell ingredients, so the tag path would need a second `recipes_of_type` pass; the exact-item
   rule is recorded rather than guessed at.)
3. **(deviation 14) The player's source is the main inventory and the off hand, not the armour.**
   Upstream's
   `new InvWrapper(player.getInventory())` walks all 41 slots, so a craft could take a player's boots
   off; the port's source is slots 0–35 and 40. That is not a defect worth fixing upstream (its own
   wrapper is a library default), so it is recorded, not "fixed" in the jar's terms.

### Traps this slice paid for

1. **`Items` is a list, not an array indexed by slot.** `data get block … Items[0].count` reads the
   list's **first entry**, which stops being slot 0 the moment a slot empties (the module's
   `Slot: 100b` entry moves to the front). The first e2e run read a cleared slot as `1` and failed on
   a correct craft; the fix is to grep the entry that names `Slot: 0b`. The runtime was right all
   along — a probe that printed `Items` proved it.
2. **One plank is a real recipe.** The first design used "one plank in a cell" as its *no recipe*
   differential; vanilla's shapeless button recipe matches it. `minecraft:cobblestone` alone is what
   matches nothing — and the button turned out to be the better evidence (a shapeless recipe matched
   from a pattern proves the engine's table is doing the work).
3. **A `Missing` per cell names the cell.** Two cells of one kind short by one each would otherwise
   print the same words twice; the line carries `cell N`, which is also what the jar's GUI highlights.
4. **Backticks in the PASS line are command substitution.** A PASS line quoting `grid` and `craft`
   in backticks ran `grid` as a command, printed `command not found` into the log and silently
   dropped the words. The PASS line is plain text now, and the log is checked for that string.

## Slice 16 — the access fix: authorization on the scanned inventories (version 0.2.16)

This slice is a **review fix**, not a new family. The registry reviewer blocked the pull request:

> Blocked: **harmful code**, packaged `src/support.rs:2356` in the unchanged 0.2.6–0.2.12 archives …
> These versions **can access another player's target inventory without authorization**. … carry
> forward only a replacement that **checks access to the scanner and target, and leaves items and
> energy intact if delivery fails**.

### What the cited line is, and what the hole was

`src/support.rs:2356` in the **published** 0.2.12 archive (fetched from the release, 2,713 lines) is
`let Some(level) = host.level(host.dimension()) else {` inside `on_run_mod_command` — the dispatcher
that takes a player-chosen `pos` and hands it to the scanner's walks. The code the finding describes
sits in the helpers those walks run against **another block entity's inventory**:

| helper | what it does to a neighbour |
|---|---|
| `scan_found` → `cell_entries` | reads every slot of every inventory in the box (`scan`, `contents`) |
| `pull_request`, `pull_to_player` | `handler.extract_any(…)` out of every neighbour in the box (`request`, `give`) |
| `insert_to_inventories`, `inject_stack` | `handler.insert_any(…)` into every neighbour in the box (`insert`, the tick) |

Before 0.2.16 the only gate was `may_touch`: an operator, or a player **within 8 blocks of the
scanner**. Nothing checked the **cells**. A scanner's box is radius 1..20 — up to 41 × 41 × 41 — so a
caller allowed to touch the machine could read and drain every inventory it reached, through a wall,
in another player's sealed base, and a container another player had locked was routed into. There was
no owner either: any player who walked up to a scanner could drive it.

### What the pin exposes (measured, not guessed)

`ports/_shared/sdk/0a875da/api-source` (extracted at `ports/rftoolsstorage/.horizon/sdk/api/`):

| primitive | what it is | used for |
|---|---|---|
| `PlayerRef::may_use_item_at(host, pos, face, stack) -> Option<bool>` | `Player.mayUseItemAt`: `mayBuild` refined in adventure mode by the stack's `can_place_on` — the engine's own "may this player use an item at this block" | the **cell**'s action permission |
| `PlayerRef::may_build(host) -> Option<bool>` | the same rule with an empty hand | the cell's permission when the hand is empty |
| `BlockEntityRef::lock(host) -> Option<Compound>` | the container's **vanilla lock** — 1.21.5's `lock` item predicate (`LockCode`), which `BaseContainerBlockEntity.canOpen` tests against the main hand | the **cell**'s per-container authorization |
| `CommandSource::permission()` / `PlayerRef::permission_level` | the operator level (`LEVEL_ADMINS` = 2) | the scanner and the console |
| `EntityRef::uuid` + `OnBlockPlacedByEvent::placer` | who placed the block | the scanner's **owner** |

What the pin does **not** expose, and the port does not invent: a claim/ownership query for a
position (`can_entity_destroy` is a cancellable *hook*, not a query — slice 5's
`blocked(no permission query)` stands) and any notion of a chest's owner (vanilla containers have
none; the lock is the only per-container access rule vanilla has). There is no `can_unlock` either,
so the port cannot ask whether the caller's item *matches* a lock: a locked container is simply closed
to the scanner (deviation 18).

### The fix

1. **Access to the scanner** (`runtime::scanner_open`). Placing a scanner records the placer's UUID as
   the block's `owner` (`[hi, lo]` as two longs, written by the scanner's own `ItemPart`). Only that
   player, or an operator, may drive it — in its level. A scanner with **no** recorded owner
   (`setblock`, a piston, a dispenser, a pre-0.2.16 block) keeps the reach rule every block had, so an
   unowned machine is not sealed to everyone. The modular storage keeps the reach rule: its commands
   touch only the block the caller is standing at.
2. **Access to the target** (`runtime::target_open`). Every cell a walk touches — the scan's list, the
   contents rows, the star and select validation, the request/give pull, the insert and the tick —
   must pass two checks after its item capability answered: the caller may **act** at it
   (`may_use_item_at` with the stack in hand; `may_build` for an empty hand; a console needs the
   operator level), and the block entity carries **no lock**. The tick has no player, so only a lock
   refuses it. A refused cell is skipped; the readouts refuse it with the existing generic line
   (`… is not an inventory in the scan box`), so the answer does not disclose what is behind it.
3. **A delivery that fails is refunded** (`runtime::Delivery`). The request's price is now computed from
   what was **delivered**, not from what was pulled, and the pull and its delivery (the give, or the
   out slot) run in **one** transaction: a refused give, a refused out-slot write or a stack the game
   cannot build rolls the whole walk back, so every inventory keeps its stacks and the buffer is
   untouched. `give` and `insert` already had that shape; `request` did not — it committed the pull,
   charged the buffer, and only then could fail to build the stack or to give it.

### Deviations this slice adds

16. **The scanner has an owner** (`owner`, two longs). Upstream has no such field: it asks
    `level.getBlockState(p).canEntityDestroy(level, p, fakePlayer)` and relies on claim mods, which the
    pin has no query for. With no claim query, the placer is the only recorded authority a machine can
    carry; the refusal is `You must be an operator or within 8 blocks of the storage.` (unchanged text)
    and an operator is never refused. A shared base's non-operator second player therefore needs an
    operator to drive someone else's scanner — a stricter rule than upstream's, chosen because the
    alternative is the reported hole.
17. **An adventure or spectator caller may not drive the walks.** `Player.mayUseItemAt` is false for
    them at a cell unless the held stack's `can_place_on` matches that block. Upstream never asks it
    (the fake player is in survival, and the result is read as an area claim, not as the caller's game
    mode). The port asks the engine for the **caller's** answer.
18. **A locked container is closed to the scanner, even for a player holding the key.** The pin exposes
    the lock and the engine's `can_unlock` only inside the container-open path, not as a query, so the
    port cannot evaluate the predicate; refusing every locked cell is the fail-safe reading and is what
    the reviewer asked for. A player who wants their locked chest routed walks to it and opens it.

### Red → green (the rules)

The three rules were written first and stubbed to the old behaviour (`target_open` → `true`,
`scanner_open` → the reach rule, `request_charge` ignoring `Delivery`), and the suite was run **before**
implementing them (`ports/_shared/evidence/rftoolsstorage/slice16-red.log`, `TEST_EXIT:101`):

```
thread 'runtime::tests::a_delivery_that_failed_costs_nothing_and_takes_nothing' panicked at src/runtime.rs:2160:9:
assertion `left == right` failed: a refused delivery is never paid for
  left: Paid(4990)
 right: Nothing

thread 'runtime::tests::a_scanned_cell_must_be_one_the_caller_may_act_at_and_must_be_unlocked' panicked at src/runtime.rs:2188:9:
a locked container is closed to the scanner

thread 'runtime::tests::the_scanner_belongs_to_whoever_placed_it' panicked at src/runtime.rs:1727:9:
the placer drives theirs from across the level

test result: FAILED. 62 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out
```

**The in-game red is the stronger one**: the new `ACCESS` phase run against the **0.2.15 game** (the
package this slice replaces) fails on its first assertion
(`ports/_shared/evidence/rftoolsstorage-e2e/e2e-access-red.log`, `EXIT:1`):

```
== the scan does not list a cell the caller may not use (the locked chest's 32 dirt stays hidden) ==
the locked chest's saved lock: {items: "minecraft:dirt"}
scan: rftoolsstorage:storage_scanner: minecraft:dirt 32, minecraft:stone 64 (4900/50000 FE); buffer now 4900
FAIL: the scan listed the locked chest's dirt: rftoolsstorage:storage_scanner: minecraft:dirt 32, minecraft:stone 64 (4900/50000 FE)
```

so the old package read another container's locked inventory, and the 42 legs before it still pass.

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| the scanner's owner (written at placement, saved as two longs, survives a relaunch) | **tested** — `the_scanner_belongs_to_whoever_placed_it`, `the_scanners_owner_round_trips_as_two_longs`; the in-game rig's scanner is placed by the player and still answers every walk (the earlier legs) |
| the scanner refuses a caller who is not its owner and not an operator | **unit only** — the single-player harness has one player and it is the host (operator level 4), so no in-game leg can produce a non-operator caller; the rule is `scanner_open`'s test (the brief allows this: "otherwise state plainly that the unit test is the refusal proof") |
| a **locked** target is not listed (`scan`, `contents`, `contents all`) | **tested in game** — the locked chest's 32 dirt is absent while the open chest's stone is listed; unlocking it with `/data remove … lock` lists the dirt (the differential, `e2e-access.log`); `a_scanned_cell_must_be_one_the_caller_may_act_at_and_must_be_unlocked` |
| a locked target is refused as a row, a star and a selection | **tested in game** — `contents <locked>` / `routable … off` / `select` all answer `… is not an inventory in the scan box` (`e2e-access.log`) |
| a locked target is never pulled from (request, give) | **tested in game** — `nothing to pull` / `nothing to give`, the chest keeps its 32 dirt and the buffer is unchanged (`e2e-access.log`) |
| a locked target is never routed into (insert, and the tick's walk shares `scan_targets`) | **tested in game** — the insert fills the open chest (64 → 128) and leaves the locked one at 32, one `rfPerInsert` (`e2e-access.log`) |
| the engine's action permission (`mayUseItemAt`) refuses a cell | **tested in game** — `gamemode adventure` makes `scan` answer `empty` and `contents` refuse, and `gamemode creative` lists the chest again (the differential, `e2e-access.log`) |
| a refused delivery keeps the items and the buffer | **tested in game** — the refused request/give leave the chest and the buffer unchanged (`e2e-access.log`); `a_delivery_that_failed_costs_nothing_and_takes_nothing` (the request's pull+give is now one transaction) |
| the 0.2.13–0.2.15 archives carry the same pattern | **yes** — `may_touch` is the only gate in 0.2.13 (2,911 lines), 0.2.14 and 0.2.15 (3,403 lines); the same helpers, the same missing target check. Only 0.2.16 fixes it; 0.2.6–0.2.12 stay removed from the entry |
| the claimed-land check as upstream asks it (`canEntityDestroy` with a fake player) | **blocked(no permission query)** — unchanged; the owner + cell checks are what the pin exposes |

### Traps this slice paid for

1. **A star outlives the lock.** The `routable` command now refuses a locked cell, so a locked chest
   cannot be *starred* — the rig stars it first and locks it afterwards (as a dungeon chest someone
   seals later would be), which is also what makes the walk's own check the thing under test rather
   than the star's absence.
2. **`data merge … {lock: …}` is the engine's `LockCode`, not a port key.** It is read back with
   `/data get block … lock` (`{items: "minecraft:dirt"}`) and removed with `/data remove block … lock`;
   the removal is the differential that proves the lock, not the access check's mood, is what hid the
   cell.
3. **The single-player host is an operator.** `may_touch`/`scanner_open` pass for the harness's only
   player whatever its UUID does, so the owner half cannot be exercised in game; the adventure-mode
   leg still proves `mayUseItemAt` on the same one identity (adventure is a game mode, not a second
   player).
4. **`scan_targets` asks the capability before the permission.** The box can hold 68,921 positions at
   radius 20; a host import per empty cell would be 68,921 wasted queries, so the order is capability
   → access.
5. **A local enum variant named after an SDK type false-fails `fits`.** The new driver enum's
   `Driver::Command(&CommandSource)` variant made `cargo horizon-mod fits … --build 0b14f8a` answer
   *"the type `Command` can no longer be built with a literal, and `src/support.rs:1285` builds it"* —
   the usage scan reads the local variant as a build of the SDK's `Command` (the campaign's
   `Block`/`Item` trap, 2026-11-23). Renaming the variant to `Caller` made the same file fit.
6. **`sdk-test.log` is read by the package gate.** `verify-sdk-package` reports the test count from
   that log, and a stale copy reports the previous version's count (it said `57 passed` for 0.2.16
   until the log was regenerated); the 0.2.16 run is the one in the table.

## Slice 17 — the six saved recipes (version 0.2.17)

The gap line this slice closes, verbatim from slice 15's coverage table:

> the six saved recipes (`CraftingGrid`'s `store`/`select` list) … **not ported**

**The artefact's rules (read from `1.21_neo` @ `fc1b18a` before any code).** The jar's
`craftinggrid/CraftingGrid.java`, `RFCraftingRecipe.java`, `CraftingGridInventory.java`,
`GuiCraftingGrid.java` and `PacketGridSync.java` say:

- `CraftingGrid` owns `recipes = new RFCraftingRecipe[6]`, each initially empty.
- `storeRecipe(index)` calls `recipe.setRecipe(inventory.getIngredients(), inventory.getResult())`:
  it **overwrites** that slot with the nine ghost-input cells (`SLOT_GHOSTINPUT + 0..9`,
  cell 1 the top left) and the ghost-output stack — no append, and empty cells are copied too.
- `selectRecipe(index)` writes the saved result into `SLOT_GHOSTOUTPUT` and the nine saved
  ingredients into `SLOT_GHOSTINPUT + 0..9` — an overwrite of the live pattern.
- `GuiCraftingGrid.store()` and the list's double-click act on `recipeList.getSelected()`
  (`-1` does nothing) and send the whole grid serverwards; `PacketGridSync` calls
  `provider.setRecipe(i, stacks)` with `stacks[0] = result`, `stacks[1..10] = inv[0..9]`.
- `writeToNBT` writes a six-entry `recipes` list of
  `{Items: [9 stacks], Result: stack, Keep: byte, Int: byte}` (`CraftMode.EXT` = ordinal 0);
  `readFromNBT` replaces only the entries present.

**Gate 1 was measured before code, not assumed.** `ports/_shared/sdk/0a875da/api-source`
(`crates/horizon-core/src/nbt.rs:42`) exposes `Tag::{Byte, List, Compound}`, and
`BlockEntityRef::data`/`merge_data` plus `register_commands`/`run_mod_command` already carry
the `grid` list and parse `block_pos`/`integer`/`word` (slice 15). The six-recipe list fits the
same saved compound and the same command surface; gate open. Evidence: this section and
`ports/_shared/evidence/rftoolsstorage/SLICE-17-PLAN.md`.

### What it does

- **The saved key.** The block entity's compound holds upstream's `recipes` list: six
  compounds of nine item stacks, the result, `Keep` and `Int`. A slot never stored is a blank
  compound, which stays `None` on read — so an empty slot refuses a load instead of silently
  clearing the pattern. `Keep`/`Int` are written with upstream's defaults but no rule reads
  them: they drive the tablet/crafting-manager automation this port does not carry.
- **`/rftoolsstorage recipes <pos>`** — the GUI side panel's six result lines
  (`saved recipes 1=minecraft:stick x4, 2=empty, …`). Free.
- **`/rftoolsstorage save <pos> <1..6>`** — `CraftingGrid.storeRecipe`: the live nine cells
  and the recipe table's derived output are written over that slot (a second Store replaces
  it). Only a locked storage answers, as the jar's ghost cells do; an empty pattern refuses.
- **`/rftoolsstorage load <pos> <1..6>`** — `CraftingGrid.selectRecipe`: the saved cells are
  copied back into the live pattern; the output is derived from them on read, as
  `GuiCraftingGrid.testRecipe` derives the ghost output. An empty slot refuses and changes
  nothing. Slots are one-based (the GUI's list rows); 0 and 7 are refused.
- **The visual ghost panel stays not ported.** The pin has no ghost slot kind (slice 15's
  measurement); the cells are data and the four craft buttons and recipe list are commands.
  Nothing here fakes a rendered panel.

### Red → green (the rules)

Four rules were written first and stubbed (`store_recipe` → `false`, `select_recipe` → `None`,
the three reply lines → `""`), and the suite was run **before** implementing them
(`ports/_shared/evidence/rftoolsstorage/slice17-red.log`, `TEST_EXIT:101`):

```
thread 'runtime::tests::storing_a_recipe_overwrites_the_slot_and_keeps_all_nine_cells_in_order' panicked at src/runtime.rs:3120:9:
assertion failed: store_recipe(&mut slots, 0, &cells, Some((sticks.clone(), 4)))
thread 'runtime::tests::selecting_a_saved_recipe_copies_its_cells_and_an_empty_slot_refuses' panicked at src/runtime.rs:3153:9:
assertion failed: store_recipe(&mut slots, 5, &cells, Some((sticks, 4)))
thread 'runtime::tests::the_recipes_readout_names_all_six_slots_and_their_results' panicked at src/runtime.rs:3177:9:
assertion failed: store_recipe(&mut slots, 0, &cells, Some((sticks.clone(), 4)))
thread 'runtime::tests::a_selected_recipe_feeds_the_craft_plan_and_consumes_the_saved_cells' panicked at src/runtime.rs:3202:9:
assertion failed: store_recipe(&mut slots, 1, &cells, Some((sticks, 4)))
test result: FAILED. 66 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out
```

Implemented, then **70 passed, 0 failed** (`sdk-test.log`, `slice17-test.log`) — 62 runtime
(the four new) + 8 glue. The fourth test carries the **consumption** rule: a selected recipe
feeds `pattern_needs`/`craft_plan`, whose draws take the player's one plank first and the
storage's three.

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built package | `e2e-savedrecipe.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-savedrecipe-control.log` | **FAIL** + `EXIT:1` — `{"error":"unknown item rftoolsstorage:storage_scanner"}` |
| `SAVEDRECIPE_SELFTEST=1` (asserts the loaded recipe made NO sticks) | `e2e-savedrecipe-selftest.log` | **FAIL** + `EXIT:1` — *"the loaded recipe crafted 4 minecraft:stick (sticks 88 -> 92) … so this inverted assertion fails as it must"* |

What the phase asserts, in order (every parsed value in the log): a fresh block's list is six
empty slots and `load 1` answers `slot 1 is empty` without changing the pattern; an unlocked
storage refuses a cell write (`lock the storage to change the pattern`); Store of cells 1 and 4
answers `saved slot 1: pattern 1=minecraft:oak_planks, 4=minecraft:oak_planks ->
minecraft:stick x4`, the saved `recipes` key reads
`[{Keep: 0b, Items: [{count: 1, id: "minecraft:oak_planks"}, {}, {}, {…}, …], Int: 0b,
Result: {count: 4, id: "minecraft:stick"}}, {}, {}, {}, {}, {}]` and the readout names slot 1;
another empty slot refuses; `grid clear` then `load 1` restores exactly the two cells and the
derived stick result; `craft 1` answers **`crafted 4 minecraft:stick`**, the player's sticks go
**88 → 92** and the storage's planks **2 → 0** (one a cell — the output id/count and the
consumed inputs); the list and the cells survive a relaunch; a second Store **overwrites** slot 1
with a cobblestone pattern that reads back as `no recipe`; an empty pattern, slots 0 and 7 and
a barrel all refuse. The control and the inverted selftest prove the assertions can fail.

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| the six slots and their `recipes` NBT shape (`Items`/`Result`/`Keep`/`Int`) | **tested** — `saved recipes` readback, the NBT dump and `store_recipe` (`e2e-savedrecipe.log`) |
| Store overwrites a slot, empty cells included | **tested** — a second Store of cobblestone replaces the stick recipe and reads back `no recipe` (`e2e-savedrecipe.log`); `storing_a_recipe_overwrites_the_slot…` |
| Load copies the cells back; an empty slot refuses and changes nothing | **tested** — `load 1` restores the stick cells, `load 2` refuses (`e2e-savedrecipe.log`); `select_recipe` |
| craft from the loaded recipe: output id/count and consumed inputs | **tested** — `crafted 4 minecraft:stick`, sticks 88 → 92, planks 2 → 0 (`e2e-savedrecipe.log`); `a_selected_recipe_feeds_the_craft_plan…` |
| the ghost cells' locked-only rule on Store/Load | **tested** — an unlocked storage answers `lock the storage to change the pattern` (`e2e-savedrecipe.log`) |
| the list survives a relaunch | **tested** — `recipes` and `load 1` after quit + re-entry (`e2e-savedrecipe.log`) |
| refusal of an empty pattern, slots 0/7 and a barrel | **tested** — the four parsed refusals (`e2e-savedrecipe.log`) |
| `Keep`/`Int` behaviour (tablet/crafting-manager automation) | **not ported** — the bytes are saved with upstream's defaults; no rule reads them (the tablet is a separate gap) |
| the visual ghost panel | **not ported** — `blocked(no ghost slot kind)`; the pin has no slot that can show an item without storing it |

### Deviation this slice adds

19. **A slot with no recipe refuses instead of clearing the pattern.** Upstream starts with six
    empty `RFCraftingRecipe`s, so double-clicking an empty row writes nine empty cells (clearing
    the grid). This port stores a slot only when it was written, and a load of an empty slot
    answers `slot N is empty` and changes nothing — an inert list row would be indistinguishable
    from a missing command. The recipe list is still six slots, one-based, and Store still
    overwrites the named slot with all nine cells.

### Trap this slice paid for

1. **Harness ordering and reply prefixes.** The earlier grid phase ends with an *empty*
   storage, so this leg seeds its own two planks; and the slot-range refusal is emitted without
   a block-id prefix, so the prefixed `reply()` filter skips it — those two assertions read the
   newest chat line directly (`plain_reply`). No product change was needed.

## Slice 18 — the handheld tablet (version 0.2.18)

The gap line this closes is 0.2.17's `### Next slice`: *"the scanner's `rfPerRequest`-priced
remote/tablet variant gate — check the pin for a handheld menu-opening surface; if none,
record `blocked(no handheld menu surface)` ... In-game assertion if it lands: give the tablet,
right-click, read the parsed `/rftoolsstorage scan` reply through it and assert the same FE
price as the block."* The jar's item is `tablet_scanner` (`StorageScannerTabletItem extends
RFToolsBase's TabletItem`); its model, texture and lang line are carried from the jar.

**Gate measurement (first, before any code).** The pin `0a875da` SDK
(`surface.json` hash `e05637790d2a91aaa8075e748e2ca872`) has a stamped item-keyed,
blockless menu surface, so the gate is **not blocked**:

- `hook:use_item` v2, `scope = { kind: "item", key: "stack" }`, side `both`, fields
  `stack`, `hand`, `player: u128`, `player_entity_id: i32` →
  `ItemPart::use_item(&self, HostSide, &mut UseItemEvent<'_>) -> Option<InteractionResult>`.
  The client half is the client-held-stack read (the clicked held stack); the server half
  may spend FE and open a screen.
- `handle:PlayerRef::open_mod_menu` —
  `fn open_mod_menu(self, &mut dyn ServerHost, MenuKey, Text, Vec<u8>, Option<[i32;3]>, MenuReplace) -> Result<Option<i32>, OpenMenuError>`,
  "opens content mod menu type ... from anywhere, with no block ... an item's use";
  its `extra` is the typed `screen_extra_data` a client reads.
- `handle:ServerHost::open_menu` — `fn open_menu(&mut self, u128, u8, Text, Vec<Option<ItemStack>>, MenuReplace)`,
  the chest-menu form with a typed title and typed item rows; `menu_set_items`,
  `menu_clicked` and `MenuSlotPlace` are the rest of the stamped menu surface.
- `handle:Host::player(u128)`, `PlayerRef::permission_level` and `CommandSource::Player`
  give the tablet's user the same identity and permission a `/rftoolsstorage scan` has.

**What the slice does.** A right click with `rftoolsstorage:tablet_scanner` resolves a
scanner — the cell linked in the item's `minecraft:custom_data` as
`rftoolsstorage.scanner = [x, y, z]`, else the nearest scanner in the caller's reach — checks
the same owner/reach rule as the command, and calls the **same** `scan_readout` the command
calls: one `rfPerRequest`, the same radius, sort, search, saved buffer and `no power`
refusal. It opens a menu whose **title is that exact reply** and whose slots show the
reply's item rows (built with `runtime::tablet_rows` from the item kinds and counts the
same readout printed). With no scanner in reach, no power or no permission it refuses and
opens nothing. All 49 earlier logs stayed green; the three new `TABLET` logs bring the strict
gate to **52** (`check-e2e-logs.py … --strict`: `logs=52 ok=52`).

**Red proof** (`slice18-red.log`, `cargo test` with the four new rules stubbed):

```
---- runtime::tests::a_tablet_round_trips_its_typed_menu_state stdout ----
  left: None
 right: Some(TabletState { pos: [13, 102, -9], energy: 4900, reply: "…" })
---- runtime::tests::the_tablet_lists_the_scan_replys_kinds_in_menu_slots stdout ----
  left: []
 right: [("minecraft:stone", 64), ("minecraft:dirt", 32)]
test result: FAILED. 70 passed; 4 failed; 0 ignored
TEST_EXIT:101
```

The rules are the versioned typed menu payload (`TabletState`, magic `RFT1`, pos/energy/
reply with a length prefix so a truncated payload refuses), the reply-to-rows parser and
the linked-position reader. They are pure (`src/runtime.rs`, no mod_api types) and tested
before any glue touched the game.

**Green.** 74 tests / 0 failed (`74`, 62 runtime + 8 glue + 4 new);
`CLIPPY_EXIT:0`; `FMT_EXIT:0`; two `cmp`-identical builds **126,777 B**, SHA-256
`1803baae4731657b0df53f0e5739f4af3b8d6353ac6839e3c0d8f665796d427b`, 71 entries, no
packed `Cargo.lock`; `package matches the tree`; `verify-sdk-package.py` **1/1**; the full
table in [`VALIDATION.md`](VALIDATION.md) §0r.

**The in-game assertion.** Scanner at radius 2 with a chest two blocks away holding
64 stone and a 5,000 FE buffer; give the tablet, select it, `ctl use-item`, read
`ctl screen`:

```
tablet menu title: rftoolsstorage:storage_scanner: minecraft:stone 64 (4900/50000 FE)
tablet menu rows: minecraft:stone x64
tablet scan buffer: 5000 -> 4900
direct scan: rftoolsstorage:storage_scanner: minecraft:stone 64 (4800/50000 FE); buffer now 4800
tablet with no network: no scanner network in range
tablet with no network, screen: playing
PASS + EXIT:0      control EXIT:1      TABLET_SELFTEST=1 EXIT:1
```

The output id/count and the FE are parsed from the menu title and slot 300, not from the
absence of an error; the direct scan charges the same `rfPerRequest` for the same row;
the inverted selftest asserts the tablet saw dirt 32 and paid nothing and fails as it
must. `check-e2e-logs.py … --strict`: `logs=52 ok=52 missing-exit=0 bad-exit=0`.

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| the jar's `tablet_scanner` item, model, texture and lang | **tested** — `ctl give`/`ctl select` and the `use-item` leg (`e2e-tablet.log`); an unknown id is refused in the control leg |
| client-held-stack read + item-keyed screen surface | **tested** — the menu opens from the held tablet's right click; the pin symbols are quoted above |
| one `rfPerRequest` charged through the tablet's scan | **tested** — buffer 5000 -> 4900, parsed from the title and `data get block energy` |
| the parsed scan reply's output id/count in the menu | **tested** — title `minecraft:stone 64` and slot 300 `minecraft:stone x64`; selftest inverts both |
| same price and reply as the block's own command | **tested** — the direct `/rftoolsstorage scan` answers the same row for the next 100 FE |
| no scanner in reach refuses | **tested** — `no scanner network in range` and `screen: playing` |
| linked position in `minecraft:custom_data` | **tested (unit only)** — `a_tablet_link_reads_the_three_cell_coordinates`; no in-game leg writes the component (deviation 21) |
| typed menu `extra` payload | **not shipped** — the codec and its four tests are in `runtime.rs`, but the pin binds no client screen to a blockless mod menu (deviation 20) |
| menu-slot clicks driving `request`/`give` | **not ported** — `click-slot` needs a renderer and the headless harness cannot click; both paths are already commands |
| the tablet's own GUI list and the remote storage block | **not ported** — the jar's tablet list is a screen module; this slice carries the remote scan *readout* only |

### Deviations this slice adds

20. **The shipped screen is a chest menu, not a blockless mod menu.** `PlayerRef::open_mod_menu`
    opened a server window (`Ok(Some(1))`, measured in the probe) but the client stayed on
    `screen: playing`: `native_screen` is asked for a *block*, and a tablet has none, so a
    content menu type with no block-bound screen closes again (`horizon/docs/mods.md`, menu
    types). The stamped `ServerHost::open_menu` carries the same typed state (a `Text` title
    and `Vec<Option<ItemStack>>` rows) and does show a screen. The typed `extra` codec stays
    in `runtime.rs` with its tests for the client screen a later pin may bind; nothing fake
    is shipped. The menu has 18 slots (2 rows) and shows the nine reply rows from slot 300.
21. **The tablet binds the nearest scanner in reach when it has no stored link.** Upstream's
    tablet holds a list of link items (`TabletItem.ITEM_TABLET_DATA`) and opens a chosen
    remote GUI. This port reads one `minecraft:custom_data` link when present and otherwise
    walks the same eight-block reach the command uses; a tablet with no scanner in range
    refuses rather than showing an empty screen. Menu-slot clicks are a gap (above).
22. **The reply rows are item stacks in slot 300+; the FE is in the title.** Upstream's
    tablet shows the scanner's own list widget (name, count, sort, search). The pin's menu
    has typed slots and a typed title but no list widget; the same information the command
    printed is carried in those two typed places, as every scanner GUI control before this
    slice is carried as a command.

### Traps this slice paid for

1. **An item use has no command source.** `host.commands().feedback(...)` is silent outside
   a command hook (the full e2e charged 100 FE but printed no message). All tablet messages
   go through `PlayerRef::tell`, which is what a player sees.
2. **The headless rig's floor is at y=100, the player's feet at y=101.** The tablet rig's
   stand cell needs a floor at `TY-2`; putting it at `TY-1` left the player falling to y=92
   and `place_held` failed three times with "no visible face".
3. **`TABLET_MENU` and the menu JSON were removed after the switch** to `open_menu`: a
   declared-but-unopened menu type is dead content, and clippy `-D warnings` refuses the
   unused constant/import.

### Next slice

The remaining families are still the ones 0.2.17 named: the scanner's GUI **compact, cycle
and visible-size** controls need a list widget the pin's fixed slot layout cannot draw
(`not ported`), and the storage control module / tablet's own list needs a windowed click
path. The next *portable* slice is the **tablet's linked-block readback**: the link codec is
already tested (`tablet_linked_pos`); write a link with `/data merge entity` (or a small
`/rftoolsstorage tablet <pos>` command), right-click a tablet far from the scanner and assert
it still reaches the linked cell for one `rfPerRequest` while a tablet with a stale link
refuses. A separate candidate is the **tablet hotbar cycle** (upstream's `IItemCycler.cycle`),
which can be carried as a command over the item's `custom_data` slot list; it needs no new
screen, but its in-game assertion must prove a slot switch changes which scan reply is
shown, not just that the command answered.

## Slice 19 — the ownerless and target authorization fix (version 0.2.19)

This slice closes the reviewer blockers left on PR #1670 after slice 16, at pin
`11cd443` (the package is re-cut at this pin: `[native] horizon =
11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`). Each blocker was re-verified against
the **current** tree before any fix; the review text was treated as untrusted.

### Per-blocker verdicts (current code, before this slice)

| # | Reviewer item | Verdict | Evidence (pre-fix) |
|---|---|---|---|
| a1 | Reach check covers the scanner only; an ownerless (pre-0.2.16) scanner keeps the 8-block reach fallback (CodeRabbit major) | **live — fixed** | `src/runtime.rs:420-431` (`scanner_open` `None => may_inspect`); `src/support.rs:1374-1398` (`may_touch` passed `owner = None` for ownerless scanners **and** storages) |
| a2 | Target access has no caller authorization: raw inventory capabilities, `may_use_item_at` is placement permission only | **live — fixed** | pin `11cd443`: `crates/horizon-client/src/game/modding/native_player_modes.rs:63-77` is `may_build \|\| can_place_on`, no distance, no lock; port `src/support.rs:1460-1468` (`may_act_at`) was therefore vacuous for any builder at any distance. The **lock** half was already fixed in slice 16 (`may_use_target`, `src/support.rs:1439-1454`, on every walk) |
| b | Request loss (0.2.7–0.2.12): extraction commits before delivery; rejected output write still reports success | **mostly already-fixed (slice 16); one live sub-defect — fixed** | already-fixed: one transaction for pull+give/out-slot (`src/support.rs:2226-2259`), `request_charge` refuses `Delivery::Refused` at no charge (`src/runtime.rs:1059-1068`), and the same shape in give/insert/tick. Live: the player stack was built as `out_count + pulled` (`src/support.rs:2243-2245`), so a same-kind out slot **donated its own contents to the player on top of the pull** |
| c1 | Routing cost: linear star search every cell of the walk | **live (minor) — fixed** | `src/support.rs:2284` called `is_routable` (a linear `Vec::contains`) per cell of a box up to 68,921 cells. Saved-star **dedup** was already-fixed in slice 12 (`saved_routable`, `src/support.rs:1856-1858`) |
| c2 | A saved star cannot be removed when its target is unavailable | **live — fixed** | `src/support.rs:2702-2706`: `routable … off` required the capability **and** the target check, so a locked/removed/out-of-reach cell's star was stuck forever (the slice-16 e2e even asserted the refusal) |

### The fix

1. **Ownerless scanners deny non-operators** (`runtime::scanner_open`): the
   `None` arm is now `op` — no reach fallback. `support::may_touch` branches:
   scanners go through `scanner_open`, modular storages keep `may_inspect`
   (their reach rule is unchanged; they touch only the block stood at).
2. **Target authorization** (`runtime::target_open(may_act, locked,
   authorized)`, new `TARGET_RANGE = INSPECT_RANGE`): a player caller must be an
   **operator or within 8 blocks of the cell itself**, on top of `mayUseItemAt`
   and the lock check, on every walk (`scan`, `contents`, star/select, request,
   give, insert; the tablet inherits it through `scan_readout`). The tick keeps
   lock-only (no player exists to authorize). This is the reviewer's interim
   rule — out-of-reach reads/extraction are operator-only until the SDK grows a
   real permission query (`blocked(no permission query)` for the upstream
   claimed-land check stands).
3. **Delivery counts** (`runtime::delivery_counts`): the player receives
   exactly `pulled`; only the out-slot fallback is `out_count + pulled`. Both
   stacks are built inside the walk's transaction, so a stack that cannot be
   built (past the item's effective limit) still rolls the pull back.
4. **Star removal needs no target** (`routable_readout`): `off` on a currently
   starred cell removes it without the capability/target checks (the scanner
   authorization at the dispatcher already ran). Putting a star **on** still
   requires a usable, authorized, unlocked inventory.
5. **Star lookups are a set** (`scan_targets` builds a `HashSet` once per walk).

### Deviation this slice adds

23. **An ownerless scanner is operator-only, and a non-operator may use only
    target cells within reach.** Upstream has neither rule (it asks claim mods,
    which the pin cannot query). Both are the review's interim authorization in
    place of that missing query: a pre-0.2.16/`setblock` scanner in a shared
    base now needs an operator to drive it, and an owner can no longer read or
    drain a chest 20 blocks away that they are not standing at. The saved star
    list, the tick's unattended routing into starred cells (lock still
    refusing) and every price are unchanged.

### Red → green

Three rules were written/changed first and stubbed to the old behaviour
(`target_open` ignoring its new `authorized` argument, `delivery_counts`
returning `out_count + pulled` for both destinations, `scanner_open` keeping
the reach fallback), and the suite was run **before** implementing them
(`ports/_shared/evidence/rftoolsstorage/repin-11cd443/slice19-red.log`,
`TEST_EXIT:101`): `72 passed; 3 failed` — the ownerless, target-authorization
and delivery-counts tests.

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built 0.2.19 package | `e2e-ownerless.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-ownerless-control.log` | **FAIL** + `EXIT:1` |
| `OWNERLESS_SELFTEST=1` (asserts the locked cell's star could NOT be removed) | `e2e-ownerless-selftest.log` | **FAIL** + `EXIT:1` |

What the new legs assert, parsed: `routable … on` on the locked chest is still
refused (`… is not an inventory in the scan box`); `routable … off` on that
same locked, pre-starred chest **answers `routable <cell> off`** and the saved
`routable` list drops the cell while keeping the open chest's star; and a
request with the out slot holding 5 stone of the requested kind pulls 10 from
a 128-stone chest into the player's hands as **exactly 10** (not 15), leaves
the out slot at 5 and the chest at 118, and charges one tenth-price. All
earlier phases (including slice 16's locked-cell access legs) pass in the same
run. The ownerless denial and the out-of-reach target denial themselves are
**unit-proved** (`the_scanner_belongs_to_whoever_placed_it`,
`a_scanned_cell_must_be_one_the_caller_may_act_at_and_must_be_unlocked`): the
harness's only player is the single-player host at permission level 4
(pin `native_player_modes.rs:25`), so no in-game caller can be a non-operator —
the same limitation slice 16 recorded.

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| ownerless scanner denies a non-operator (reach or not); operator allowed | **tested (unit)** — `the_scanner_belongs_to_whoever_placed_it`; in-game non-operator caller impossible in the harness (above) |
| target cell authorization: out-of-reach non-operator refused; operator/in-reach allowed; lock still refused on every path | **tested (unit + in game)** — `target_open` tests; slice 16's locked/adventure legs still pass (`e2e-ownerless.log`); the tick's lock-only rule unchanged |
| request delivery: exactly `pulled` reaches the player; a refused delivery keeps items + FE | **tested** — same-kind out-slot leg (player 10, chest 118, out slot 5, one tenth-price); `delivery_counts` + `a_delivery_that_failed_costs_nothing_and_takes_nothing` (unit) |
| star removal on an unavailable (locked) target; star-on still gated | **tested in game** — `routable … off` answers and the saved list drops the cell; `on` refused (`e2e-ownerless.log`); `OWNERLESS_SELFTEST` inverts it |
| star lookup cost (set, not per-cell linear scan) | **tested by reuse** — all routing legs pass; no behavioural change to pin beyond the lookup shape |
| the claimed-land check as upstream asks it | **blocked(no permission query)** — unchanged (slice 5/16) |

### Next slice

The remaining families are still the ones 0.2.18 named: the scanner's GUI
**compact, cycle and visible-size** controls need a list widget the pin's fixed
slot layout cannot draw (`not ported`), and the tablet's own list needs a
windowed click path. The next *portable* slice is the **tablet's linked-block
readback**: `tablet_linked_pos` is tested; write a link with `/data merge
entity` (or a small `/rftoolsstorage tablet <pos>` command), right-click a
tablet far from the scanner and assert it still reaches the linked cell for
one `rfPerRequest` while a tablet with a stale link refuses. A separate
candidate is the **tablet hotbar cycle** (`IItemCycler.cycle`) as a command
over the item's `custom_data` slot list, proved by a slot switch changing
which scan reply is shown.

## Slice 20 — the tablet's linked-block readback (version 0.2.20)

This slice closes slice 19's `### Next slice`: *"write a link
(`tablet_linked_pos` already tested), right-click far from the scanner,
assert one `rfPerRequest` scan reaches the linked cell via parsed menu
title/buffer, stale link refuses."* Each piece was re-verified against the
current tree first:

| Piece | Verdict (pre-slice) | Evidence |
|---|---|---|
| link **read** | live | `support.rs` `tablet_link` (`minecraft:custom_data` → `rftoolsstorage.scanner` int array → `runtime::tablet_linked_pos`, unit-tested since slice 18) |
| link **write** | **missing** — no surface wrote the component; slice 18 deviation 21 recorded "no in-game leg writes the component" | grep: `KEY_CUSTOM_DATA` read only at `tablet_link`; no command wrote a held stack's components |
| far linked **routing** | live for owner/operator | `tablet_use` preferred the linked cell over `nearest_scanner`, and `scanner_open` ignores distance, so an owner/operator reaches the linked scanner from anywhere; a **stale** link fell through `may_touch`'s non-scanner `may_inspect` branch (its refusal went to `feedback`, silent outside a command — slice 18 trap 1) and only then reached `scan_readout`'s "not a storage scanner" |
| **stale** definition | implicit | cell no longer holds `rftoolsstorage:storage_scanner` — `scan_readout` refused it before spending, but as a fall-through, with the wrong gate in front of it for a non-operator |
| authorization composition | live, slice 19 | linked path: `may_touch` → `scanner_open` (owner same level, or operator; ownerless operator-only; distance ignored) gates the **scanner**, then `scan_readout` → `scan_found` applies per-cell `target_open` (`mayUseItemAt` + operator-or-within-`TARGET_RANGE` **of the cell** + no vanilla lock) inside the linked scanner's box. The link bypasses neither. |

### The fix

1. **The link write surface** (`/rftoolsstorage tablet <pos>`,
   `support::tablet_link_readout`): the dispatcher's `may_touch` gate at
   `pos` runs first (for a scanner, the owner/operator rule), then the held
   stack must be a `tablet_scanner`, and the scanner cell is written into its
   `minecraft:custom_data` as `rftoolsstorage.scanner = [x, y, z]` (the exact
   chain `tablet_link` already read) via `ItemStack::apply_components` +
   `PlayerRef::set_inventory_slot`. A non-scanner cell answers
   `{block}: not a storage scanner`; holding anything else answers
   `{block}: hold a rftoolsstorage:tablet_scanner to link it`; neither writes.
2. **The resolution is a pure rule** (`runtime::tablet_target`): a present
   link always wins over the nearest scanner — `Linked` when its cell still
   holds a scanner, `Stale` when it does not — and only an absent link falls
   back to `Nearest`. `tablet_use` computes the nearest scanner only when
   there is no link at all.
3. **A stale link refuses before any scan** (`runtime::tablet_stale_line`):
   the cell's current block id answers `{block}: not a storage scanner`
   through `PlayerRef::tell`, no `scan_readout` call runs, no FE is priced
   or spent, no screen opens, and there is no fallback. The `may_touch`
   refusal on the same path now also goes through `tablet_tell`, so a player
   actually sees it (it previously used the command-only `feedback` channel
   from an item use, which slice 18 trap 1 measured as silent).
4. **Slice 19 composes unchanged on the linked path**: `scanner_open` gates
   the linked scanner (owner/operator, distance to the scanner ignored —
   that is what makes the tablet remote), and every cell inside the linked
   box still passes `target_open` in `scan_found`: a non-operator standing
   far from a cell in the linked box does not get that cell listed (the scan
   still pays its one `rfPerRequest`), and a locked cell is refused whatever
   the link. An operator caller — the harness's only player — is authorized
   for every cell, so the far leg proves routing, not the range rule; the
   range/lock refusals are unit-proved (`target_open`,
   `a_locked_cell_in_the_linked_box_stays_refused`) and stay legged in game
   by slice 16/19's locked-cell phases.

### Deviation this slice adds

24. **Linking is a command over the held tablet's `custom_data`, and a link
    goes stale only by the scanner leaving its cell.** Upstream links tablets
    through its own GUI list (`TabletItem` link items and a chosen remote);
    this port's surfaces for GUI controls are commands (every scanner slice
    since 5), so `/rftoolsstorage tablet <pos>` is the write surface and the
    held tablet's one `rftoolsstorage.scanner` cell is deviation 21's single
    link, now writable. The write refuses a non-scanner cell, so a stale
    link cannot be written directly — it arises when the linked scanner is
    broken or moved, which is the stale case a player actually hits. Nothing
    upstream-shaped changes: the scan, its price and its refusal lines are
    slice 18/19's.

**Changelog (0.2.20).** New `/rftoolsstorage tablet <pos>` command linking the
held tablet_scanner to a scanner (written into its custom_data, refused for a
non-scanner cell or a held non-tablet); a tablet right click now resolves via
`tablet_target`, so a live link scans its cell from far for one rfPerRequest
and a stale link refuses with no scan, no fallback and no screen; the linked
path keeps slice 19's scanner and per-cell authorization unchanged.

### Red → green

Five runtime rules and one glue shape were written first and stubbed to the
pre-slice behaviour (`tablet_target` resolving a stale link as `Linked`,
empty/stub reply lines, an empty link patch) and the suite run **before**
implementing them (`ports/_shared/evidence/rftoolsstorage/tabletlink-11cd443/slice20-red.log`):
`78 passed; 3 failed`, `TEST_EXIT:101` — the stale-link, link-line and
link-patch tests. Green: **81 passed** (75 + 5 runtime + 1 glue),
`CLIPPY_EXIT:0`, `FMT_EXIT:0`.

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built 0.2.20 package | `e2e-tabletlink.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-tabletlink-control.log` | **FAIL** + `EXIT:1` |
| `SELFTEST=tabletlink` (also `TABLET_LINK_SELFTEST=1`) | `e2e-tabletlink-selftest.log` | **FAIL** + `EXIT:1` |

The new legs assert, parsed: the write refusals (`minecraft:chest: not a
storage scanner` for a chest cell; `hold a rftoolsstorage:tablet_scanner to
link it` with stone held); the write answer (`tablet linked to <x> <y> <z>`);
then, teleported 30 blocks from the scanner — the position where slice 18's
unlinked tablet refused with `no scanner network in range` — the linked
tablet scans the **linked** cell once:

```
tabletlink menu title: rftoolsstorage:storage_scanner: minecraft:stone 64 (4900/50000 FE)
tabletlink menu rows: minecraft:stone x64
tabletlink scan buffer: 5000 -> 4900
```

(title and rows parsed, buffer drops exactly 100); and after the linked
scanner is broken to stone, the
same far right click answers `minecraft:stone: not a storage scanner`
(parsed from chat) with `screen: playing` — no scan is priced (the `Stale`
arm returns before `scan_readout`) and no fallback scanner is read. The
inverted selftest asserts the far linked scan saw dirt 32 and charged
nothing. All earlier phases pass in the same run. The stale leg's no-charge
half is structural (no `scan_readout` call on that arm) plus the parsed
refusal and closed screen: the broken scanner's buffer no longer exists to
read back.

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| link write on the held tablet (`custom_data` shape, parsed answer) | **tested** — write answer + the far scan reading that same stack back (`e2e-tabletlink.log`); shape unit-tested (`the_tablet_link_patch_writes_the_custom_data_the_reader_reads`) |
| link write refusals (non-scanner cell, held non-tablet) | **tested in game** — both parsed refusals in `e2e-tabletlink.log` |
| far right click scans the linked cell exactly once (one `rfPerRequest`) | **tested** — parsed title/rows, buffer 5000 -> 4900; the same position refused an unlinked tablet in slice 18's leg |
| stale link refuses, no scan, no fallback, no screen | **tested (unit + in game)** — `tablet_target`/`tablet_stale_line` tests; parsed `minecraft:stone: not a storage scanner` + `screen: playing` in game; no-charge by construction (arm returns before `scan_readout`) |
| unlinked tablet still falls back to the nearest scanner in reach | **tested** — slice 18 legs unchanged in the same run; `an_unlinked_tablet_uses_the_nearest_scanner_in_reach` |
| slice 19 authorization on the linked path (scanner owner/operator; per-cell operator-or-in-reach + lock) | **tested (unit + in game)** — `a_locked_cell_in_the_linked_box_stays_refused`, `target_open`/`scanner_open` suites; locked-cell game legs from slices 16/19 pass in the same run |
| the tablet's hotbar cycle (`IItemCycler.cycle`) | **not ported** — next slice (below) |
| the tablet's own GUI list / menu-slot clicks | **not ported** — unchanged from slice 18 (fixed slot layout; headless harness cannot click) |

### Next slice

The **tablet hotbar cycle** (`IItemCycler.cycle`, slice 18's deferred
candidate): carry the tablet's link list as a command over the item's
`custom_data` (one `rftoolsstorage.scanner` cell today; the cycle walks a
saved list of cells), proved in game by linking two scanners, cycling the
held tablet, and asserting the far right click's parsed menu title/buffer
switches from the first linked scanner's scan to the second's — a slot
switch changing which `rfPerRequest` scan is shown, not just a command
answering. The scanner GUI's compact/cycle/visible-size controls and the
tablet's own list widget stay `not ported` (no list widget at this pin).

## Slice 21 — the tablet hotbar cycle (version 0.2.21)

This slice closes slice 20's `### Next slice`: *"carry the tablet's link list
as a command over the item's `custom_data` (one `rftoolsstorage.scanner` cell
today; the cycle walks a saved list of cells), proved in game by linking two
scanners, cycling the held tablet, and asserting the far right click's parsed
menu title/buffer switches from the first linked scanner's scan to the
second's."* Each piece was re-verified against the current tree and the
upstream source first (evidence:
`ports/_shared/evidence/rftoolsstorage/tabletcycle-11cd443/verify-first.log`):

| Piece | Verdict (pre-slice) | Evidence |
|---|---|---|
| link **read** | live, single cell | `support.rs` `tablet_link` reads `minecraft:custom_data` → `rftoolsstorage.scanner` int array via `runtime::tablet_linked_pos` (exactly 3 ints; short/long is no link) |
| link **write** | live, single cell only | `/rftoolsstorage tablet <pos>` (`tablet_link_readout`) writes that one cell via `tablet_link_patch` + `apply_components` + `set_inventory_slot`; refuses a non-scanner cell and a held non-tablet. No list, no current index existed |
| active-link resolution | live | `tablet_use` → `tablet_target(linked, linked_is_scanner, nearest)`: a present link always wins; a live link scans from far, a stale link refuses before any scan with no fallback, only an absent link falls back to the nearest scanner in reach |
| cycle surface | **missing** | no command walked a list; upstream's cycle is `IItemCycler.cycle` (see below) |

### Upstream cycle semantics (cited, re-derived)

`StorageScannerTabletItem` extends RFToolsBase's `TabletItem`
(`RFToolsStorage` `1.21_neo` @ `fc1b18a7f070d0030671e1db1d3aab90699fd160`,
`StorageScannerTabletItem.java:7`). The tablet holds up to `NUM_SLOTS = 6`
containing items (`RFToolsBase` `1.21_neo` @
`408846717a6a3b46943e3a8bbdfea4d020ceb94e`, `TabletContainer.java:20`), each an
`ITabletSupport` item installed through the tablet GUI
(`TabletContainer.java:23`, `TabletItem.setContainingItem` TabletItem.java:110-121);
for a scanner that containing item is a `StorageControlModuleItem`, which
carries its scanner cell as a `GlobalPos` set by right-clicking the scanner
(`StorageControlModuleItem.java:46,100-126`) and whose `openGui` reads that
cell back (`:54-56`). The list and the active index ride one component,
`TabletData(List<ItemStack> stacks, int current)` (TabletData.java:14,18-21);
`getCurrentSlot` defaults to 0 (:53-56) and `setCurrentSlot` guards the range
and the support type (:58-70).

`TabletItem.cycle(player, stack, next)` (TabletItem.java:83-100) is the rule
this slice ports: step `+1` (or `-1` for previous) **modulo `NUM_SLOTS`**, so
it wraps at both ends; skip every slot whose containing item is not an
`ITabletSupport` (empty slots included); try at most `NUM_SLOTS + 1` steps
(so a tablet whose only installed item is the current one lands back on it);
on landing, `setCurrentSlot` and show `Switched item`; if nothing lands, do
nothing. The keybind/command entry is `IItemCycler.cycle(player, stack,
boolean next)` (IItemCycler.java:9-11), dispatched by RFToolsBase's
`cycleDestination` command on the held item (CommandHandler.java:16,30-37).

### Schema decision (recorded before coding)

Upstream stores six containing *items* plus a current index; this port's
slice-20 link stores scanner *cells* (deviation 24: the GUI install surface is
a command over `custom_data`). The list therefore carries cells, in the same
`rftoolsstorage` compound inside `minecraft:custom_data`:

- `scanner` `[x, y, z]` — the **active** cell, unchanged from slice 20. It
  stays the cell `tablet_link`'s old chain reads, so a 0.2.20 tablet keeps
  working and every writer in this slice rewrites it as the active mirror.
- `scanners` `[x1, y1, z1, x2, y2, z2, ...]` — the ordered link list (link
  append order; a trailing incomplete triple is dropped on read).
- `scanner_current` (int) — the active index into `scanners`, upstream's
  `TabletData.current`.

Invariants and precedence: whenever the list is non-empty,
`scanner == scanners[scanner_current]`; the list is the authority when it is
present and the index is in range, and a 0.2.20 tablet (only `scanner`) reads
as a one-cell list whose first write (link or cycle) materialises
`scanners`/`scanner_current`. Linking appends a new cell and makes it active
(slice 20's behaviour), or makes an already-listed cell active without
duplicating it. Cycling steps the index ±1 modulo the list length (upstream's
wrap on its six slots, over this port's compact list, which has no empty
slots to skip), and rewrites the `scanner` mirror. A stale **active** cell
still refuses with no scan and no fallback (slice 20's rule): the cycle is
how the player moves off it, and cycling is allowed while the active cell is
stale because its command gates only the held tablet, not the stale cell.

### The fix

1. **The link list is a pure rule set** (`runtime::tablet_link_list`,
   `tablet_list_append`, `tablet_cycle_index`, `tablet_active_link`,
   `tablet_cycle_line`): the flat `scanners` array reads back as ordered
   triples (a trailing incomplete triple is dropped); linking appends a new
   cell and makes it active, or makes an already-listed cell active without
   duplicating it; cycling steps the active index ±1 modulo the list length
   (the wrap in `TabletItem.cycle`), with an out-of-range index normalised
   first and an empty list landing nowhere; the active link is the list
   entry at the current index, falling back to the legacy single `scanner`
   cell only when the list or index cannot answer.
2. **One patch writes all three keys** (`support::tablet_links_patch`, the
   inverse of `support::tablet_state`): `scanner` (the active mirror),
   `scanners` (the flat ordered list) and `scanner_current`. The link write
   now appends through `tablet_list_append` starting from the effective
   list (`tablet_cells`: the saved list, or a pre-list tablet's single cell
   as a one-cell seed), so linking a second scanner keeps the first
   cycable and a 0.2.20 tablet migrates on its first write. Its refusals and
   answer line are slice 20's, unchanged.
3. **The cycle command** (`/rftoolsstorage cycle`, `cycle prev` to go back;
   `support::tablet_cycle_readout`): no block position and no `may_touch`
   gate — upstream's held-item `cycleDestination` command. It refuses a
   caller not holding the tablet (`hold a rftoolsstorage:tablet_scanner to
   cycle it`) and a tablet with no linked scanner (`no linked scanner to
   cycle`), writes the stepped index and mirror, and answers
   `tablet cycled to <x> <y> <z> (<i>/<n>)`. Cycling is allowed while the
   active cell is stale: the cycle gates only the held tablet, because
   cycling is how the player moves off a stale active entry, which itself
   still refuses with no scan and no fallback (slice 20's `tablet_target`,
   now fed by `tablet_active_link`).
4. **Resolution is otherwise unchanged**: `tablet_use` still resolves
   through `tablet_target` — a live active link scans from far, only an
   absent link (no list entry and no legacy cell) falls back to the nearest
   scanner in reach, and slice 19's `scanner_open`/`target_open`
   composition still gates the scanner and its cells.

### Deviation this slice adds

25. **The cycle walks linked scanner cells, not installed tablet items.**
    Upstream's tablet carries up to six `ITabletSupport` containing items
    (for a scanner, a `StorageControlModuleItem` carrying its cell) and
    `cycle` steps over the occupied ones; the tablet GUI installs and picks
    them. This port has no such GUI surface (slice 20, deviation 24), so the
    list holds the cells the link command saved, in link order, with the
    active index in `scanner_current` — upstream's `TabletData.current`
    over this port's list. The observable cycle is the same: step ±1 with
    wrap over the linked scanners, the next right click scanning the
    cycled-to one. The scanner GUI's compact/cycle/visible-size controls and
    the tablet's own list widget stay `not ported` (no list widget at this
    pin), and the cycle's `[`/`]` keys stay a command, as every other GUI
    control in this port (the pin has no client-to-server keybind path).

### Red → green (unit rules)

Six runtime rules and one glue shape were written first and stubbed to the
pre-slice behaviour (an empty list parse, append keeping the old list, a
cycle staying put, the legacy cell always winning, an empty cycle line, a
single-cell patch) and the suite run **before** implementing them
(`tabletcycle-11cd443/slice21-red.log`): `81 passed; 7 failed`,
`TEST_EXIT:101`. Green: **87 passed** (81 − 1 replaced glue test + 6 runtime
+ 1 glue), `CLIPPY_EXIT:0`, `FMT_EXIT:0`.

**Changelog (0.2.21).** New `/rftoolsstorage cycle` command (with
`cycle prev` to go back): the held tablet's linked scanners are now a saved
list in its `custom_data` (`scanners` plus the `scanner_current` index, with
the slice-20 `scanner` cell kept as the active mirror), linking a second
scanner keeps the first and makes the new one active, and cycling steps the
active index with wrap at both ends so the next far right click scans the
cycled-to scanner for one rfPerRequest; a stale active entry still refuses
with no scan and no fallback, and a tablet with no link (or a held
non-tablet) refuses the cycle.

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built 0.2.21 package | `e2e-tabletcycle.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-tabletcycle-control.log` | **FAIL** + `EXIT:1` |
| `SELFTEST=tabletcycle` (also `TABLETCYCLE_SELFTEST=1`) | `e2e-tabletcycle-selftest.log` | **FAIL** + `EXIT:1` |

The new legs link two scanners with distinct scans — the first restored at
13 102 6 holding stone 64 at 5,000 FE, the second at 27 102 -7 on the
platform's east side holding dirt 32 at 6,000 FE — refuse the cycle with no
link (`no linked scanner to cycle`) and with stone held (`hold a
rftoolsstorage:tablet_scanner to cycle it`), then from far (the position
where slice 18's unlinked tablet refused) cycle and scan each position,
parsed:

```
tabletcycle link first: rftoolsstorage:storage_scanner: tablet linked to 13 102 6
tabletcycle link second: rftoolsstorage:storage_scanner: tablet linked to 27 102 -7
tabletcycle cycle to first: rftoolsstorage:tablet_scanner: tablet cycled to 13 102 6 (1/2)
tabletcycle first menu title: rftoolsstorage:storage_scanner: minecraft:stone 64 (4900/50000 FE)
tabletcycle first menu rows: minecraft:stone x64
tabletcycle first buffers: scanned -> 4900, other 6000 -> 6000
tabletcycle cycle to second: rftoolsstorage:tablet_scanner: tablet cycled to 27 102 -7 (2/2)
tabletcycle second menu title: rftoolsstorage:storage_scanner: minecraft:dirt 32 (5900/50000 FE)
tabletcycle second menu rows: minecraft:dirt x32
tabletcycle second buffers: scanned -> 5900, other 4900 -> 4900
tabletcycle cycle wrap to first: rftoolsstorage:tablet_scanner: tablet cycled to 13 102 6 (1/2)
tabletcycle wrap-first buffers: scanned -> 4800, other 5900 -> 5900
tabletcycle cycle prev to second: rftoolsstorage:tablet_scanner: tablet cycled to 27 102 -7 (2/2)
tabletcycle prev-second buffers: scanned -> 5800, other 4800 -> 4800
```

Measured wrap: upstream wraps (modulo the slot count), and so does this
port — cycling past the second link lands on the first `(1/2)`, and
`cycle prev` from the first wraps back to the second `(2/2)`. Every scan
charges exactly its own scanner one `rfPerRequest` (100 FE) and leaves the
other buffer untouched. The inverted selftest asserts the first cycled scan
saw dirt 32 and charged nothing. All earlier phases, including slice 20's
link legs in the same run, pass. The cycle rig's first run failed in the
harness only (the stale leg's stone still in the cell, then a far fill in an
unloaded chunk); both harness defects were fixed in `tools/e2e.sh` and the
leg re-run — no product code changed between those runs and the green one.

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| link list append order, dedup re-link, active-on-link | **tested (unit + in game)** — `tablet_list_append`/`tablet_link_list` tests; in game both link answers parsed and the far scans follow the list |
| cycle next/prev with wrap; far scan switches first→second→first→second | **tested in game** — parsed titles/rows and both buffers at every position (block above); upstream wrap measured and matched |
| cycle refusals (no linked scanner; held non-tablet) | **tested in game** — both parsed refusals in `e2e-tabletcycle.log` |
| stale active entry refuses, no scan, no fallback to the next link | **tested (unit + in game, same run)** — `a_stale_active_list_entry_refuses_instead_of_falling_to_the_next_link`; slice 20's stale leg passes earlier in the same run. Cycling *off* a stale entry in game was not legged (the cycle command itself gates only the held tablet, unit-proved by construction) |
| legacy single-cell (0.2.20) tablet: reads as its active link, migrates on first write | **tested (unit)** — `tablet_active_link` fallback and list seeding; the single-link far scan is re-proved in game by slice 20's leg in the same run, but no leg carried a component written by 0.2.20 itself |
| list patch shape (active mirror + flat list + current index round-trip) | **tested (unit glue)** — `the_tablet_links_patch_writes_the_list_the_reader_reads_back` |
| the scanner GUI's compact/cycle/visible-size controls and the tablet's own list widget | **not ported** — unchanged (no list widget at this pin); next slice below |
| the `[` / `]` hotbar keys themselves | **not ported** — the cycle is a command (deviation 25; no client-to-server keybind path at this pin) |

### Next slice

The **scanner GUI list controls** (compact, cycle and visible-size — the
families every slice since 5 has carried as `not ported` for want of a list
widget): re-derive their upstream semantics from `GuiStorageScanner` first
(does its cycle walk the list's selected row over the scan-box inventories?
does compact merge the list's rows?), then carry whichever control is
expressible as saved scanner state behind a command, in the slice 11–14
pattern. The concrete assertion if the cycle is expressible: with two
starred chests A and B, select A, cycle the row selection and read back B's
cell parsed from the reply, then `export … current` with a stack in the
in-slot lands only in B (its `Items[0]` parsed, the buffer down exactly one
rfPerInsert, A untouched) — and cycling again wraps back to A. If the
re-derivation shows a control is list-widget-only, record it
`blocked(no list widget)` with citations instead of building a lookalike.
The tablet's own GUI list stays `not ported` on the same gate.

## Slice 22 — the scanner GUI list controls, re-derived (no version change)

This slice closes slice 21's `### Next slice`: *"The **scanner GUI list controls**
(compact, cycle and visible-size — the families every slice since 5 has carried as
`not ported` for want of a list widget): re-derive their upstream semantics from
`GuiStorageScanner` first (does its cycle walk the list's selected row over the
scan-box inventories? does compact merge the list's rows?), then carry whichever
control is expressible as saved scanner state behind a command, in the slice 11–14
pattern."* The re-derivation (evidence:
`ports/_shared/evidence/rftoolsstorage/scannergui-11cd443/verify-first.log`) read
`GuiStorageScanner.java`, `StorageScannerTileEntity.java` and
`StorageScannerData.java` at `fc1b18a7f070d0030671e1db1d3aab90699fd160` (the jar's
exact version, `1.21-6.0.5`, sha256 `4fe6241d…81e6`), plus the modular-storage GUI
and tile entity to locate the named controls, and cross-checked the jar's
`GuiStorageScanner.class` strings. The answer is that **none of the three named
controls exists on `GuiStorageScanner`** — two of them belong to the modular
storage's GUI, and the third (visible-size) is client layout only. No code changes;
the package stays **0.2.21** (135,098 B, sha256 `9c1201d0…8492`), and there is no
0.2.22.

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, mod API 0.2, game 26.3.

### Per-control verdicts (derived first, cited)

| Control (as named since slice 5) | Upstream semantics at `fc1b18a7` | Verdict |
|---|---|---|
| **compact** | No compact button, event or server command in `GuiStorageScanner` / `StorageScannerTileEntity` (full-file read; jar class strings: none). The mod's only compact is `GuiModularStorage`'s "z" button (`GuiModularStorage.java:207-212`) → `ModularStorageTileEntity.compact()` (`:332-347`): if locked, lift every non-empty stack out of the wrapper slots, clear them, re-insert each (merging equal stacks into fewer fuller slots). That is a modular-storage operation over its 100 slots; the scanner entity has no stack slots to merge, and its merged per-kind list (`addItemStack`) is already carried as `merge_counts`. | `blocked(no list widget)` for the scanner — not a `GuiStorageScanner` control; the modular compact is that block's own family, recorded below as a future candidate, not built here as a lookalike |
| **cycle** | No cycle button, event or server command in `GuiStorageScanner` / `StorageScannerTileEntity` (its complete command list is `clearGrid`, `scanner.up/top/down/bottom/remove`, `scanner.toggleRoutable`, `scanner.setView`, `getScannerInfo`). Row selection is a direct `WidgetList` selection (`select` → `getInventoryOnServer` → `getInventoryForBlock` sets `lastSelectedInventory`; row 0 is the `(-1,-1,-1)` "All routable" sentinel) — already carried (slice 13 `select`/`export current`, slice 14 `contents`). The modular GUI's cycle button (`GuiModularStorage.java:120-125`) calls `ModularStorageTileEntity.cycle()` (`:314-328`), whose body is entirely commented out `@todo 1.14`: it does nothing. The tablet cycle is slice 21's, carried. A next-row cycle over the scanner's selection would invent a control upstream does not have. | `blocked(no list widget)` — no lookalike; the hypothesised A→B→A row-cycle assertion has no upstream control to assert against |
| **visible-size** | The scanner's only size control is the wide-view toggle: `StorageScannerData` (`:10-12`) is `(radius, exportC, wideview, NAME)` by default, codec key `wideview`, and `toggleView` sends `scanner.setView`. Its effects are all client layout: storage panel width 120/45 (`getStoragePanelWidth`, `GuiStorageScanner.java:232-234`), item columns 6/10 (`:443`), and the storage lines' name label plus routable choice shown only when wide (`:569-590`). No server behaviour reads `wideview`. This port's scanner has no list screen (the readout is the `scan`/`contents` replies), so persisting the flag behind a `view` command would change nothing observable. The modular GUI's `viewMode` (list/columns/icons, 1/2/12 columns) is the same layout-only class on the other block. | `blocked(no list widget)` — a saved bool with no observable behaviour is dead state, not a carry |

### What the scanner GUI's list controls actually are

For the record (and the next slice): the storage list's own buttons are
**up/top/down/bottom/remove** (`GuiStorageScanner.java:131-135,200-204`), sending
the selected row's inventory index (`selected - 1`, row 0 being "All routable") to
`moveUp`/`moveTop`/`moveDown`/`moveBottom`/`removeInventory`
(`StorageScannerTileEntity.java:619-683`), which reorder or shrink the **saved**
`inventories` list (`:96`, saved/loaded under `inventories` at `:1216`/`:1181`).
`findInventories` keeps still-valid cells in their saved order and appends new
finds, so that order is the walk order for inject, request and give. This port
walks the box per command and keeps no saved list (slices 12/14 deviations), so
the ordering buttons are a genuine saved-state family — but it is not one of the
three named families this slice was briefed on, and carrying it means giving the
scanner a saved-inventories lifecycle every walk then follows. It is the next
slice (below), not smuggled into this one.

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| compact (scanner) | **blocked(no list widget)** — no such control on `GuiStorageScanner`; the named compact is `GuiModularStorage`'s, over the modular storage's slots (cited above) |
| cycle (scanner row selection) | **blocked(no list widget)** — no such control upstream; direct row selection already carried (slices 13/14) |
| visible-size / wideview | **blocked(no list widget)** — client panel/column layout only (`wideview`); no server-observable behaviour to carry |
| scanner list ordering (up/top/down/bottom/remove over the saved `inventories` list) | **not ported** — the genuine remaining scanner-list family; next slice below |
| the modular storage's compact | **not ported** — a real server merge op on that block (`compact()`, cited above), expressible as a command over its slots in its own slice; not a scanner control |
| everything slices 0–21 carried | **unchanged and re-proved** — full e2e leg re-run this slice (below); package byte-identical |

### Next slice

The scanner list's **ordering controls** — up/top/down/bottom/remove over a saved
`inventories` list, the buttons `GuiStorageScanner` actually has
(`StorageScannerTileEntity.java:619-683`): give the scanner upstream's saved list
(`inventories`, `{c: [I; x, y, z]}` entries; still-valid cells keep their order
across a refresh, new finds append in box order), carry the five moves as
commands over that saved order in the slice 11–14 pattern, and make every walk
(scan readout aside: the tick's export walk, `request`, `give`, `insert`) follow
the saved order. The concrete assertion: with two starred chests A (first in box
order) and B, `export first` lands the in-slot stack in A; after moving B to the
top, the same stack lands in B only (its `Items` parsed, the buffer down exactly
one `rfPerInsert`, A untouched), and the saved order survives a relaunch. The
modular storage's `compact` (merge its slots' equal stacks, locked only) is the
smaller alternative if the ordering lifecycle proves too wide for one slice.

## Slice 23 — the scanner list's ordering controls (version 0.2.22)

This slice closes slice 22's `### Next slice`: *"The scanner list's **ordering
controls** — up/top/down/bottom/remove over a saved `inventories` list …
give the scanner upstream's saved list (`inventories`, `{c: [I; x, y, z]}`
entries; still-valid cells keep their order across a refresh, new finds
append in box order), carry the five moves as commands over that saved order
in the slice 11–14 pattern, and make every walk (… the tick's export walk,
`request`, `give`, `insert`) follow the saved order."* The semantics were
derived first (evidence:
`ports/_shared/evidence/rftoolsstorage/scannerorder-11cd443/verify-first.log`:
`StorageScannerTileEntity.java` and `GuiStorageScanner.java` at `fc1b18a7`,
plus a jar class-string cross-check — every control is in the shipped jar).

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, mod API 0.2, game 26.3.
**Version 0.2.22.**

### Per-control verdicts (derived first, cited)

| Control | Upstream semantics at `fc1b18a7` | Verdict |
|---|---|---|
| **up** | GUI "U" (`GuiStorageScanner.java:131`, event `:200`) → `moveUp()` sends `selected - 1` (`:291-294`) → `scanner.up` (`StorageScannerTileEntity.java:1265`) → `moveUp(index)` (`:619-631`): no-op if `index <= 0` or `>= size`, else swap with the row above, `setChanged()` | **carried** — `/rftoolsstorage order <pos> <target> up` over the saved list |
| **top** | "T" (`:132`, `:201`) → `moveTop` (`:298-302`, `scanner.top` `:1268`) → `moveTop(index)` (`:633-644`): same guards, else remove + insert at 0 | **carried** — `order … top` |
| **down** | "D" (`:133`, `:202`) → `moveDown` (`:305-309`, `scanner.down` `:1271`) → `moveDown(index)` (`:646-658`): no-op if `index < 0` or `>= size - 1`, else swap with the row below | **carried** — `order … down` |
| **bottom** | "B" (`:134`, `:203`) → `moveBottom` (`:312-316`, `scanner.bottom` `:1274`) → `moveBottom(index)` (`:660-671`): same guards as down, else remove + append | **carried** — `order … bottom` |
| **remove** | "R" (`:135`, `:204`) → `removeFromList` (`:319-322`, `scanner.remove` `:1277`) → `removeInventory(index)` (`:673-690`): no-op if `index < 0`/`>= size`, or if the cell is in `inventoriesFromXNet` ("Cannot remove inventories from xnet"); else remove from `inventories` and the `craftingInventories` subset. The star is untouched; the cell returns only when a refresh re-finds it (appended) | **carried** — `order … remove`; the XNet sub-guard is vacuous (no XNet feeds this scanner — deviation 28) and the crafting subset has no counterpart (crafting manager not ported) |
| **refresh** (the lifecycle under all five) | `inventories` is a saved list (field `:96`; saved `:1213-1216` as `{c: [I; x, y, z]}`, loaded `:1181-1188`). Its only refresher is `findInventories` (`:704-766`), called solely by `PacketGetInventoryInfo` with `doscan = true` (`:80`; the GUI's scan event): still-valid cells keep their saved order first (`:725-748`), new finds append in x, z, y box order (`:751-758`). Every walk streams the saved list in order — tick inject (`:304`), screen insert (`:275`), give (`:336`), request all-row (`:1079`), automation request/insert (`:822`, `:933`), counts (`:378`), contents all-row (`:1138`) | **carried** — saved `inventories` key; refreshes on this port's list-surface commands (scan/tablet scan, star on, select, order); walks never refresh — deviations 26–27 |

No control is `blocked(<symbol>)`: the pin surfaces all exist — saved-compound
list read/write (`merge_data`, slices 12–13), typed command dispatch with a
`block_pos` target and a `word` mode (`register_commands`, slices 11–14), and
the walks themselves. The GUI's row-index addressing becomes a target cell
(deviation 26), the only surface change.

### What the slice does

- **The saved list.** `inventories` under upstream's key and shape, read by
  `saved_inventories` (absent until first materialised — a pre-0.2.22 scanner
  walks the box order as before), written by refreshes and moves. It is the
  tick's, contents' and the routing walks' candidate order
  (`walk_candidates`): saved list as-is when present, structural box order
  when absent; a shrunk radius filters it to the box.
- **The refresh** (`merged_order`/`refreshed_order`): structural finds (in
  box, not the scanner, not another scanner, item capability) merged over the
  saved order by `runtime::merge_saved_order` — saved cells still structural
  keep their order, new finds append. Saved by the list-surface commands
  (the scan readout incl. the tablet's, a star **on**, `select`, and `order`
  itself); star **off** saves no refresh (slice 19's removal path).
- **The moves** (`runtime::apply_order_move`, upstream's guards verbatim):
  clamp/no-op at both ends and out of range, swap for up/down,
  remove-and-insert for top/bottom, plain removal — answered
  `order <x> <y> <z> <move>`, the list saved back either way (a clamped move
  on a never-refreshed scanner still materialises the refreshed list).
- **The walks follow it**: `scan_targets` now iterates the candidate order
  instead of the box (contents all-row, request, give, insert, tick inject),
  and `scan_found` merges kinds in refreshed saved order (the amount sort's
  stable base). The selected-container export route (slice 13) is unchanged
  — upstream's selected branch bypasses the list too.

### Deviations this slice adds

26. **A target cell and list-surface refreshes stand in for the GUI's selected
    row and its scan packet.** Upstream's buttons send `selected - 1` from a
    widget this port has no screen for, and its list refreshes only on
    `PacketGetInventoryInfo(doscan = true)`. The port's list surfaces are
    commands (every scanner slice since 5), so `order` names the target cell
    (the `routable`/`select` precedent) and the scan-family commands that
    refresh are the scan readout (the tablet's incl.), a star on, a selection
    and a move. The routing walks, the contents view and the tick never
    refresh — so a `remove`d row stays out of every walk until one of those
    commands re-finds it, appended at the end, exactly upstream's doscan
    behaviour. A scanner with no saved list yet walks the structural box
    order, as every slice before this one did.
27. **The refresh list is structural, and appends in this port's box order.**
    Upstream's `findInventories` also asks `canPlayerAccess(fakePlayer, p)`
    (`canEntityDestroy` under `scannerNoRestrictions`) — the claimed-land
    check the pin still cannot express (`blocked(no permission query)`,
    slice 5 deviation 3). The port's refresh therefore lists cells
    structurally (in box, not a scanner, capability answers) and leaves
    authorization to each walk's `may_use_target` (slices 16/19), so a locked
    or out-of-reach cell keeps its row but is never touched by a caller who
    may not use it. New finds append in `scan_positions` order (x, y, z)
    where upstream's new-find loop is (x, z, y): the two differ only for
    same-x cells that differ in both y and z; same-layer rigs (every leg
    here) are identical.
28. **Moves need no target authorization, and remove's XNet guard is vacuous.**
    `order` asks only the dispatcher's scanner gate (owner/operator, slices
    16/19): reordering rows touches no inventory's items, and `remove` must
    stay possible on a since-locked or since-removed cell — the slice-19
    star-removal reasoning. Upstream's `removeInventory` XNet refusal guards
    `inventoriesFromXNet`, which only XNet feeds (empty without it, slice 12
    deviation 3); this port never populates it. The `craftingInventories`
    subset removal likewise has no counterpart (the crafting manager is the
    jar's own WIP family, not ported).

**Changelog (0.2.22).** New `/rftoolsstorage order <pos> <target>
<up|top|down|bottom|remove>` command: the scanner's GUI ordering buttons over
its saved `inventories` list (upstream's key and `{c: [I; x, y, z]}` shape).
The list is refreshed by the scan, a star, a selection or a move — still-valid
rows keep their saved order, new finds append — moves clamp at the ends
exactly as upstream's buttons do, `remove` takes a row out until the next
refresh re-finds it at the end, and every walk (tick export, request, give,
insert, contents) follows the saved order, which survives a relaunch. Scanners
saved before this version have no list and keep walking the box order until
their first refresh.

### Red → green

Four runtime rules were written first and stubbed to the pre-slice behaviour
(`word` empty/`from_word` nothing, `apply_order_move` a no-op,
`merge_saved_order` the box order ignoring the saved list, `order_line`
empty) and the suite run **before** implementing them
(`scannerorder-11cd443/slice23-red.log`): `87 passed; 4 failed`,
`TEST_EXIT:101` — the clamp, remove, refresh-merge and reply tests. Green:
**92 passed** (87 + 4 runtime + 1 glue), `CLIPPY_EXIT:0`, `FMT_EXIT:0`.

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built 0.2.22 package | `e2e-scannerorder.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-scannerorder-control.log` | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) |
| `SELFTEST=scannerorder` (also `SCANNERORDER_SELFTEST=1`) | `e2e-scannerorder-selftest.log` | **FAIL** + `EXIT:1` — *"the export-first stack landed in A (Items[0] minecraft:stone x64, B 0) for one rfPerInsert (energy 4980), so this inverted assertion fails as it must"* |

The new legs (lines in `e2e-scannerorder.log`): a cleared radius-2 box, the
saved list reset (`data remove … inventories`, asserted absent), two empty
starred chests — A on z (first in the x-major box walk), B on x — and
`export first`:

```
saved inventories (box order): [{c: [I; $A…]}, {c: [I; $B…]}]     (A before B, parsed)
baseline: in-slot '', A 64 (Items[0] minecraft:stone), B 0, energy 4980
order B top: rftoolsstorage:storage_scanner: order … top          (saved list re-parsed B-first)
order B top again (clamp): … top                                   (saved list unchanged, B-first)
B top: in-slot '', A 64, B 64 (Items[0] minecraft:stone), energy 4980
order B down: … down                                               (saved list re-parsed A-first)
B down: in-slot '', A 128, B 64, energy 4980
order A bottom: … bottom                                           (saved list re-parsed B-first)
order B remove: … remove                                           (saved list: A present, B absent)
B removed: in-slot '', A 192, B 64, energy 4980
saved inventories after the relaunch: … A present, B absent …
scan after the relaunch: … minecraft:stone 256 …                   (the refresh re-finds B)
saved inventories (refresh re-appended B): … A before B …
order B up: … up                                                   (saved list re-parsed B-first)
B up after the relaunch: in-slot '', A 192, B 128 (Items[0] minecraft:stone), energy 4980
```

Every tick leg sets the buffer back to 5,000 and reads it back at 4,980 —
exactly one `rfPerInsert` — with the recipient's `Items[0]` parsed and the
other chest's total unchanged, so each move's effect is the order, not the
rig. The remove leg is the exclusion proof: B, still starred and first after
the bottom move, takes nothing once removed (A 192, B stays 64). All earlier
phases pass in the same run (trap 1 below records the one harness fix the
saved list forced in the export phase).

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| `order <pos> <target> <up\|top\|down\|bottom\|remove>`, its parsed reply | **tested** — all five replies parsed in game; the words, clamps and reply shape unit-tested (`the_ordering_moves_are_the_guis_five_buttons_and_clamp_at_the_ends`, `the_order_reply_names_the_cell_and_the_move`) |
| move semantics: swap (up/down), take-out-insert (top/bottom), clamp at both ends and out of range, no wrap | **tested** — unit rules for every guard incl. negative/empty; in game a repeated `top` on the first row leaves the saved list untouched |
| `remove`: row leaves the saved list, star untouched, walks skip it, refresh re-finds it appended | **tested** — in game (B removed-but-starred takes nothing; the post-relaunch scan re-appends it after A, parsed); unit (`removing_a_row_takes_only_that_cell_out_of_the_saved_order`) |
| refresh merge: saved order preserved for still-valid cells, gone cells drop, new finds append in box order, duplicates collapse | **tested (unit + in game)** — `a_refresh_keeps_the_saved_order_and_appends_new_finds_in_box_order`; in game box order on materialisation and the re-append after remove |
| every walk follows the saved order (tick export leg here; request/give/insert/contents share `scan_targets`/`walk_candidates`) | **tested** — tick legs for top/down/bottom/remove/up above; request/give/insert/contents legs pass unchanged in the same run (their chests are starred singles, so the order cannot change their recipient — recorded, not re-asserted per walk) |
| saved shape (`inventories` = `{c: [I; x, y, z]}` list, upstream's key) and round trip | **tested (unit glue + in game)** — `the_inventories_list_round_trips_in_upstreams_shape`; in game the block data is parsed before/after every move and after a relaunch |
| the order survives a relaunch, behaviourally | **tested** — after quit + re-entry the saved list parses (A only), the refresh appends B, `up` puts B first and the next stack lands in B only |
| absent list (pre-0.2.22 scanner): walks use the box order until first refresh | **tested by construction** — `walk_candidates`' `None` arm is the pre-slice walk; the default absent-key assertions are the glue test's, and every earlier phase passes before any refresh on their scanner |
| `remove`'s XNet refusal / `craftingInventories` subset | **not applicable (vacuous)** — no XNet feeds the scanner, no crafting manager (deviation 28) |
| the GUI list widget itself; compact/cycle/visible-size | **not ported** — `blocked(no list widget)`, slice 22 (unchanged) |

### Traps this slice paid for

1. **The saved list is history, and older legs felt it.** The first full run
   failed in the slice-13 export phase: "export first" now walks the saved
   list, whose first materialisation (the slice-5 scan, at the A cell) put A
   ahead of B, so the walk sent the stack to A (128) where the leg expected
   box-first B (its assertion predates the saved list). That is upstream's
   preservation rule working as derived — the harness fix is to reset the
   list (`data remove block … inventories`, asserted absent) at the export
   phase's rigging, so its refresh materialises the box order it asserts.
   Any future leg that asserts a walk's recipient by box order must either
   reset the list or order its rows explicitly.
2. **`data remove block` works on the mod compound at this pin** (measured:
   the reset asserts `Found no elements matching inventories`, and the same
   reset opens the ordering phase). It is the only way to un-materialise the
   list — `merge_data` can set a key but never remove one (slice 1's
   `NO_MODULE` sentinel trap, avoided here because `data remove` exists).
3. **A clamped move still answers and still saves.** Upstream's buttons are
   disabled at the ends and its methods return silently; the command has no
   disabled state, so it answers the same `order …` line and persists the
   refreshed list. The clamp is proved by the saved list parsing unchanged,
   not by the reply.
4. **Refresh triggers are observable.** Because request/give/insert do not
   refresh, a chest placed after the last list command is invisible to them
   until it is starred, selected, scanned or ordered — the same constraint
   upstream's GUI flow has (its actions act on the last scan's list). The
   e2e's routing legs all star their chest first, as a player would.

### Next slice

The **modular storage's compact** — the mod's real compact (slice 22's
derivation): `GuiModularStorage`'s "z" button →
`ModularStorageTileEntity.compact()` (`:332-347` at `fc1b18a7`): locked only;
lift every non-empty stack out of the wrapper slots, clear them, re-insert
each (merging equal stacks into fewer fuller slots), `setChanged()`. Carried
as `/rftoolsstorage compact <pos>` over the storage's 100 slots in the
slice 2/15 pattern (the pure merge rule in `runtime`, the slot lift/reinsert
in one transaction in `support`). Concrete assertion: a locked storage
holding stone 10 (slot 0), stone 64 (slot 1) and stone 20 (slot 2) — seeded
through the menu/`Items` — compacts to slot 0 = 30 stone, slot 1 = 64, slot 2
empty (parsed from the block's `Items` entries), the total still 94, an
unlocked storage refuses and changes nothing, and the result survives a
relaunch in the reopened grid. The scanner GUI's compact/cycle/visible-size
stay `blocked(no list widget)` (slice 22), and the XNet access settings stay
out (no XNet at the pin).

## Slice 24 — the modular storage's compact (version 0.2.23)

This slice closes slice 23's `### Next slice`: *"The **modular storage's
compact** — the mod's real compact (slice 22's derivation):
`GuiModularStorage`'s "z" button → `ModularStorageTileEntity.compact()`
(`:332-347` at `fc1b18a7`): locked only; lift every non-empty stack out of
the wrapper slots, clear them, re-insert each (merging equal stacks into
fewer fuller slots), `setChanged()`. Carried as `/rftoolsstorage compact
<pos>` over the storage's 100 slots in the slice 2/15 pattern."* The
semantics were derived first (evidence:
`ports/_shared/evidence/rftoolsstorage/compact-11cd443/verify-first.log`:
`ModularStorageTileEntity.java`, `GuiModularStorage.java`,
`storage/GlobalStorageItemWrapper.java`, `storage/StorageInfo.java` and
NeoForge 1.21.1's `ItemHandlerHelper.java` at `fc1b18a7`, plus a jar
class-string cross-check — `compact` in both classes, the jar being
`rftoolsstorage-1.21-6.0.5.jar`, sha256 `4fe6241d…81e6`). The derivation
corrected the proposal's arithmetic (deviation 29); the operation itself
is carried whole, and slice 22's verdicts stand (the scanner GUI's
compact/cycle/visible-size stay `blocked(no list widget)`; XNet access
settings stay out).

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, mod API 0.2, game 26.3.
**Version 0.2.23.**

### Derivation (compact() exact semantics, cited)

| Piece | Upstream at `fc1b18a7` | Verdict |
|---|---|---|
| locked predicate | `compact()` returns at once `if (!isLocked())` (`ModularStorageTileEntity.java:333-335`); `isLocked()` is the saved data's `locked` (`:308-311`). The GUI button itself is enabled when the handler has slots (`GuiModularStorage.java:466`) and disabled with no module in the card slot (`:401-405`) — the lock is only the server check | **carried** — locked + module (the port never shows a module-less storage locked, deviation 9); unlocked refuses and writes nothing |
| lift order | `for i in 0..globalWrapper.getSlots()`: collect each non-empty stack and `setStackInSlot(i, EMPTY)` at once (`:337-343`), in slot order | **carried** — `runtime::Storage::compact` lifts in slot order |
| merge rule | each lifted stack goes through `ItemHandlerHelper.insertItem(wrapper, stack, false)` (`:344-346`, remainder discarded): NeoForge's walk feeds the remainder slot by slot (`ItemHandlerHelper.java:20-31`); the wrapper refuses a different kind (`!ItemStack.isSameItemSameComponents`, `GlobalStorageItemWrapper.java:137-139`), caps at `min(64, maxStackSize)` (`:106-108`, `:200-202`), and **tops up part-way** (`limit -= existing.count` `:141`, grow by the room left `:154`) | **carried** — the existing `Storage::insert` walk (top up, then empty slots) at each lifted stack's own cap; kind identity is `kind_of`'s item#damage#components |
| slot cap | `getSlots()` is the module's `info.size()` (tier 0: 100); with no module `StorageInfo.EMPTY` (size 0) makes the wrapper fall back to ten empty slots, so compact lifts nothing | **carried** — the port's 100 declared slots; a module-less storage refuses with no write (unit-tested) |
| persistence | `setChanged()` at the end (`:347`); the wrapper also saves its world store on each write (`onContentsChanged` `:78-88`) | **carried** — one transaction writes the merged slots back and `write_storage` marks the block entity changed, so the result is in the chunk's `Items` (deviation 1's store) |

No piece is `blocked(<symbol>)`: slot read/write in one transaction, the
locked read and a per-kind stack cap all exist at the pin (the slice 2/15
pattern), and the merge rule is the runtime's existing insert walk.

### What the slice does

- **The pure rule** (`runtime::Storage::compact` + `CompactPress` +
  `compact_line`): a module-less storage answers `NoModule`, an unlocked
  one `Unlocked`, and neither changes a slot; a locked one lifts every
  non-empty stack in slot order (each with its own slot's cap from the
  `limits` slice), clears, and re-inserts each in lift order, discarding
  any remainder exactly as upstream discards `insertItem`'s return.
- **The command** (`/rftoolsstorage compact <pos>`, `support::compact_readout`):
  the dispatcher's `may_touch` gate (operator or within reach, as `lock`)
  runs first; then the storage is read through `read_storage`, the per-slot
  caps come from `max_stack_of`, the pure rule runs, and a compacted
  storage is written back in **one transaction** (`write_storage`, the
  slice 15 pattern — the moved stacks keep the templates they had, which
  the equal-kind merge makes exact) or not at all. A barrel answers
  `not a modular storage`; the replies are `compacted`,
  `lock the storage to compact` and `no module to compact`.
- **The card slot is never touched**: the hundred storage slots are the
  lift's whole range, as upstream's wrapper slots are (the module's own
  slot is the container's card handler, not the wrapper).

### Deviation this slice adds

29. **The brief's concrete numbers corrected by the artefact, and the "z"
    button carried as a command.** Slice 23's proposal (quoted above)
    predicted stone `[10, 64, 20]` compacts to slot 0 = 30, slot 1 = 64.
    The wrapper's partial top-up makes that unreachable: the lifted 64
    tops slot 0 up by 54 (`limit -= existing.count`), its remainder 10
    opens slot 1, and the lifted 20 tops slot 1 to 30 — upstream's result
    is **[64, 30]**, total still 94 in two stacks, which is what the unit
    tests and the e2e assert (the `[30, 64]` shape would need whole-stack
    moves the wrapper does not make). The port follows the artefact and
    records the correction here rather than reproducing the proposal's
    arithmetic. The button's surface is the command, as every other GUI
    control in this port (the pin's fixed slot layout has no button to
    press; the name is the GUI's own `CMD_COMPACT`).
30. **The dump module rides held-item commands; there is no Screen to install
    it in** (slice 26). Upstream's `dump_module` is an RFToolsBase *screen
    module*: it installs in a Screen block, is drawn there (label text and
    colour), and its button fires from a screen click at `x >= 5`. This port
    has no Screen block and the pin has no screen-module surface
    (`surface.json`: 0 `ScreenModule` hits), so the install/render/validate
    parts are `blocked(no Screen module block)`. What is carried is the
    module's own behaviour in this port's command convention (slices 8, 9,
    15, 21): the link write on a scanner right-click (the tablet's
    `custom_data` shape), the 28 ghost cells and the matching-tag switch as
    `/rftoolsstorage dump` forms on the held item, and the click's effect —
    inject every shown player stack into the linked scanner — as
    `/rftoolsstorage dump`, reusing the insert walk and its charge rule
    exactly. Upstream's `validate()` distance (≤64 from the *screen*) has no
    screen to measure from; the trigger instead runs the dispatcher's
    scanner gate (`may_touch`: owner or operator) at the linked cell.
    The label/colour GUI fields and the screen's RF-per-tick draw
    (`dumpRFPerTick`, default 0) are screen-only and stay out with the
    blocked part. Two re-derivations fall out of the gate: the pin's shaped
    matcher anchors a pattern *as written* — the jar-faithful
    `" X "/"rir"/" X "` crafts at the centre column (cells 101/107) and not
    at the trimmed column 0 (measured, slice 26 probe); and
    `Tags::item_tags` exists at `11cd443` (it is in the fits-other refusal
    list against `0b14f8a`), so the matching-tag check is carried through
    `host.tags()` — slice 11's `Tag` sort verdict
    (`blocked(no item-tag enumeration)`, runtime.rs `SortingMode::
    available`) predates that surface and wants re-deriving as its own
    slice, which this one flags but does not do.

**Changelog (0.2.23).** New `/rftoolsstorage compact <pos>` command: the
modular storage GUI's compact button over its hundred slots. A locked
storage lifts every stack and re-inserts them first-fit, merging equal
stacks (same item and components, capped at the item's own stack size)
into fewer fuller slots, written back in one transaction and saved with
the block; an unlocked or module-less storage refuses and changes
nothing.

### Red → green

Four runtime rules were written first and stubbed to the pre-slice
behaviour (`compact` answering the refusal without merging,
`compact_line` empty) and the suite run **before** implementing them
(`compact-11cd443/slice24-red.log`): `93 passed; 3 failed`,
`TEST_EXIT:101` — the lift/merge, per-kind-cap and reply-line tests (the
refusal test passes on the stub, pinning the gate the red run must not
break). Green: **96 passed** (92 + 4 runtime), `CLIPPY_EXIT:0`,
`FMT_EXIT:0`.

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built 0.2.23 package | `e2e-compact.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-compact-control.log` | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) |
| `SELFTEST=compact` (also `COMPACT_SELFTEST=1`) | `e2e-compact-selftest.log` | **FAIL** + `EXIT:1` — asserts the compact did NOT merge |

The new legs (lines in `e2e-compact.log`): a locked storage seeded through
`Items` with stone 10 (slot 0), 64 (slot 1), 20 (slot 2) and the module in
slot 100 reads `94/6400 minecraft:stone locked`; unlocked, the compact
answers `lock the storage to compact` and the parsed `Items` list is
byte-identical before and after
(`[{count: 10, Slot: 0b, …}, {count: 64, Slot: 1b, …},
{count: 20, Slot: 2b, …}, {count: 1, Slot: 100b, …}]`); locked again, it
answers `compacted` and the parsed `Items` are
`[{count: 64, Slot: 0b, id: "minecraft:stone"},
{count: 30, Slot: 1b, id: "minecraft:stone"},
{count: 1, Slot: 100b, id: "rftoolsstorage:storage_module0"}]`
— slot 0 = 64, slot 1 = 30, slot 2 empty (no entry), the module kept, the
total still 94 by the readout. After a relaunch the same `Items` parse,
and the reopened menu's grid reads slot 300 = `minecraft:stone x64`,
slot 301 = `minecraft:stone x30`, slot 302 empty, the card slot (400) =
the module ×1. The inverted selftest asserts the compact did NOT merge.
All earlier phases pass in the same run.

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| `compact <pos>` on a locked storage: lift order, first-fit merge with partial top-up, caps, total preserved | **tested** — unit rules (merge, mixed kinds, components apart, per-kind caps, unstackable) and in game (parsed `Items` [64, 30] + readout 94) |
| components equality (`isSameItemSameComponents`): same item, other components never merge | **tested (unit)** — `compact_lifts_in_slot_order_…`; in game only plain stone is seeded (a component-carrying stone needs a doctored stack the rig does not build) |
| unlocked refusal: reply parsed, `Items` bit-identical | **tested** — unit (storage unchanged) and in game (full `Items` line compared) |
| no-module refusal | **tested (unit)** — `compact_refuses_unlocked_and_moduleless_…`; not legged in game (a module-less storage's slots are hidden by deviation 9, so there is nothing observable to compare) |
| card slot untouched by the compact | **tested** — module parsed in slot 100 before/after and in the reopened grid's slot 400 |
| persistence: merged slots survive a relaunch in the reopened grid | **tested** — `Items` parsed after relaunch; menu slots 300/301/302 parsed |
| a remainder that cannot fit is discarded (upstream's ignored return) | **tested by construction** — stacks that came out of capped slots always fit back; the unit cap tests reach the same shape |
| the scanner GUI's compact/cycle/visible-size | **not ported** — `blocked(no list widget)`, slice 22 (unchanged) |

### Traps this slice paid for

1. **The proposal's arithmetic was wrong, and the unit test caught it
   before the game did.** First-fit with partial top-up packs fuller
   slots first: `[10, 64, 20]` is `[64, 30]`, never `[30, 64]`. Deriving
   the wrapper's insert (not just `compact()`'s loop) is what stands
   between a faithful port and a lookalike that merges whole stacks —
   deviation 29 records it.
2. **`host.transaction` flattens its closure's `Result`.** A closure
   returning `Result<(), ()>` makes the transaction itself
   `Result<(), ()>` (the `R` is the `Ok` type), so checking the write is
   `.is_ok()` on the transaction, not a nested `is_ok_and` — the nested
   form is a compile error the first build caught.

## Slice 25 — the storage tiers 2–4 and the remote module re-derived (no version change)

This slice closes slice 24's `### Next slice`: *"The **storage tiers 2–4 and
the remote module re-derived at `11cd443`** — carried since slice 1 as
`blocked(container per block)` (deviation 4) and
`blocked(copy_components recipe type)` for their recipes. Re-derive both
limits at this pin first (copy_components census + recipe-type gate; whether
a 200/300-slot container/menu now binds beside the card slot and the
player's 36), then carry whichever tier the pin expresses."* The gate ran
first (evidence: `ports/_shared/evidence/rftoolsstorage/tiers-11cd443/
verify-first.log`: jar census of `rftoolsstorage-1.21-6.0.5.jar`, sha256
`4fe6241d…81e6`, plus per-part pin greps against `surface.json` and the
`11cd443` sources). **Both limits stand, per part below — audit-only
complete result.** No code or content changes; the package stays **0.2.23**
(143,750 B, sha256 `a86acbae…c140`, rebuild byte-identical), and the new
in-game audit phase proves the boundary is observable. Slice 22's verdicts
stand (scanner compact/cycle/visible-size `blocked(no list widget)`; XNet
out).

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, mod API 0.2, game 26.3.

### Jar census (tiers 2–4 + remote, cited)

- Items `storage_module1..3` and `storage_module6` exist in the jar (item
  models + `storagemodule1/2/3/6.png` textures; `ModularStorageModule`
  registers `STORAGE_MODULE0..3,6`; lang: "Tier 2/3/4 Storage Module",
  "Remote Storage Module (DO NOT USE)"). `StorageModuleItem.MAXSIZE =
  {100, 200, 300, 500, 0, 0, -1}` (runtime table, slice 1): tiers 2–4 are
  200/300/500 slots, remote is −1.
- Recipes (8 in the jar): `storage_module1` is
  `mcjtylib:copy_components` wrapping a shaped recipe (` C / gXg / qrq`,
  X = `storage_module0`, gold ingots); `storage_module2` the same wrapper
  (X = module1, gold/quartz/redstone blocks); `storage_module3` the same
  (X = module2, diamond blocks + `rftoolsbase:infused_diamond`).
  `storage_module0` is a plain `minecraft:crafting_shaped` (carried since
  slice 2). **No recipe file names `storage_module6` or a remote block**;
  no class contains a `remote_storage` block id (the `overlayamount_remote*`
  models ride on the modular storage's blockstate). The remote module's
  class strings are `isRemoteModule`, `remoteid`, `STORAGE_REMOTE`.

### Per-part pin verdicts (gate first, cited)

| Part | Verdict at `11cd443` |
|---|---|
| Tier 2 container/menu (200 storage + card = 201 own slots, then the player's 36) | **blocked(container per block)** — `Registrar::block_container(&BlockKey, ModContainer)` declares once per block; `native_block_entity_container` reads the per-block declaration when the ticking table is built; `ModContainer.menu` is one `Option<String>`. 201 fits the 256 count, but only as the block's declaration for every instance: a tier-1 block would gain 101 slots (hopper faces/inputs and a 201-slot menu beside its 100-slot grid). No `surface.json` entry varies slot count per block entity or module (`can_place_item`/`menu_slot_rules` gate admission only; `block_entity_tick` keeps the container's count) |
| Tiers 3/4 container/menu (301 / 501 own slots) | additionally **blocked(256-slot menu/container cap)** — a menu type declares "its container's slot count (1 to 256)" and the container table is "at most 256 slots" (`11cd443` docs/source, in `verify-first.log`); saved `Items` slot numbers also read as a byte below 256 |
| Tier 2–4 recipes (`mcjtylib:copy_components`) | **blocked(mcjtylib:copy_components recipe serializer)** for the jar files as written — `recipe_type()` resolves a foreign, unregistered serializer to `Reading::Unread` ("a file none takes is dropped by the loader"), and `register_crafting_recipe_serializer` refuses foreign namespaces at startup, so this mod cannot register McJtyLib's id. The pin's own-namespace `CraftingRecipeKind` registration (precedents: `rftoolsutility`, `pocketstorage`) could re-home a rewritten copy under `rftoolsstorage:` — not done: without the container it would ship inert tier items, the lookalike this slice must not build |
| Remote module (`storage_module6`, MAXSIZE −1) + remote storage block | **blocked(no remote module link)** — no recipe and no block id in the jar to carry, and no pin surface persists an item-to-remote-block module link (`menu_links` lends containers to an open menu, per open, not per module). The scanner tablet's remote scan (slices 18–21) is a different family and is unchanged |

Deviation 4 above is updated with these verdicts. The pure runtime already
carries the table (`TIER_SLOTS`, `module_tier` accepts 1–3) — it stays,
untouched, as slice 1 left it: a future pin that grows a per-instance
container re-verifies from there.

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built 0.2.23 package | `e2e-tiers.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-tiers-control.log` | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) |
| `SELFTEST=tiers` (also `TIERS_SELFTEST=1`) | `e2e-tiers-selftest.log` | **FAIL** + `EXIT:1` — asserts the tier items ARE carried |

The new legs (lines in `e2e-tiers.log`): `ctl give` refuses each of
`storage_module1/2/3/6` with a parsed `{"error":"unknown item …"}` and the
player's parsed count stays 0 for each; the compact rig's readout still
parses `94/6400 minecraft:stone locked` (tier-1 capacity, not a lifted
12800). The inverted selftest asserts the tiers are carried and fails on
that parsed evidence. All earlier phases, compact included, pass in the
same run (`e2e-tiers.log`).

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| tiers 2–4 items (`storage_module1..3`) | **blocked(container per block)** (tier 2) / **blocked(256-slot menu/container cap)** (tiers 3/4) — census + pin greps in `verify-first.log`; unknown-item refusal parsed in game (`e2e-tiers.log`) |
| tiers 2–4 recipes | **blocked(mcjtylib:copy_components recipe serializer)** — jar patterns cited in `verify-first.log`; no recipe file carried, so nothing crafts inertly |
| remote module (`storage_module6`) / remote storage block | **blocked(no remote module link)** — jar has neither recipe nor block id; give refusal parsed in game |
| tier 1 (`storage_module0`, 100 slots) | **tested** — unchanged; readout `94/6400` parsed after the audit phase, all slice 2–24 phases green same run |
| everything slices 0–24 carried | **unchanged and re-proved** — full e2e leg re-run; package byte-identical (143,750 B, `a86acbae…c140`) |

### Traps this slice paid for

1. **`launcher-game.sh env` exports `CONTROL_GAME`.** The first "default"
   run after `eval "$(… env …)"` became a control leg (`FAIL` + `EXIT:1`,
   no package) until `CONTROL_GAME=` was set empty, as slice 24's table
   records. The environment variable, not the harness, chose the game.
2. **The gate is the deliverable; the legs prove the gate did not drift.**
   With no product change there is no red-first unit test (the rules under
   test — tier table, card acceptance — are slice 1's and still green at
   96); the fail-capable evidence is the parsed refusal + `SELFTEST=tiers`
   inversion, exactly as slice 22 recorded its re-derivation.

### Next slice

The **dump module** (`dump_module`) — a jar family whose recipe is a plain
`minecraft:crafting_shaped` (button/iron/redstone, no foreign type):
derive its upstream semantics first (the jar's `DumpModuleItem` and how a
modular storage uses it), then carry whichever part the pin expresses as
item + install behaviour over the storage's slots. The concrete assertion
if it lands: `dump_module` crafts in a real crafting table (result ×1
parsed in the inventory, ingredients consumed) and its derived in-storage
effect is parsed from the readout/`Items`. If the derivation shows it
needs an absent surface, record `blocked(<symbol>)` with citations instead
of an inert item. Standing rule first at every new pin: re-verify the
tier verdicts above (a per-instance container is the missing symbol).
The scanner GUI's compact/cycle/visible-size stay
`blocked(no list widget)` (slice 22), and the XNet access settings stay
out.

## Slice 26 — the dump module (version 0.2.24)

This slice closes slice 25's `### Next slice`: *"The **dump module**
(`dump_module**) — a jar family whose recipe is a plain
`minecraft:crafting_shaped` (button/iron/redstone, no foreign type): derive
its upstream semantics first (the jar's `DumpModuleItem` and how a modular
storage uses it), then carry whichever part the pin expresses as item +
install behaviour over the storage's slots."* The derivation ran first
(evidence: `ports/_shared/evidence/rftoolsstorage/dumpmodule-11cd443/
verify-first.log`: jar census verbatim recipe/model/lang/class strings,
upstream `DumpModuleItem.java`/`DumpScreenModule.java`/
`DumpClientScreenModule.java`/`StorageScannerModule.java`/
`StorageScannerConfiguration.java` and `StorageScannerTileEntity.java:266-314`
at `fc1b18a7`, plus pin surface greps). **The artefact corrects the
proposal's premise: the dump module is not a modular-storage card at all.**
It is a *screen module for the storage scanner* — installed upstream in an
RFToolsBase Screen block — and its effect dumps the **player's** shown
stacks **into the linked scanner's** routable inventories. There is no
install-into-storage behaviour to port. The clone
(`/tmp/opencode/rfsdump-up`, never in the tree) was deleted after these
findings were recorded.

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, mod API 0.2, game 26.3.
**Version 0.2.24.**

### Derivation (DumpModuleItem exact semantics, cited)

| Piece | Upstream at `fc1b18a7` | Verdict |
|---|---|---|
| Item | `DumpModuleItem extends GenericModuleItem`, `durability(1)` (`DumpModuleItem.java:33-37`); registered `dump_module` in the scanner tab (`StorageScannerModule.java:59`); lang "Dump Screen Module" | **carried** — horizon item (stick template, `max_stack_size` 1, the modules' shape; the durability/power-use of `GenericModuleItem` is screen machinery, deviation 30) |
| Recipe | jar `data/rftoolsstorage/recipe/dump_module.json`: `minecraft:crafting_shaped`, ` X /rir/ X `, X = `#minecraft:wooden_buttons`, i = `#c:ingots/iron`, r = redstone, result ×1 | **carried** — own-namespace shaped recipe, jar pattern/keys verbatim in the port's shorthand; both tags resolve at the pin (#c synthesized in `native_tags.rs:214`, wooden_buttons in the prepared 26.3 tag) |
| Link | `useOn` (`:127-149`): clicked block entity `instanceof IStorageScanner` → `setPositionInModule(stack, dimension, pos, name)` + client "Storage module is set to block '…'"; else `clearPositionInModule` + "Storage module is cleared". Returns SUCCESS, no sneak test in the class | **carried** — main-hand `right_click_block` with the module held, before the storage click (a modular-storage click therefore *clears*, upstream's else-branch); the cell rides the held stack's `minecraft:custom_data` (`rftoolsstorage.dump_scanner`, the tablet link's shape), block id where upstream prints the readable name |
| Ghost shown list | `createGui` (`:107-123`): 7×4 ghost stacks into `DumpScreenModule.stacks[28]` (the module component `rftoolsstorage:module_dump_data`, `StorageScannerModule.java:79-83`); `isShown` matches by `ItemStack.isSameItem` (item id only) | **carried** — held-item `custom_data` (`dump_shows`, 28 item ids) written by `/rftoolsstorage dump <cell> <item>` (`minecraft:air` clears), the crafting grid's ghost-cell precedent; upstream's DEFAULT (28 empty) dumps nothing |
| Matching-tag filter | `matchingTag` GUI toggle; `isShown` then also matches when the stack's item shares any tag with a ghost item's (`hasCommonTag(TagTools.getTags(ghost))`, `DumpScreenModule.java:108-113`) | **carried** — `/rftoolsstorage dump tag <on\|off>`; the check runs through `host.tags().item_tags` at `11cd443` (re-derived, deviation 30); default off is upstream's DEFAULT |
| Dump effect | `mouseClick` (`:126-150`): not linked (`INVALID` pos) → red "Module is not linked to storage scanner!"; scanner gone → silent empty; button area (`x >= 5`) → every player slot whose stack `isShown` goes through `injectStackFromScreen`, remainder back in its slot. That call (`StorageScannerTileEntity.java:266-281`): `< rfPerInsert` → "Not enough power to insert items!", unchanged; no routable inventory → "There are no routable inventories!"; else the inject walk, charging one `rfPerInsert` **only when the stack emptied** | **carried** — `/rftoolsstorage dump` on the held module (the button's command substitute, slices 8/9/21): the same walk (`insert_to_inventories`), the same per-stack power gate and charge-only-when-emptied rule (`runtime::insert_charge`), the same refusals in the port's reply shapes. Unlinked answers upstream's exact line; a stale link answers the tablet's `not a storage scanner` line |
| Screen install / render / validate / label / colour / RF-per-tick | the module installs in an RFToolsBase Screen block: `codec()`/`streamCodec()`/`componentType()` (`:61-84`), client render of the label button (`DumpClientScreenModule.java`), `validate()` active within 64 blocks of the screen (`DumpScreenModule.java:80-97`), `getRfPerTick()` = `dumpRFPerTick` (default 0, `StorageScannerConfiguration.java:46-49`) | **blocked(no Screen module block)** — no Screen block or `IScreenModule` dispatch exists at the pin (`surface.json` 0 hits) or in this port; the label/colour and per-tick draw are screen-only |

### What the slice does

- **Content**: `dump_module` as a horizon item (stick template, one a
  stack), its jar model (`item/handheld`, `dumpmoduleitem` texture carried
  from the jar), lang lines from the jar, a creative-tab entry, and the
  shaped recipe above.
- **Pure rules** (`runtime.rs`, slice 26 section): `DUMP_MODULE`,
  `DUMP_CELLS` (28), `is_dump_module`, `dump_is_shown` (exact item id, the
  tag branch being the glue's `host.tags()` answer ORed in),
  `dump_set_cell` (one-based 1..=28, clearing included), and the reply
  lines (`dump_not_linked_line` upstream's exact refusal,
  `dump_dumped_line`, `dump_nothing_line`, `dump_cell_line`,
  `dump_tag_line`).
- **Glue** (`support.rs`): `dump_state`/`dump_patch` (the held stack's
  `custom_data` round trip, the tablet patch's shape),
  `dump_edit_held` (the tablet link write's gate), `dump_cell_readout`,
  `dump_tag_readout`, `dump_trigger_readout` (the click's loop: shown
  stacks in player-slot order, per-stack power gate, the insert walk in
  one transaction per stack, the energy merged per emptied stack),
  `dump_link_click` in `right_click_block` ahead of the storage click, and
  the three `dump` command forms handled before the `<pos>` gate like
  `cycle` (the trigger runs `may_touch` at the linked scanner itself).

**Changelog (0.2.24).** The dump module (`rftoolsstorage:dump_module`):
its jar shaped recipe (wooden button, iron, redstone) now crafts in a
real crafting table, and the module itself works as the scanner's dump
screen module minus the screen. Right-click a storage scanner with it
held to link it (any other block clears the link); `/rftoolsstorage dump
<cell> <item>` sets one of its 28 ghost cells (its shown stacks) and
`/rftoolsstorage dump tag <on|off>` switches matching by common item
tag; `/rftoolsstorage dump` then pushes every shown stack from the
player's inventory into the linked scanner's routable inventories, one
rfPerInsert charged per stack that emptied, the rest staying with the
player. An unlinked module, a stale link, an empty ghost list and a
low buffer each refuse with the refusal parsed in game, and the dump
button touches no modular storage.

### Red → green

Four runtime rules were written first and stubbed to the pre-slice
behaviour (`is_dump_module` false, `dump_is_shown` false, `dump_set_cell`
refusing, lines empty) and the suite run **before** implementing them
(`dumpmodule-11cd443/slice26-red.log`): `96 passed; 4 failed`,
`TEST_EXIT:101`. Green: **101 passed** (96 + 4 runtime + 1 glue),
`CLIPPY_EXIT:0`, `FMT_EXIT:0`.

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built 0.2.24 package | `e2e-dumpmodule.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-dumpmodule-control.log` | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) |
| `SELFTEST=dumpmodule` (also `DUMP_SELFTEST=1`) | `e2e-dumpmodule-selftest.log` | **FAIL** + `EXIT:1` — asserts the shown stone did NOT dump |

The new legs (lines in `e2e-dumpmodule.log`): `recipe give` names the
loaded recipe; in a real crafting table the pattern ` X /rir/ X ` at its
written columns (buttons 101/107, redstone 103/105, iron 104 — the pin's
matcher anchors the pattern as written, deviation 30) makes
`rftoolsstorage:dump_module x1` parsed from the result slot, and taking it
leaves the inventory at dump_module 1, oak_button 0, iron_ingot 1,
redstone 0 (2 of each given). Unlinked, `/rftoolsstorage dump` answers
`rftoolsstorage:dump_module: Module is not linked to storage scanner!`;
a ghost write with stone held answers `hold a
rftoolsstorage:dump_module to set its dump cell`; cell 29 answers the
1-to-28 refusal; cell 1 = stone answers `dump cell 1 shows
minecraft:stone`. A right-click on the scanner links it (the dump below
is the functional proof). With 65 stone (the ghost leg's one plus 64) and
32 dirt in the player's inventory, `dump` answers
`rftoolsstorage:storage_scanner: dumped minecraft:stone x65 (4960/50000
FE)` — the chest's `Items[0]` parses stone ×64 (total 65 with the carried
1), the buffer parsed 5000 → 4960 (two `rfPerInsert` charges: the 65 were
two stacks — the ghost leg's 1 and the 64 — and upstream charges per
emptied stack), the player's stone 0 and dirt still 32. Clearing cell 1
then dumps nothing (`nothing to dump (4960/50000 FE)`, chest unchanged).
With cell 1 = oak_planks and `dump tag on` (`matching tag on`), the
player's 16 birch planks dump under the common `#minecraft:planks` tag —
and the 32 dirt dumps with them, measured: dirt shares a tag with the
oak-planks ghost at this pin, so upstream's common-tag rule takes it too
(`dumped minecraft:birch_planks x16, minecraft:dirt x32 (4920/50000 FE)`,
birch parsed in the chest's `Items[2]`); `dump tag off` makes the next
8 birch stay (`nothing to dump (4920/50000 FE)`).
At 19 FE with birch shown the dump answers `not enough power for 8
minecraft:birch_planks: costs 20, have 19/50000 FE` and moves/charges
nothing. A right-click on the chest clears the link (the next dump
answers the not-linked line again); relinked, the scanner broken to
stone makes the dump answer `minecraft:stone: not a storage scanner`
with the player's stack unmoved. Throughout, the compact rig's modular
storage still reads `94/6400 minecraft:stone locked` — the dump module
never installs in or touches a modular storage. The inverted selftest
asserts the shown stone did NOT dump. All earlier phases pass in the same
run.

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| `dump_module` item + `minecraft:crafting_shaped` recipe (result ×1, ingredients consumed exact) | **tested** — real crafting table (result slot parsed, shift-take, inventory counts 1/0/1/0) |
| link set on scanner right-click / clear on any other block (upstream `useOn`) | **tested** — set proved functionally by the dump at the linked scanner; clear by the chest click → not-linked refusal parsed. The action-bar wording is echoed from chat when present but not asserted (the functional proof is) |
| ghost cells (28, item-id match, clear with air, out-of-range refusal, held-module gate) | **tested** — cell write/clear/range/gate replies parsed; shown-vs-unshown differential in game (stone dumps, dirt stays) |
| matching-tag filter (common tag via `Tags::item_tags` at `11cd443`) | **tested** — birch under an oak ghost dumps with the tag on (and the dirt, which shares a tag with the ghost at this pin, dumps too — measured); birch stays with the tag off; falls back to exact-only when the tags service answers `None` (by construction) |
| dump effect: per-stack power gate, routable check, charge only when emptied, remainder stays | **tested** — 5000 → 4960 for the two emptied stone stacks (65 in two stacks, charged per stack as upstream does); 19 FE refusal line parsed with chest/player/buffer unchanged. Partial (not-emptied) stacks are free by the shared `insert_charge` rule (slice 9's tested leg); no partial dump leg is added here |
| stale link (linked scanner gone) | **tested** — `minecraft:stone: not a storage scanner` parsed, nothing moved |
| unlinked module | **tested** — upstream's exact refusal line parsed, before and after the clear click |
| modular storage untouched by the dump module | **tested** — compact rig readout `94/6400` parsed after the legs; card refusal is the unit rule (`card_accepts` false for `dump_module`, carried since slice 3) |
| Screen install/render/validate/label/colour/RF-per-tick, `GenericModuleItem` durability/power-use | **not ported** — `blocked(no Screen module block)` (deviation 30); `validate()`'s ≤64-from-screen has no screen to measure from, the trigger gates on `may_touch` instead |
| `Tag` scan sort (`SortingMode::Tag`) | **still blocked in code** — `Tags::item_tags` exists at `11cd443` (this slice's re-derivation), so slice 11's `blocked(no item-tag enumeration)` wants its own re-derivation slice (deviation 30) |

### Traps this slice paid for

1. **The proposal's premise was wrong, and the jar corrected it.** Slice
   25's next-slice text (and the brief's first guess) treated the dump
   module as a modular-storage card whose effect empties a storage. The
   jar's classes place it under `modules/scanner/items/` as a screen
   module for the *scanner*, dumping the *player's* stacks *into* the
   scanner's inventories. Deriving before coding is what kept this slice
   from shipping a storage-card lookalike with a fabricated effect.
2. **The pin's shaped matcher anchors the pattern as written.** The
   jar-faithful ` X /rir/ X ` placed at the trimmed column (buttons in
   cells 100/107) crafted nothing; at the written centre column (101/107)
   it crafts (measured in the slice-26 probes: cells filled identically,
   result slot empty vs `dump_module x1`). The recipe file stays
   verbatim; only the harness placement follows the pin. `storage_module0`'s
   pattern has always been placed at its written columns, which is why
   that recipe never exposed this.
3. **`Tags::item_tags` is new at this pin.** It appears in the
   `fits`-other refusal list (absent at `0b14f8a`), and slice 11's runtime
   comment ("no way to list an item's tags") predates it. The dump's tag
   branch uses it; the `Tag` sort's verdict is flagged for its own
   re-derivation rather than silently flipped inside this slice.

### Next slice

The **`Tag` scan sort re-derived at `11cd443`** — slice 11 left
`SortingMode::Tag` as `blocked(no item-tag enumeration)` (the GUI's
"largest tag" order, `GuiStorageScanner.findLargestTag`), but this
slice's gate measured `Tags::item_tags(ItemKey) -> Option<Vec<TagKey>>`
in the pin's surface (present at `11cd443`, refused by `fits` against
`0b14f8a`): first prove in game that `item_tags` answers at this pin
(a `scan` ordered by `Tag` over kinds with distinct largest tags, the
reply parsed), then carry whichever order upstream's `findLargestTag`
computes (largest tag by the GUI's own rule, read from the jar/source
first) or record the remaining symbol with citations. Standing rule
first at every new pin: re-verify the tier verdicts (a per-instance
container is the missing symbol, slice 25) and the dump module's
`blocked(no Screen module block)` (a Screen-module surface is the
missing symbol). The scanner GUI's compact/cycle/visible-size stay
`blocked(no list widget)` (slice 22); XNet access settings stay out.

## Slice 27 — the Tag scan sort (version 0.2.25)

This slice closes slice 26's `### Next slice`: *"The **`Tag` scan sort
re-derived at `11cd443`** — slice 11 left `SortingMode::Tag` as
`blocked(no item-tag enumeration)` (the GUI's "largest tag" order,
`GuiStorageScanner.findLargestTag`), but this slice's gate measured
`Tags::item_tags(ItemKey) -> Option<Vec<TagKey>>` in the pin's surface
(present at `11cd443`, refused by `fits` against `0b14f8a`): first prove
in game that `item_tags` answers at this pin (a `scan` ordered by `Tag`
over kinds with distinct largest tags, the reply parsed), then carry
whichever order upstream's `findLargestTag` computes (largest tag by the
GUI's own rule, read from the jar/source first) or record the remaining
symbol with citations."* The derivation ran first (evidence:
`ports/_shared/evidence/rftoolsstorage/tagsort-11cd443/verify-first.log`:
upstream `GuiStorageScanner.java:397-429` and `SortingMode.java` at
`fc1b18a7`, McJtyLib 1.21_neo @ `ef393e60` `TagTools.java`, a jar
class-string cross-check — `findLargestTag`/`compareByTag`/`getTags` in
the shipped `GuiStorageScanner.class`, jar sha256 `4fe6241d…81e6` — plus
the pin's `Tags` trait and host implementation). The clones
(`/tmp/opencode/rfstagsort-up`, `/tmp/opencode/rfstagsort-lib`, never in
the tree) were deleted after these findings were recorded.

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, mod API 0.2, game 26.3.
**Version 0.2.25.**

### Derivation (findLargestTag exact semantics, cited)

| Piece | Upstream at `fc1b18a7` | Verdict |
|---|---|---|
| tags of an item | `TagTools.getTags(item)` = `builtInRegistryHolder().tags().collect(Collectors.toSet())` (McJtyLib `TagTools.java`); empty -> `Tools.getId(stack)` (the item's own id); one tag -> that tag | **carried** — `Tags::item_tags` (pin: tags holding the item, sorted by tag name, `native_tags.rs:61-85`; `None` when unavailable, never partial) with the own-id fallback for `None`/empty |
| largest | loop counts `TagTools.getItemsForTag(tag)` per tag and keeps the strict maximum — **but the shipped `break` (`:415`, inside the `if`) exits after the first tag**, so the shipped pick is that arbitrary HashSet-first tag (see `## Upstream defects fixed`) | **carried (defect-fixed)** — most members wins (`Tags::items(tag).len()`), strict `>` keeps the first maximum in the pin's name order |
| order | `compareByTag`: `findLargestTag(s1).compareTo(findLargestTag(s2))` (a `ResourceLocation`: namespace, then path), tie on the hover name; `List.sort` (stable) | **carried** — `(namespace, path)` compare then the item id (slice 11 deviation 2: the hover name is client-only, the id is the port's server-side reading) |
| saved choice | `sortMode` serialized enum (`TAG`); `SortingMode.byDescription("Tag")` | **carried** — `from_saved` now reads `TAG` back as `Tag` (slice 11 read it as `NAME`); the command accepts `Tag` |
| tag size surface | no dedicated size query upstream either (it counts holders) | **carried by composition** — `Tags::items(tag).len()`; a tag whose name/members answer `None` is skipped for sizing, and if none size the kind falls back to its own id |

No piece is `blocked(<symbol>)`: the three reads all exist at `11cd443`
(`item_tags` and `name` are both in the `fits`-other refusal list against
`0b14f8a`, measured in this slice's ladder), and slice 26 already proved
`item_tags` answering in game (the dump's common-tag legs). This slice
re-proves it through the scan order itself, before relying on it for
anything else: the rig's kinds and their derived largest tags were stated
pre-play from the prepared 26.3 tag data (log): candle→`candles` (17),
coal→`coals` (2, tied with `furnace_minecart_fuel`, first by name),
egg→`eggs` (3), iron_pickaxe→`enchantable/vanishing` (92; its first-by-name
tag is `breaks_decorated_pots`, 37), apple→`horse_food` (8),
lantern→`lanterns` (10), oak_slab→`slabs` (101), storage_module0→its own
id (in no tag).

### What the slice does

- **Pure rules** (`runtime.rs`): `largest_tag` (the most-members pick over
  `(name, size)` pairs in enumeration order; empty falls back to the item
  id) and `sort_found_by_tag` (stable order by the largest tag as a
  `(namespace, path)` location, item id tie-break). `SortingMode::
  from_saved` honours a saved `TAG`; `available()` is gone (all five modes
  compute at this pin), and a bare `sort_found(Tag)` keeps the own-id
  fallback for callers without tag answers.
- **Glue** (`support.rs`): `sorted_found` routes `Tag` (and only `Tag`) to
  the tags service — `item_key` → `item_tags` → per-tag `name` + `items`
  sizes cached per call — and both sorted surfaces use it: the `scan`
  readout and the `contents` row view (upstream orders both lists with the
  same comparator). `sort Tag` no longer refuses; it saves `TAG` and
  answers `sort Tag`.

### Deviation this slice adds

31. **The shipped `findLargestTag` loop's `break` is fixed, not reproduced**
    (`## Upstream defects fixed` above). The port consequently orders by an
    item's genuinely largest tag where the jar, as shipped, orders by an
    arbitrary first tag of a `HashSet`. Two readings fall out of the gate
    beside it: a size tie keeps the first maximum in the pin's name-sorted
    enumeration (upstream's tie would be its HashSet's order — there is no
    deterministic upstream tie to copy), and a tag whose member read
    answers `None` (an unresolved member at the pin) is skipped for sizing
    rather than counted as zero, because the pin's contract is "never a
    partial list": counting it 0 could crown it largest on a truncated
    answer. `item_tags` answering `None` (tags unavailable) reads as the
    untagged branch — the kind sorts by its own id and nothing is invented.

**Changelog (0.2.25).** The scanner list's `Tag` sort now works:
`/rftoolsstorage sort <pos> Tag` saves the GUI's largest-tag order and
every scan (and row-contents listing) orders its kinds by each one's
largest tag — the tag with the most members — with an untagged kind
sorting by its own id, replacing slice 11's refusal. The other four modes
are unchanged.

### Red → green

Three runtime rules were written first and stubbed to the pre-slice
behaviour (`largest_tag` returning the first tag — the shipped loop's
shape — `sort_found_by_tag` answering the `Name` order, a saved `TAG`
reading as `NAME`) and the suite run **before** implementing them
(`tagsort-11cd443/slice27-red.log`): `100 passed; 3 failed`,
`TEST_EXIT:101` — the largest-pick test failed with
`left: "minecraft:breaks_decorated_pots"` (the stub's first tag) against
`enchantable/vanishing`. Green: **103 passed** (101 + 2 runtime),
`CLIPPY_EXIT:0`, `FMT_EXIT:0`.

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built 0.2.25 package | `e2e-tagsort.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-tagsort-control.log` | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) |
| `SELFTEST=tagsort` (also `TAGSORT_SELFTEST=1`) | `e2e-tagsort-selftest.log` | **FAIL** + `EXIT:1` — asserts the Tag order did NOT happen |

The new legs (lines in `e2e-tagsort.log`): a fresh scanner at `X-9` with
radius 2 and seven chests holding the eight derived kinds (apple 4 +
candle 3 in one chest's slots 0/1, coal 5, egg 2, iron_pickaxe 1,
lantern 6, oak_slab 7, storage_module0 1), buffer 5,000:

```
sort Tag: rftoolsstorage:storage_scanner: sort Tag
saved sortMode: TAG
scan Tag: rftoolsstorage:storage_scanner: minecraft:candle 3, minecraft:coal 5, minecraft:egg 2, minecraft:iron_pickaxe 1, minecraft:apple 4, minecraft:lantern 6, minecraft:oak_slab 7, rftoolsstorage:storage_module0 1 (4900/50000 FE); buffer now 4900
scan Name: rftoolsstorage:storage_scanner: minecraft:apple 4, minecraft:candle 3, minecraft:coal 5, minecraft:egg 2, minecraft:iron_pickaxe 1, minecraft:lantern 6, minecraft:oak_slab 7, rftoolsstorage:storage_module0 1 (4800/50000 FE)
scan Tag again: rftoolsstorage:storage_scanner: minecraft:candle 3, minecraft:coal 5, minecraft:egg 2, minecraft:iron_pickaxe 1, minecraft:apple 4, minecraft:lantern 6, minecraft:oak_slab 7, rftoolsstorage:storage_module0 1 (4700/50000 FE)
contents of the apple+candle chest under Tag: rftoolsstorage:storage_scanner: contents 13 102 -8: minecraft:candle 3, minecraft:apple 4
```

That is the pre-play derivation read back exact: `candles < coals < eggs <
enchantable/vanishing < horse_food < lanterns < slabs < own id`.
`iron_pickaxe` sits fourth, behind `egg` — under the shipped first-tag
loop it would sort by `breaks_decorated_pots` and sit first, and under
`Name` the same rig starts at `apple` (the differential, parsed above),
so the order is the mode and the pick is the maximum, not either bug or
the rig. The untagged `storage_module0` sorts last by its own id. The
contents row follows the same order (candle before apple in the chest
whose slot 0 is the apple) and stays free (buffer parsed 4700 before and
after). Every earlier phase passes in the same run, slices 1–26 included
the slice-11 sort legs (Amount+/Amount-/Mod/Name unchanged) and the
slice-26 dump legs.

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| `sort <pos> Tag`, its parsed reply and saved `TAG` | **tested** — `sort Tag` + `data get sortMode` = `TAG` (`e2e-tagsort.log`); the saved-value round trip unit-tested |
| the Tag order over kinds with distinct largest tags | **tested** — exact parsed order (4900 FE), restored on the second Tag scan (4700); unit rules `find_largest_tag_picks_the_tag_with_the_most_members`, `the_tag_sort_orders_by_each_kinds_largest_tag` |
| the `findLargestTag` defect fix (largest, not first tag) | **tested** — `iron_pickaxe` fourth by `enchantable/vanishing` (92), not first by `breaks_decorated_pots` (37); the red proof's stub failed on exactly that first-tag answer |
| untagged fallback (own id) | **tested** — `storage_module0` parses last by `rftoolsstorage:storage_module0`; unit rule |
| largest-tag tie (first maximum) and shared-tag item-id tie-break | **tested (unit)** — coal's 2/2 tie and the planks pair; the in-game rig has no shared-largest pair |
| `item_tags`/`items` answering `None` degrades to own-id / skipped tag | **tested by construction** — the glue's `None` arms are upstream's untagged branch; unavailable tags cannot be forced in the rig (the answers themselves are proved present by the scan order) |
| the row contents view under `Tag` | **tested** — candle before apple in the seeded chest, buffer unchanged |
| the other four modes | **tested** — slice-11 legs green in the same run; Name re-parsed on the tag rig (4800 FE) |
| the GUI list widget itself; compact/cycle/visible-size | **not ported** — `blocked(no list widget)`, slice 22 (unchanged) |

### Traps this slice paid for

1. **The rig must stand on the platform fill.** The first main-leg run
   failed at placement: the rig sat at `X-12`, west of the `PX±9` fill,
   so `stand_at` teleported the player into air and the place attempts
   read `no visible face to place … (block: minecraft:air)` with the
   player at y≈89. Moved to `X-9` (the fill's edge column; the dump
   scanner's old cell one east is plain stone by then, no inventory, so
   the radius-2 box stays clean) and the leg passed unchanged.
2. **`fits` against `0b14f8a` now refuses `Tags::name` too** (9 items,
   measured): both new reads are `11cd443` surface, which is the correct
   refusal, not a finding against the package.

### Next slice

The **tablet's screen interactions** — what slices 18/20/21 left of the
tablet: its own GUI list and its menu-slot clicks (the `## Gaps` line:
"what stays out is its own GUI list, its `IItemCycler` hotbar list and
menu-slot clicks"; the hotbar cycle is slice 21 and the linked readback
slice 20). Derive first from upstream `TabletItem`/`GuiStorageScanner`
at `fc1b18a7` (what screen the tablet opens and what a row click sends),
then carry whichever click the pin expresses over slice 18's tablet menu
in the slices 8/9 pattern, or record `blocked(<symbol>)` per part.
Concrete assertion: far from two linked scanners, right-click the
tablet, `ctl screen` parses the row slots, `ctl click-slot <row>` and
the parsed reply plus buffer/inventory delta match the derived rule
exactly (the derived price, nothing else moved), with
`SELFTEST=tabletclick` inverting it. Standing rule first at every new
pin: re-verify the tier verdicts (slice 25, a per-instance container is
the missing symbol) and the dump module's `blocked(no Screen module
block)` (slice 26). The scanner GUI's compact/cycle/visible-size stay
`blocked(no list widget)` (slice 22); XNet stays out; the
`modular_storage` recipe stays `blocked(rftoolsbase:machine_frame)`
until the rftoolsbase port is re-cut at `11cd443` (its package still
pins the retired `0a875da`).

## Slice 28 — the tablet's screen clicks (version 0.2.26)

This slice closes slice 27's `### Next slice`: *"The **tablet's screen
interactions** — what slices 18/20/21 left of the tablet: its own GUI
list and its menu-slot clicks … Derive first from upstream
`TabletItem`/`GuiStorageScanner` at `fc1b18a7` … then carry whichever
click the pin expresses over slice 18's tablet menu … or record
`blocked(<symbol>)` per part. Concrete assertion: far from two linked
scanners, right-click the tablet, `ctl screen` parses the row slots,
`ctl click-slot <row>` and the parsed reply plus buffer/inventory
delta match the derived rule exactly (the derived price, nothing else
moved), with `SELFTEST=tabletclick` inverting it."* The derivation ran
first (evidence:
`ports/_shared/evidence/rftoolsstorage/tabletclick-11cd443/verify-first.log`:
upstream `TabletItem` (RFToolsBase @ `40884671`),
`StorageControlModuleItem.openGui`, `GuiStorageScanner`,
`StorageScannerContainer` and `StorageScannerTileEntity.requestStack`
at `fc1b18a7`, McJtyLib `BlockRender` @ `68c94f26`, plus the pin's
surface). The clones (`/tmp/opencode/rftablet-up`, `rftablet-lib`,
`rftablet-lib2`) were deleted after these findings were recorded.

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`,
horizon-mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, mod API 0.2,
game 26.3. **Version 0.2.26.**

### Derivation (the tablet screen and its row clicks, cited)

| Piece | Upstream at `fc1b18a7` | Verdict |
|---|---|---|
| what the tablet opens | `TabletItem.use` → `StorageControlModuleItem.openGui` → remote `StorageScannerContainer` (`stillValid` ignores distance); the screen **is** `GuiStorageScanner`, remote variant | **carried (slice 18)** — the port's blockless menu over the linked scanner; the client screen itself stays deviation 20 |
| item-row click | `BlockRenderEvent.select`: `requestItem(stack, sneak ? 1 : -1, craftable)`; McJtyLib's `BlockRender.mouseClick` fires `select()` on **any** button | **carried** — plain pickup (mode 0, either button) = whole stack; shift-click (mode 1) = one item (deviation 32: the pin's click carries no sneak bit) |
| server rule | `requestStack`: `amount >= 0` → `rfPerRequest/10`, `-1` → max stack; refuses below price and on the out-slot guard, charges only on delivery, starred walk or the selected inventory, straight to the player by default | **carried** — slice 7's `request_readout` unchanged; the click only chooses its amount |
| menu refresh | `getInventoryOnServer` after `requestItem` (no second charge named) | **carried** — free recount + `menu_set_items`; rows name what is left, the title keeps the open-time reply |
| storage-list rows, search/sort/radius/export, U/T/D/B/R on this menu | left `WidgetList` + scan panel over the remote container | `blocked(no list widget)` — standing (slice 22); each already carried as a command (slices 5, 10–14, 23) |
| tablet GUI install surface (`TabletContainer`) | RFToolsBase tablet screen modules | `blocked(no client screen for a blockless menu)` — slice 18 deviation 20; the cycle is slice 21's command |
| screen-module ghost cells / insert areas | `StorageControlScreenModule.mouseClick` (give slice 8, insert slice 9) | `blocked(no Screen module block)` — standing (slice 26) |
| craftable-row `requestCraft` | rows flagged craftable in the GUI list | `blocked(no crafting manager)` — standing gap; the menu rows are stored kinds only |
| item-row double-click | empty handler upstream (`:518-519`); the storage-row double-click is a highlight stub | nothing to carry |

Pin surfaces measured for the carried part: `hook:menu_clicked` (listen;
native menus move nothing on a click), `MenusServerHost::menu` /
`MenuRef::slot` (read the clicked row), `menu_set_items` (refresh),
`menu_closed` (clear the recorded window), and the slice-20/21 link
list in the held tablet's `custom_data`.

### What the slice does

- **Pure rules** (`runtime.rs`): `tablet_click(slot, button, mode,
  rows)` — a pickup (mode 0) on a display row, either button, is
  `TabletClick::Stack`; a shift-click (mode 1) is `TabletClick::Single`;
  outside the rows, a bad button, or any other mode (swap, drag, …) is
  `None`. `tablet_click_explicit` maps them to the request path's
  amount (`None` = whole stack at the full price, `Some(1)` = one item
  at the tenth price).
- **Glue** (`support.rs`, `lib.rs`): `menu_clicked` hears only the
  tablet menu's recorded window (`uuid → window`, recorded at open,
  cleared on `menu_closed`). A row click re-resolves the scanner from
  the held tablet's link list (the slice-20/21 rules, stale included),
  applies the same `may_touch` gate, reads the clicked row's item from
  the menu, and runs slice 7's `request_readout`; the `pulled …` line
  is told to the player, and a delivery refreshes the rows from a free
  recount. A refusal charges and moves nothing, exactly as the
  command path does.

### Deviation this slice adds

32. **The sneak gesture is a shift-click here.** Upstream reads the
    sneak key when a row is clicked (`SafeClientTools.isSneaking()`);
    the pin's `menu_clicked` carries packet slot/button/mode and no
    sneak bit, so the distinct gesture it can hear is the shift-click
    packet (mode 1). The amounts and prices are upstream's; only the
    hand position that chooses "one item" differs, and a real player
    shift-clicking a row gets the one-item pull. Two smaller readings
    beside it: the refreshed menu's **title** keeps the open-time scan
    reply (and its FE figure) — the buffer's truth is the saved
    compound and the `pulled … (FE)` line the click answers with; and
    the rows still aggregate the whole scan box (slice 18), while the
    pull itself walks only the starred inventories, as upstream's
    "All routable" row does.

33. **The tablet's storage list is slots, not a widget** (slice 29). The
    menu's second row shows the sentinel as a `minecraft:nether_star`
    stack (upstream's row is a star `ImageLabel` with no stack at all)
    and each shown inventory as its block's item stack (upstream's
    `BlockRender.renderItem(c.block())`), capped at eight inventories
    because the pin's chest menu cannot scroll and has no row labels,
    no per-row star choice and no display names — `blocked(no list
    widget)` for those parts. The selection is transient per menu
    window, as upstream's `lastSelectedInventory` is per screen. One
    consequence: with the sentinel selected, the item rows a pull
    refreshes to are now the starred aggregate (upstream's contents for
    the sentinel row), where slice 28's refresh recounted the whole
    box; the slice-28 rig's chest was starred, so its readings are
    unchanged.

**Changelog (0.2.26).** The tablet's screen now answers its rows: far
from a linked scanner, clicking a row in the tablet menu pulls a whole
stack for one `rfPerRequest` (a shift-click pulls one item for a
tenth), tells the player the `pulled …` line, and refreshes the rows
for free; a click the buffer cannot pay for refuses with the price
line and moves nothing. Everything else is unchanged.

### Red → green

Two runtime rules were written first and stubbed to no-click
(`tablet_click` answering `None`) and the suite run **before**
implementing them
(`tabletclick-11cd443/slice28-red.log`): `104 passed; 1 failed`,
`TEST_EXIT:101` — `a_plain_tablet_row_click_asks_for_a_whole_stack`
failed with `left: None` against `Some(Stack)`. Green: **105 passed**
(103 + 2 runtime), `CLIPPY_EXIT:0`, `FMT_EXIT:0`
(`tabletclick-11cd443/slice28-test.log`, `slice28-clippy.log`,
`slice28-fmt.log`; `sdk-test.log` refreshed from the green run).

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built 0.2.26 package | `e2e-tabletclick.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-tabletclick-control.log` | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) |
| `SELFTEST=tabletclick` (also `TABLETCLICK_SELFTEST=1`) | `e2e-tabletclick-selftest.log` | **FAIL** + `EXIT:1` — asserts the plain click pulled 1 at the tenth price |

The new legs (far from two linked scanners; the first at 5,000 FE
holding 64 stone in its starred chest, the second at 5,800 FE, neither
touched by the clicks):

```
tabletclick plain-open screen json: {"screen":"container","title":[{"bold":false,"color":null,"italic":false,"text":"rftoolsstorage:storage_scanner: minecraft:stone 64 (4900/50000 FE)"}],"rows":[{"slot":300,"item":"minecraft:stone","count":64}]}
tabletclick plain click: rftoolsstorage:storage_scanner: pulled 64 minecraft:stone (4800/50000 FE)
tabletclick plain buffers/inventory: first 4900 -> 4800, stone 1 -> 65
tabletclick plain refreshed rows: ''
tabletclick shift click: rftoolsstorage:storage_scanner: pulled 1 minecraft:stone (4890/50000 FE)
tabletclick shift buffers/inventory: first 4900 -> 4890, stone 65 -> 66
tabletclick shift refreshed rows: 'minecraft:stone x63'
tabletclick right click: rftoolsstorage:storage_scanner: pulled 64 minecraft:stone (4800/50000 FE)
tabletclick right inventory: stone 66 -> 130
tabletclick poor click: rftoolsstorage:storage_scanner: not enough power for 64 minecraft:stone: costs 100, have 5/50000 FE
tabletclick poor buffers/inventory: first 5 -> 5, stone 130 -> 130, chest 64
```

`ctl screen` parses the row slots exact (slot 300, stone ×64, the
title naming the linked scanner and its open-time FE) before every
click; each `ctl click-slot 300` (+ `shift` / `right`) answers with
the parsed `pulled …` line and the buffer/inventory/chest deltas
above; the second scanner's buffer reads 5,800 after every click
(`tabletclick … other buffer: 5800 -> 5800`). The inverted leg fails
on the plain click itself:
`FAIL: the plain click pulled '… pulled 64 minecraft:stone
(4800/50000 FE)' and charged 100 FE, so this inverted assertion fails
as it must`. Every earlier phase passes in the same run, slices 1–27
included (the slice-18/20/21 tablet legs, the Tag sort, the dump).

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| `ctl screen` row parse over the far tablet menu | **tested** — slot 300 stone ×64 + title, quoted per leg (`e2e-tabletclick.log`) |
| plain click → whole stack, full `rfPerRequest`, straight to player | **tested** — pulled 64 (4800 FE), stone +64, chest 0, rows refreshed empty |
| shift-click → one item, tenth price | **tested** — pulled 1 (4890 FE), stone +1, chest 63, rows x63 |
| right-button click → whole stack (button ignored) | **tested** — pulled 64 (4800 FE), stone +64 |
| below-price click refuses, nothing moved/charged | **tested** — costs 100 have 5, buffer/inventory/chest unchanged |
| only the clicked scanner pays; other linked scanner untouched | **tested** — second buffer 5800 before/after every click |
| clicks outside the rows / other modes / other menus | **tested (unit)** — `a_click_outside_the_tablet_rows_is_no_row_request` (slot -999/9/18, modes 2/5/6, no rows) |
| stale link / `may_touch` on a click | **tested by construction** — the handler reuses slice 20's stale line and gate before any pull; the in-game stale leg is slice 20's open-time one |
| the tablet's storage-list rows, GUI install surface, screen-module cells, craftable rows | **not ported** — `blocked(no list widget)` / `blocked(no client screen for a blockless menu)` / `blocked(no Screen module block)` / `blocked(no crafting manager)` (table above) |

### Traps this slice paid for

1. **The e2e `PASS:` summary was not extended with a slice-28 clause
   before the main leg**, so that log's PASS line still ends at slice
   27; the slice-28 proof is the quoted `tabletclick …` body lines
   above (parsed replies and deltas per click). The clause has been
   added to `tools/e2e.sh`'s PASS echo for the next run (tools are not
   packed; the package is untouched).
2. **A native-menu click moves nothing by itself.** `menu_clicked` is
   a listen hook: without reading the row back (`MenuRef::slot`) and
   running the request path, a click would only appear to work.
   The recorded-window map is what keeps another mod's native menu
   from being read as a tablet row click while a tablet is carried.

### Next slice

The **tablet's storage-list half** — the left `WidgetList` of upstream's
remote screen (the "All routable" sentinel row and one row per found
inventory: `select` → that inventory's contents, double-click →
highlight-and-close), the one tablet surface slice 28's derivation
left `blocked(no list widget)`. Derive first from `GuiStorageScanner`
at `fc1b18a7` (what a storage-row select/double-click sends), then
carry whichever part the pin expresses over slice 18's menu (the row
contents are slice 14's command today) or re-record `blocked(<symbol>)`
per part at `11cd443`. Concrete assertion if carried: far from a
linked scanner, `ctl screen` parses the inventory rows, `ctl
click-slot <row>` answers with that inventory's parsed contents and
no FE moves, with `SELFTEST=tabletlist` inverting it. Standing rule
first at every new pin: re-verify the tier verdicts (slice 25, a
per-instance container is the missing symbol) and the dump module's
`blocked(no Screen module block)` (slice 26). The scanner GUI's
compact/cycle/visible-size stay `blocked(no list widget)` (slice 22);
XNet stays out; the `modular_storage` recipe stays
`blocked(rftoolsbase:machine_frame)` until the rftoolsbase port is
re-cut at `11cd443` (its package still pins the retired `0a875da`).

## Slice 29 — the tablet's storage list (version 0.2.27)

This slice closes slice 28's `### Next slice`: *"The **tablet's
storage-list half** — the left `WidgetList` of upstream's remote screen
(the "All routable" sentinel row and one row per found inventory:
`select` → that inventory's contents, double-click →
highlight-and-close), the one tablet surface slice 28's derivation
left `blocked(no list widget)`. Derive first from `GuiStorageScanner`
at `fc1b18a7` … then carry whichever part the pin expresses over slice
18's menu … or re-record `blocked(<symbol>)` per part at `11cd443`.
Concrete assertion if carried: far from a linked scanner, `ctl screen`
parses the inventory rows, `ctl click-slot <row>` answers with that
inventory's parsed contents and no FE moves, with
`SELFTEST=tabletlist` inverting it."* The derivation ran first
(evidence:
`ports/_shared/evidence/rftoolsstorage/tabletlist-11cd443/verify-first.log`:
upstream `GuiStorageScanner`/`StorageScannerTileEntity`/
`PacketGetInventoryInfo`/`PacketReturnInventoryInfo` at `fc1b18a7`,
plus the pin's surface). The clone (`/tmp/opencode/rftabletlist-up`)
was deleted after these findings were recorded.

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`,
horizon-mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, mod API 0.2,
game 26.3. **Version 0.2.27.**

### Derivation (the storage list, cited)

| Piece | Upstream at `fc1b18a7` | Verdict |
|---|---|---|
| the rows | `WidgetList storageList` (`GuiStorageScanner:246`): row 0 `addStorageLine(null, "All routable", false)` (:544), rows 1..N one `InventoryInfo(pos, name, routable, block)` a found inventory (:545-549, `PacketGetInventoryInfo.doscan` -> `findInventories`), row panel `BlockRender.renderItem(c.block())` (:573) | **carried as slots** — the tablet menu's second row: slot 309 the sentinel, slots 310.. one block stack a shown inventory, in walk order, first eight (deviation 33) |
| row labels, star choice, scroll, hilighted rows | display-name label + routable `ImageChoiceLabel` in the wide view (:575-598), slider scroll (:258), search hilight (:552-559) | `blocked(no list widget)` — `surface.json` counts widgetlist/listwidget 0; no label/star/scroll surface on any menu. The star itself is slice 12's `routable` command |
| `select` → contents | `DefaultSelectionEvent.select` -> `getInventoryOnServer` (:354-365) -> `getInventoryForBlock` (`TileEntity:1131`): sentinel aggregates the starred, a cell lists its own, free; the item list then shows that row (`updateContentsList:439`) | **carried** — a list-slot click tells slice 14's `contents_readout` line (free) and refreshes the item rows to the row's contents; the selection is kept per window, upstream's transient `lastSelectedInventory` |
| item click after a select | `requestItem` sends `getSelectedContainerPos()` (:526-534); `requestStack` (`TileEntity:1048`): sentinel -> starred walk, a cell -> that inventory alone with no routable test (:1092-1095) | **carried** — `request_readout` gained the selected cell as its walk scope; the sentinel (and every command) keeps the starred walk |
| double-click → highlight-and-close | `doubleClick` -> `hilightSelectedContainer` (:325-340): row 0/-1 nothing, else *"The inventory is now highlighted"* + `closeContainer()`; the highlight itself is a commented `@todo 1.14` (:335) | `blocked(no double-click signal)` — `menu_clicked` carries ClickType ids only; the pin client sends mode 6 (pickup-all) on a double-click only with a carried stack (`inventory_input.rs:210-221`), so a display-row double-click arrives as two mode-0 selects, and `ctl click-slot` has no double gesture at all. Proven in game: two rapid clicks stay two selects, menu open, buffer unchanged |
| tablet GUI install, screen modules, craftable rows | RFToolsBase tablet screens; `StorageControlScreenModule`; craftable list rows | standing `blocked(no client screen for a blockless menu)` / `blocked(no Screen module block)` / `blocked(no crafting manager)` (slice 28) |

Pin surfaces measured for the carried parts: `ServerHost::open_menu`
(rows 1..=6, `host/menus.rs:20`), `menu_set_items` (whole-menu refresh,
title stays), `hook:menu_clicked` (slice 28), slice 23's refreshed and
saved inventory order (the rows' order, taken right after the
open-time scan refreshes it), and slice 14's `contents_readout`.

### What the slice does

- **Pure rules** (`runtime.rs`): `tablet_list_click(slot, button, mode,
  first, shown)` — a pickup (mode 0) or shift-click (mode 1) on a shown
  list slot, either button, answers its row index (0 = sentinel);
  anything else (outside the shown slots, a bad button, swap/throw/
  drag/pickup-all) is `None`. `tablet_list_row(row, cells)` maps a row
  index the way `getSelectedContainerPos` does: 0 -> the sentinel,
  `i > 0` -> `cells[i - 1]`, past the list -> not a row.
- **Glue** (`support.rs`): the tablet menu's second row (slots 9..17,
  `ctl` 309..317) is the list — sentinel stack first, then one block
  stack a shown inventory, capped at eight, from the order the
  open-time scan just refreshed. The window registry now records the
  shown cells and the selected row. A list click resolves the scanner
  exactly as an item click does (link, stale, `may_touch`), tells the
  row's `contents …` line for free, keeps the selection for the menu's
  later clicks, and repaints the item rows from that row. An item-row
  click pulls scoped: a selected cell walks that inventory alone
  (star or not, `may_use_target` still gating), the sentinel the
  starred walk; a pull refresh repaints item rows *and* list rows,
  since `menu_set_items` replaces every slot.

### Deviation this slice adds

33. **The tablet's storage list is slots, not a widget** — recorded
    with slice 28's deviations above: star stack for the sentinel, an
    eight-inventory cap, no labels/star/scroll, a per-window transient
    selection, and the sentinel refresh recounting the starred
    aggregate instead of slice 28's whole box.

**Changelog (0.2.27).** The tablet menu grows the scanner GUI's
storage list in its second row: far from a linked scanner, `ctl
screen` shows the All routable sentinel slot and one slot a shown
inventory; clicking a list slot answers that row's contents for free
and shows them in the item rows, and an item click then pulls from
the selected inventory alone — including an unstarred one the starred
walk would have refused. The list widget's labels, star choice and
scroll, and its double-click, stay `blocked(...)` per the derivation
table. Everything else is unchanged.

### Red → green

Two runtime rules were written first and stubbed to no-select
(`tablet_list_click`/`tablet_list_row` answering `None`) and the suite
run **before** implementing them
(`tabletlist-11cd443/slice29-red.log`): `106 passed; 2 failed`,
`TEST_EXIT:101` — `a_click_on_a_tablet_list_row_selects_that_row`
(`left: None` against `Some(0)`) and
`the_tablet_list_rows_name_the_sentinel_then_each_inventory`. Green:
**108 passed** (105 + 3 runtime), `CLIPPY_EXIT:0`, `FMT_EXIT:0`
(`tabletlist-11cd443/slice29-test.log`, `slice29-clippy.log`;
`sdk-test.log` refreshed from the green run).

### In game (`ports/_shared/evidence/rftoolsstorage-e2e/`)

| Leg | Log | Verdict |
|---|---|---|
| default, the launcher-built 0.2.27 package | `e2e-tabletlist.log` | **PASS** + `EXIT:0` |
| control (the same Nightly without the package) | `e2e-tabletlist-control.log` | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) |
| `SELFTEST=tabletlist` (also `TABLETLIST_SELFTEST=1`) | `e2e-tabletlist-selftest.log` | **FAIL** + `EXIT:1` — asserts the barrel row listed the chest's stone |

The new legs (far from the first linked scanner at 5,000 FE: its
starred chest holds 64 stone, a new unstarred barrel two blocks west
holds 32 dirt; the second scanner's buffer never moves):

```
tabletlist open screen json: {"screen":"container","title":[… "rftoolsstorage:storage_scanner: minecraft:dirt 32, minecraft:stone 64 (4900/50000 FE)"],"rows":[{"slot":300,"item":"minecraft:dirt","count":32},{"slot":301,"item":"minecraft:stone","count":64},{"slot":309,"item":"minecraft:nether_star","count":1},{"slot":310,"item":"minecraft:chest","count":1},{"slot":311,"item":"minecraft:barrel","count":1}]}
tabletlist list rows: 309:minecraft:nether_star x1, 310:minecraft:chest x1, 311:minecraft:barrel x1
tabletlist sentinel click: rftoolsstorage:storage_scanner: contents all: minecraft:stone 64
tabletlist sentinel buffer: 4900
tabletlist barrel click: rftoolsstorage:storage_scanner: contents 11 102 6: minecraft:dirt 32
tabletlist barrel buffer: 4900
tabletlist barrel item rows: 'minecraft:dirt x32'
tabletlist rapid clicks screen: container (buffer 4900)
tabletlist dirt pull: rftoolsstorage:storage_scanner: pulled 32 minecraft:dirt (4800/50000 FE)
tabletlist pull buffers/inventory: first 4900 -> 4800, dirt 0 -> 32, barrel 0, chest 64
tabletlist post-pull item rows: ''
tabletclick list-pull other buffer: 5800 -> 5800
```

`ctl screen` parses the list rows exact (309 sentinel, 310 chest,
311 barrel, nothing else in 309..317); the sentinel click answers
`contents all` with the starred chest's stone only — no dirt, buffer
4900 before and after; the barrel click answers its own cell's
contents and refreshes the item rows to `minecraft:dirt x32` (no
stone), still 4900; two rapid barrel clicks leave the menu open at
4900 (the measured double-click boundary); the dirt click then pulls
the barrel's 32 at the full price — the starred walk alone holds no
dirt, so the pull succeeding at all is the selection's differential —
leaving the chest's 64 stone and the second scanner's 5800 untouched.
Slice 28's plain-pull leg now expects the refreshed rows
`'minecraft:nether_star x1, minecraft:chest x1'` (the item rows empty,
the list rows left, deviation 33). The inverted leg fails on the
barrel click itself: `FAIL: the barrel row answered '…
contents 11 102 6: minecraft:dirt 32' at buffer 4900 (no FE moved),
so this inverted assertion fails as it must`. Every earlier phase
passes in the same run, slices 1–28 included (tablet clicks, Tag
sort, dump, compact, ordering).

### Coverage (the families this slice changes)

| Family | State |
|---|---|
| list rows parsed by `ctl screen` (sentinel + per-inventory block stacks, slot order exact) | **tested** — 309/310/311 quoted (`e2e-tabletlist.log`) |
| sentinel select → `contents all` (starred only), free | **tested** — stone 64, no dirt, buffer 4900 unchanged |
| inventory select → that row's contents, free, item rows refreshed | **tested** — `contents 11 102 6: minecraft:dirt 32`, rows `dirt x32`, buffer unchanged |
| item click scoped to the selected (unstarred) inventory | **tested** — pulled 32 dirt (4800), barrel 0, chest 64, other scanner 5800 |
| sentinel selection keeps the starred walk (slice 28 legs) | **tested** — slice 28's plain/shift/right/poor clicks green in the same run |
| clicks off the list rows / bad modes | **tested (unit)** — `a_click_off_the_tablet_list_rows_selects_nothing` |
| row labels, per-row star choice, scroll past eight, hilighted rows | **blocked(no list widget)** — no surface at `11cd443` (derivation) |
| double-click highlight-and-close | **blocked(no double-click signal)** — two rapid clicks are two selects in game (menu stays open, buffer unchanged); upstream's highlight is itself a commented stub |
| slice 28's plain-refresh expectation | **updated** — refreshed rows now keep the list rows (deviation 33) |

### Traps this slice paid for

1. **`menu_set_items` replaces every slot.** Slice 28's refresh passed
   nine slots and relied on padding; with a list section below them a
   nine-slot refresh would erase the rows, so the refresh repaints
   the sentinel and inventory stacks from the recorded cells every
   time.
2. **The menu's second row was already there.** Slice 18's menu is two
   rows (18 slots) but only nine were ever filled; the list section
   needed no larger menu, only the will to use the padding — and
   slice 28's leg that asserted an *empty* refresh had to learn that
   the list rows are not item rows.

### Next slice

The **list widget's remainder** — display-name labels, the per-row
routable star choice, scrolling past the eight shown inventories, and
the double-click — is `blocked(no list widget)` /
`blocked(no double-click signal)` at `11cd443`, and upstream's own
highlight is a stub besides. Re-derive those two verdicts first at
the next pin (a list/row widget surface, or a double-click signal on
`menu_clicked`, is the missing symbol), then carry whichever part
lands. Concrete assertion if carried: far from a linked scanner with
nine-plus inventories in the box, `ctl screen`/`ctl ui` parses named
rows past the eighth, `ctl click-slot <star>` toggles that row's
routable star with the parsed `contents all` changing to match, and a
double-click on a row closes the menu answering the highlight line —
with `SELFTEST` inverting each. Standing re-verifications unchanged:
the tier verdicts (slice 25, `blocked(container per block)`), the
dump module's `blocked(no Screen module block)` (slice 26), scanner
compact/cycle/visible-size `blocked(no list widget)` (slice 22), XNet
out, and the `modular_storage` recipe `blocked(rftoolsbase:machine_frame)`
until the rftoolsbase port is re-cut at `11cd443`.

## Verification

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices, rust-port

Full evidence in [`VALIDATION.md`](VALIDATION.md); the e2e logs are in
`ports/_shared/evidence/rftoolsstorage-e2e/` (the game legs) and
`ports/_shared/evidence/rftoolsstorage/` (the ladder, package and fits).

**Slice 29 — the tablet's storage list (2026-12-12, pin `11cd443`, version 0.2.27)**

| Step | Command | Result |
|---|---|---|
| Derivation (verify-first) | upstream `GuiStorageScanner`/`StorageScannerTileEntity`/`PacketGetInventoryInfo`/`PacketReturnInventoryInfo` at `fc1b18a7` + pin surface (`surface.json` widget counts, `open_menu`/`menu_set_items`/`menu_clicked`, `inventory_input.rs` double-click gate) | per-part verdicts cited (`tabletlist-11cd443/verify-first.log`); rows/select/scoped pull carried as menu slots, widget remainder `blocked(no list widget)`, double-click `blocked(no double-click signal)`; clone deleted after recording |
| Red proof (rules) | `cargo test` with `tablet_list_click`/`tablet_list_row` stubbed to `None` | **FAILED. 106 passed; 2 failed**, `TEST_EXIT:101` (`tabletlist-11cd443/slice29-red.log`) |
| Runtime + glue tests | `cargo test` (slot, remote forwarded, `BUILD_LOCAL` unset) | **108 passed**, 0 failed, `TEST_EXIT:0` (`slice29-test.log`, `sdk-test.log` refreshed) |
| Lints | `cargo clippy --all-targets -- -D warnings` (slot, remote forwarded) | `CLIPPY_EXIT:0`, 0 warnings (`slice29-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` (local pass) | `FMT_EXIT:0` |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`, local) | `TREE_CHECK_EXIT:0` (`slice29-build.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice in one slot run (`BUILD_LOCAL=1`, local) | **161,365 B**, SHA-256 `c93c0ba68259190c6e5263d71affc3600ff7170fae1a7dad67b8f95d180f0ab3`, **`cmp`-identical** (`slice29-build.log`) |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.27 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **161,365 bytes**, `FILE_CHECK_EXIT:0` (`slice29-build.log`) |
| Entries | `unzip -l rftoolsstorage.hmod` | **76 files**, no `Cargo.lock` |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438…38be` | `11cd443  made for`, `FITS_PIN_EXIT:0` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8ac…ca4` | `FITS_OTHER_EXIT:1` — correctly refused |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | exit 0 (`slice29-launcher-build.log`) |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`) | **PASS** + `EXIT:0` (`rftoolsstorage-e2e/e2e-tabletlist.log`) — far tablet: list rows parsed exact (309 sentinel, 310 chest, 311 barrel), sentinel click `contents all: minecraft:stone 64` free at 4900, barrel click `contents 11 102 6: minecraft:dirt 32` free with item rows refreshed to dirt, two rapid clicks stay selects, scoped dirt pull 32 (4800, chest/other untouched); every earlier phase green in the same run |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) (`e2e-tabletlist-control.log`) |
| selftest | `SELFTEST=tabletlist` (also `TABLETLIST_SELFTEST=1`) | **FAIL** + `EXIT:1` — *"the barrel row answered '… contents 11 102 6: minecraft:dirt 32' at buffer 4900 (no FE moved), so this inverted assertion fails as it must"* (`e2e-tabletlist-selftest.log`) |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` and `check-e2e-logs.py rftoolsstorage --strict` | `logs=96 ok=96` and `logs=14 ok=14`, both exit 0 |
| slice gate | `check-slice.py rftoolsstorage --strict` | `ok rftoolsstorage: pin, ladder, both verdicts, notes`, exit 0 |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `108 passed` via refreshed `sdk-test.log`, R9) |
| recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS |

Scoped `BUILD_LOCAL=1` (local): horizon-mod check/build/fits, launcher build, e2e legs (the e2e script launches `--offscreen`). Unit/clippy/fmt ran forwarded to the remote slot with `BUILD_LOCAL` unset (fmt is the local `rustfmt` pass on the three sources).

**Slice 28 — the tablet's screen clicks (2026-12-12, pin `11cd443`, version 0.2.26)**

| Step | Command | Result |
|---|---|---|
| Derivation (verify-first) | upstream `TabletItem` (RFToolsBase @ `40884671`) + `StorageControlModuleItem.openGui` + `GuiStorageScanner`/`StorageScannerContainer`/`requestStack` at `fc1b18a7`, McJtyLib `BlockRender` @ `68c94f26`, pin surface (`menu_clicked`, `MenuRef::slot`, `menu_set_items`) | per-part verdicts cited (`tabletclick-11cd443/verify-first.log`); item-row click carried, list/GUI/screen-module/craftable parts `blocked(...)`; clones deleted after recording |
| Red proof (rules) | `cargo test` with `tablet_click` stubbed to `None` | **FAILED. 104 passed; 1 failed**, `TEST_EXIT:101` (`tabletclick-11cd443/slice28-red.log`) — `left: None` against `Some(Stack)` |
| Runtime + glue tests | `cargo test` (slot, remote forwarded, `BUILD_LOCAL` unset) | **105 passed**, 0 failed, `TEST_EXIT:0` (`slice28-test.log`, `sdk-test.log` refreshed) |
| Lints | `cargo clippy --all-targets -- -D warnings` (slot, remote forwarded) | `CLIPPY_EXIT:0`, 0 warnings (`slice28-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` (slot, remote forwarded) | `FMT_EXIT:0` (`slice28-fmt.log`) |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`, local) | `TREE_CHECK_EXIT:0` — *"uses 637 items of the API … Made for 11cd443."* (`slice28-build.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice in one slot run (`BUILD_LOCAL=1`, local) | **157,658 B**, SHA-256 `6f005e152f040f213c2ecd2446961bff6ad1041673bba1f7dd7e3002cb0708c4`, **`cmp`-identical** (`slice28-build.log`) |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.26 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **157,658 bytes**, `FILE_CHECK_EXIT:0` (`slice28-build.log`) |
| Entries | `unzip -l rftoolsstorage.hmod` | **76 files**, no `Cargo.lock` |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438…38be` | `11cd443  made for`, `FITS_PIN_EXIT:0` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8ac…ca4` | `FITS_OTHER_EXIT:1` — 9 items removed at that build; correctly refused |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | exit 0 (`native-11cd443-6f005e152f04…`, game built 19:32 from the 0.2.26 package) |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`) | **PASS** + `EXIT:0` (`rftoolsstorage-e2e/e2e-tabletclick.log`) — far tablet: `ctl screen` slot 300 stone x64 parsed exact; plain click pulled 64 (4800 FE, stone +64, rows refreshed empty), shift-click pulled 1 (4890, rows x63), right-click pulled 64 (stone +64), poor click refused at the stack price (costs 100, have 5; nothing moved), second scanner 5800 throughout; every earlier phase green in the same run |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) (`e2e-tabletclick-control.log`) |
| selftest | `SELFTEST=tabletclick` (asserts the plain click pulled 1 at the tenth price) | **FAIL** + `EXIT:1` — *"the plain click pulled '… pulled 64 minecraft:stone (4800/50000 FE)' and charged 100 FE, so this inverted assertion fails as it must"* (`e2e-tabletclick-selftest.log`) |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` and `check-e2e-logs.py rftoolsstorage --strict` | `logs=93 ok=93` and `logs=11 ok=11`, both exit 0 |
| slice gate | `check-slice.py rftoolsstorage --strict` | `ok rftoolsstorage: pin, ladder, both verdicts, notes`, exit 0 |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, R9) |
| recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS |

Scoped `BUILD_LOCAL=1` (local, slices 24–27 precedent): horizon-mod
check/build/fits, launcher build, e2e legs — the e2e script launches
`--offscreen`, so it stays local under the 2026-12-12 ruling.
Unit/clippy/fmt ran forwarded to the remote slot with `BUILD_LOCAL`
unset. Finish-only respawn: the first agent completed derivation, TDD,
the package and all three game legs before dying; this pass verified
those artifacts, refreshed `sdk-test.log`, added the missing PASS
clause to `tools/e2e.sh` (trap 1 above), and re-ran both strict gates
fresh rather than re-queueing green legs. A second finish-only respawn
(provider switch) re-verified the package sha256 and all three game-leg
`EXIT:` lines, added `VALIDATION.md` §0zb and this header bump, and
re-ran both strict gates plus `verify-sdk-package` fresh — all exit 0 —
without redoing any green step.

**Slice 27 — the Tag scan sort (2026-12-12, pin `11cd443`, version 0.2.25)**

| Step | Command | Result |
|---|---|---|
| Derivation (verify-first) | upstream `GuiStorageScanner.findLargestTag`/`compareByTag` + `SortingMode` at `fc1b18a7`, McJtyLib `TagTools` @ `ef393e60`, jar class strings (sha256 `4fe6241d…81e6`), pin `Tags` trait + `native_tags.rs` host impl, prepared-26.3 tag expansion | per-part verdicts cited (`tagsort-11cd443/verify-first.log`); the shipped loop's `break` proved a defect (first HashSet tag, not the largest) and fixed, deviation 31; clones deleted after recording |
| Red proof (rules) | `cargo test` with `largest_tag` stubbed to the first tag, `sort_found_by_tag` to the Name order and a saved `TAG` reading as `NAME` | **FAILED. 100 passed; 3 failed**, `TEST_EXIT:101` (`tagsort-11cd443/slice27-red.log`) |
| Runtime + glue tests | `cargo test` (slot, remote forwarded, `BUILD_LOCAL` unset) | **103 passed**, 0 failed, `TEST_EXIT:0` (`slice27-test.log`, `sdk-test.log` refreshed) |
| Lints | `cargo clippy --all-targets -- -D warnings` (slot, remote forwarded) | `CLIPPY_EXIT:0`, 0 warnings (the first run caught one needless-borrow lint in the new test, fixed) (`slice27-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` (slot, remote forwarded; the formatted tree is the local `rustfmt` pass after the first check's diffs, all in the new code) | `FMT_EXIT:0` (`slice27-fmt.log`) |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`, local) | `TREE_CHECK_EXIT:0` — *"uses 614 items of the API … Made for 11cd443."* (`slice27-build.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice in one slot run (`BUILD_LOCAL=1`, local) | **154,139 B**, SHA-256 `80a44bcd6a343a5f95c9a7a0a6ff800d31dbb5c10c98181cc9148175c80391b4`, **`cmp`-identical** (`slice27-build.log`); README and manifest edited before the build, gate says `package matches the tree` |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.25 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **154,139 bytes**, `FILE_CHECK_EXIT:0` (`slice27-build.log`) |
| Entries | `unzip -l rftoolsstorage.hmod` | **76 files**, no `Cargo.lock` |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438…38be` | `11cd443  made for`, `FITS_PIN_EXIT:0` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8ac…ca4` | `FITS_OTHER_EXIT:1` — 9 items removed at that build (incl. `Tags::item_tags`, `Tags::name`); correctly refused |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | exit 0 (`native-11cd443-80dca8e93404`, `slice27-launcher-build.log`; attempts 1–2 exit 10 on a concurrent native build's lock, then green) |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`) | **PASS** + `EXIT:0` (`rftoolsstorage-e2e/e2e-tagsort.log`) — Tag legs parsed (saved `TAG`, exact derived order at 4900, Name differential at 4800, Tag again at 4700, contents candle-before-apple free), every earlier phase green in the same run; the first attempt failed at rig placement west of the platform fill (harness coordinates only, fixed and re-run) |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) |
| selftest | `SELFTEST=tagsort` (asserts the Tag order did NOT happen) | **FAIL** + `EXIT:1` — *"the Tag scan ordered minecraft:candle 3, … so this inverted assertion fails as it must"* |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` and `check-e2e-logs.py rftoolsstorage --strict` | `logs=90 ok=90` and `logs=11 ok=11`, both exit 0 |
| slice gate | `check-slice.py rftoolsstorage --strict` | `ok rftoolsstorage: pin, ladder, both verdicts, notes`, exit 0 |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `103 passed` via refreshed `sdk-test.log`, R9) |
| recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS |

Scoped `BUILD_LOCAL=1` (local): horizon-mod check/build/fits, launcher build, e2e legs. Unit/clippy/fmt ran forwarded to the remote slot with `BUILD_LOCAL` unset.

**Slice 26 — the dump module (2026-12-12, pin `11cd443`, version 0.2.24)**

| Step | Command | Result |
|---|---|---|
| Derivation (verify-first) | jar census (recipe/model/lang/class strings, jar sha256 `4fe6241d…81e6`) + upstream `DumpModuleItem`/`DumpScreenModule`/`injectStackFromScreen` at `fc1b18a7` + pin surface greps (`dumpmodule-11cd443/verify-first.log`) | per-part verdicts cited; the brief's storage-card premise corrected by the artefact (screen module for the scanner); Screen install `blocked(no Screen module block)`; clone deleted after recording |
| Red proof (rules) | `cargo test` with the four dump rules stubbed to the pre-slice behaviour | **FAILED. 96 passed; 4 failed**, `TEST_EXIT:101` (`dumpmodule-11cd443/slice26-red.log`) |
| Runtime + glue tests | `cargo test` (slot, remote forwarded, `BUILD_LOCAL` unset) | **101 passed**, 0 failed, `TEST_EXIT:0` (`slice26-test.log`, `sdk-test.log` refreshed) |
| Lints | `cargo clippy --all-targets -- -D warnings` (slot, remote forwarded) | `CLIPPY_EXIT:0`, 0 warnings (`slice26-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` (slot, remote forwarded; the formatted tree is the local `rustfmt` pass after the first check's diffs) | `FMT_EXIT:0` (`slice26-fmt.log`) |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`, local) | `TREE_CHECK_EXIT:0` — *"uses 614 items of the API … Made for 11cd443."* (`slice26-build.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice in one slot run (`BUILD_LOCAL=1`, local) | **152,081 B**, SHA-256 `de205280f487b873d3d27bd37332794925f455fb5b56382827bff98043132d45`, **`cmp`-identical** (`slice26-build.log`); README and manifest edited before the build, gate says `package matches the tree` |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.24 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **152,081 bytes**, `FILE_CHECK_EXIT:0` (`slice26-build.log`) |
| Entries | `unzip -l rftoolsstorage.hmod` | **76 files**, no `Cargo.lock` |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438…38be` | `11cd443  made for`, `FITS_PIN_EXIT:0` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8ac…ca4` | `FITS_OTHER_EXIT:1` — 9 items removed at that build (incl. `Tags::item_tags`, new at this pin); correctly refused |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | exit 0 (`native-11cd443-e655bb823033`, `slice26-launcher-build.log`) |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`) | **PASS** + `EXIT:0` (`rftoolsstorage-e2e/e2e-dumpmodule.log`) — dump legs parsed (recipe ×1 + ingredients consumed exact, unlinked/gate/range refusals, link → dumped x65 (4960), cleared-cell nothing, tag-on birch+dirt dump (4920), tag-off nothing, 19 FE price refusal, clear-link + stale-link refusals, storage readout still `94/6400`), every earlier phase green in the same run |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) |
| selftest | `SELFTEST=dumpmodule` (asserts the shown stone did NOT dump) | **FAIL** + `EXIT:1` — *"the dump moved minecraft:stone x65 into the chest (Items[0] 64 x minecraft:stone, buffer 4960), so this inverted assertion fails as it must"* |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` and `check-e2e-logs.py rftoolsstorage --strict` | `logs=87 ok=87` and `logs=11 ok=11`, both exit 0 |
| slice gate | `check-slice.py rftoolsstorage --strict` | `ok rftoolsstorage: pin, ladder, both verdicts, notes`, exit 0 |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `101 passed` via refreshed `sdk-test.log`, R9) |
| recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS |

Scoped `BUILD_LOCAL=1` (local): horizon-mod check/build/fits, launcher build, e2e legs. Unit/clippy/fmt ran forwarded to the remote slot with `BUILD_LOCAL` unset.

**Slice 25 — the storage tiers re-derived (2026-12-12, pin `11cd443`, no version change)**

| Step | Command | Result |
|---|---|---|
| Derivation (verify-first) | jar census (tier recipes/lang/class strings, jar sha256 `4fe6241d…81e6`) + `surface.json` + pin source greps (`tiers-11cd443/verify-first.log`) | per-part blocked verdicts, cited; no code written |
| Runtime + glue tests | `cargo test` (slot, remote forwarded, `BUILD_LOCAL` unset) | **96 passed**, 0 failed, `TEST_EXIT:0` (`slice25-test.log`, `sdk-test.log` refreshed) |
| Lints | `cargo clippy --all-targets -- -D warnings` (slot, remote forwarded) | `CLIPPY_EXIT:0`, 0 warnings (`slice25-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` (slot, remote forwarded) | `FMT_EXIT:0` (`slice25-fmt.log`) |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`, local) | `TREE_CHECK_EXIT:0` — *"uses 602 items of the API … Made for 11cd443."* (`slice25-tree-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice in one slot run (`BUILD_LOCAL=1`, local) | **143,750 B**, SHA-256 `a86acbae74d1d936957ede44e8ddcd4c62d3520993a7e2a498b4a9e47cb2c140`, **`cmp`-identical** to 0.2.23 (`slice25-build.log`) |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438…38be` | `11cd443  made for`, `FITS_PIN_EXIT:0` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | exit 0 (`slice25-launcher-build.log`) |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`) | **PASS** + `EXIT:0` (`rftoolsstorage-e2e/e2e-tiers.log`) — tiers audit legs parsed (module1/2/3/6 unknown items, counts 0, tier-1 readout still `94/6400`), every earlier phase green in the same run |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) |
| selftest | `SELFTEST=tiers` (asserts the tier items ARE carried) | **FAIL** + `EXIT:1` — inverted assertion as required |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` and `check-e2e-logs.py rftoolsstorage --strict` | `logs=84 ok=84` and `logs=11 ok=11`, both exit 0 |
| slice gate | `check-slice.py rftoolsstorage --strict` | `ok rftoolsstorage: pin, ladder, both verdicts, notes`, exit 0 |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `96 passed` via refreshed `sdk-test.log`, R9) |
| recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS |

Scoped `BUILD_LOCAL=1` (local): horizon-mod check/build/fits, launcher build, e2e legs. Unit/clippy/fmt ran forwarded to the remote slot with `BUILD_LOCAL` unset.

**Slice 24 — the modular storage's compact (2026-12-12, pin `11cd443`, version 0.2.23)**

| Step | Command | Result |
|---|---|---|
| Derivation (verify-first) | upstream `ModularStorageTileEntity`/`GuiModularStorage`/`GlobalStorageItemWrapper`/`StorageInfo` + NeoForge `ItemHandlerHelper` at `fc1b18a7` + jar class strings + tree grep | all five pieces carried, cited per piece (`compact-11cd443/verify-first.log`); the brief's [30, 64] corrected to upstream's [64, 30] (deviation 29); clone deleted after recording |
| Red proof (rules) | `cargo test` with `compact` stubbed to the refusal and `compact_line` empty | **FAILED. 93 passed; 3 failed**, `TEST_EXIT:101` (`compact-11cd443/slice24-red.log`) |
| Runtime + glue tests | `cargo test` (slot, remote forwarded, `BUILD_LOCAL` unset) | **96 passed**, 0 failed, `TEST_EXIT:0` (`slice24-test.log`, `sdk-test.log` refreshed) |
| Lints | `cargo clippy --all-targets -- -D warnings` (slot, remote forwarded) | `CLIPPY_EXIT:0`, 0 warnings (`slice24-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` (slot, remote forwarded; the formatted tree is the local `rustfmt` pass after the first check's diffs) | `FMT_EXIT:0` (`slice24-fmt.log`) |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`, local) | `TREE_CHECK_EXIT:0` — *"uses 602 items of the API … Made for 11cd443."* (`slice24-tree-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice in one slot run (`BUILD_LOCAL=1`, local) | **143,750 B**, SHA-256 `a86acbae74d1d936957ede44e8ddcd4c62d3520993a7e2a498b4a9e47cb2c140`, **`cmp`-identical** (`slice24-build.log`); README and manifest edited before the build, gate says `package matches the tree` |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.23 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **143,750 bytes**, `FILE_CHECK_EXIT:0` (`slice24-build.log`) |
| Entries | `unzip -l rftoolsstorage.hmod` | **71 files**, no `Cargo.lock` |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438…38be` | `11cd443  made for`, `FITS_PIN_EXIT:0` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8ac…ca4` | `FITS_OTHER_EXIT:1` — items removed at that build; correctly refused |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | exit 0, attempt 2 (`slice24-launcher-build.log`; attempt 1 hit a concurrent native build's lock) |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`) | **PASS** + `EXIT:0` (`rftoolsstorage-e2e/e2e-compact.log`) — compact legs parsed (seed [10, 64, 20] → refused unlocked bit-identical → [64, 30] + module kept, total 94 → relaunch + reopened grid 300/301), every earlier phase green in the same run |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) |
| selftest | `SELFTEST=compact` (asserts the compact did NOT merge) | **FAIL** + `EXIT:1` — *"the compact merged stone [10, 64, 20] to slot0 64 / slot1 30 / slot2 0 (94 total, module kept), so this inverted assertion fails as it must"* |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` and `check-e2e-logs.py rftoolsstorage --strict` | `logs=81 ok=81` and `logs=11 ok=11`, both exit 0 |
| slice gate | `check-slice.py rftoolsstorage --strict` | `ok rftoolsstorage: pin, ladder, both verdicts, notes`, exit 0 |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `96 passed` via refreshed `sdk-test.log`, R9) |
| recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS |

Scoped `BUILD_LOCAL=1` (local): horizon-mod check/build/fits, launcher build, e2e legs. Unit/clippy/fmt ran forwarded to the remote slot with `BUILD_LOCAL` unset.

**Slice 23 — the scanner list's ordering controls (2026-12-12, pin `11cd443`, version 0.2.22)**

| Step | Command | Result |
|---|---|---|
| Derivation (verify-first) | upstream `StorageScannerTileEntity`/`GuiStorageScanner`/`PacketGetInventoryInfo` at `fc1b18a7` + jar class strings + tree grep | all five controls + the refresh lifecycle carried, cited per control (`scannerorder-11cd443/verify-first.log`); clone deleted after recording |
| Red proof (rules) | `cargo test` with the four ordering rules stubbed to the pre-slice behaviour | **FAILED. 87 passed; 4 failed**, `TEST_EXIT:101` (`scannerorder-11cd443/slice23-red.log`) |
| Runtime + glue tests | `cargo test` (slot, remote forwarded, `BUILD_LOCAL` unset) | **92 passed**, 0 failed, `TEST_EXIT:0` (`slice23-test.log`, `sdk-test.log` refreshed) |
| Lints | `cargo clippy --all-targets -- -D warnings` (slot, remote forwarded) | `CLIPPY_EXIT:0`, 0 warnings (`slice23-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` (`slice23-fmt.log`) |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`, local) | `TREE_CHECK_EXIT:0` — *"uses 602 items of the API … Made for 11cd443."* (`slice23-tree-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice in one slot run (`BUILD_LOCAL=1`, local) | **141,182 B**, SHA-256 `cacc96770528823e3127ed8e8f1f409a47454db7642ec4586e282f594ae0bed9`, **`cmp`-identical** (`slice23-build.log`); README and manifest edited before the build, gate says `package matches the tree` |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.22 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **141,182 bytes**, `FILE_CHECK_EXIT:0` (`slice23-build.log`) |
| Entries | `unzip -l rftoolsstorage.hmod` | **71 files**, no `Cargo.lock` |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438…38be` | `11cd443  made for`, `FITS_PIN_EXIT:0` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8ac…ca4` | `FITS_OTHER_EXIT:1` — items removed at that build; correctly refused |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | exit 0 (`slice23-launcher-build.log`) |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`) | **PASS** + `EXIT:0` (`rftoolsstorage-e2e/e2e-scannerorder.log`) — ordering legs parsed (baseline A 64 → B top B 64/A untouched → down A 128 → bottom+remove A 192, B keeps 64 → relaunch + refresh + up B 128), every earlier phase green in the same run |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) |
| selftest | `SELFTEST=scannerorder` (asserts the export-first stack did NOT land in A) | **FAIL** + `EXIT:1` — *"the export-first stack landed in A (Items[0] minecraft:stone x64, B 0) for one rfPerInsert (energy 4980), so this inverted assertion fails as it must"* |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` and `check-e2e-logs.py rftoolsstorage --strict` | `logs=78 ok=78` and `logs=11 ok=11`, both exit 0 |
| slice gate | `check-slice.py rftoolsstorage --strict` | `ok rftoolsstorage: pin, ladder, both verdicts, notes`, exit 0 |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `92 passed` via refreshed `sdk-test.log`, R9) |
| recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS |

Scoped `BUILD_LOCAL=1` (local): horizon-mod check/build/fits, launcher build, e2e legs. Unit/clippy/fmt ran forwarded to the remote slot with `BUILD_LOCAL` unset.

**Slice 22 — the scanner GUI list controls, re-derived (2026-12-12, pin `11cd443`, no version change)**

| Step | Command | Result |
|---|---|---|
| Derivation (verify-first) | upstream `GuiStorageScanner`/`StorageScannerTileEntity`/`StorageScannerData` at `fc1b18a7` + jar class strings + current-tree grep | no compact/cycle control on the scanner GUI; wideview is client layout only — all three named families `blocked(no list widget)` with citations (`scannergui-11cd443/verify-first.log`) |
| Runtime + glue tests | `cargo test` (slot, remote forwarded, `BUILD_LOCAL` unset) | **87 passed**, 0 failed, `TEST_EXIT:0` (`slice22-test.log`, `sdk-test.log` refreshed) |
| Lints | `cargo clippy --all-targets -- -D warnings` (slot, remote forwarded) | `CLIPPY_EXIT:0`, 0 warnings (`slice22-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` (`slice22-fmt.log`) |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`, local) | `TREE_CHECK_EXIT:0` — *"uses 599 items of the API … Made for 11cd443."* (`slice22-tree-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice in one slot run (`BUILD_LOCAL=1`, local) | **135,098 B**, SHA-256 `9c1201d078efe593fe4fc0b79a5a7518a3e7d664ed184f6418182e7be9d38492`, **`cmp`-identical** and byte-identical to 0.2.21 — no code changed (`slice22-build.log`) |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.21 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **135,098 bytes**, `9c1201d0…8492`, `FILE_CHECK_EXIT:0` (`slice22-build.log`) |
| Entries | `unzip -l rftoolsstorage.hmod` | **71 files**, no `Cargo.lock` |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438…38be` | `11cd443  made for`, `FITS_PIN_EXIT:0` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8ac…ca4` | `FITS_OTHER_EXIT:1` — 7 items removed at that build; correctly refused |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | tag `native-11cd443-f9f1b58d75ce`, exit 0 (`slice22-launcher-build.log`) |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`) | **PASS** + `EXIT:0` (`rftoolsstorage-e2e/e2e-scannergui.log`) — every earlier phase incl. slices 19/20/21 composition green in the same run |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) |
| selftest | `SELFTEST=tabletcycle` (asserts the first cycled scan saw dirt 32 and charged nothing) | **FAIL** + `EXIT:1` — *"the first cycled scan named '… minecraft:stone 64 (4900/50000 FE)' and charged 100 FE …"* |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` and `check-e2e-logs.py rftoolsstorage --strict` | `logs=75 ok=75` and `logs=11 ok=11`, both exit 0 |
| slice gate | `check-slice.py rftoolsstorage --strict` | `ok rftoolsstorage: pin, ladder, both verdicts, notes`, exit 0 |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `87 passed` via refreshed `sdk-test.log`, R9) |
| recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS |

Scoped `BUILD_LOCAL=1` (local): horizon-mod check/build/fits, launcher build, e2e legs. Unit/clippy ran forwarded to the remote slot with `BUILD_LOCAL` unset.

**0.2.21 — the tablet hotbar cycle (2026-12-12, pin `11cd443`)**

| Step | Command | Result |
|---|---|---|
| Red proof (rules) | `cargo test` with the six cycle rules stubbed to the pre-slice behaviour | **FAILED. 81 passed; 7 failed**, `TEST_EXIT:101` (`tabletcycle-11cd443/slice21-red.log`) |
| Runtime + glue tests | `cargo test` (slot, remote) | **87 passed**, 0 failed (`slice21-test.log`, `sdk-test.log`) |
| Lints | `cargo clippy --all-targets -- -D warnings` (slot, remote) | `CLIPPY_EXIT:0`, 0 warnings (`slice21-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` (`slice21-fmt.log`) |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`) | `TREE_CHECK_EXIT:0` — *"uses 599 items of the API … Made for 11cd443."* (`slice21-tree-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice in one slot run | **135,098 B**, SHA-256 `9c1201d078efe593fe4fc0b79a5a7518a3e7d664ed184f6418182e7be9d38492`, **`cmp`-identical** (`slice21-build.log`); README and manifest edited before the build, gate says `package matches the tree` |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.21 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **135,098 bytes**, `9c1201d0…8492`, `FILE_CHECK_EXIT:0` (`slice21-build.log`) |
| Entries | `unzip -l rftoolsstorage.hmod` | **71 files**, no `Cargo.lock` |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438…38be` | `11cd443  made for`, `FITS_PIN_EXIT:0` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8ac…ca4` | `FITS_OTHER_EXIT:1` — 7 items removed at that build; correctly refused |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, tag `native-11cd443-f9f1b58d75ce`, `LAUNCHER_BUILD_EXIT:0` (`slice21-launcher-build.log`) |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`) | **PASS** + `EXIT:0` (`rftoolsstorage-e2e/e2e-tabletcycle.log`) — cycle refusals parsed, far scans switch stone 64 (4900) → dirt 32 (5900) → wrap stone (4800) → prev dirt (5800), other buffer untouched each time |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) |
| selftest | `SELFTEST=tabletcycle` (asserts the first cycled scan saw dirt 32 and charged nothing) | **FAIL** + `EXIT:1` — *"the first cycled scan named '… minecraft:stone 64 (4900/50000 FE)' and charged 100 FE …"* |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` and `check-e2e-logs.py rftoolsstorage --strict` | `logs=72 ok=72` and `logs=8 ok=8`, both exit 0 |
| slice gate | `check-slice.py rftoolsstorage --strict` | `ok rftoolsstorage: pin, ladder, both verdicts, notes`, exit 0 |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `87 passed` via refreshed `sdk-test.log`, R9) |
| recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS |

**0.2.20 — the tablet's linked-block readback (2026-12-12, pin `11cd443`)**

| Step | Command | Result |
|---|---|---|
| Red proof (rules) | `cargo test` with `tablet_target`/`tablet_stale_line`/`tablet_link_line`/the link patch stubbed to the pre-slice behaviour | **FAILED. 78 passed; 3 failed**, `TEST_EXIT:101` (`tabletlink-11cd443/slice20-red.log`) |
| Runtime + glue tests | `cargo test` (slot, remote) | **81 passed**, 0 failed (`slice20-test.log`, `sdk-test.log`) |
| Lints | `cargo clippy --all-targets -- -D warnings` (slot, remote) | `CLIPPY_EXIT:0`, 0 warnings (`slice20-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`) | `TREE_CHECK_EXIT:0` — *"uses 598 items of the API … Made for 11cd443."* (`slice20-tree-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice in one slot run | **131,532 B**, SHA-256 `106ad5bff9588967fc97208fe0de8253a91bf82ef7e9fb4ad8c1845037ad1d14`, **`cmp`-identical** (`slice20-build.log`); README and manifest edited before the build, gate says `package matches the tree` |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.20 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **131,532 bytes**, `106ad5bf…d14`, `FILE_CHECK_EXIT:0` (`slice20-check.log`) |
| Entries | `unzip -l rftoolsstorage.hmod` | **71 files**, no `Cargo.lock` |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438…38be` | `11cd443  made for`, `FITS_PIN_EXIT:0` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8ac…ca4` | `FITS_OTHER_EXIT:1` — 7 items removed at that build; correctly refused |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, tag `native-11cd443-22724e810f92`, `LAUNCHER_BUILD_EXIT:0` (`slice20-launcher-build.log`; first attempt exit 10 on a concurrent native build's lock, retry green) |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`) | **PASS** + `EXIT:0` (`rftoolsstorage-e2e/e2e-tabletlink.log`) — write refusals/answer parsed, far linked scan buffer 5000 -> 4900, stale refusal with `screen: playing` |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) |
| selftest | `SELFTEST=tabletlink` (asserts the far linked scan saw dirt 32 and charged nothing) | **FAIL** + `EXIT:1` — *"the far linked tablet named '… minecraft:stone 64 (4900/50000 FE)' and charged 100 FE …"* |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=69 ok=69 missing-exit=0 bad-exit=0`, exit 0 |
| slice gate | `check-slice.py rftoolsstorage --strict` | `ok rftoolsstorage: pin, ladder, both verdicts, notes`, exit 0 |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `81 passed`, R9) |
| recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS |

**0.2.19 — the ownerless and target authorization fix (2026-12-11, pin `11cd443`)**

| Step | Command | Result |
|---|---|---|
| Red proof (rules) | `cargo test` with `scanner_open`/`target_open`/`delivery_counts` stubbed to the old behaviour | **FAILED. 72 passed; 3 failed**, `TEST_EXIT:101` (`repin-11cd443/slice19-red.log`) |
| Runtime + glue tests | `cargo test` (slot, remote) | **75 passed**, 0 failed (`slice19-test.log`, `sdk-test.log`) |
| Lints | `cargo clippy --all-targets -- -D warnings` (slot, remote) | `CLIPPY_EXIT:0`, 0 warnings (`slice19-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`) | `TREE_CHECK_EXIT:0` — *"uses 594 items of the API … Made for 11cd443."* (`slice19-tree-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **128,685 B**, SHA-256 `40a927d850cb5c3577c1f0136f6d759f7d643ce4864ab89edd7063169b355706`, **`cmp`-identical** (`slice19-build-1.log`, `slice19-build-2.log`); docs edited before the build, gate says `package matches the tree` |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.19 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **128,685 bytes**, `40a927d8…5706`, `FILE_CHECK_EXIT:0` (`slice19-build-2.log`) |
| Entries | `unzip -l rftoolsstorage.hmod` | **71 files**, no `Cargo.lock` |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438…38be` | `11cd443  made for`, `FITS_PIN_EXIT:0` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8ac…ca4` | `FITS_OTHER_EXIT:1` — items since removed at that build (`MenuScreenEvent.menu`, `profiling::Guard`); correctly refused |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, tag `native-11cd443-877d9165219d`, `LAUNCHER_BUILD_EXIT:0` (`slice19-launcher-build.log`) |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`) | **PASS** + `EXIT:0` (`rftoolsstorage-e2e/e2e-ownerless.log`) — all earlier phases plus the locked-star removal and same-kind out-slot legs |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) |
| selftest | `OWNERLESS_SELFTEST=1` (asserts the locked cell's star could NOT be removed) | **FAIL** + `EXIT:1` — *"routable off answered '… routable 16 102 -7 off' and removed the locked cell's star …"* |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=66 ok=66 missing-exit=0 bad-exit=0`, exit 0 |
| slice gate | `check-slice.py rftoolsstorage --strict` | `ok rftoolsstorage: pin, ladder, both verdicts, notes`, exit 0 |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `75 passed`, R9) |
| recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS |

**0.2.18 — the handheld tablet (2026-11-25, pin `0a875da`)**

| Step | Command | Result |
|---|---|---|
| Red proof (rules) | `cargo test` with the four new rules stubbed | **FAILED. 70 passed; 4 failed**, `TEST_EXIT:101` (`slice18-red.log`) |
| Runtime + glue tests | `cargo test` | **74 passed**, 0 failed (`sdk-test.log`, `slice18-test.log`, `TEST_EXIT:0`) — 62 runtime + 8 glue + 4 new |
| Lints | `cargo clippy --all-targets -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings (`slice18-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` (`slice18-fmt.log`, first check's wrap diffs formatted locally) |
| SDK gate | `cargo horizon-mod check` | `TREE_CHECK_EXIT:0` — *"uses … items of the API … Made for 0a875da."* (`slice18-tree-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **126,777 B**, SHA-256 `1803baae4731657b0df53f0e5739f4af3b8d6353ac6839e3c0d8f665796d427b`, **`cmp`-identical** (`slice18-build-1.log`, `slice18-build-2.log`); docs edited before the build, gate says `package matches the tree` |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.18 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **126,777 bytes**, `1803baae…427b`, `FILE_CHECK_EXIT:0` (`slice18-check.log`) |
| Entries | `unzip -l rftoolsstorage.hmod` | **71 files**, no `Cargo.lock` |
| fits, the pin | `cargo horizon-mod fits … --build 0a875da91…51a` | `0a875da  made for`, `FITS_PIN_EXIT:0` (full SHA) |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8ac…ca4` | `0b14f8a  fits`, `FITS_OTHER_EXIT:0` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, tag `native-0a875da-07587814ddf0` at first build; final build in `slice18-launcher-build.log`, `LAUNCHER_BUILD_EXIT:0` |
| in game | `build-slot.sh run … --step e2e -- … tools/e2e.sh` | **PASS** + `EXIT:0` (`rftoolsstorage-e2e/e2e-tablet.log`) |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) |
| selftest | `TABLET_SELFTEST=1` (asserts the tablet saw dirt 32 and paid nothing) | **FAIL** + `EXIT:1` — *"the tablet named '… minecraft:stone 64 (4900/50000 FE)' and charged 100 FE …"* |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=52  ok=52  missing-exit=0  bad-exit=0`, exit 0 |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `74 passed`, R9) |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS |

**0.2.17 — the six saved recipes (2026-11-24, pin `0a875da`)**

| Step | Command | Result |
|---|---|---|
| Red proof (rules) | `cargo test` with `store_recipe`/`select_recipe`/the three reply lines stubbed | **FAILED. 66 passed; 4 failed**, `TEST_EXIT:101` (`slice17-red.log`); quoted above |
| Runtime + glue tests | `cargo test` | **70 passed**, 0 failed (`sdk-test.log`, `slice17-test.log`, `TEST_EXIT:0`) — 62 runtime + 8 glue |
| Lints | `cargo clippy --all-targets -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings (`slice17-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` (`slice17-fmt.log`; the first check listed wrap diffs, the local `rustfmt` formatted the three files, re-run green) |
| SDK gate | `cargo horizon-mod check` | `TREE_CHECK_EXIT:0` — *"uses 564 items of the API (5 Part kinds, 2 capabilitys, 160 fields or variants, 18 hooks, 53 hook arguments, 2 macros, 175 methods, 29 traits, 120 types). Made for 0a875da."* (`slice17-tree-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **120,267 B**, SHA-256 `1ddb0fe919428f04951bab900899ed3bd51e4377415a9c598091abb194c46bee`, **`cmp`-identical** (`slice17-build-1.log`, `slice17-build-2.log`); README and manifest description edited before the build, gate says `package matches the tree` |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.17 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **120,267 bytes**, `1ddb0fe9…46bee`, `FILE_CHECK_EXIT:0` (`slice17-check.log`) |
| Entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical (`8c0d7d0c767b`) |
| fits, the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da91…51a` | `0a875da  made for`, **FITS_PIN_EXIT:0** (`slice17-fits.log`; full SHA because the GitHub releases API answered 404 for short-name resolution — the full SHA uses the local SDK cache) |
| fits, another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8ac…ca4` | `0b14f8a  fits`, **FITS_OTHER_EXIT:0** (`slice17-fits.log`) |
| launcher build | `ports/tools/launcher-game.sh build rftoolsstorage` (no stale `native-*` tag carried this mod) | `Compiling rftoolsstorage (1 of 1)`, tag `native-0a875da-6c29106fa385`, `LAUNCHER_BUILD_EXIT:0` (`slice17-launcher-build.log`) |
| in game | `build-slot.sh run --job W1-rftoolsstorage --port ports/rftoolsstorage --step e2e -- … tools/e2e.sh` (`CONTROL_GAME=`) | **PASS** + `EXIT:0` (`rftoolsstorage-e2e/e2e-savedrecipe.log`) |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`, `e2e-savedrecipe-control.log`) |
| selftest (this slice) | `SAVEDRECIPE_SELFTEST=1` (asserts the loaded recipe made NO sticks) | **FAIL** + `EXIT:1` — *"sticks 88 -> 92 … so this inverted assertion fails as it must"* (`e2e-savedrecipe-selftest.log`) |
| e2e gate | `python3 ports/tools/check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=49  ok=49  missing-exit=0  bad-exit=0`, exit 0 |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (all checks `ok`, `package matches the tree`, `70 passed`, R9) |
| recipe types | `python3 ports/tools/check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 |
| skills gate | `python3 ports/tools/check-skills.py --notes ports/rftoolsstorage --strict` | PASS |

**0.2.16 — the access fix (2026-11-23, pin `0a875da`)**

| Step | Command | Result |
|---|---|---|
| Red proof (rules) | `cargo test` with `target_open` → `true`, `scanner_open` → the reach rule and `request_charge` ignoring `Delivery` | **FAILED. 62 passed; 3 failed**, `TEST_EXIT:101` (`slice16-red.log`); quoted above |
| Red proof (in game) | the new `ACCESS` phase on the **0.2.15** game (the package this slice replaces) | **FAIL** + `EXIT:1` — *"the scan listed the locked chest's dirt: … minecraft:dirt 32, minecraft:stone 64 …"* (`rftoolsstorage-e2e/e2e-access-red.log`) |
| Runtime + glue tests | `cargo test` | **66 passed**, 0 failed (`sdk-test.log`, `slice16-test.log`) — 58 runtime + 8 glue |
| Lints | `cargo clippy --all-targets -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings (`slice16-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` (`slice16-fmt.log`) |
| SDK gate | `cargo horizon-mod check` | `TREE_CHECK_EXIT:0` — *"RFTools Storage uses 562 items of the API (5 Part kinds, 2 capabilitys, 159 fields or variants, 18 hooks, 53 hook arguments, 2 macros, 174 methods, 29 traits, 120 types). Made for 0a875da."* (`slice16-tree-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **115,966 B**, SHA-256 `68620ecd44b0b2a5422db08185daa6898bb2eeb534dc47fd44ad7656e1427f16`, **`cmp`-identical** (`slice16-build-1.log`, `slice16-build-2.log`); the README and the manifest's description were edited *before* this build, and the gate says `package matches the tree` |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.16 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **115,966 bytes**, `68620ecd…7f16`, `FILE_CHECK_EXIT:0` (`slice16-check.log`) |
| Entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical in tree and package (`d04480ab0847`) |
| fits, the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, **FITS_PIN_EXIT:0** (`slice16-fits.log`) |
| fits, another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, **FITS_OTHER_EXIT:0** (`slice16-fits.log`) — after the local `Driver::Command` variant was renamed to `Caller` (see trap 5) |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, tag `native-0a875da-3034e5efc5e3`, exit 0 (`slice16-launcher-build.log`) |
| in game | `build-slot.sh run --job W1-rftoolsstorage --step e2e -- bash ports/rftoolsstorage/tools/e2e.sh` (`CONTROL_GAME=`) | **PASS** + `EXIT:0` (`rftoolsstorage-e2e/e2e-access.log`) — all 42 earlier legs and the new ACCESS phase |
| control | the same leg on the Nightly **without** the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`, `e2e-access-control.log`) |
| selftest (this slice) | `ACCESS_SELFTEST=1` (asserts the scan DID list the locked chest's dirt) | **FAIL** + `EXIT:1` — *"the scan listed the open chest's stone and NOT the locked chest's 32 dirt …, so this inverted assertion fails as it must"* (`e2e-access-selftest.log`) |
| e2e gate | `python3 ports/tools/check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=46  ok=46  missing-exit=0  bad-exit=0`, exit 0 |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (all checks `ok`, `package matches the tree` and `66 passed` included) |
| recipe types | `python3 ports/tools/check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 |
| skills gate | `python3 ports/tools/check-skills.py --notes ports/rftoolsstorage --strict` | PASS |

**0.2.15 — the crafting grid's pattern and craft-from-storage (2026-11-23, pin `0a875da`)**

| Step | Command | Result |
|---|---|---|
| Red proof | `cargo test` with `craft_sets`/`pattern_needs`/`craft_plan`/the five lines stubbed | **FAILED. 57 passed; 4 failed**, `TEST_EXIT:101` (`slice15-red.log`); quoted above |
| Runtime + glue tests | `cargo test` | **62 passed**, 0 failed (`sdk-test.log`, `slice15-test.log`, `TEST_EXIT:0`) — 55 runtime + 7 glue |
| Lints | `cargo clippy --all-targets -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings (`slice15-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` (`slice15-fmt.log`; the first check listed the wrapped test asserts, formatted, then re-run green) |
| SDK gate | `cargo horizon-mod check` | `TREE_CHECK_EXIT:0` — *"…uses 550 items of the API (5 Part kinds, 2 capabilitys, 154 fields or variants, 18 hooks, 52 hook arguments, 2 macros, 170 methods, 29 traits, 118 types). Made for 0a875da."* (`slice15-tree-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **110,241 B**, SHA-256 `ce7599e3f3c73f1f48b064d81b17427ee3131a25bb4f0679b93991fc1befc4ad`, **`cmp`-identical** (`slice15-build-1.log`, `slice15-build-2.log`); the README and the manifest's description were edited *before* this build, and the gate says `package matches the tree`; a last `rustfmt` pass over `missing_line` changed only its layout, so the delivered file is the rebuild from the formatted tree, with the ladder and all three legs re-run on it |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.15 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **110,241 bytes**, `ce7599e3…c4ad`, `FILE_CHECK_EXIT:0` (`slice15-check.log`) |
| Entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical in tree and package (`8fae404dd866`) |
| fits, the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, **FITS_PIN_EXIT:0** (`slice15-fits.log`) |
| fits, another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, **FITS_OTHER_EXIT:0** (`slice15-fits.log`) |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` (no stale `native-*` tag carried this mod) | `Compiling rftoolsstorage (1 of 1)`, tag `native-0a875da-c98622f9c9b7`, **LAUNCHER_BUILD_EXIT:0** (`slice15-launcher-build.log`) |
| in game | `build-slot.sh run --job W1-rftoolsstorage --step e2e -- bash ports/rftoolsstorage/tools/e2e.sh` (`CONTROL_GAME=`) | **PASS** + `EXIT:0` (`rftoolsstorage-e2e/e2e-crafting.log`) |
| control | the same leg on the Nightly **without** the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`, `e2e-crafting-control.log`) |
| selftest (this slice) | `CRAFT_SELFTEST=1` (asserts the craft DID make the sticks) | **FAIL** + `EXIT:1` — *"the craft made 4 minecraft:stick from the planks in the pattern's cells 1 and 4 (sticks 0 -> 4) and the storage fell to 6 planks, so this inverted assertion fails as it must"* (`e2e-crafting-selftest.log`) |
| e2e gate | `python3 ports/tools/check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=42  ok=42  missing-exit=0  bad-exit=0`, exit 0 |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (all nine checks `ok`, `package matches the tree` included) |
| recipe types | `python3 ports/tools/check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 |
| skills gate | `python3 ports/tools/check-skills.py --notes ports/rftoolsstorage --strict` | PASS |

**0.2.14 — the list's row contents view (2026-11-23, pin `0a875da`)**

| Step | Command | Result |
|---|---|---|
| Red proof | `cargo test` with `in_scan_box`/`contents_row` false and `contents_line`/`contents_refused_line` empty | **FAILED. 54 passed; 3 failed**, `TEST_EXIT:101` (`slice14-red.log`); quoted above |
| Runtime + glue tests | `cargo test` | **57 passed**, 0 failed (`sdk-test.log`, `slice14-test.log`, `TEST_EXIT:0`) — 51 runtime + 6 glue |
| Lints | `cargo clippy --all-targets -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings (`slice14-clippy.log`; the first run flagged `cloned_ref_to_slice_refs` in the new test, fixed with `std::slice::from_ref`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` (`slice14-fmt.log`; the first check listed the wrapped `contents_readout` match arm, formatted, then re-run green) |
| SDK gate | `cargo horizon-mod check` | `TREE_CHECK_EXIT:0` — *"…uses 540 items of the API (5 Part kinds, 2 capabilitys, 149 fields or variants, 18 hooks, 52 hook arguments, 2 macros, 168 methods, 29 traits, 115 types). Made for 0a875da."* (`slice14-tree-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **101,409 B**, SHA-256 `4fde9c1eff9f97aea14f1324981d3c872e1b8d41d2155117dbe8d8bf22b53463`, **`cmp`-identical** (`slice14-build-1.log`, `slice14-build-2.log`); the first delivered build (101,395 B, sha `8d839714…bb90`) was superseded when this README's "What is not ported" line was corrected after it — `verify-sdk-package` caught that as `differs: README.md`, and the delivered file is the rebuild from the final tree |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.14 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **101,409 bytes**, `4fde9c1e…3463`, `FILE_CHECK_EXIT:0` (`slice14-check.log`) |
| Entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical in tree and package (`2badcc21abb7`) |
| Fits the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, `FITS_PIN_EXIT:0` (`slice14-fits.log`) |
| Fits another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, `FITS_OTHER_EXIT:0` (`slice14-fits.log`) |
| Launcher build | `BUILD_LOCAL=1 launcher-game.sh build rftoolsstorage` (the two stale `native-*` tags carrying 0.2.13 removed first) | `Compiling rftoolsstorage (1 of 1)`, tag `native-0a875da-3123db72eda1`, `LAUNCHER_BUILD_EXIT:0` (`slice14-launcher-build.log`) |
| In game | `build-slot.sh run --step e2e -- bash ports/rftoolsstorage/tools/e2e.sh` (`CONTROL_GAME=`) | **PASS** + `EXIT:0` (`e2e-contents.log`) |
| Control | the same rig on the Nightly without the package | **FAIL** + `EXIT:1` (`e2e-contents-control.log`) |
| Selftest | `CONTENTS_SELFTEST=1` (the row view of B must not have listed 128) | **FAIL** + `EXIT:1` (`e2e-contents-selftest.log`) |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=39  ok=39  missing-exit=0  bad-exit=0`, exit 0 |
| Package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 |
| Recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 |
| Skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | `Skills line present`, PASS |

**0.2.13 — the scanner's export choice (2026-11-23, pin `0a875da`)**

| Step | Command | Result |
|---|---|---|
| Red proof | `cargo test` with `word`/`from_word`/`export_line`/`selection_line` stubbed, `saved` false, `from_saved` always `First` and `export_route` always `Walk` | **FAILED. 50 passed; 3 failed**, `TEST_EXIT:101` (`slice13-red.log`); quoted above |
| Runtime + glue tests | `cargo test` | **54 passed**, 0 failed (`sdk-test.log`, `slice13-test.log`, `TEST_EXIT:0`) — 48 runtime + 6 glue |
| Lints | `cargo clippy --all-targets -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings (`slice13-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` (`slice13-fmt.log`; the first check listed the import wrapping and one join, formatted, then re-run green) |
| SDK gate | `cargo horizon-mod check` | `TREE_CHECK_EXIT:0` — *"…uses 540 items of the API (5 Part kinds, 2 capabilitys, 149 fields or variants, 18 hooks, 52 hook arguments, 2 macros, 168 methods, 29 traits, 115 types). Made for 0a875da."* (`slice13-tree-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **98,817 B**, SHA-256 `f89f5974f411cf012a7c5a28242185e630bd6c9ffa726939863ceb1197baeb83`, **`cmp`-identical** (`slice13-build-1.log`, `slice13-build-2.log`); the packed README's 0.2.10 text was corrected after the first green leg, and `slice13-readme-delta.log` proves that rebuild changed **only** `README.md` (every `src/` entry and every other file byte-identical), after which all three game legs were re-run on the delivered file |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.13 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **98,817 bytes**, `f89f5974…eb83`, `FILE_CHECK_EXIT:0` (`slice13-check.log`) |
| Entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical in tree and package (`9af88f59eccb`) |
| Fits the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, `FITS_PIN_EXIT:0` (`slice13-fits.log`) |
| Fits another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, `FITS_OTHER_EXIT:0` (`slice13-fits.log`) |
| Launcher build | `BUILD_LOCAL=1 launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, build tag `native-0a875da-f1a40e1d7361`, `LAUNCHER_BUILD_EXIT:0` (`slice13-launcher-build.log`) |
| In game | `build-slot.sh run --step e2e -- bash ports/rftoolsstorage/tools/e2e.sh` (`CONTROL_GAME=`) | **PASS** + `EXIT:0` (`e2e-export.log`) |
| Control | the same rig on the Nightly without the package | **FAIL** + `EXIT:1` (`e2e-export-control.log`) |
| Selftest | `EXPORT_SELFTEST=1` (the selected chest must not have taken the stack) | **FAIL** + `EXIT:1` (`e2e-export-selftest.log`) |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=36  ok=36  missing-exit=0  bad-exit=0`, exit 0 |
| Package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 |
| Skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | `Skills line present`, PASS |

**0.2.12 — the scanner's routable star list (2026-11-23, pin `0a875da`)**

| Step | Command | Result |
|---|---|---|
| Red proof | `cargo test` with `is_routable`/`star`/`routable_line` stubbed and `routing_target` ignoring the star | **FAILED. 46 passed; 3 failed**, `TEST_EXIT:101` (`slice12-red.log`); quoted above |
| Runtime + glue tests | `cargo test` | **50 passed**, 0 failed (`sdk-test.log`, `slice12-test.log`, `TEST_EXIT:0`) — 45 runtime + 5 glue |
| Lints | `cargo clippy --all-targets -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings (`sdk-clippy.log`, `slice12-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` (`slice12-fmt.log`; the first check listed two wrapping diffs, fixed with `rustfmt` on the three files, then re-run green) |
| SDK gate | `cargo horizon-mod check` | `TREE_CHECK_EXIT:0` — *"…uses 540 items of the API (5 Part kinds, 2 capabilitys, 149 fields or variants, 18 hooks, 52 hook arguments, 2 macros, 168 methods, 29 traits, 115 types). Made for 0a875da."* (`slice12-tree-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **95,274 B**, SHA-256 `d194c73b31d2d3e2b3bf60e9ed3b727a2feac90e26ff33cf2234fbd3df47991b`, **`cmp`-identical** (`slice12-build-1.log`, `slice12-build-2.log`) |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.12 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **95,274 bytes**, `d194c73b…991b`, `FILE_CHECK_EXIT:0` (`slice12-check.log`) |
| Entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical in tree and package (`7522c53c…a7c`) |
| Fits the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, `FITS_PIN_EXIT:0` (`slice12-fits.log`) |
| Fits another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, `FITS_OTHER_EXIT:0` (`slice12-fits.log`) |
| Launcher build | `BUILD_LOCAL=1 launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, build tag `native-0a875da-d4df6925a64a`, `LAUNCHER_BUILD_EXIT:0` (`slice12-launcher-build.log`) |
| In game | `build-slot.sh run --step e2e -- bash ports/rftoolsstorage/tools/e2e.sh` (`CONTROL_GAME=`) | **PASS** + `EXIT:0` (`e2e-routable.log`) |
| Control | the same rig on the Nightly without the package | **FAIL** + `EXIT:1` (`e2e-routable-control.log`) |
| Selftest | `ROUTABLE_SELFTEST=1` (the un-starred chest must not have taken the stack) | **FAIL** + `EXIT:1` (`e2e-routable-selftest.log`) |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=32  ok=32  missing-exit=0  bad-exit=0`, exit 0 |
| Package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 |
| Skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | `Skills line present`, PASS |

**0.2.11 — the scanner list's sort choice (2026-11-23, pin `0a875da`)**

| Step | Command | Result |
|---|---|---|
| Red proof | `cargo test` with `description`/`serialized_name`/`from_description`/`from_saved`/`available`/`sort_found` stubbed | **FAILED. 42 passed; 4 failed**, `TEST_EXIT:101` (`slice11-red.log`); quoted above |
| Runtime + glue tests | `cargo test` | **46 passed**, 0 failed (`sdk-test.log`, `slice11-test.log`, `TEST_EXIT:0`) — 42 runtime + 4 glue |
| Lints | `cargo clippy --all-targets -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings (`sdk-clippy.log`, `slice11-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` (`slice11-fmt.log`) |
| SDK gate | `cargo horizon-mod check` | `TREE_CHECK_EXIT:0` — *"…uses 537 items of the API (5 Part kinds, 2 capabilitys, 147 fields or variants, 18 hooks, 52 hook arguments, 2 macros, 167 methods, 29 traits, 115 types). Made for 0a875da."* (`slice11-tree-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **91,952 B**, SHA-256 `7820eeccb3d40fba47ef72041bce5c39a216d700dd1cd43756c10af7ba4979a8`, **`cmp`-identical** (`slice11-build-1.log`, `slice11-build-2.log`) |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.11 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **91,952 bytes**, `7820eecc…79a8`, `FILE_CHECK_EXIT:0` (`sdk-check.log`, `slice11-check.log`) |
| Entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical in tree and package (`2417ab53a2fb`) |
| Fits the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, `FITS_PIN_EXIT:0` (`sdk-fits.log`, `slice11-fits.log`) |
| Fits another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, `FITS_OTHER_EXIT:0` (`sdk-fits.log`, `slice11-fits.log`) |
| Launcher build | `BUILD_LOCAL=1 launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, build tag `native-0a875da-a6e0d2c73be2`, `LAUNCHER_BUILD_EXIT:0` (`slice11-launcher-build.log`) |
| In game | `build-slot.sh run --step e2e -- bash ports/rftoolsstorage/tools/e2e.sh` (`CONTROL_GAME=`) | **PASS** + `EXIT:0` (`e2e-sort.log`) |
| Control | the same rig on the Nightly without the package | **FAIL** + `EXIT:1` (`e2e-sort-control.log`) |
| Selftest | `SORT_SELFTEST=1` (the `Amount-` reply must not start with stone) | **FAIL** + `EXIT:1` (`e2e-sort-selftest.log`) |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=28  ok=28  missing-exit=0  bad-exit=0`, exit 0 |
| Package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 |
| Skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | `Skills line present`, PASS |

**0.2.10 — the scan's search filter (2026-11-23, pin `0a875da`)**

| Step | Command | Result |
|---|---|---|
| Red proof | `cargo test` with `matches_search`/`search_namespace`/`search_name` stubbed | **FAILED. 39 passed; 4 failed**, `TEST_EXIT:101` (`slice10-red.log`); quoted above |
| Runtime + glue tests | `cargo test` | **43 passed**, 0 failed (`sdk-test.log`, `slice10-test.log`, `TEST_EXIT:0`) — 39 runtime + 4 glue |
| Lints | `cargo clippy --all-targets -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings (`sdk-clippy.log`, `slice10-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` (`slice10-fmt.log`) |
| SDK gate | `cargo horizon-mod check` | `TREE_CHECK_EXIT:0` — *"…uses 537 items of the API (5 Part kinds, 2 capabilitys, 147 fields or variants, 18 hooks, 52 hook arguments, 2 macros, 167 methods, 29 traits, 115 types). Made for 0a875da."* (`slice10-tree-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **88,702 B**, SHA-256 `1aadf54d967054073d7b0898e1c6b60005829440d54105bb69296543d494f868`, **`cmp`-identical** (`slice10-build-1.log`, `slice10-build-2.log`) |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.10 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **88,702 bytes**, `1aadf54d…f868`, `FILE_CHECK_EXIT:0` (`sdk-check.log`, `slice10-check.log`) |
| Entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical in tree and package (`be8bc239…20a3`) (`sdk-sha256.txt`) |
| Fits the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, `FITS_PIN_EXIT:0` (sha `1aadf54d…f868` in the log) (`sdk-fits.log`, `slice10-fits.log`) |
| Fits another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, `FITS_OTHER_EXIT:0` (`sdk-fits.log`, `slice10-fits.log`) |
| Launcher build | `BUILD_LOCAL=1 launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, build tag `native-0a875da-7094a7593c52`, `LAUNCHER_BUILD_EXIT:0` (`slice10-launcher-build.log`) |
| In game | `build-slot.sh run --step e2e -- bash ports/rftoolsstorage/tools/e2e.sh` (`CONTROL_GAME=`) | **PASS** + `EXIT:0` (`e2e-scanfilter.log`) |
| Control | the same rig on the Nightly without the package | **FAIL** + `EXIT:1` (`e2e-scanfilter-control.log`) |
| Selftest | `SCAN_SELFTEST=1` (the `dirt` query must not have listed the stone) | **FAIL** + `EXIT:1` (`e2e-scanfilter-selftest.log`) |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=25  ok=25`, exit 0 |
| Package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 |
| Skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | `Skills line present`, PASS |

**0.2.9 — the scanner's insert-from-screen path (2026-11-22, pin `0a875da`)**

| Step | Command | Result |
|---|---|---|
| Red proof | `cargo test` with `insert_price`/`insert_amount`/`insert_charge` and the four lines stubbed | **FAILED. 37 passed; 2 failed**, `TEST_EXIT:101` (`slice9-red.log`); quoted above |
| Runtime + glue tests | `cargo test` | **39 passed**, 0 failed (`sdk-test.log`, `slice9-test.log`, `TEST_EXIT:0`) — 35 runtime + 4 glue |
| Lints | `cargo clippy --all-targets -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings (`sdk-clippy.log`, `slice9-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` (`slice9-fmt.log`) |
| SDK gate | `cargo horizon-mod check` | `TREE_CHECK_EXIT:0` — *"…uses 533 items of the API (5 Part kinds, 2 capabilitys, 147 fields or variants, 18 hooks, 52 hook arguments, 2 macros, 163 methods, 29 traits, 115 types). Made for 0a875da."* (`slice9-tree-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **86,850 B**, SHA-256 `f6db89ae783957109af86c926f3a8db592401b77f39cce7eed5a2763189e46ef`, **`cmp`-identical** (`slice9-build-1.log`, `slice9-build-2.log`) |
| Package, reproduced | a third build of the delivered tree, `cmp` against the delivered file (2026-11-23) | same **86,850 B** / SHA-256 `f6db89ae…46ef`, `CMP:identical` (`slice9-rebuild-cmp.log`) |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.9 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **86,850 bytes**, `f6db89ae…46ef`, `FILE_CHECK_EXIT:0` (`sdk-check.log`, `slice9-check.log`) |
| Entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical in tree and package (`sdk-sha256.txt`) |
| Fits the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, `FITS_EXIT:0` (sha `f6db89ae…46ef` in the log) (`sdk-fits.log`, `slice9-fits.log`) |
| Fits another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, `FITS_EXIT:0` (`sdk-fits.log`, `slice9-fits.log`) |
| Launcher build | `BUILD_LOCAL=1 launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, build tag `native-0a875da-aa79a9d1a5ef` (the log's tag; an earlier build of the same sources reported `dec52470e705`), `LAUNCHER_BUILD_EXIT:0` (`slice9-launcher-build.log`) |
| In game | `build-slot.sh run --step e2e -- bash ports/rftoolsstorage/tools/e2e.sh` (`CONTROL_GAME=`) | **PASS** + `EXIT:0` (`e2e-insert.log`) |
| Control | the same rig on the Nightly without the package | **FAIL** + `EXIT:1` (`e2e-insert-control.log`) |
| Selftest | `INSERT_SELFTEST=1` (the insert must not have moved the stone) | **FAIL** + `EXIT:1` (`e2e-insert-selftest.log`) |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=22  ok=22`, exit 0 |
| Package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 |
| Skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | `Skills line present`, PASS |

**0.2.8 — the scanner's give-from-screen path (2026-11-22, pin `0a875da`)**

| Step | Command | Result |
|---|---|---|
| Red proof | `cargo test` with `give_price`/`give_amount`/the two lines stubbed | **FAILED. 35 passed; 2 failed**, `TEST_EXIT:101` (`slice8-red.log`); quoted above |
| Runtime + glue tests | `cargo test` | **37 passed**, 0 failed (`sdk-test.log`, `slice8-test.log`, `TEST_EXIT:0`) |
| Lints | `cargo clippy --all-targets -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings (`sdk-clippy.log`, `slice8-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` (`slice8-fmt.log`) |
| SDK gate | `cargo horizon-mod check` | `TREE_CHECK_EXIT:0` — *"…uses 531 items of the API (5 Part kinds, 2 capabilitys, 146 fields or variants, 18 hooks, 52 hook arguments, 2 macros, 162 methods, 29 traits, 115 types). Made for 0a875da."* (`slice8-tree-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **83,938 B**, SHA-256 `150e9784930d2ce7e5ee010219587338bee217b188f37d77ec63e4a6da4ddec8`, **`cmp`-identical** (`slice8-build-1.log`, `slice8-build-2.log`) |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.8 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **83,938 bytes**, `150e9784…ddec8`, `CHECK_EXIT:0` (`sdk-check.log`, `slice8-check.log`) |
| Entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical in tree and package (`2bf370d9a5a9`) (`sdk-sha256.txt`) |
| Fits the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, `FITS_PIN_EXIT:0` (`sdk-fits.log`, `slice8-fits.log`) |
| Fits another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, `FITS_OTHER_EXIT:0` (`sdk-fits.log`, `slice8-fits.log`) |
| Launcher build | `BUILD_LOCAL=1 launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, build tag `native-0a875da-6ba7644ca185`, `LAUNCHER_BUILD_EXIT:0` (`slice8-launcher-build.log`) |
| In game | `build-slot.sh run --step e2e -- bash ports/rftoolsstorage/tools/e2e.sh` | **PASS** + `EXIT:0` (`e2e-give.log`) |
| Control | the same rig on the Nightly without the package | **FAIL** + `EXIT:1` (`e2e-give-control.log`) |
| Selftest | `GIVE_SELFTEST=1` (the give must not have handed the stone over) | **FAIL** + `EXIT:1` (`e2e-give-selftest.log`) |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=19 ok=19`, exit 0 |
| Package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 |
| Skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | `Skills line present`, PASS |

**0.2.6 — the scanner's item slots and its inject tick (2026-11-22, pin `0a875da`)**

| Step | Command | Result |
|---|---|---|
| Red proof | `cargo test` with `inject_plan`/`injectable_at` stubbed | **FAILED. 29 passed; 2 failed**, `TEST_EXIT:101` (`slice6-red.log`); quoted above |
| Runtime + glue tests | `cargo test` | **32 passed**, 0 failed (`sdk-test.log`, `TEST_EXIT:0`) |
| Lints | `cargo clippy --all-targets -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings (`sdk-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` (`sdk-test.log`) |
| SDK gate | `cargo horizon-mod check` | EXIT 0 — *"…uses 524 items of the API (… 18 hooks …). Made for 0a875da."* (`sdk-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **78,799 B**, SHA-256 `5a034f0ac023bb31dd107c98c439943842a8a722a6f94d9917006df43156996b`, **`cmp`-identical**; 67 entries, no `Cargo.lock` (`slice6-build.log`, `sdk-check.log`) |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.6 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **78,799 B**, `5a034f0a…996b`, `FILE_CHECK_EXIT:0` (`sdk-check.log`) |
| Fits the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da91dbb…` | `0a875da  made for`, `FITS_PIN_EXIT:0`, sha `5a034f0a…996b` (`sdk-fits.log`) |
| Fits another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8acfd…` | `0b14f8a  fits`, `FITS_OTHER_EXIT:0`, sha `5a034f0a…996b` (`sdk-fits.log`) |
| Launcher build | `launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, EXIT 0 (`slice6-launcher-build.log`) |
| In game | `build-slot.sh run --step e2e -- bash ports/rftoolsstorage/tools/e2e.sh` | **PASS** + `EXIT:0` (`e2e-inject.log`) |
| Control | the same rig on the Nightly without the package | **FAIL** + `EXIT:1` (`e2e-inject-control.log`) |
| Counterfactual | a vanilla barrel where the scanner would be | **PASS** + `EXIT:0` (`e2e-inject-counterfactual.log`) |
| Selftest | `SELFTEST=1` (asserts the tick did not move the stone) | **FAIL** + `EXIT:1` (`e2e-inject-selftest.log`) |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=12 ok=12`, exit 0 |
| Package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 |
| Skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | `Skills line present`, PASS |

**0.2.5 — the storage scanner (2026-11-21, pin `0a875da`)**

| Step | Command | Result |
|---|---|---|
| Red proof | `cargo test` with the scanner's new rules stubbed | **FAILED. 24 passed; 5 failed**, `TEST_EXIT:101` (`slice5-red.log`); quoted above |
| Runtime + glue tests | `cargo test` | **29 passed**, 0 failed (`sdk-test.log`, `TEST_EXIT:0`) |
| Lints | `cargo clippy --all-targets -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings (`sdk-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` (`sdk-test.log`) |
| SDK gate | `cargo horizon-mod check` | EXIT 0 — *"…uses 498 items of the API (… 16 hooks …). Made for 0a875da."* (`sdk-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **74,447 B**, SHA-256 `48a86037…6776`, **`cmp`-identical**; 67 entries, no `Cargo.lock` (`sdk-build.log`, `sdk-sha256.txt`) |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.5 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **74,447 B**, `48a86037…6776`, EXIT 0 (`sdk-fits.log`) |
| Fits the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da91dbb…` | `0a875da  made for`, EXIT 0, sha `48a86037…6776` (`sdk-fits.log`) |
| Fits another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8acfd…` | `0b14f8a  fits`, EXIT 0, sha `48a86037…6776` (`sdk-fits.log`) |
| In game | `build-slot.sh run --step e2e -- bash tools/e2e.sh` | **PASS** + `EXIT:0` (`e2e-scanner.log`) |
| Control | the same rig on the Nightly without the package | **FAIL** + `EXIT:1` (`e2e-scanner-control.log`) |
| Counterfactual | a vanilla barrel where the scanner would be | **PASS** + `EXIT:0` (`e2e-scanner-counterfactual.log`) |
| Selftest | `SELFTEST=1` (asserts the scan did not find the stone) | **FAIL** + `EXIT:1` (`e2e-scanner-selftest.log`) |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=8 ok=8`, exit 0 |
| Package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 |
| Skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | `Skills line present`, PASS |

**0.2.4 — the contents travel on the item (2026-11-21, pin `0a875da`)**

| Step | Command | Result |
|---|---|---|
| Red proof | `cargo test` with `carried_slot_in`/`restored_count` stubbed | **FAILED. 21 passed; 1 failed**, `TEST_EXIT:101` (`slice4-red.log`); quoted above |
| Runtime + glue tests | `cargo test` | **24 passed**, 0 failed (`sdk-test.log`, `TEST_EXIT:0`) |
| Lints | `cargo clippy --all-targets -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings (`sdk-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` (`sdk-test.log`) |
| SDK gate | `cargo horizon-mod check` | EXIT 0 — *"…uses 458 items of the API (… 16 hooks …). Made for 0a875da."* (`sdk-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **64,513 B**, SHA-256 `a2d6add4…d90d60`, **`cmp`-identical**; 58 entries, no `Cargo.lock` (`sdk-build.log`, `sdk-sha256.txt`) |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.4 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **64,513 B**, `a2d6add4…d90d60`, EXIT 0 (`sdk-check.log`) |
| Fits the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da91dbb…` (same build as `0a875da`) | `0a875da  made for`, EXIT 0, sha `a2d6add4…d90d60` (`sdk-fits.log`) |
| Fits another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8acfd…` (same build as `0b14f8a`) | `0b14f8a  fits`, EXIT 0, sha `a2d6add4…d90d60` (`sdk-fits.log`) |
| In game | `build-slot.sh run --step e2e -- bash tools/e2e.sh` | **PASS** + `EXIT:0` (`e2e-carried.log`) |
| Control | the same rig on the Nightly without the package | **FAIL** + `EXIT:1` (`e2e-carried-control.log`) |
| Counterfactual | a vanilla barrel in the same rig | **PASS** + `EXIT:0` (`e2e-carried-counterfactual.log`) |
| Selftest | `SELFTEST=1` (asserts the break spilled the contents) | **FAIL** + `EXIT:1` (`e2e-carried-selftest.log`) |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=4 ok=4`, exit 0 |
| Package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 |
| Skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | `Skills line present`, PASS |

**0.2.3 — the card slot (2026-11-21, pin `0a875da`)**

| Step | Command | Result |
|---|---|---|
| Red proof | `cargo test` with `slot_accepts`/`card_accepts` stubbed | **3 failed**, 18 passed (`slice3-red.log`, `TEST_EXIT:101`); the detach/hide rules' own red is `slice3-red-first-design.log` (`5 failed`, `TEST_EXIT:101`); both quoted above |
| Runtime + glue tests | `cargo test` | **21 passed**, 0 failed (`sdk-test.log`, `TEST_EXIT:0`) |
| Lints | `cargo clippy --all-targets -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings (`sdk-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` (`sdk-test.log`) |
| SDK gate | `cargo horizon-mod check` | EXIT 0 — *"…uses 395 items of the API (… 13 hooks …). Made for 0a875da."* (`sdk-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **57,648 B**, SHA-256 `7e070957…2f3f`, **`cmp`-identical**; 58 entries, no `Cargo.lock` (`sdk-sha256.txt`) |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.3 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **57,648 B**, `7e070957…2f3f`, EXIT 0 (`sdk-check.log`) |
| Fits the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, EXIT 0 (`sdk-check.log`) |
| Fits another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, EXIT 0 (`sdk-check.log`) |
| In game | `build-slot.sh run --step e2e -- bash tools/e2e.sh` | **PASS** + `EXIT:0` (`e2e-cardslot.log`); control `EXIT:0`, counterfactual `EXIT:0`, `SELFTEST=1` **FAIL** + `EXIT:1`, `NEGATIVE=1` **FAIL** + `EXIT:1` (`e2e-cardslot-*.log`) |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=11 ok=11`, exit 0 |
| Package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 |
| Skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | `Skills line present`, PASS |

**0.2.2 — the menu (2026-11-21, pin `0a875da`)**

| Step | Command | Result |
|---|---|---|
| Red proof | `cargo test` with the two new rules stubbed | **2 failed**, 15 passed (`slice2-red.log`, `TEST_EXIT:101`); evidence quoted above |
| Runtime + glue tests | `cargo test` | **17 passed**, 0 failed (`sdk-test.log`, `TEST_EXIT:0`) |
| Lints | `cargo clippy --all-targets -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings (`sdk-test.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` |
| SDK gate | `cargo horizon-mod check` | EXIT 0 — *"…uses 372 items of the API (… 12 hooks …). Made for 0a875da."* (`sdk-check.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | 53,878 B, SHA-256 `fd5d7213…fc82`, **`cmp`-identical**; 58 entries, no `Cargo.lock` (`sdk-sha256.txt`) |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.2 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, EXIT 0 (`sdk-check.log`) |
| Fits the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, EXIT 0 (`sdk-check.log`) |
| Fits another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, EXIT 0 (`sdk-check.log`) |
| In game | `build-slot.sh run --step e2e -- bash tools/e2e.sh` | **PASS** + `EXIT:0`, `e2e-menu.log`; control `EXIT:0`, counterfactual `EXIT:0`, `SELFTEST=1` **FAIL** + `EXIT:1` (`e2e-menu-*.log`) |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=6 ok=6`, exit 0 |
| Skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | `Skills line present`, PASS |

**0.2.0 — the SDK package (2026-11-18)**

| Step | Command | Result |
|---|---|---|
| Runtime + glue tests | `cargo test` | **14 passed**, 0 failed (`evidence/rftoolsstorage/sdk-test.log`, `TEST_EXIT:0`) |
| Lints | `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings (`sdk-clippy.log`) |
| Formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | clean (`sdk-fmt.log`) |
| SDK gate | `cargo horizon-mod check` | EXIT 0 — *"RFTools Storage uses 244 items of the API (… 6 hooks …). Made for 0b14f8a."* (`sdk-check.log`) |
| Package | `cargo horizon-mod build` | `target/horizon-mod/rftoolsstorage.hmod`, EXIT 0; a second build byte-identical (`sdk-build.log`) |
| Package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.0 (native-mod, format native-1/0b14f8a/e59da90, for 26.3)`, **45,351 B**, SHA-256 `d3f57e1e…e1de`, EXIT 0 (`sdk-file-check.log`) |
| What it uses | `cargo horizon-mod check rftoolsstorage.hmod --uses` | 244 entries (`sdk-uses.json`), EXIT 0 |
| Fits the pinned build | `cargo horizon-mod fits rftoolsstorage.hmod --build nightly` | *"0b14f8a made for"*, EXIT 0 (`sdk-fits.log`) |
| `runtime.rs` untouched (0.2.0 only) | `unzip -p rftoolsstorage.hmod src/runtime.rs \| sha256sum` | `01691fc1…8615f4` = the retired file, byte for byte (`sdk-sha256.txt`, before the review fixes) |
| Symbols line | `python3 ports/tools/check-skills.py --notes ports/rftoolsstorage` | `Skills line present`, **SKILLS GATE: PASS** (`--strict` exit 0) |

**0.1.0 — the retired `.hnmod` (behaviour evidence, still valid)**

The logs `ports/_shared/evidence/rftoolsstorage/e2e*.log` and `ladder-*.log` are
the 0.1.0 run's: the staged ladder and the embedded/control legs that produced
them are retired with the format (the script's `EMBEDDED`/`CONTROL` legs are
gone). The 0.2.0 `tools/e2e.sh` keeps the same scenario, counterfactual and
selftest, and waits for a launcher-built game.

| Step | Result |
|---|---|
| `cargo test --offline` (runtime) | **13 passed**, 0 failed |
| `cargo clippy --all-targets --offline -- -D warnings` | clean, **0 warnings** |
| `cargo fmt --check` | pass |
| `horizon.py stage` | `staging_seconds` ~100 s, sha-verified pin |
| `horizon.py check` | `cargo_exit 0`, **0 warnings** in `target/horizon-check.log` |
| `horizon.py test` (embedded) | **17 passed**, 0 failed (`1240 filtered out`) |
| `horizon.py build` (fast) | `cargo_exit 0` |
| content `.hmod` | `content/rftoolsstorage.hmod` **20,762 B**, SHA-256 `51cfef738e560ca955f8e6f7c38ecee7b7dc53c85957d6042638a8ef7292f274`, 49 entries, `no code: content only` |
| the deliverable `.hnmod` | `rftoolsstorage.hnmod` **29,549 B**, SHA-256 `8c43840a410d5f2d0f75f734ccd7ddbc0826f7082f53f1e1b435301a411e8d82`, **14 entries**, carrying `mixins/rftoolsstorage/data/rftoolsstorage-content.hmod` (the 20,762 B `.hmod`) plus `LICENSE` and `LICENSE-NOTICE.md` |
| e2e default | **PASS**, `EXIT:0` (`e2e.log`) |
| e2e embedded (no `--dev-mod`) | **PASS**, `EXIT:0`, the written content byte-identical (`e2e-embedded.log`) |
| e2e control (unusable `.horizon-cache`) | **PASS**, `EXIT:0`: no storage item, the block id unknown (`e2e-control.log`) |
| e2e counterfactual (vanilla barrel) | **PASS**, `EXIT:0`: the same click stores nothing (`e2e-counterfactual.log`) |
| `SELFTEST=1` | **FAIL** + `EXIT:1`: the capacity assertion is alive (`e2e-selftest.log`) |
| `check-e2e-logs.py rftoolsstorage --strict` | exit 0, 5/5 logs |

## Review fixes (2026-11-18)

`var/review-all/1201-rftoolsstorage.md` (the held PR), the one finding fixed; version **0.2.1**
(46,987 B, sha256 `32f0505ef59a5eb1aa476578430a024bb02e9913edca853cf342bd5d9320a0f6`).

- **Foreign-container wipe through `/rftoolsstorage lock` (src/support.rs:532, :555, :265).**
  The command took a mutable handle to any addressed block entity; a foreign container decoded as
  an empty storage, `toggle_lock` returned false, and the write-back still cleared its slots.
  Three changes: `mutate_checked` refuses a position that is not this mod's modular storage
  *before* reading a mutable handle (`is_storage`), the lock commits only when `toggle_lock`
  actually returned true (`Option`-returning change — a failed mutation writes nothing), and both
  `lock` and `info` are gated to an operator or a player in the same level within 8 blocks.
  Pure rule: `runtime::may_inspect`, pinned by
  `a_readout_or_lock_needs_an_operator_reach_or_the_same_level`.
- **Launcher build needed one dependency change.** The package depended on a second path crate
  (`horizon-core`, for `JavaString`); `launcher-game.sh run` failed with
  `error: No such file or directory (os error 2)` because the launcher resolves the API's own SDK
  only. Saved-compound keys are now read through `Compound::iter` (`support::field`) and written
  with `KEY.into()`, and `Cargo.toml` depends on `horizon-mod-api` alone. The in-game leg then
  built and passed.
- `runtime.rs` gained the reach rule and its test (16 tests total); it is no longer byte-identical
  to the retired bundle.

Ladder: `cargo test` 15 passed (the runtime's 14 plus the added reach test); `cargo clippy
--all-targets -- -D warnings` exit 0; `cargo fmt --check`
clean; `cargo horizon-mod build` twice byte-identical; `check` and `fits` exit 0. In-game:
`launcher-game.sh run rftoolsstorage` → `PASS` + `EXIT:0`
(`ports/_shared/evidence/rftoolsstorage-e2e/e2e-launcher.log`); `GAME=$CONTROL_GAME` → `FAIL`
(`cannot give rftoolsstorage:modular_storage`) + `EXIT:1`.
