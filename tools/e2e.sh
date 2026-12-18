#!/usr/bin/env bash
# In-game check for RFTools Storage slice 5: the **storage scanner**.
#
# Default run (offscreen renderer, creative launch):
#   1. `rftoolsstorage:storage_scanner` places, reads back with its `facing`;
#   2. a fresh scanner has **no power**: `/rftoolsstorage scan <pos>` answers
#      `no power (0/50000 FE)` and reads nothing;
#   3. charged to 5,000 FE (`/data merge block … {energy: 5000}`), the scanner at
#      its **default radius 1** finds nothing two blocks away — the 3 x 3 x 3 box;
#   4. `/rftoolsstorage radius <pos> 2` (the GUI's radius slider, which this slice
#      has no screen for) widens it: the scan answers **`minecraft:stone 64`** for
#      a chest two blocks away, and not the `minecraft:dirt 32` of a chest three
#      away (outside the box) — the counterfactual;
#   5. radius 3 brings the dirt too: the box is the scanner's, and the scan counts
#      each kind once across every inventory in it;
#   6. every scan costs `rfPerRequest` (100 FE): the reply prints the buffer after
#      it, and 5,000 → 4,900 → 4,800 is asserted at every step;
#   7. an emptied buffer (`energy: 0`) answers `no power (0/50000 FE)` and reads
#      nothing; charging it again makes the same scan answer again;
#   8. a scan of a block that is not a scanner answers `not a storage scanner`
#      (the modular storage and a chest alike);
#   9. the radius and the buffer survive a relaunch and the scan still answers;
#  10. the scanner's loot table drops its own item on a survival break;
#  11. the carried `storage_scanner` recipe is in the table: its pattern with a
#      stone block where `rftoolsbase:machine_frame` belongs crafts nothing, and
#      `/give rftoolsbase:machine_frame` is refused — the frame is RFToolsBase's
#      item and that mod is not in this build (the campaign's port of it pins
#      `0b14f8a`), so the recipe is **blocked**, recorded in `notes.md`;
#  12. the modular storage still answers its readout (`0/0 empty no module`);
#  13. **the inject tick (slice 6)**: 64 stone in the scanner's in-slot is pushed
#      into the empty chest two blocks away on the first tick — the chest's
#      `Items[0]` reads `minecraft:stone` x64 and the buffer drops by exactly one
#      `rfPerInsert` (5,000 -> 4,980); with the buffer at 0 the next stack stays in
#      the slot and the chest keeps its 64, and recharging proves the stall was the
#      power (chest 128); the auto slot (2) routes too; `ctl container`'s items are
#      routed; a stack no inventory accepts is still charged one attempt (20 FE
#      pays one, 19 pays none) and stays in the slot; the walk passes a full barrel
#      for the chest behind it; the out slot is never written.
#  14. **the request path (slice 7)**: with a chest two blocks away holding 128
#      stone, radius 2 and the buffer at 5,000, `/rftoolsstorage request <pos>
#      minecraft:stone 32` pulls 32 stone into the player's inventory (the
#      reference's straight-to-inventory default), leaves the chest at 96 and the
#      buffer at 4,990 (an explicit count costs a tenth of `rfPerRequest`); a
#      request for `minecraft:dirt` (nothing in the box holds it) refuses with
#      `nothing to pull` and charges nothing; at buffer 9 the same request refuses
#      with the price line (`costs 10`); the same request through `ctl command`
#      also goes straight to the player (the reference's default), leaving the out
#      slot empty; and a counterfactual seeds the out slot with another kind, so
#      the same request is refused and the chest is untouched.
#  15. **the give path (slice 8)**: with the chest reseeded with 64 stone, the out
#      slot still holding the request counterfactual's dirt, radius 2 and the
#      buffer at 5,000, `/rftoolsstorage give <pos> minecraft:stone` hands the
#      **whole stack** straight to the player (64), empties the chest and charges
#      the **full** `rfPerRequest` (5,000 -> 4,900) without touching the out slot;
#      `give … minecraft:stone single` hands **one** item (chest 3 -> 2, buffer
#      4,900 -> 4,800); a give for a kind nothing holds refuses with `nothing to
#      give` and charges nothing; and at buffer 99 the same give refuses with the
#      price line (`costs 100`) and leaves the chest alone.
#  16. **the insert path (slice 9)**: with an empty chest two blocks away, radius
#      2, the buffer at 5,000 and 64 stone in the player's inventory,
#      `/rftoolsstorage insert <pos> minecraft:stone` pushes the stack into the
#      chest's `Items[0]` (id and count 64), empties the player's stack and charges
#      exactly one `rfPerInsert` (5,000 -> 4,980); the explicit count form inserts
#      10 of 64 (chest 74, player 54, one more `rfPerInsert`); a barrel with room
#      for only 32 takes 32 of the 64 and charges **nothing** (the remainder stays
#      with the player) — the reference charges only when the stack emptied; a full
#      barrel as the only inventory moves nothing, leaves the player's 64 stone and
#      the buffer at 5,000; a box with nothing routable answers `there are no
#      routable inventories` and charges nothing; and a chest addressed as a
#      scanner is refused.
#  17. **the scan's filter (slice 10)**: the GUI list's search box, as `scan`'s
#      optional term (`getMatcher`). At radius 3, with a chest two blocks away
#      holding 64 stone and one three away holding 32 dirt and the buffer at
#      5,000, `scan <pos> @minecraft` lists both kinds (4,900), `scan <pos> dirt`
#      only the dirt (4,800), `scan <pos> stone` only the stone (4,700) and
#      `scan <pos> @nomatch` answers `empty` with the price still paid (4,600);
#      the unfiltered `scan <pos>` lists both again (4,500) — the differential.
#  18. **the sort choice (slice 11)**: the GUI list's sort, as a saved mode. At
#      radius 3 with a chest two away holding 32 stone and one three away holding
#      64 dirt, `sort <pos> Amount-` + `scan` answers `minecraft:dirt 64,
#      minecraft:stone 32` and saves `AMOUNT_DESCENDING`; `Amount+` answers the
#      stone first; `Name` answers the dirt first (the differential); a third
#      chest's `rftoolsstorage:storage_module0` sorts after both `minecraft:`
#      kinds under `Mod`; and the saved `Amount-` order is read back after a
#      relaunch (the search phase's rig restored first).
#  19. **the routable star list (slice 12)**: the GUI's per-inventory star, as a
#      saved set. A fresh scanner's set is empty (`StorageScannerTileEntity`'s
#      `routable = new HashSet<>()`), so a tick with 64 stone in the in-slot and
#      two empty chests two blocks away (A at S+2 on x, B at S+2 on z) routes
#      nothing and still charges its 20 FE; starring B and un-starring A sends the
#      next stack to B while A stays empty; `scan` still lists A's 32 dirt and B's
#      64 stone (the star filters routing, not the list); re-starring A (and
#      un-starring B) makes A the recipient (A 96); and the saved `routable` list
#      keeps A across a relaunch, after which A takes another stack (160).
#  20. **the export choice (slice 13)**: the GUI's "Export to current container",
#      as a saved choice plus the list's selected inventory. At radius 2, with two
#      starred empty chests two blocks away (A at S+2 on x, B at S+2 on z, so B is
#      first in the x-major walk), `export <pos> current` + `select <pos> B` sends
#      the in-slot's 64 stone to **B only** (A 0, one rfPerInsert); `select <pos> A`
#      sends the next stack to A while B keeps its 64; the choice and the selection
#      are saved with the block (`exportc` 1b, `selected` = A) and survive a
#      relaunch; a **selected full barrel** refuses without falling through to the
#      walk (the in-slot keeps its 64, A and B unchanged); and `export <pos> first`
#      restores the starred walk, which routes the same stack to B (128).
#  21. **the row contents view (slice 14)**: the list's per-row contents
#      (`getInventoryForBlock`), as `/rftoolsstorage contents <pos> <target|all>`.
#      At radius 2, with A (S+2 on x, 64 stone) and B (S+2 on z, 128 stone) both
#      starred and the buffer at **0**, `contents <pos> B` answers
#      `minecraft:stone 128` and `contents <pos> A` answers `64` — a row listing is
#      not a request, so the buffer stays 0; un-starring B leaves the all row with
#      A's 64 while the single row B still lists its 128 (the star filters the
#      "All routable" row, not a row); with nothing starred the all row is `empty`;
#      a cell outside the box, the scanner's own cell and a cell with no inventory
#      are all refused with `is not an inventory in the scan box`, still free.
#
#  22. **the crafting grid (slice 15)**: the jar's ghost pattern (`CraftingGridInventory`:
#      nine memory cells and a derived output) and its four craft buttons
#      (`StorageCraftingTools.craftItems`), carried as `/rftoolsstorage grid` and
#      `/rftoolsstorage craft`. A fresh block's pattern is empty and a craft refuses;
#      a cobblestone cell matches no recipe (and takes nothing) while one plank is the
#      shapeless oak button and two planks in the stick shape are `minecraft:stick x4`
#      — the game's own table, not a hardcoded recipe — and the block's saved `grid`
#      key holds the cells; `craft 1` makes 4 sticks out of the storage's planks for
#      **one** set and takes exactly one plank a cell (8 -> 6), `craft 4` is one set
#      (4 -> 2) and `craft 8` two (2 -> 0, 16 sticks); an empty storage answers
#      `missing cell 1: 16 …, cell 4: 16 …` and takes nothing, and `craft stack` takes
#      16 planks a cell for 64 sticks; the **player's inventory is the first source**
#      (upstream's `InvWrapper` order): 2 planks of the player's go before the
#      storage's 8, which stays at 8; an **unlocked** storage hands nothing out
#      (`GlobalStorageItemWrapper.extractItem`), so the same craft answers `missing 1`
#      a cell and the storage keeps its planks, and a cell write is refused with
#      `lock the storage to change the pattern` (the jar's ghost cells); the pattern
#      is the block's saved `grid` key, so it survives a relaunch and crafts again;
#      `grid <pos> clear` empties it; a barrel answers `not a modular storage`.
#
#  23. **the six saved recipes (slice 17)**: the GUI side panel's `storeRecipe`/
#      `selectRecipe` list, carried as the block's `recipes` key and
#      `/rftoolsstorage recipes|save|load`. A fresh block lists six empty slots and
#      a load of one refuses; the recipe list's ghost cells obey the same locked-only
#      rule; `save 1` stores the stick pattern (nine cells and its derived output),
#      the NBT carries `Items`/`Result`/`Keep`/`Int`, and the readout names slot 1;
#      clearing the grid and `load 1` restores exactly the saved cells; `craft 1`
#      then makes **4 sticks** and takes **two planks** from the storage (the output
#      id/count and the consumed inputs, parsed from the reply and the block data);
#      the list survives a relaunch; a second `save 1` overwrites the slot (a
#      cobblestone pattern reads back as `no recipe`); an empty pattern, slots 0 and
#      7 and a barrel all refuse. The inverted `SAVEDRECIPE_SELFTEST=1` asserts the
#      loaded recipe made NO sticks (it MUST end `FAIL:` + `EXIT:1`).
#
#  24. **the ownerless/target authorization fix (slice 19, PR #1670)**: a star
#      placed before its chest was locked can still be **removed** while the
#      chest is locked (`routable … off` answers and the saved list drops the
#      cell), while putting a star on the locked cell stays refused; and a
#      request whose out slot already holds the **same kind** hands the player
#      exactly the pulled count (10, chest 128 -> 118, out slot keeps its 5,
#      one tenth-price) — never the slot's own stack on top. The ownerless
#      scanner denial and the out-of-reach target denial are unit-proved
#      (`scanner_open` / `target_open`): the harness's only player is the
#      single-player host operator, so no in-game caller can be a non-operator.
#      The inverted `OWNERLESS_SELFTEST=1` asserts the locked star could NOT
#      be removed (it MUST end `FAIL:` + `EXIT:1`).
#
#  25. **the tablet link (slice 20)**: `/rftoolsstorage tablet <pos>` writes the
#      scanner cell into the held tablet's `minecraft:custom_data`
#      (`rftoolsstorage.scanner`), and a right click far from that scanner —
#      where an unlinked tablet refuses (slice 18 leg above) — scans the
#      **linked** cell for one `rfPerRequest`, parsed from the menu title, its
#      rows and the buffer before/after; breaking the linked scanner makes the
#      link stale, and the same far right click then refuses
#      (`minecraft:stone: not a storage scanner`, no screen, no scan). The
#      inverted `TABLET_LINK_SELFTEST=1` (also `SELFTEST=tabletlink`) asserts
#      the far linked scan saw dirt 32 and charged nothing (it MUST end
#      `FAIL:` + `EXIT:1`).
#
#  26. **the tablet hotbar cycle (slice 21)**: `/rftoolsstorage cycle` (the
#      jar's `IItemCycler.cycle`) walks the held tablet's saved link list.
#      Two scanners with distinct scans (stone 64 at 5,000 FE, dirt 32 at
#      6,000 FE on the platform's east side) are linked in order; cycling wraps the active index and the
#      far right click's parsed menu title/rows/buffers switch between the
#      two scanners' scans (first 4,900, second 5,900, wrap back to the
#      first at 4,800, `cycle prev` back to the second at 5,800), with the
#      other scanner's buffer untouched on every leg. A tablet with no link
#      and a held non-tablet refuse the cycle. The inverted
#      `TABLETCYCLE_SELFTEST=1` (also `SELFTEST=tabletcycle`) asserts the
#      first cycled scan saw dirt 32 and charged nothing (MUST end
#      `FAIL:` + `EXIT:1`).
#
#  28. **the modular storage's compact (slice 24)**: `GuiModularStorage`'s "z"
#      button → `ModularStorageTileEntity.compact()` (fc1b18a7 :332-347):
#      locked only; lift every non-empty stack in slot order, clear, re-insert
#      each (ItemHandlerHelper's first-fit walk; the wrapper tops an equal
#      stack up part-way). A locked storage seeded stone 10/64/20 in slots
#      0/1/2 compacts to slot0=64, slot1=30, slot2 empty — the 64 tops slot 0
#      up by 54 and its remainder 10 opens slot 1, then the 20 tops it up
#      (parsed `Items` entries, total still 94, card-slot module kept) — an
#      unlocked storage refuses (`lock the storage to compact`) with its
#      `Items` bit-identical, and the merged slots survive a relaunch in the
#      reopened grid (menu slots 300/301 parsed). The inverted
#      `COMPACT_SELFTEST=1` (also `SELFTEST=compact`) asserts the compact did
#      NOT merge (MUST end `FAIL:` + `EXIT:1`).
#
#  30. **the dump module (slice 26)**: `DumpModuleItem` is a *screen* module
#      for the storage scanner (the jar proves it, not a modular-storage
#      card): its shaped recipe crafts in a real table (result x1 parsed,
#      ingredients consumed); right-clicking a scanner with it held links it
#      (anything else clears); ghost cell 1 = stone dumps the player's
#      stone (the ghost leg's 1 plus 64, two stacks) into the linked
#      scanner's starred chest for two rfPerInsert (dirt stays, buffer
#      parsed), a cleared cell dumps
#      nothing, matching-tag on dumps birch planks under an oak-planks
#      ghost (a common tag; the dirt shares one too, measured), off dumps
#      nothing again, 19 FE refuses with
#      the price line, a cleared link answers the not-linked line and a
#      stale link the not-a-scanner line; the compact rig's modular
#      storage readout is unchanged throughout. The inverted
#      `DUMP_SELFTEST=1` (also `SELFTEST=dumpmodule`) asserts the stone
#      was NOT dumped (MUST end `FAIL:` + `EXIT:1`).
#
#  31. **the Tag scan sort (slice 27)**: `SortingMode::Tag` re-derived at
#      pin `11cd443` — `findLargestTag`'s intended rule (most tag members;
#      the shipped loop's `break` after the first tag is an upstream defect
#      this port fixes, notes deviation 31) carried through
#      `Tags::item_tags`/`items`/`name`. Eight kinds with derived largest
#      tags (candles, coals, eggs, enchantable/vanishing, horse_food,
#      lanterns, slabs, own-id fallback) scan in that order under `sort Tag`
#      (saved `TAG` parsed), in item-id order under `sort Name` (the
#      differential), Tag again after, and the row contents view follows
#      the same order for free. The inverted `TAGSORT_SELFTEST=1` (also
#      `SELFTEST=tagsort`) asserts the Tag order did NOT happen (MUST end
#      `FAIL:` + `EXIT:1`).
#
#  32. **the tablet screen clicks (slice 28)**: the tablet menu's row slots
#      are `GuiStorageScanner`'s item rows — a plain click on a row pulls a
#      whole stack (`requestStack` amount -1, the full `rfPerRequest`), a
#      shift-click one item (amount 1, the tenth price), a right-click a
#      whole stack (upstream's widget ignores the button); the pulled line,
#      the buffer, the player's stone and the chest's stone are all parsed
#      before/after, the menu refreshes free (a listing is not a request),
#      a click at 5 FE refuses at the full stack price moving/charging
#      nothing, and the other linked scanner's buffer never moves. The
#      inverted `TABLETCLICK_SELFTEST=1` (also `SELFTEST=tabletclick`)
#      asserts the plain click pulled 1 at the tenth price (MUST end
#      `FAIL:` + `EXIT:1`).
#
#  33. **the tablet storage list (slice 29)**: the tablet menu's second row is
#      `GuiStorageScanner`'s left `WidgetList` over slice 18's menu — slot 309
#      is the "All routable" sentinel (a star stack), slots after it one per
#      shown inventory carrying its block stack (chest, barrel, parsed exact
#      from `ctl screen`). Clicking the sentinel answers `contents all`
#      (starred only: the chest's stone, not the unstarred barrel's dirt)
#      for free; clicking the barrel's row answers its own contents and
#      refreshes the item rows to them, still free (buffer parsed
#      before/after); then a dirt click on the refreshed row pulls from the
#      selected barrel alone (the starred walk holds no dirt — the
#      differential), leaving the chest's stone and the other scanner's
#      buffer untouched. Two rapid clicks on a list row are two selects
#      (the pin has no double-click signal for a display row, and upstream's
#      highlight is a commented stub): the menu stays open, recorded
#      `blocked(no double-click signal)`. The inverted
#      `TABLETLIST_SELFTEST=1` (also `SELFTEST=tabletlist`) asserts the
#      barrel row listed the chest's stone (MUST end `FAIL:` + `EXIT:1`).
#
#  29. **the tiers audit (slice 25, no version change)**: the storage tiers
#      2-4 (`storage_module1..3`) and the remote module (`storage_module6`)
#      re-derived at pin `11cd443` are `blocked(...)` per part (container
#      per block, the 256-slot menu/container cap, the foreign
#      `mcjtylib:copy_components` recipe serializer, no remote module link;
#      see `notes.md` Slice 25), so this phase asserts the boundary in
#      game: each tier item is refused by `ctl give` (`unknown item`, parsed)
#      and the tier-1 readout still caps at 6400 while the compact rig
#      holds its 94 stone. The inverted `TIERS_SELFTEST=1` (also
#      `SELFTEST=tiers`) asserts the tiers ARE carried (MUST end
#      `FAIL:` + `EXIT:1`).
#
#  27. **the scanner list's ordering controls (slice 23)**: up/top/down/bottom/
#      remove over the scanner's saved `inventories` list (the GUI's U/T/D/B/R
#      buttons). Two starred chests (A first in box order, B second): `export
#      first` lands the in-slot stack in A; moving B to the top sends the same
#      stack to B only; down/bottom/remove reorder or take rows out (a removed
#      starred row is skipped until a scan refresh re-finds it at the end);
#      and the saved order survives a relaunch. The inverted
#      `SCANNERORDER_SELFTEST=1` (also `SELFTEST=scannerorder`) asserts the
#      export-first stack did NOT land in A (MUST end `FAIL:` + `EXIT:1`).
#
# The newly-ported phase's inverted run is **SAVEDRECIPE_SELFTEST=1**: it asserts the
# loaded recipe did NOT make the sticks (the run MUST end `FAIL:` + `EXIT:1`).
# CRAFT_SELFTEST=1 does the same for the earlier slicing-grid phase.
#
# SELFTEST=1 keeps the scenario and asserts that the tick did NOT push the stone
# into the chest, so the run MUST fail with a `FAIL:` verdict (the assertion the
# slice rests on is proved able to fail). REQUEST_SELFTEST=1 does the same for the
# request path (the chest must NOT have dropped to 96), GIVE_SELFTEST=1 for the
# give path (the give must NOT have handed the stone over), INSERT_SELFTEST=1
# for the insert path (the chest must NOT have received the 64 stone),
# SCAN_SELFTEST=1 for the scan filter (the `dirt` query must NOT list the stone)
# SORT_SELFTEST=1 for the sort (the `Amount-` reply must NOT start with stone),
# ROUTABLE_SELFTEST=1 for the star list (the un-starred chest must NOT have
# received the stack), EXPORT_SELFTEST=1 for the export choice (the selected
# chest must NOT have received the stack), CONTENTS_SELFTEST=1 for the row
# view (B's row must NOT have listed 128 stone), ACCESS_SELFTEST=1 for the
# access rule (the locked chest MUST have taken the stack: the run MUST fail),
# and OWNERLESS_SELFTEST=1 for slice 19 (the locked cell's star MUST have been
# un-removable: the run MUST fail), and TABLETCYCLE_SELFTEST=1 (also
# SELFTEST=tabletcycle) for slice 21 (the first cycled scan MUST NOT have
# seen dirt 32 free: the run MUST fail), and SCANNERORDER_SELFTEST=1 (also
# SELFTEST=scannerorder) for slice 23 (the export-first stack MUST NOT have
# landed in A: the run MUST fail), and COMPACT_SELFTEST=1 (also
# SELFTEST=compact) for slice 24 (the compact MUST NOT have merged the seeded
# stacks: the run MUST fail), and TIERS_SELFTEST=1 (also SELFTEST=tiers) for
# slice 25 (the tier items MUST NOT exist in this build: the run MUST fail), and
# DUMP_SELFTEST=1 (also SELFTEST=dumpmodule) for slice 26 (the shown stone MUST
# NOT have dumped: the run MUST fail), and TAGSORT_SELFTEST=1 (also
# SELFTEST=tagsort) for slice 27 (the Tag order MUST NOT have happened: the run
# MUST fail), and TABLETCLICK_SELFTEST=1 (also SELFTEST=tabletclick) for
# slice 28 (the plain row click MUST NOT have pulled 1 at the tenth price:
# the run MUST fail), and TABLETLIST_SELFTEST=1 (also SELFTEST=tabletlist)
# for slice 29 (the barrel row MUST NOT have listed the chest's stone: the
# run MUST fail).
# COUNTERFACTUAL=1 puts a vanilla barrel where the scanner would be and proves the
# same commands answer `not a storage scanner` on it. CONTROL_GAME first runs
# the same rig on the Nightly without the package: the scanner give is refused
# as unknown there (asserted in-leg), then the main scenario runs on GAME.
#
# The SDK migration made the mod one flat `.hmod` the launcher compiles into the
# game, so GAME must name a game the launcher built with it:
#   ports/tools/gh-slice.sh prepare (hosted) rftoolsstorage
#   eval "$(ports/tools/hosted workflow env (gh-slice.sh) rftoolsstorage)"
#   build-slot.sh run --job e2e-rftoolsstorage --port ports/rftoolsstorage \
#       --step e2e -- bash tools/e2e.sh
set -euo pipefail

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
SHARED=$CLONE/ports/_shared/bin/horizon-7ec3f5b
# The shared `horizon-ctl` speaks the same control protocol at this pin; a
# launcher-built one beside GAME is what `hosted workflow env (gh-slice.sh)` exports.
CTL=${CTL:-$SHARED/horizon-ctl}
GAME=${GAME:-$PORT/target/horizon-cargo/fast/horizon-client}
CONTROL_GAME=${CONTROL_GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SOCK=${SOCK:-/tmp/opencode/rftoolsstorage-e2e.sock}
COUNTERFACTUAL=${COUNTERFACTUAL:-0}
SELFTEST=${SELFTEST:-0}
REQUEST_SELFTEST=${REQUEST_SELFTEST:-0}
GIVE_SELFTEST=${GIVE_SELFTEST:-0}
INSERT_SELFTEST=${INSERT_SELFTEST:-0}
SCAN_SELFTEST=${SCAN_SELFTEST:-0}
SORT_SELFTEST=${SORT_SELFTEST:-0}
ROUTABLE_SELFTEST=${ROUTABLE_SELFTEST:-0}
EXPORT_SELFTEST=${EXPORT_SELFTEST:-0}
CONTENTS_SELFTEST=${CONTENTS_SELFTEST:-0}
CRAFT_SELFTEST=${CRAFT_SELFTEST:-0}
SAVEDRECIPE_SELFTEST=${SAVEDRECIPE_SELFTEST:-0}
ACCESS_SELFTEST=${ACCESS_SELFTEST:-0}
OWNERLESS_SELFTEST=${OWNERLESS_SELFTEST:-0}
TABLET_SELFTEST=${TABLET_SELFTEST:-0}
TABLET_LINK_SELFTEST=${TABLET_LINK_SELFTEST:-0}
TABLETCYCLE_SELFTEST=${TABLETCYCLE_SELFTEST:-0}
SCANNERORDER_SELFTEST=${SCANNERORDER_SELFTEST:-0}
COMPACT_SELFTEST=${COMPACT_SELFTEST:-0}
TIERS_SELFTEST=${TIERS_SELFTEST:-0}
DUMP_SELFTEST=${DUMP_SELFTEST:-0}
TAGSORT_SELFTEST=${TAGSORT_SELFTEST:-0}
TABLETCLICK_SELFTEST=${TABLETCLICK_SELFTEST:-0}
TABLETLIST_SELFTEST=${TABLETLIST_SELFTEST:-0}
CONFIG_SELFTEST=${CONFIG_SELFTEST:-0}

SCANNER=rftoolsstorage:storage_scanner
STORAGE=rftoolsstorage:modular_storage
TABLET=rftoolsstorage:tablet_scanner
MAX_FE=50000
PRICE=100

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME (build it with ports/tools/launcher-game.sh)" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

SCRATCH=$(mktemp -d "${E2E_TMP:-/tmp/opencode}"/rftoolsstorage-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")"
rm -f "$SOCK"
cd "$SCRATCH"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
fail() { echo "FAIL: $*" >&2; exit 1; }
say() { echo "== $* =="; }
count_item() { ctl inventory | jq -r --arg i "$1" '.counts[$i] // 0'; }
block_name() { ctl block "$1" "$2" "$3" | jq -r '.block // "unknown"'; }
block_state() { ctl block "$1" "$2" "$3" | jq -r '.state // "unknown"'; }
block_facing() { block_state "$1" "$2" "$3" | sed -n 's/.*facing=\([a-z]*\).*/\1/p'; }
# A mod command's answer in chat: native commands are heard through the player's
# chat, so `ctl chat` (not `ctl command`, which runs the console path).
reply() { ctl chat "/rftoolsstorage $*" >/dev/null; ctl wait 8 >/dev/null; ctl messages 8 | jq -r '.chat[]' | grep -m1 -E '^[a-z0-9_.-]+:[a-z0-9_./-]+:' || true; }
# `/data get block X Y Z path`: the block entity's saved value, with no mod code in
# the path. A path reply prints `<x>, <y>, <z> has the following block data: <value>`.
data_block() { # x y z path
    local x=$1 y=$2 z=$3 path=$4 line value
    ctl command "data get block $x $y $z $path" >/dev/null
    ctl wait 8 >/dev/null
    line=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 'has the following block data' || true)
    [ -n "$line" ] || fail "no data get reply for $path at $x,$y,$z: $(ctl messages 6 | jq -c '.chat')"
    value=${line##*has the following block data: }
    value=${value#\"}
    value=${value%\"}
    echo "$value"
}
# Sets the scanner's saved buffer: the `energy` int the game's own energy handler
# reads (`ModEnergyBuffer`), written with vanilla's own `/data merge block`.
set_energy() { # x y z amount
    ctl command "data merge block $1 $2 $3 {energy: $4}" >/dev/null
    ctl wait 6 >/dev/null
}
# A chest at (x, y, z) holding `count` of `item` in its first slot.
fill_chest() { # x y z item count
    ctl setblock "$1" "$2" "$3" minecraft:chest >/dev/null
    ctl wait 2 >/dev/null
    ctl command "item replace block $1 $2 $3 container.0 with $4 $5" >/dev/null
    ctl wait 2 >/dev/null
    local n id
    n=$(data_block "$1" "$2" "$3" 'Items[0].count')
    id=$(data_block "$1" "$2" "$3" 'Items[0].id')
    echo "  chest at $1,$2,$3: $n x $id" >&2
    [ "$n" = "$5" ] || fail "the chest at $1,$2,$3 holds '$n', expected $5"
    [ "$id" = "$4" ] || fail "the chest at $1,$2,$3 holds '$id', expected $4"
}
# The scanner's scan reply (a command a player sends: `ctl chat`).
scan() { # x y z
    local line
    line=$(reply scan "$1" "$2" "$3")
    [ -n "$line" ] || fail "the scan at $1,$2,$3 answered nothing: $(ctl messages 6 | jq -c '.chat')"
    echo "$line"
}
# The scan with the GUI search box's filter (`getMatcher`): `scan <pos> <query>`.
scan_query() { # x y z query
    local line
    line=$(reply scan "$1" "$2" "$3" "$4")
    [ -n "$line" ] || fail "the scan at $1,$2,$3 for '$4' answered nothing: $(ctl messages 6 | jq -c '.chat')"
    echo "$line"
}
radius_cmd() { # x y z n
    local line
    line=$(reply radius "$1" "$2" "$3" "$4")
    [ -n "$line" ] || fail "the radius command at $1,$2,$3 answered nothing: $(ctl messages 6 | jq -c '.chat')"
    echo "$line"
}
sort_cmd() { # x y z mode
    local line
    line=$(reply sort "$1" "$2" "$3" "$4")
    [ -n "$line" ] || fail "the sort command at $1,$2,$3 answered nothing: $(ctl messages 6 | jq -c '.chat')"
    echo "$line"
}
routable_cmd() { # x y z target-x target-y target-z on|off
    local line
    line=$(reply routable "$1" "$2" "$3" "$4" "$5" "$6" "$7")
    [ -n "$line" ] || fail "the routable command at $1,$2,$3 answered nothing: $(ctl messages 6 | jq -c '.chat')"
    echo "$line"
}
export_cmd() { # x y z current|first
    local line
    line=$(reply export "$1" "$2" "$3" "$4")
    [ -n "$line" ] || fail "the export command at $1,$2,$3 answered nothing: $(ctl messages 6 | jq -c '.chat')"
    echo "$line"
}
select_cmd() { # x y z target-x target-y target-z
    local line
    line=$(reply select "$1" "$2" "$3" "$4" "$5" "$6")
    [ -n "$line" ] || fail "the select command at $1,$2,$3 answered nothing: $(ctl messages 6 | jq -c '.chat')"
    echo "$line"
}
order_cmd() { # x y z target-x target-y target-z move
    local line
    line=$(reply order "$1" "$2" "$3" "$4" "$5" "$6" "$7")
    [ -n "$line" ] || fail "the order command at $1,$2,$3 for $4,$5,$6 $7 answered nothing: $(ctl messages 6 | jq -c '.chat')"
    echo "$line"
}
compact_cmd() { # x y z — the modular storage's "z" button (slice 24)
    local line
    line=$(reply compact "$1" "$2" "$3")
    [ -n "$line" ] || fail "the compact at $1,$2,$3 answered nothing: $(ctl messages 6 | jq -c '.chat')"
    echo "$line"
}
contents_cmd() { # x y z target-x target-y target-z
    local line
    line=$(reply contents "$1" "$2" "$3" "$4" "$5" "$6")
    [ -n "$line" ] || fail "the contents command at $1,$2,$3 answered nothing: $(ctl messages 6 | jq -c '.chat')"
    echo "$line"
}
contents_all_cmd() { # x y z
    local line
    line=$(reply contents "$1" "$2" "$3" all)
    [ -n "$line" ] || fail "the contents-all command at $1,$2,$3 answered nothing: $(ctl messages 6 | jq -c '.chat')"
    echo "$line"
}
request_cmd() { # x y z item [count]
    local line
    if [ $# -ge 5 ]; then
        line=$(reply request "$1" "$2" "$3" "$4" "$5")
    else
        line=$(reply request "$1" "$2" "$3" "$4")
    fi
    [ -n "$line" ] || fail "the request at $1,$2,$3 answered nothing: $(ctl messages 6 | jq -c '.chat')"
    echo "$line"
}
give_cmd() { # x y z item [single]
    local line
    if [ $# -ge 5 ]; then
        line=$(reply give "$1" "$2" "$3" "$4" "$5")
    else
        line=$(reply give "$1" "$2" "$3" "$4")
    fi
    [ -n "$line" ] || fail "the give at $1,$2,$3 answered nothing: $(ctl messages 6 | jq -c '.chat')"
    echo "$line"
}
insert_cmd() { # x y z item [count]
    local line
    if [ $# -ge 5 ]; then
        line=$(reply insert "$1" "$2" "$3" "$4" "$5")
    else
        line=$(reply insert "$1" "$2" "$3" "$4")
    fi
    [ -n "$line" ] || fail "the insert at $1,$2,$3 answered nothing: $(ctl messages 6 | jq -c '.chat')"
    echo "$line"
}
energy_of() { data_block "$1" "$2" "$3" energy; }
grid_cmd() { # x y z — the pattern readback
    local line
    line=$(reply grid "$1" "$2" "$3")
    [ -n "$line" ] || fail "the grid readback at $1,$2,$3 answered nothing: $(ctl messages 6 | jq -c '.chat')"
    echo "$line"
}
grid_set() { # x y z cell item
    local line
    line=$(reply grid "$1" "$2" "$3" "$4" "$5")
    [ -n "$line" ] || fail "grid $4 $5 answered nothing: $(ctl messages 6 | jq -c '.chat')"
    echo "$line"
}
grid_clear() { # x y z
    local line
    line=$(reply grid "$1" "$2" "$3" clear)
    [ -n "$line" ] || fail "grid clear answered nothing: $(ctl messages 6 | jq -c '.chat')"
    echo "$line"
}
craft_cmd() { # x y z 1|4|8|stack
    local line
    line=$(reply craft "$1" "$2" "$3" "$4")
    [ -n "$line" ] || fail "craft $4 answered nothing: $(ctl messages 6 | jq -c '.chat')"
    echo "$line"
}
recipes_cmd() { # x y z — the six saved recipe slots
    local line
    line=$(reply recipes "$1" "$2" "$3")
    [ -n "$line" ] || fail "the recipes readout at $1,$2,$3 answered nothing: $(ctl messages 6 | jq -c '.chat')"
    echo "$line"
}
save_cmd() { # x y z slot
    local line
    line=$(reply save "$1" "$2" "$3" "$4")
    [ -n "$line" ] || fail "save $4 answered nothing: $(ctl messages 6 | jq -c '.chat')"
    echo "$line"
}
load_cmd() { # x y z slot
    local line
    line=$(reply load "$1" "$2" "$3" "$4")
    [ -n "$line" ] || fail "load $4 answered nothing: $(ctl messages 6 | jq -c '.chat')"
    echo "$line"
}
# A storage seeded for the crafting-grid legs: `count` oak planks in its first
# storage slot and a tier-1 module in the card slot (100), locked (so it hands
# items out, as upstream's wrapper does only while locked).
seed_crafting_storage() { # x y z planks [locked]
    local items
    items="{Slot: 0b, id: \"minecraft:oak_planks\", count: $4}"
    if [ "${5:-1}" = 1 ]; then
        items="$items, {Slot: 100b, id: \"rftoolsstorage:storage_module0\", count: 1}"
    fi
    ctl command "data merge block $1 $2 $3 {Items: [$items], locked: ${5:-1}b}" >/dev/null
    ctl wait 4 >/dev/null
}
# The planks in the crafting rig's storage slot 0. `Items` is a *list*, so
# `Items[0]` stops being slot 0 the moment a slot empties (the module's entry moves
# to the front): read the entry that names `Slot: 0b`.
planks_at() { # x y z
    local line n
    line=$(data_reply "$1" "$2" "$3" Items)
    n=$(printf '%s' "$line" | sed -n 's/.*{count: \([0-9]*\), Slot: 0b, id: "minecraft:oak_planks"}.*/\1/p')
    echo "${n:-0}"
}

# The count of `item` in the modular storage's named `Slot` of its `Items`
# list (0 when no entry names that slot — an emptied slot says nothing).
storage_slot_count() { # x y z slot item
    local line n
    line=$(data_reply "$1" "$2" "$3" Items)
    n=$(printf '%s' "$line" | sed -n "s/.*{count: \([0-9]*\), Slot: $4b, id: \"$5\"}.*/\1/p")
    echo "${n:-0}"
}

# --- the inject tick (slice 6) --------------------------------------------
# A /data get whose path may not exist: `/data get block … Items[0].count` on an
# empty list answers `Found no elements matching Items`, not a value. The newest
# chat line is the reply (`ctl messages` lists it first).
data_reply() { # x y z path
    ctl command "data get block $1 $2 $3 $4" >/dev/null
    ctl wait 6 >/dev/null
    ctl messages 6 | jq -r '.chat[0] // "NONE"'
}
# The value of a /data get path, or the empty string when the path does not exist.
data_value() { # x y z path
    local line
    line=$(data_reply "$@")
    case "$line" in
        *"has the following block data: "*)
            line=${line##*has the following block data: }
            echo "${line//\"/}"
            ;;
        *) echo "" ;;
    esac
}
slot_count() { data_value "$1" "$2" "$3" "Items[$4].count"; }
slot_id() { data_value "$1" "$2" "$3" "Items[$4].id"; }
# The sum of a container's first thirteen slots (`Items[0..12].count`): enough for
# every stack this scenario routes, and 13 reads instead of 27.
inv_total() { # x y z
    local x=$1 y=$2 z=$3 sum=0 i v
    for i in $(seq 0 12); do
        v=$(slot_count "$x" "$y" "$z" "$i")
        [ -z "$v" ] && continue
        sum=$((sum + v))
    done
    echo "$sum"
}
# A full 27-slot container's item list body (one entry a slot, 64 each).
full_slots() { # item
    local i body=""
    for i in $(seq 0 26); do
        body="${body}${body:+, }{Slot: ${i}b, id: \"$1\", count: 64}"
    done
    echo "$body"
}
# A barrel with 26 slots full of `item` and the 27th holding `last` of it: room for
# exactly `64 - last` more, which makes a partial insert (and its free price).
nearly_full_slots() { # item last
    local i body=""
    for i in $(seq 0 25); do
        body="${body}${body:+, }{Slot: ${i}b, id: \"$1\", count: 64}"
    done
    body="${body}, {Slot: 26b, id: \"$1\", count: $2}"
    echo "$body"
}
# `/data merge block … {Items: […]}` replaces the container's item list: every slot
# not named is emptied, which is also how a phase starts from a clean slot.
seed_slots() { # x y z "<items list body>"
    ctl command "data merge block $1 $2 $3 {Items: [$4]}" >/dev/null
    ctl wait 2 >/dev/null
}

# Stand two blocks in front of (x, z) on the rig's floor: `ctl place` refuses a
# cell the player's own box overlaps. The console `/tp` is used and verified.
stand_at() { # x z [y]
    local want_y=${3:-101} i arrived
    for i in 1 2 3; do
        ctl command "execute in minecraft:overworld run tp @s $1.5 $want_y $2.5" >/dev/null
        ctl wait 8 >/dev/null
        arrived=$(ctl state | jq -r --arg x "$1.5" --arg z "$2.5" \
            '.player.position as $p
             | ((($p[0] - ($x|tonumber)) | if . < 0 then -. else . end) < 1)
               and ((($p[2] - ($z|tonumber)) | if . < 0 then -. else . end) < 1)')
        [ "$arrived" = true ] && return 0
    done
    echo "  stand_at $1,$2: the player is at $(ctl state | jq -c '.player.position') after three teleports" >&2
}

# Place the held/given item at a position and check the block is there; a refusal
# keeps the stack and is retried from the same spot.
place_held() { # x y z block
    local x=$1 y=$2 z=$3 block=$4 i reply name
    for i in 1 2 3; do
        stand_at "$x" "$((z + 2))"
        reply=$(ctl place "$x" "$Y" "$z" --item "$block" 2>&1) || true
        ctl wait 8 >/dev/null
        name=$(block_name "$x" "$Y" "$z")
        [ "$name" = "$block" ] && return 0
        echo "  place attempt $i at $x,$Y,$z from $(ctl state | jq -c '.player.position'): $reply (block: ${name:-unknown})" >&2
        [ "$(count_item "$block")" != 0 ] \
            || fail "$block left the inventory and is not at $x,$Y,$z"
        ctl wait 10 >/dev/null
    done
    fail "$block did not place at $x,$Y,$z"
}

# --- the crafting table (the recipe leg) -----------------------------------
# One ingredient into a crafting grid cell: pick the stack up, right-click the
# cell (which places one), put the rest back.
place_one() {
    local item=$1 cell=$2 src
    src=$(ctl screen | jq -r --arg i "$item" '[.slots[]? | select(.slot < 36 and .item == $i) | .slot] | first // ""')
    [ -n "$src" ] || fail "no $item in the inventory for the recipe"
    ctl click-slot "$src" >/dev/null
    ctl wait 1 >/dev/null
    ctl click-slot "$cell" right >/dev/null
    ctl wait 1 >/dev/null
    ctl click-slot "$src" >/dev/null
    ctl wait 1 >/dev/null
}
# A crafting table at the given spot with the grid open (the harness's recipe path).
open_table() { # x y z
    ctl close >/dev/null 2>&1 || true
    ctl wait 2 >/dev/null
    ctl setblock "$1" "$2" "$3" minecraft:air >/dev/null
    ctl setblock "$1" "$2" "$3" minecraft:crafting_table >/dev/null
    ctl wait 2 >/dev/null
    ctl command "execute in minecraft:overworld run tp @s $(( $1 - 1 )).5 $2 $(( $3 )).5" >/dev/null
    ctl wait 4 >/dev/null
    ctl interact "$1" "$2" "$3" >/dev/null || fail "the crafting table did not take the click"
    ctl wait 6 >/dev/null
    # The crafting table's screen reports `inventory` in this build; its grid is
    # slots 100..108 with the result at 200 (36 + 9 + 1).
    local grid
    grid=$(ctl screen | jq '[.slots[]? | select(.slot >= 100)] | length')
    [ "$grid" = 10 ] || fail "the crafting table did not open its grid ($grid grid slots)"
}
craft_result() { ctl screen | jq -r '[.slots[]? | select(.slot == 200 and ((.item // "") != "")) | "\(.item) x\(.count)"] | first // "empty"'; }

cleanup() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    rm -rf "$SCRATCH" 2>/dev/null || true
    echo "EXIT:$status"
}
trap cleanup EXIT

launch() {
    "$CTL" --socket "$SOCK" launch \
        --game "$1" --world RFToolsStorageE2E --seed 20261105 --creative --offscreen --wait \
        --game-dir "$SCRATCH/game" --resources "$RES" >/dev/null
    ctl wait-ready 180 >/dev/null
    if grep -q "content mods not loaded" "${SOCK}.log" 2>/dev/null; then
        grep "content mods not loaded" "${SOCK}.log" >&2
        fail "the content mod did not load"
    fi
}

# CONTROL_GAME: the same rig on the same Nightly with the package left out.
# The scenario cannot even start there, so the give is refused as unknown; if
# the control game accepted the scanner the main run would prove nothing.
# (Hosted template shape, cf. morered/botanypots: the control leg asserts its
# refusal and returns; only a standalone control invocation fails the script.)
control_leg() {
    say "control: the same rig on the game without the package"
    launch "$CONTROL_GAME"
    ctl command "fill -8 100 -8 8 100 8 minecraft:stone" >/dev/null
    ctl command "fill -8 101 -8 8 110 8 minecraft:air" >/dev/null
    ctl tp 0.5 101 3.5 >/dev/null
    ctl wait 20 >/dev/null
    got=$(ctl give "$SCANNER" 1 2>&1 || true)
    echo "control give: $got"
    echo "$got" | grep -q 'unknown item' || fail "the control game accepted $SCANNER: $got"
    echo "without the package there is no $SCANNER to place or scan with, so nothing of this scenario can run there"
    ctl quit >/dev/null 2>&1 || true
    ctl wait 4 >/dev/null 2>&1 || true
}
if [ -n "$CONTROL_GAME" ]; then control_leg; fi

say "launch (offscreen renderer, creative)"
launch "$GAME"

say "an Overworld platform at y=100, away from the terrain"
PX=$(ctl state | jq -r '.player.position[0]' | cut -d. -f1)
PZ=$(ctl state | jq -r '.player.position[2]' | cut -d. -f1)
ctl command "fill $((PX-9)) 100 $((PZ-9)) $((PX+9)) 100 $((PZ+9)) minecraft:stone" >/dev/null
ctl command "fill $((PX-9)) 101 $((PZ-9)) $((PX+9)) 115 $((PZ+9)) minecraft:air" >/dev/null
ctl tp "$PX.5" 101 "$((PZ+3)).5" >/dev/null
ctl wait 20
ctl command "gamerule spawn_mobs false" >/dev/null
ctl command "kill @e[type=!minecraft:player]" >/dev/null
ctl wait 20
X=$PX
Y=102
Z1=$((PZ + 1))
SX=$X
SY=$Y
SZ=$Z1
ctl close >/dev/null 2>&1 || true
ctl look 180 0
ctl wait 6

if [ "$COUNTERFACTUAL" = 1 ]; then
    PLACE=minecraft:barrel
else
    PLACE=$SCANNER
fi

say "place $PLACE at $SX $SY $SZ"
ctl setblock "$SX" "$((SY - 1))" "$SZ" minecraft:stone >/dev/null
ctl give "$PLACE" 1 >/dev/null || fail "cannot give $PLACE"
ctl wait 6
ctl select 1 >/dev/null || true
ctl wait 6
ctl place "$SX" "$SY" "$SZ" --item "$PLACE" >/dev/null || fail "cannot place $PLACE"
ctl wait 6
[ "$(block_name "$SX" "$SY" "$SZ")" = "$PLACE" ] || fail "the placed block is $(block_name "$SX" "$SY" "$SZ"), expected $PLACE"
facing=$(block_facing "$SX" "$SY" "$SZ")
echo "placed: $(block_state "$SX" "$SY" "$SZ")"
ctl look-at block "$SX" "$SY" "$SZ" "${facing:-north}" >/dev/null || true
ctl wait 6

if [ "$COUNTERFACTUAL" = 1 ]; then
    say "counterfactual: a vanilla barrel answers 'not a storage scanner' to the same commands"
    line=$(scan "$SX" "$SY" "$SZ")
    echo "scan: $line"
    echo "$line" | grep -q 'not a storage scanner' || fail "the barrel answered as a scanner: $line"
    line=$(radius_cmd "$SX" "$SY" "$SZ" 2)
    echo "radius: $line"
    echo "$line" | grep -q 'not a storage scanner' || fail "the barrel took a radius: $line"
    echo "PASS: a barrel is not a storage scanner — /rftoolsstorage scan and radius refuse it — so the scan's answers come from the port's own block, not from any block with a block entity"
    exit 0
fi

[ -n "$facing" ] || fail "the scanner block has no facing property"

say "a fresh scanner has no power: the scan refuses and reads nothing"
line=$(scan "$SX" "$SY" "$SZ")
echo "scan: $line"
echo "$line" | grep -q "^$SCANNER: no power (0/$MAX_FE FE)$" || fail "a fresh scanner answered: $line"
case "$line" in
    *minecraft:stone*) fail "an unpowered scan read an inventory: $line" ;;
    *) ;;
esac

say "charged to 5,000 FE, the default radius 1 finds nothing two blocks away"
set_energy "$SX" "$SY" "$SZ" 5000
charged=$(energy_of "$SX" "$SY" "$SZ")
echo "saved buffer: $charged"
[ "$charged" = 5000 ] || fail "the buffer reads $charged, expected 5000"

say "a chest two blocks away holds 64 stone; one three away holds 32 dirt"
CHEST_X=$((SX + 2))
FAR_X=$((SX + 3))
fill_chest "$CHEST_X" "$SY" "$SZ" minecraft:stone 64
fill_chest "$FAR_X" "$SY" "$SZ" minecraft:dirt 32

line=$(scan "$SX" "$SY" "$SZ")
spent=$(energy_of "$SX" "$SY" "$SZ")
echo "scan: $line; buffer now $spent"
case "$line" in
    *minecraft:stone*) fail "radius 1 read a chest two blocks away: $line" ;;
    *) ;;
esac
echo "$line" | grep -q "empty ($((5000 - PRICE))/$MAX_FE FE)" || fail "the radius-1 scan answered: $line"
[ "$spent" = "$((5000 - PRICE))" ] || fail "the scan left $spent FE, expected $((5000 - PRICE))"

say "/rftoolsstorage radius 2 widens the box (the GUI's radius slider)"
line=$(radius_cmd "$SX" "$SY" "$SZ" 2)
echo "radius: $line"
echo "$line" | grep -q "^$SCANNER: radius 2$" || fail "the radius command answered: $line"
saved_radius=$(data_block "$SX" "$SY" "$SZ" radius)
echo "saved radius: $saved_radius"
[ "$saved_radius" = 2 ] || fail "the saved radius is $saved_radius, expected 2"

say "THE SLICE'S ASSERTION: the scan answers the chest two blocks away (minecraft:stone 64)"
line=$(scan "$SX" "$SY" "$SZ")
spent=$(energy_of "$SX" "$SY" "$SZ")
echo "scan: $line; buffer now $spent"
echo "$line" | grep -q "^$SCANNER: minecraft:stone 64 (4800/$MAX_FE FE)$" || fail "the radius-2 scan answered: $line"
[ "$spent" = "$((5000 - 2 * PRICE))" ] || fail "two scans left $spent FE, expected $((5000 - 2 * PRICE))"
case "$line" in
    *minecraft:dirt*) fail "the scan read the chest three blocks away at radius 2: $line" ;;
    *) ;;
esac

say "radius 3 brings the chest three away too: both kinds, one entry each"
line=$(radius_cmd "$SX" "$SY" "$SZ" 3)
echo "radius: $line"
line=$(scan "$SX" "$SY" "$SZ")
spent=$(energy_of "$SX" "$SY" "$SZ")
echo "scan: $line; buffer now $spent"
echo "$line" | grep -q '^'"$SCANNER"': minecraft:dirt 32, minecraft:stone 64 (' || fail "the radius-3 scan answered: $line"
[ "$spent" = "$((5000 - 3 * PRICE))" ] || fail "three scans left $spent FE, expected $((5000 - 3 * PRICE))"

say "THE SCAN FILTER: the GUI list's search box — every word is '@modid' (a namespace prefix) or a case-insensitive name contains"
# The box is the radius-3 one: a chest two blocks away with 64 stone, one three
# away with 32 dirt (the brief's rig). Each query is paid like the unfiltered scan
# (upstream's search narrows the list a request is made from, and this readout is
# that list — slice 5's deviation 1), so the buffer walks 5,000 -> 4,900 -> 4,800
# -> 4,700 -> 4,600 and the differential scan leaves it at 4,500.
set_energy "$SX" "$SY" "$SZ" 5000
line=$(scan_query "$SX" "$SY" "$SZ" "@minecraft")
spent=$(energy_of "$SX" "$SY" "$SZ")
echo "scan @minecraft: $line; buffer now $spent"
echo "$line" | grep -q "^$SCANNER: minecraft:dirt 32, minecraft:stone 64 (4900/$MAX_FE FE)$" \
    || fail "the '@minecraft' scan answered: $line"
[ "$spent" = "$((5000 - PRICE))" ] || fail "the '@minecraft' scan left $spent FE, expected $((5000 - PRICE))"

line=$(scan_query "$SX" "$SY" "$SZ" dirt)
spent=$(energy_of "$SX" "$SY" "$SZ")
echo "scan dirt: $line; buffer now $spent"
echo "$line" | grep -q "^$SCANNER: minecraft:dirt 32 (4800/$MAX_FE FE)$" \
    || fail "the 'dirt' scan answered: $line"
[ "$spent" = "$((5000 - 2 * PRICE))" ] || fail "the 'dirt' scan left $spent FE, expected $((5000 - 2 * PRICE))"

if [ "$SCAN_SELFTEST" = 1 ]; then
    say "SCAN_SELFTEST: assert the 'dirt' query DID list the stone (must fail)"
    case "$line" in
        *minecraft:stone*)
            fail "the 'dirt' query listed the stone too ($line), so the filter is broken and this inverted assertion wrongly held" ;;
        *)
            fail "the 'dirt' query listed only minecraft:dirt 32 and not the stone 64 two blocks away ($line), so this inverted assertion fails as it must" ;;
    esac
fi

line=$(scan_query "$SX" "$SY" "$SZ" stone)
spent=$(energy_of "$SX" "$SY" "$SZ")
echo "scan stone: $line; buffer now $spent"
echo "$line" | grep -q "^$SCANNER: minecraft:stone 64 (4700/$MAX_FE FE)$" \
    || fail "the 'stone' scan answered: $line"
[ "$spent" = "$((5000 - 3 * PRICE))" ] || fail "the 'stone' scan left $spent FE, expected $((5000 - 3 * PRICE))"
case "$line" in
    *minecraft:dirt*) fail "the 'stone' query listed the dirt: $line" ;;
    *) ;;
esac

line=$(scan_query "$SX" "$SY" "$SZ" "@nomatch")
spent=$(energy_of "$SX" "$SY" "$SZ")
echo "scan @nomatch: $line; buffer now $spent"
echo "$line" | grep -q "^$SCANNER: empty (4600/$MAX_FE FE)$" \
    || fail "the '@nomatch' scan answered: $line"
[ "$spent" = "$((5000 - 4 * PRICE))" ] || fail "the '@nomatch' scan left $spent FE, expected $((5000 - 4 * PRICE)) (the price is paid even when nothing matches)"
case "$line" in
    *minecraft:*) fail "the '@nomatch' query listed an item: $line" ;;
    *) ;;
esac

say "the unfiltered scan still lists both — the differential for the filter"
line=$(scan "$SX" "$SY" "$SZ")
spent=$(energy_of "$SX" "$SY" "$SZ")
echo "scan (no query): $line; buffer now $spent"
echo "$line" | grep -q "^$SCANNER: minecraft:dirt 32, minecraft:stone 64 (4500/$MAX_FE FE)$" \
    || fail "the unfiltered scan after the queries answered: $line"
[ "$spent" = "$((5000 - 5 * PRICE))" ] || fail "the differential scan left $spent FE, expected $((5000 - 5 * PRICE))"

say "THE SORT CHOICE: the GUI list's sort — Amount+, Amount-, Mod, Name (Tag is blocked at this pin)"
# The brief's rig: a chest two away with 32 stone, one three away with 64 dirt,
# the buffer back at 5,000 and radius 3. The counts are the opposite of the
# search phase's, so Amount- (dirt first) and Name (dirt first) agree while
# Amount+ (stone first) differs — the differential that proves the order is the
# mode, not the rig. Every scan still costs one rfPerRequest.
fill_chest "$CHEST_X" "$SY" "$SZ" minecraft:stone 32
fill_chest "$FAR_X" "$SY" "$SZ" minecraft:dirt 64
set_energy "$SX" "$SY" "$SZ" 5000
line=$(sort_cmd "$SX" "$SY" "$SZ" 'Amount-')
echo "sort Amount-: $line"
echo "$line" | grep -q "^$SCANNER: sort Amount-$" || fail "the sort command answered: $line"
saved_sort=$(data_block "$SX" "$SY" "$SZ" sortMode)
echo "saved sortMode: $saved_sort"
[ "$saved_sort" = AMOUNT_DESCENDING ] || fail "the saved sortMode is '$saved_sort', expected AMOUNT_DESCENDING"
line=$(scan "$SX" "$SY" "$SZ")
spent=$(energy_of "$SX" "$SY" "$SZ")
echo "scan Amount-: $line; buffer now $spent"
echo "$line" | grep -q "^$SCANNER: minecraft:dirt 64, minecraft:stone 32 (4900/$MAX_FE FE)$" \
    || fail "the Amount- scan answered: $line"
[ "$spent" = "$((5000 - PRICE))" ] || fail "the Amount- scan left $spent FE, expected $((5000 - PRICE))"

if [ "$SORT_SELFTEST" = 1 ]; then
    say "SORT_SELFTEST: assert the Amount- reply DID start with stone (must fail)"
    case "$line" in
        *"$SCANNER: minecraft:stone "*)
            fail "the Amount- scan started with stone ($line), so the order is broken and this inverted assertion wrongly held" ;;
        *)
            fail "the Amount- scan started with minecraft:dirt 64 and not the stone 32 ($line), so this inverted assertion fails as it must" ;;
    esac
fi

line=$(sort_cmd "$SX" "$SY" "$SZ" 'Amount+')
echo "sort Amount+: $line"
echo "$line" | grep -q "^$SCANNER: sort Amount+$" || fail "the sort command answered: $line"
line=$(scan "$SX" "$SY" "$SZ")
echo "scan Amount+: $line"
echo "$line" | grep -q "^$SCANNER: minecraft:stone 32, minecraft:dirt 64 (4800/$MAX_FE FE)$" \
    || fail "the Amount+ scan answered: $line"

line=$(sort_cmd "$SX" "$SY" "$SZ" Name)
echo "sort Name: $line"
echo "$line" | grep -q "^$SCANNER: sort Name$" || fail "the sort command answered: $line"
line=$(scan "$SX" "$SY" "$SZ")
echo "scan Name: $line"
echo "$line" | grep -q "^$SCANNER: minecraft:dirt 64, minecraft:stone 32 (4700/$MAX_FE FE)$" \
    || fail "the Name scan answered: $line"

say "the Mod order puts a rftoolsstorage stack after both minecraft kinds"
# A third chest (not adjacent to the row, so it cannot merge) holds the port's
# own module item: minecraft sorts before rftoolsstorage.
MODX=$((SX - 2))
MODZ=$SZ
fill_chest "$MODX" "$SY" "$MODZ" rftoolsstorage:storage_module0 1
line=$(sort_cmd "$SX" "$SY" "$SZ" Mod)
echo "sort Mod: $line"
echo "$line" | grep -q "^$SCANNER: sort Mod$" || fail "the sort command answered: $line"
line=$(scan "$SX" "$SY" "$SZ")
echo "scan Mod: $line"
echo "$line" | grep -q "^$SCANNER: minecraft:dirt 64, minecraft:stone 32, rftoolsstorage:storage_module0 1 (4600/$MAX_FE FE)$" \
    || fail "the Mod scan answered: $line"
ctl setblock "$MODX" "$SY" "$MODZ" minecraft:air >/dev/null
ctl wait 4 >/dev/null

# Restore the search phase's rig and the default order for the rest of the run.
fill_chest "$CHEST_X" "$SY" "$SZ" minecraft:stone 64
fill_chest "$FAR_X" "$SY" "$SZ" minecraft:dirt 32
line=$(sort_cmd "$SX" "$SY" "$SZ" Name)
echo "sort back to Name: $line"
line=$(scan "$SX" "$SY" "$SZ")
echo "scan after the sort phase: $line"
echo "$line" | grep -q "^$SCANNER: minecraft:dirt 32, minecraft:stone 64 (" \
    || fail "the restored NAME scan answered: $line"

say "an emptied buffer refuses the scan with no power, and reads nothing"
set_energy "$SX" "$SY" "$SZ" 0
line=$(scan "$SX" "$SY" "$SZ")
spent=$(energy_of "$SX" "$SY" "$SZ")
echo "scan: $line; buffer now $spent"
echo "$line" | grep -q "^$SCANNER: no power (0/$MAX_FE FE)$" || fail "an empty buffer answered: $line"
case "$line" in
    *minecraft:stone*) fail "an unpowered scan read an inventory: $line" ;;
    *) ;;
esac
[ "$spent" = 0 ] || fail "a refused scan changed the buffer to $spent"

say "charged again, the same scan answers again"
set_energy "$SX" "$SY" "$SZ" 5000
line=$(scan "$SX" "$SY" "$SZ")
spent=$(energy_of "$SX" "$SY" "$SZ")
echo "scan: $line; buffer now $spent"
echo "$line" | grep -q 'minecraft:stone 64' || fail "the recharged scan answered: $line"
[ "$spent" = "$((5000 - PRICE))" ] || fail "a scan cost $((5000 - spent)) FE, expected $PRICE"

say "a scan of a block that is not a scanner is refused, and changes nothing"
line=$(scan "$CHEST_X" "$SY" "$SZ")
echo "scan of the chest: $line"
echo "$line" | grep -q '^minecraft:chest: not a storage scanner$' || fail "the chest answered: $line"

say "the modular storage still answers its own readout, and is not a scanner"
STORAGE_AT=$((SZ + 5))
ctl command "clear @a" >/dev/null
ctl setblock "$((X + 5))" "$((Y - 1))" "$STORAGE_AT" minecraft:stone >/dev/null
stand_at "$((X + 5))" "$STORAGE_AT"
ctl give "$STORAGE" 1 >/dev/null || fail "cannot give $STORAGE"
ctl wait 6
ctl select 1 >/dev/null || true
ctl wait 6
place_held "$((X + 5))" "$Y" "$STORAGE_AT" "$STORAGE"
line=$(reply info "$((X + 5))" "$Y" "$STORAGE_AT")
echo "info: $line"
echo "$line" | grep -q "^$STORAGE: 0/0 empty no module$" || fail "the modular storage's readout: $line"
line=$(scan "$((X + 5))" "$Y" "$STORAGE_AT")
echo "scan of the modular storage: $line"
echo "$line" | grep -q "^$STORAGE: not a storage scanner$" || fail "the modular storage answered: $line"

say "the radius, the buffer and the saved sort choice survive a relaunch, and the scan still answers"
line=$(sort_cmd "$SX" "$SY" "$SZ" 'Amount-')
echo "sort before the relaunch: $line"
line=$(scan "$SX" "$SY" "$SZ")
echo "scan before the relaunch: $line"
echo "$line" | grep -q "^$SCANNER: minecraft:stone 64, minecraft:dirt 32 (" \
    || fail "the Amount- scan before the relaunch answered: $line"
before=$(energy_of "$SX" "$SY" "$SZ")
ctl quit >/dev/null 2>&1 || true
sleep 5
rm -f "$SOCK"
launch "$GAME"
ctl wait 20 >/dev/null
after=$(energy_of "$SX" "$SY" "$SZ")
saved_radius=$(data_block "$SX" "$SY" "$SZ" radius)
saved_sort=$(data_block "$SX" "$SY" "$SZ" sortMode)
line=$(scan "$SX" "$SY" "$SZ")
echo "relaunch: buffer $before -> $after, radius $saved_radius, sort $saved_sort; scan: $line"
[ "$after" = "$before" ] || fail "the relaunch changed the buffer $before -> $after"
[ "$saved_radius" = 3 ] || fail "the relaunch changed the radius to $saved_radius"
[ "$saved_sort" = AMOUNT_DESCENDING ] || fail "the relaunch lost the sort choice (saved '$saved_sort')"
echo "$line" | grep -q "^$SCANNER: minecraft:stone 64, minecraft:dirt 32 (" \
    || fail "the scan after the relaunch answered: $line"

say "THE ROUTABLE STAR LIST: a fresh scanner routes nothing, the star filters routing but not the list"
# Two chests two blocks away on different axes — A at S+2 on x, B at S+2 on z —
# so neither joins the other (two adjacent chests are one double chest). The walk
# is x, then y, then z, so B comes before A; a phase with only one of them starred
# cannot be explained by the order.
ROUTABLE_A=$((SX + 2))
ROUTABLE_B=$((SZ + 2))
line=$(sort_cmd "$SX" "$SY" "$SZ" Name)
echo "sort Name: $line"
ctl setblock "$FAR_X" "$SY" "$SZ" minecraft:air >/dev/null
ctl setblock "$ROUTABLE_A" "$SY" "$SZ" minecraft:air >/dev/null
ctl setblock "$ROUTABLE_A" "$SY" "$SZ" minecraft:chest >/dev/null
ctl setblock "$SX" "$SY" "$ROUTABLE_B" minecraft:air >/dev/null
ctl setblock "$SX" "$SY" "$ROUTABLE_B" minecraft:chest >/dev/null
ctl wait 4
line=$(radius_cmd "$SX" "$SY" "$SZ" 2)
echo "radius: $line"
seed_slots "$SX" "$SY" "$SZ" ''
saved=$(data_reply "$SX" "$SY" "$SZ" routable)
echo "saved routable (default): $saved"
case "$saved" in
    *"Found no elements"*) ;;
    *) fail "a fresh scanner has a routable list: $saved" ;;
esac
# 20 FE pays exactly one attempt (the tick charges even when nothing accepts the
# stack — slice 6), so the assertion does not depend on how many ticks the reads
# cost: the stack must still be in the slot and both chests empty.
ctl command "data merge block $SX $SY $SZ {energy: 20}" >/dev/null
seed_slots "$SX" "$SY" "$SZ" '{Slot: 0b, id: "minecraft:stone", count: 64}'
ctl wait 10
in_slot=$(slot_count "$SX" "$SY" "$SZ" 0)
a_total=$(inv_total "$ROUTABLE_A" "$SY" "$SZ")
b_total=$(inv_total "$SX" "$SY" "$ROUTABLE_B")
energy=$(energy_of "$SX" "$SY" "$SZ")
echo "no star: in-slot ${in_slot}, A ${a_total}, B ${b_total}, energy ${energy}"
[ "$in_slot" = 64 ] || fail "with no star the in-slot holds '$in_slot', expected its 64 stone"
[ "$a_total" = 0 ] || fail "with no star chest A took $a_total"
[ "$b_total" = 0 ] || fail "with no star chest B took $b_total"
[ "$energy" = 0 ] || fail "the unstarred attempt left $energy, expected 20 - 20 (one paid attempt)"

line=$(routable_cmd "$SX" "$SY" "$SZ" "$SX" "$SY" "$ROUTABLE_B" on)
echo "star B: $line"
echo "$line" | grep -q "^$SCANNER: routable $SX $SY $ROUTABLE_B on$" || fail "the star command answered: $line"
line=$(routable_cmd "$SX" "$SY" "$SZ" "$ROUTABLE_A" "$SY" "$SZ" on)
echo "star A: $line"
echo "$line" | grep -q "^$SCANNER: routable $ROUTABLE_A $SY $SZ on$" || fail "the star command answered: $line"
line=$(routable_cmd "$SX" "$SY" "$SZ" "$ROUTABLE_A" "$SY" "$SZ" off)
echo "un-star A: $line"
echo "$line" | grep -q "^$SCANNER: routable $ROUTABLE_A $SY $SZ off$" || fail "the un-star command answered: $line"
saved=$(data_reply "$SX" "$SY" "$SZ" routable)
echo "saved routable (B only): $saved"
case "$saved" in
    *"[I; $SX, $SY, $ROUTABLE_B]"*) ;;
    *) fail "the saved routable list does not name B: $saved" ;;
esac
case "$saved" in
    *"[I; $ROUTABLE_A, $SY, $SZ]"*) fail "the un-starred A is still in the saved list: $saved" ;;
    *) ;;
esac

# The 64 stone the unstarred tick could not move is still in the in-slot: the
# star is what lets the very same stack go, for one rfPerInsert.
ctl command "data merge block $SX $SY $SZ {energy: 5000}" >/dev/null
ctl wait 10
in_slot=$(slot_count "$SX" "$SY" "$SZ" 0)
a_total=$(inv_total "$ROUTABLE_A" "$SY" "$SZ")
b_total=$(inv_total "$SX" "$SY" "$ROUTABLE_B")
energy=$(energy_of "$SX" "$SY" "$SZ")
echo "B starred, A unstarred: in-slot '${in_slot}', A ${a_total}, B ${b_total}, energy ${energy}"
[ "$in_slot" = "" ] || fail "the starred walk left $in_slot stone in the in-slot"
[ "$a_total" = 0 ] || fail "the un-starred chest A took $a_total stone"
[ "$b_total" = 64 ] || fail "the starred chest B holds $b_total, expected 64"
[ "$energy" = "$((5000 - 20))" ] || fail "the starred walk left $energy, expected one rfPerInsert off 5000"

if [ "$ROUTABLE_SELFTEST" = 1 ]; then
    say "ROUTABLE_SELFTEST: assert the un-starred chest DID take the stack (must fail)"
    fail "the un-starred chest A stayed empty (${a_total}) and the starred B took the 64 stone (energy ${energy}), so the star filtered routing; this inverted assertion fails as it must"
fi

say "the scan still lists the un-starred inventory: the star filters routing, not the list"
fill_chest "$ROUTABLE_A" "$SY" "$SZ" minecraft:dirt 32
ctl command "data merge block $SX $SY $SZ {energy: 5000}" >/dev/null
line=$(scan "$SX" "$SY" "$SZ")
spent=$(energy_of "$SX" "$SY" "$SZ")
echo "scan with A unstarred: $line; buffer now $spent"
echo "$line" | grep -q "^$SCANNER: minecraft:dirt 32, minecraft:stone 64 (4900/$MAX_FE FE)$" \
    || fail "the scan of the un-starred chest answered: $line"
[ "$spent" = "$((5000 - PRICE))" ] || fail "the scan left $spent FE, expected its $PRICE"

say "re-starring A makes it the walk's recipient again"
line=$(routable_cmd "$SX" "$SY" "$SZ" "$ROUTABLE_A" "$SY" "$SZ" on)
echo "star A again: $line"
line=$(routable_cmd "$SX" "$SY" "$SZ" "$SX" "$SY" "$ROUTABLE_B" off)
echo "un-star B: $line"
ctl command "data merge block $SX $SY $SZ {energy: 5000}" >/dev/null
seed_slots "$SX" "$SY" "$SZ" '{Slot: 0b, id: "minecraft:stone", count: 64}'
ctl wait 10
in_slot=$(slot_count "$SX" "$SY" "$SZ" 0)
a_total=$(inv_total "$ROUTABLE_A" "$SY" "$SZ")
b_total=$(inv_total "$SX" "$SY" "$ROUTABLE_B")
energy=$(energy_of "$SX" "$SY" "$SZ")
echo "A re-starred, B unstarred: in-slot '${in_slot}', A ${a_total}, B ${b_total}, energy ${energy}"
[ "$in_slot" = "" ] || fail "the re-starred walk left $in_slot stone in the in-slot"
[ "$a_total" = "$((32 + 64))" ] || fail "the re-starred chest A holds $a_total, expected its 32 dirt and 64 stone"
[ "$b_total" = 64 ] || fail "the un-starred chest B changed to $b_total"

say "the saved star list survives a relaunch, and the starred inventory still receives"
ctl quit >/dev/null 2>&1 || true
sleep 5
rm -f "$SOCK"
launch "$GAME"
ctl wait 20 >/dev/null
saved=$(data_reply "$SX" "$SY" "$SZ" routable)
echo "saved routable after the relaunch: $saved"
case "$saved" in
    *"[I; $ROUTABLE_A, $SY, $SZ]"*) ;;
    *) fail "the relaunch lost the star on A: $saved" ;;
esac
case "$saved" in
    *"[I; $SX, $SY, $ROUTABLE_B]"*) fail "the relaunch kept B's un-star: $saved" ;;
    *) ;;
esac
ctl command "data merge block $SX $SY $SZ {energy: 5000}" >/dev/null
seed_slots "$SX" "$SY" "$SZ" '{Slot: 0b, id: "minecraft:stone", count: 64}'
ctl wait 10
in_slot=$(slot_count "$SX" "$SY" "$SZ" 0)
a_total=$(inv_total "$ROUTABLE_A" "$SY" "$SZ")
b_total=$(inv_total "$SX" "$SY" "$ROUTABLE_B")
energy=$(energy_of "$SX" "$SY" "$SZ")
echo "after the relaunch: in-slot '${in_slot}', A ${a_total}, B ${b_total}, energy ${energy}"
[ "$in_slot" = "" ] || fail "the relaunched walk left $in_slot stone in the in-slot"
[ "$a_total" = "$((32 + 128))" ] || fail "the relaunched chest A holds $a_total, expected 160"
[ "$b_total" = 64 ] || fail "the relaunched un-starred chest B changed to $b_total"
# B leaves the box for the rest of the run; A (the chest two away on x) stays
# starred, so the inject/request/give/insert phases route to it as before.
ctl setblock "$SX" "$SY" "$ROUTABLE_B" minecraft:air >/dev/null
ctl wait 4

say "THE INJECT TICK: 64 stone in the in-slot goes to the chest two blocks away, for one rfPerInsert"
# The chest must be empty (and alone: two adjacent chests are one double chest), so
# its Items[0] can only be the stack the tick pushed there. The star list filters
# every routing walk (slice 12), so the chest this phase routes into must be
# starred: A's position already is, and the call is the explicit assertion of it.
CHEST_X=$((SX + 2))
ctl setblock "$CHEST_X" "$SY" "$SZ" minecraft:air >/dev/null
ctl setblock "$CHEST_X" "$SY" "$SZ" minecraft:chest >/dev/null
ctl wait 4
line=$(routable_cmd "$SX" "$SY" "$SZ" "$CHEST_X" "$SY" "$SZ" on)
echo "star the inject chest: $line"
line=$(radius_cmd "$SX" "$SY" "$SZ" 2)
echo "radius: $line"
ctl command "data merge block $SX $SY $SZ {energy: 5000}" >/dev/null
ctl wait 4
echo "before the seed: in-slot '$(slot_count "$SX" "$SY" "$SZ" 0)' chest total $(inv_total "$CHEST_X" "$SY" "$SZ") energy $(energy_of "$SX" "$SY" "$SZ")"
case "$(data_reply "$SX" "$SY" "$SZ" 'Items[0].count')" in
    *"Found no elements"*) ;;
    *) fail "the scanner's in-slot is not empty before the seed" ;;
esac
seed_slots "$SX" "$SY" "$SZ" '{Slot: 0b, id: "minecraft:stone", count: 64}'
echo "after the seed: in-slot $(slot_count "$SX" "$SY" "$SZ" 0) energy $(energy_of "$SX" "$SY" "$SZ")"
# The merge, the read above and the tick: ten ticks are plenty for one push.
ctl wait 10
in_slot=$(slot_count "$SX" "$SY" "$SZ" 0)
chest_id=$(slot_id "$CHEST_X" "$SY" "$SZ" 0)
chest_count=$(slot_count "$CHEST_X" "$SY" "$SZ" 0)
energy=$(energy_of "$SX" "$SY" "$SZ")
echo "after 10 ticks: in-slot '${in_slot}', chest Items[0] = ${chest_count} x ${chest_id}, energy ${energy}"
[ "$in_slot" = "" ] || fail "the in-slot still holds $in_slot stone after the tick"
[ "$chest_id" = "minecraft:stone" ] || fail "the chest's Items[0] is '$chest_id', expected minecraft:stone"
[ "$chest_count" = 64 ] || fail "the chest's Items[0] holds $chest_count, expected 64"
[ "$energy" = "$((5000 - 20))" ] || fail "the buffer is $energy, expected one rfPerInsert off 5000 (4980)"

if [ "$SELFTEST" = 1 ]; then
    say "SELFTEST: assert the tick did NOT push the stone into the chest (must fail)"
    fail "the tick moved 64 stone from the in-slot into the chest two blocks away (energy ${energy}), so this inverted assertion fails as it must (selftest, must fail)"
fi

say "counterfactual: buffer 0, another 64 stone in the in-slot -> the chest keeps 64 and the slot keeps the stone"
ctl command "data merge block $SX $SY $SZ {energy: 0}" >/dev/null
seed_slots "$SX" "$SY" "$SZ" '{Slot: 0b, id: "minecraft:stone", count: 64}'
ctl wait 10
in_slot=$(slot_count "$SX" "$SY" "$SZ" 0)
chest=$(inv_total "$CHEST_X" "$SY" "$SZ")
energy=$(energy_of "$SX" "$SY" "$SZ")
echo "buffer 0: in-slot ${in_slot}, chest total ${chest}, energy ${energy}"
[ "$in_slot" = 64 ] || fail "with no power the in-slot holds '$in_slot', expected its 64 stone"
[ "$chest" = 64 ] || fail "with no power the chest holds $chest, expected its 64"
[ "$energy" = 0 ] || fail "a refused tick changed the buffer to $energy"

say "recharged, the same stack goes: the stall was the power, not the walk"
ctl command "data merge block $SX $SY $SZ {energy: 5000}" >/dev/null
ctl wait 10
in_slot=$(slot_count "$SX" "$SY" "$SZ" 0)
chest=$(inv_total "$CHEST_X" "$SY" "$SZ")
energy=$(energy_of "$SX" "$SY" "$SZ")
echo "recharged: in-slot '${in_slot}', chest total ${chest}, energy ${energy}"
[ "$in_slot" = "" ] || fail "the recharged scanner still holds $in_slot stone"
[ "$chest" = 128 ] || fail "the chest holds $chest after the second stack, expected 128"
[ "$energy" = "$((5000 - 20))" ] || fail "the second stack cost more than one rfPerInsert ($energy)"

say "the automation input (slot 2) routes through the same tick"
seed_slots "$SX" "$SY" "$SZ" '{Slot: 2b, id: "minecraft:stone", count: 32}'
ctl wait 10
auto_slot=$(slot_count "$SX" "$SY" "$SZ" 2)
chest=$(inv_total "$CHEST_X" "$SY" "$SZ")
energy=$(energy_of "$SX" "$SY" "$SZ")
echo "auto slot: '${auto_slot}', chest total ${chest}, energy ${energy}"
[ "$auto_slot" = "" ] || fail "the auto slot still holds $auto_slot"
[ "$chest" = 160 ] || fail "the chest holds $chest after the auto slot, expected 160"
[ "$energy" = "$((5000 - 2 * 20))" ] || fail "two inserts left $energy, expected 5000 - 2 x 20"

say "items the game puts in the container are routed too (ctl container -> the tick)"
chest_before=$(inv_total "$CHEST_X" "$SY" "$SZ")
energy_before=$(energy_of "$SX" "$SY" "$SZ")
ctl container "$SX" "$SY" "$SZ" minecraft:stone 3 >/dev/null
ctl wait 10
chest=$(inv_total "$CHEST_X" "$SY" "$SZ")
energy=$(energy_of "$SX" "$SY" "$SZ")
echo "container path: chest ${chest_before} -> ${chest}, energy ${energy_before} -> ${energy}"
[ "$chest" = "$((chest_before + 3))" ] || fail "the container's 3 stone did not reach the chest (${chest_before} -> ${chest})"
[ "$energy" = "$((energy_before - 20))" ] || fail "the container's stack cost $((energy_before - energy)), expected one rfPerInsert"

say "a stack nothing accepts still costs its attempt: 20 FE pays one, 19 pays none"
ctl setblock "$CHEST_X" "$SY" "$SZ" minecraft:air >/dev/null
ctl setblock "$CHEST_X" "$SY" "$SZ" minecraft:barrel >/dev/null
ctl wait 4
seed_slots "$CHEST_X" "$SY" "$SZ" "$(full_slots minecraft:stone)"
ctl wait 4
echo "the full barrel holds $(slot_count "$CHEST_X" "$SY" "$SZ" 0) x 27 slots of stone"
ctl command "data merge block $SX $SY $SZ {energy: 20}" >/dev/null
seed_slots "$SX" "$SY" "$SZ" '{Slot: 0b, id: "minecraft:dirt", count: 64}'
ctl wait 20
in_slot=$(slot_count "$SX" "$SY" "$SZ" 0)
energy=$(energy_of "$SX" "$SY" "$SZ")
echo "20 FE: in-slot ${in_slot} dirt, energy ${energy}"
[ "$in_slot" = 64 ] || fail "the refused dirt left the in-slot ($in_slot)"
[ "$energy" = 0 ] || fail "the refused attempt left $energy, expected 20 - 20"
ctl command "data merge block $SX $SY $SZ {energy: 19}" >/dev/null
ctl wait 20
in_slot=$(slot_count "$SX" "$SY" "$SZ" 0)
energy=$(energy_of "$SX" "$SY" "$SZ")
echo "19 FE: in-slot ${in_slot} dirt, energy ${energy}"
[ "$energy" = 19 ] || fail "19 FE paid for an attempt ($energy)"
[ "$in_slot" = 64 ] || fail "the refused dirt left the in-slot ($in_slot)"

say "the walk passes a refusing inventory for the one behind it (a full barrel at S+1, a chest at S+2)"
BARREL_X=$((SX + 1))
ctl setblock "$BARREL_X" "$SY" "$SZ" minecraft:barrel >/dev/null
ctl wait 4
line=$(routable_cmd "$SX" "$SY" "$SZ" "$BARREL_X" "$SY" "$SZ" on)
echo "star the refusing barrel: $line"
seed_slots "$BARREL_X" "$SY" "$SZ" "$(full_slots minecraft:stone)"
ctl wait 4
ctl setblock "$CHEST_X" "$SY" "$SZ" minecraft:air >/dev/null
ctl setblock "$CHEST_X" "$SY" "$SZ" minecraft:chest >/dev/null
ctl wait 4
# The dirt from the 19-FE phase is still in the slot and 19 cannot buy an attempt:
# seed the same stack (so the phase starts from one known stack), then pay.
seed_slots "$SX" "$SY" "$SZ" '{Slot: 0b, id: "minecraft:dirt", count: 64}'
ctl command "data merge block $SX $SY $SZ {energy: 5000}" >/dev/null
ctl wait 10
in_slot=$(slot_count "$SX" "$SY" "$SZ" 0)
barrel_first=$(slot_count "$BARREL_X" "$SY" "$SZ" 0)
barrel_last=$(slot_count "$BARREL_X" "$SY" "$SZ" 26)
chest_dirt=$(slot_id "$CHEST_X" "$SY" "$SZ" 0)
chest_count=$(slot_count "$CHEST_X" "$SY" "$SZ" 0)
echo "walk: in-slot '${in_slot}', barrel ${barrel_first}..${barrel_last} stone, chest ${chest_count} x ${chest_dirt}"
[ "$in_slot" = "" ] || fail "the walk left $in_slot dirt in the in-slot"
[ "$barrel_first" = 64 ] && [ "$barrel_last" = 64 ] || fail "the full barrel changed ($barrel_first..$barrel_last)"
[ "$chest_dirt" = "minecraft:dirt" ] || fail "the chest behind the barrel holds '${chest_dirt}'"
[ "$chest_count" = 64 ] || fail "the chest behind the barrel holds $chest_count, expected 64"

say "the out slot (1) is declared and never written by the tick"
out_slot=$(data_reply "$SX" "$SY" "$SZ" 'Items[1].count')
echo "out slot reply: $out_slot"
case "$out_slot" in
    *"Found no elements"*) ;;
    *) fail "the tick wrote the out slot: $out_slot" ;;
esac
echo "scanner container: $(ctl container "$SX" "$SY" "$SZ" | jq -c .)"

say "THE REQUEST PATH: /rftoolsstorage request <pos> minecraft:stone 32 pulls from the chest"
# One chest two blocks away is the only inventory in radius 2: the full barrel at
# S+1 and the dirt chest at S+3 the inject phases left are removed. The chest is
# alone (two adjacent chests would merge into one double chest).
ctl setblock "$((SX + 1))" "$SY" "$SZ" minecraft:air >/dev/null
ctl setblock "$((SX + 3))" "$SY" "$SZ" minecraft:air >/dev/null
ctl setblock "$CHEST_X" "$SY" "$SZ" minecraft:air >/dev/null
ctl setblock "$CHEST_X" "$SY" "$SZ" minecraft:chest >/dev/null
ctl wait 4
seed_slots "$CHEST_X" "$SY" "$SZ" '{Slot: 0b, id: "minecraft:stone", count: 64}, {Slot: 1b, id: "minecraft:stone", count: 64}'
# Clear the scanner's own slots (the out slot included) and charge the buffer.
seed_slots "$SX" "$SY" "$SZ" ''
line=$(radius_cmd "$SX" "$SY" "$SZ" 2)
echo "radius: $line"
ctl command "data merge block $SX $SY $SZ {energy: 5000}" >/dev/null
ctl command "clear @a" >/dev/null
ctl wait 6
stand_at "$SX" "$SZ"
ctl wait 6
chest_before=$(inv_total "$CHEST_X" "$SY" "$SZ")
energy_before=$(energy_of "$SX" "$SY" "$SZ")
echo "before the request: chest ${chest_before} stone, energy ${energy_before}, player stone $(count_item minecraft:stone)"
[ "$chest_before" = 128 ] || fail "the chest holds $chest_before stone before the request, expected 128"
[ "$energy_before" = 5000 ] || fail "the buffer is $energy_before before the request, expected 5000"

line=$(request_cmd "$SX" "$SY" "$SZ" minecraft:stone 32)
echo "request 32 stone: $line"
echo "$line" | grep -q "^$SCANNER: pulled 32 minecraft:stone (4990/$MAX_FE FE)$" || fail "the request answered: $line"
chest_after=$(inv_total "$CHEST_X" "$SY" "$SZ")
energy_after=$(energy_of "$SX" "$SY" "$SZ")
held=$(count_item minecraft:stone)
echo "after the request: chest ${chest_after} stone, energy ${energy_after}, player stone ${held}"
[ "$chest_after" = 96 ] || fail "the chest holds $chest_after after pulling 32, expected 96"
[ "$energy_after" = "$((5000 - 10))" ] || fail "the request cost $((5000 - energy_after)) FE, expected 10 (a tenth of rfPerRequest)"
[ "$held" = 32 ] || fail "the player holds $held stone, expected the 32 pulled (requestStraightToInventory's default)"

if [ "$REQUEST_SELFTEST" = 1 ]; then
    say "REQUEST_SELFTEST: assert the request did NOT pull the stone (must fail)"
    fail "the request pulled 32 stone out of the chest (128 -> ${chest_after}) and charged 10 FE (5000 -> ${energy_after}), so this inverted assertion fails as it must"
fi

say "a request for a kind nothing holds refuses and charges nothing"
line=$(request_cmd "$SX" "$SY" "$SZ" minecraft:dirt 32)
echo "request 32 dirt: $line"
echo "$line" | grep -q "^$SCANNER: nothing to pull for minecraft:dirt (4990/$MAX_FE FE)$" || fail "the dirt request answered: $line"
chest_after=$(inv_total "$CHEST_X" "$SY" "$SZ")
energy_after=$(energy_of "$SX" "$SY" "$SZ")
echo "after the refused dirt request: chest ${chest_after} stone, energy ${energy_after}, player dirt $(count_item minecraft:dirt)"
[ "$chest_after" = 96 ] || fail "the refused dirt request changed the chest to $chest_after"
[ "$energy_after" = "$((5000 - 10))" ] || fail "the refused dirt request charged ($energy_after)"
[ "$(count_item minecraft:dirt)" = 0 ] || fail "the refused dirt request gave the player dirt"

say "with the buffer below the price the same request is refused with the price line"
ctl command "data merge block $SX $SY $SZ {energy: 9}" >/dev/null
ctl wait 6
line=$(request_cmd "$SX" "$SY" "$SZ" minecraft:stone 32)
echo "request 32 stone at 9 FE: $line"
echo "$line" | grep -q 'costs 10' || fail "the refusal does not print the price: $line"
echo "$line" | grep -q "9/$MAX_FE FE" || fail "the refusal does not print the buffer: $line"
chest_after=$(inv_total "$CHEST_X" "$SY" "$SZ")
energy_after=$(energy_of "$SX" "$SY" "$SZ")
echo "after the 9-FE refusal: chest ${chest_after} stone, energy ${energy_after}, player stone $(count_item minecraft:stone)"
[ "$chest_after" = 96 ] || fail "a request without the power changed the chest to $chest_after"
[ "$energy_after" = 9 ] || fail "a refused request changed the buffer to $energy_after"

say "the same request through ctl command goes straight to the player too (the reference's default)"
ctl command "data merge block $SX $SY $SZ {energy: 5000}" >/dev/null
ctl wait 6
out_reply=$(ctl command "/rftoolsstorage request $SX $SY $SZ minecraft:stone 16" 2>&1 || true)
echo "command request 16 stone: $out_reply"
ctl wait 8
out_count=$(data_reply "$SX" "$SY" "$SZ" 'Items[1].count')
chest_after=$(inv_total "$CHEST_X" "$SY" "$SZ")
energy_after=$(energy_of "$SX" "$SY" "$SZ")
echo "after the command request: out slot reply '${out_count}', chest ${chest_after} stone, energy ${energy_after}, player stone $(count_item minecraft:stone)"
case "$out_count" in
    *"Found no elements"*) ;;
    *) fail "the out slot kept the delivered stack: $out_count" ;;
esac
[ "$chest_after" = 80 ] || fail "the chest holds $chest_after after the 16-stone pull, expected 80"
[ "$energy_after" = "$((5000 - 10))" ] || fail "the command request cost $((5000 - energy_after)) FE, expected 10"
[ "$(count_item minecraft:stone)" = 48 ] || fail "the player holds $(count_item minecraft:stone) stone, expected 32 + 16"

say "counterfactual: an out slot holding another kind refuses the request and leaves the chest alone"
ctl command "data merge block $SX $SY $SZ {energy: 5000}" >/dev/null
seed_slots "$SX" "$SY" "$SZ" '{Slot: 1b, id: "minecraft:dirt", count: 1}'
ctl wait 6
line=$(request_cmd "$SX" "$SY" "$SZ" minecraft:stone 32)
echo "request 32 stone with a dirt out slot: $line"
echo "$line" | grep -q 'out slot holds minecraft:dirt' || fail "the out-slot refusal answered: $line"
chest_after=$(inv_total "$CHEST_X" "$SY" "$SZ")
energy_after=$(energy_of "$SX" "$SY" "$SZ")
echo "after the out-slot counterfactual: chest ${chest_after} stone, energy ${energy_after}, player stone $(count_item minecraft:stone)"
[ "$chest_after" = 80 ] || fail "the out-slot counterfactual pulled from the chest ($chest_after)"
[ "$energy_after" = 5000 ] || fail "the out-slot counterfactual charged ($energy_after)"

say "THE GIVE PATH: /rftoolsstorage give <pos> minecraft:stone hands the stack straight to the player"
# The give path is the storage control screen module's click
# (`giveToPlayerFromScreen`): it has **no out slot at all**, so the dirt the request
# counterfactual left in slot 1 is not a guard here — it must still be there after
# the give. One chest two blocks away is the only inventory in radius 2, and the
# scanner's own in/auto slots stay empty (the tick runs during every `ctl wait`).
seed_slots "$CHEST_X" "$SY" "$SZ" '{Slot: 0b, id: "minecraft:stone", count: 64}'
ctl command "data merge block $SX $SY $SZ {energy: 5000}" >/dev/null
ctl command "clear @a" >/dev/null
ctl wait 6
stand_at "$SX" "$SZ"
ctl wait 6
chest_before=$(inv_total "$CHEST_X" "$SY" "$SZ")
energy_before=$(energy_of "$SX" "$SY" "$SZ")
# The counterfactual seeded the out slot with `/data merge block … {Items: [{Slot:
# 1b, …}]}`, which writes **one list entry** carrying `Slot: 1b`: the list's first
# entry is the out slot (a merge replaces the whole list, so nothing else is in it).
out_before_slot=$(data_value "$SX" "$SY" "$SZ" 'Items[0].Slot')
out_before=$(slot_id "$SX" "$SY" "$SZ" 0)
echo "before the give: chest ${chest_before} stone, energy ${energy_before}, player stone $(count_item minecraft:stone), out slot '${out_before}' (Slot ${out_before_slot})"
[ "$chest_before" = 64 ] || fail "the chest holds $chest_before stone before the give, expected 64"
[ "$energy_before" = 5000 ] || fail "the buffer is $energy_before before the give, expected 5000"
[ "$out_before_slot" = "1b" ] || fail "the first Items entry carries Slot '$out_before_slot', expected the out slot's 1b"
[ "$out_before" = "minecraft:dirt" ] || fail "the out slot holds '$out_before', expected the request counterfactual's dirt"

line=$(give_cmd "$SX" "$SY" "$SZ" minecraft:stone)
echo "give stone: $line"
echo "$line" | grep -q "^$SCANNER: gave 64 minecraft:stone (4900/$MAX_FE FE)$" || fail "the give answered: $line"
chest_after=$(inv_total "$CHEST_X" "$SY" "$SZ")
energy_after=$(energy_of "$SX" "$SY" "$SZ")
held=$(count_item minecraft:stone)
out_after_slot=$(data_value "$SX" "$SY" "$SZ" 'Items[0].Slot')
out_after=$(slot_id "$SX" "$SY" "$SZ" 0)
echo "after the give: chest ${chest_after} stone, energy ${energy_after}, player stone ${held}, out slot '${out_after}' (Slot ${out_after_slot})"
[ "$chest_after" = 0 ] || fail "the chest holds $chest_after after giving its 64, expected 0"
[ "$energy_after" = "$((5000 - PRICE))" ] || fail "the give cost $((5000 - energy_after)) FE, expected $PRICE (the whole price, a stack or one item)"
[ "$held" = 64 ] || fail "the player holds $held stone, expected the 64 given"
[ "$out_after_slot" = "1b" ] && [ "$out_after" = "minecraft:dirt" ] \
    || fail "the give touched the out slot (now '${out_after}' at Slot '${out_after_slot}'): the give path has no out slot"

if [ "$GIVE_SELFTEST" = 1 ]; then
    say "GIVE_SELFTEST: assert the give did NOT hand the stone over (must fail)"
    fail "the give handed 64 stone to the player (chest 64 -> ${chest_after}, player holds ${held}) and charged $PRICE FE (5000 -> ${energy_after}), so this inverted assertion fails as it must"
fi

say "a give with single hands one item and drains one"
seed_slots "$CHEST_X" "$SY" "$SZ" '{Slot: 0b, id: "minecraft:stone", count: 3}'
seed_slots "$SX" "$SY" "$SZ" ''
ctl wait 6
line=$(give_cmd "$SX" "$SY" "$SZ" minecraft:stone single)
echo "give single stone: $line"
echo "$line" | grep -q "^$SCANNER: gave 1 minecraft:stone (4800/$MAX_FE FE)$" || fail "the single give answered: $line"
chest_after=$(inv_total "$CHEST_X" "$SY" "$SZ")
energy_after=$(energy_of "$SX" "$SY" "$SZ")
held=$(count_item minecraft:stone)
echo "after the single give: chest ${chest_after} stone, energy ${energy_after}, player stone ${held}"
[ "$chest_after" = 2 ] || fail "the chest holds $chest_after after a single give, expected 3 - 1"
[ "$energy_after" = "$((5000 - 2 * PRICE))" ] || fail "the single give cost more than the price ($energy_after)"
[ "$held" = 65 ] || fail "the player holds $held stone after a single give, expected 64 + 1"

say "a give for a kind nothing holds refuses and charges nothing"
line=$(give_cmd "$SX" "$SY" "$SZ" minecraft:dirt)
echo "give dirt: $line"
echo "$line" | grep -q "^$SCANNER: nothing to give for minecraft:dirt (4800/$MAX_FE FE)$" || fail "the dirt give answered: $line"
chest_after=$(inv_total "$CHEST_X" "$SY" "$SZ")
energy_after=$(energy_of "$SX" "$SY" "$SZ")
echo "after the refused dirt give: chest ${chest_after} stone, energy ${energy_after}, player dirt $(count_item minecraft:dirt)"
[ "$chest_after" = 2 ] || fail "the refused dirt give changed the chest to $chest_after"
[ "$energy_after" = "$((5000 - 2 * PRICE))" ] || fail "the refused dirt give charged ($energy_after)"
[ "$(count_item minecraft:dirt)" = 0 ] || fail "the refused dirt give handed the player dirt"

say "counterfactual: buffer 99 refuses the give with the price line and leaves the chest alone"
ctl command "data merge block $SX $SY $SZ {energy: 99}" >/dev/null
ctl wait 6
line=$(give_cmd "$SX" "$SY" "$SZ" minecraft:stone)
echo "give stone at 99 FE: $line"
echo "$line" | grep -q 'costs 100' || fail "the give refusal does not print the price: $line"
echo "$line" | grep -q "99/$MAX_FE FE" || fail "the give refusal does not print the buffer: $line"
chest_after=$(inv_total "$CHEST_X" "$SY" "$SZ")
energy_after=$(energy_of "$SX" "$SY" "$SZ")
held=$(count_item minecraft:stone)
echo "after the 99-FE refusal: chest ${chest_after} stone, energy ${energy_after}, player stone ${held}"
[ "$chest_after" = 2 ] || fail "a give without the power changed the chest to $chest_after"
[ "$energy_after" = 99 ] || fail "a refused give changed the buffer to $energy_after"
[ "$held" = 65 ] || fail "a refused give changed the player's stone to $held"

say "a give on a block that is not a scanner is refused before anything is read"
line=$(give_cmd "$CHEST_X" "$SY" "$SZ" minecraft:stone)
echo "give on the chest: $line"
echo "$line" | grep -q '^minecraft:chest: not a storage scanner$' || fail "the chest took a give: $line"

say "THE INSERT PATH: /rftoolsstorage insert <pos> minecraft:stone pushes the player's stack out, for one rfPerInsert when it emptied"
# The screen's insert button (`injectStackFromScreen`): the player hands a stack
# over, the walk pushes it into the scanned inventories, and the remainder stays in
# the player's slot. The one inventory in radius 2 is the empty chest two blocks
# away (the barrel at S+1 and the dirt chest at S+3 were removed by the request
# phase), so its Items[0] can only be what the insert pushed there.
ctl setblock "$CHEST_X" "$SY" "$SZ" minecraft:air >/dev/null
ctl setblock "$CHEST_X" "$SY" "$SZ" minecraft:chest >/dev/null
ctl wait 4
seed_slots "$SX" "$SY" "$SZ" ''
line=$(radius_cmd "$SX" "$SY" "$SZ" 2)
echo "radius: $line"
ctl command "data merge block $SX $SY $SZ {energy: 5000}" >/dev/null
ctl command "clear @a" >/dev/null
ctl wait 6
stand_at "$SX" "$SZ"
ctl wait 6
ctl give minecraft:stone 64 >/dev/null || fail "cannot give the player 64 stone"
ctl wait 8
held=$(count_item minecraft:stone)
echo "before the insert: chest $(inv_total "$CHEST_X" "$SY" "$SZ") stone, energy $(energy_of "$SX" "$SY" "$SZ"), player stone ${held}"
[ "$held" = 64 ] || fail "the player holds $held stone before the insert, expected 64"

line=$(insert_cmd "$SX" "$SY" "$SZ" minecraft:stone)
echo "insert stone: $line"
echo "$line" | grep -q "^$SCANNER: inserted 64 minecraft:stone (4980/$MAX_FE FE)$" || fail "the insert answered: $line"
chest_id=$(slot_id "$CHEST_X" "$SY" "$SZ" 0)
chest_count=$(slot_count "$CHEST_X" "$SY" "$SZ" 0)
energy_after=$(energy_of "$SX" "$SY" "$SZ")
held=$(count_item minecraft:stone)
echo "after the insert: chest Items[0] = ${chest_count} x ${chest_id}, energy ${energy_after}, player stone ${held}"
[ "$chest_id" = "minecraft:stone" ] || fail "the chest's Items[0] is '$chest_id', expected minecraft:stone"
[ "$chest_count" = 64 ] || fail "the chest's Items[0] holds $chest_count, expected 64"
[ "$energy_after" = "$((5000 - 20))" ] || fail "the insert cost $((5000 - energy_after)) FE, expected exactly one rfPerInsert (4980)"
[ "$held" = 0 ] || fail "the player holds $held stone after handing 64 over, expected 0"

if [ "$INSERT_SELFTEST" = 1 ]; then
    say "INSERT_SELFTEST: assert the insert did NOT move the stone into the chest (must fail)"
    fail "the insert moved 64 stone from the player into the chest (player 64 -> ${held}, chest 0 -> ${chest_count}) and charged one rfPerInsert (5000 -> ${energy_after}), so this inverted assertion fails as it must"
fi

say "an explicit count inserts that many: 10 of the player's 64, one rfPerInsert when they all went in"
ctl command "clear @a" >/dev/null
ctl wait 4
ctl give minecraft:stone 64 >/dev/null || fail "cannot give the player 64 stone"
ctl wait 8
line=$(insert_cmd "$SX" "$SY" "$SZ" minecraft:stone 10)
echo "insert 10 stone: $line"
echo "$line" | grep -q "^$SCANNER: inserted 10 minecraft:stone (4960/$MAX_FE FE)$" || fail "the count insert answered: $line"
chest_after=$(inv_total "$CHEST_X" "$SY" "$SZ")
energy_after=$(energy_of "$SX" "$SY" "$SZ")
held=$(count_item minecraft:stone)
echo "after the 10-stone insert: chest ${chest_after} stone, energy ${energy_after}, player stone ${held}"
[ "$chest_after" = 74 ] || fail "the chest holds $chest_after after 64 + 10, expected 74"
[ "$energy_after" = "$((5000 - 2 * 20))" ] || fail "the count insert left $energy_after, expected 5000 - 2 x 20"
[ "$held" = 54 ] || fail "the player holds $held stone after inserting 10 of 64, expected 54"

say "counterfactual: a barrel with room for 32 takes 32 of the 64 and charges nothing (the stack did not empty)"
ctl setblock "$CHEST_X" "$SY" "$SZ" minecraft:air >/dev/null
ctl setblock "$CHEST_X" "$SY" "$SZ" minecraft:barrel >/dev/null
ctl wait 4
seed_slots "$CHEST_X" "$SY" "$SZ" "$(nearly_full_slots minecraft:stone 32)"
ctl wait 4
ctl command "data merge block $SX $SY $SZ {energy: 5000}" >/dev/null
ctl command "clear @a" >/dev/null
ctl wait 6
ctl give minecraft:stone 64 >/dev/null || fail "cannot give the player 64 stone"
ctl wait 8
line=$(insert_cmd "$SX" "$SY" "$SZ" minecraft:stone)
echo "insert stone into a barrel with room for 32: $line"
echo "$line" | grep -q "^$SCANNER: inserted 32 of 64 minecraft:stone; the rest stays with you, no charge (5000/$MAX_FE FE)$" || fail "the partial insert answered: $line"
barrel_last=$(slot_count "$CHEST_X" "$SY" "$SZ" 26)
energy_after=$(energy_of "$SX" "$SY" "$SZ")
held=$(count_item minecraft:stone)
echo "after the partial insert: barrel slot 26 = ${barrel_last} stone, energy ${energy_after}, player stone ${held}"
[ "$barrel_last" = 64 ] || fail "the barrel's last slot holds $barrel_last, expected 32 + 32"
[ "$energy_after" = 5000 ] || fail "a partial insert charged ($energy_after): the reference charges only an emptied stack"
[ "$held" = 32 ] || fail "the player holds $held stone, expected the 32 that did not fit"

say "counterfactual: a full barrel as the only inventory moves nothing, charges nothing and leaves the player's 64 stone"
ctl setblock "$CHEST_X" "$SY" "$SZ" minecraft:air >/dev/null
ctl setblock "$CHEST_X" "$SY" "$SZ" minecraft:barrel >/dev/null
ctl wait 4
seed_slots "$CHEST_X" "$SY" "$SZ" "$(full_slots minecraft:stone)"
ctl wait 4
ctl command "data merge block $SX $SY $SZ {energy: 5000}" >/dev/null
ctl command "clear @a" >/dev/null
ctl wait 6
ctl give minecraft:stone 64 >/dev/null || fail "cannot give the player 64 stone"
ctl wait 8
line=$(insert_cmd "$SX" "$SY" "$SZ" minecraft:stone)
echo "insert stone into a full barrel: $line"
echo "$line" | grep -q "^$SCANNER: inserted 0 of 64 minecraft:stone; the rest stays with you, no charge (5000/$MAX_FE FE)$" || fail "the full-barrel insert answered: $line"
barrel_first=$(slot_count "$CHEST_X" "$SY" "$SZ" 0)
barrel_last=$(slot_count "$CHEST_X" "$SY" "$SZ" 26)
energy_after=$(energy_of "$SX" "$SY" "$SZ")
held=$(count_item minecraft:stone)
echo "after the full-barrel insert: barrel ${barrel_first}..${barrel_last} stone, energy ${energy_after}, player stone ${held}"
[ "$barrel_first" = 64 ] && [ "$barrel_last" = 64 ] || fail "the full barrel changed ($barrel_first..$barrel_last)"
[ "$energy_after" = 5000 ] || fail "an insert that moved nothing charged ($energy_after)"
[ "$held" = 64 ] || fail "the player holds $held stone, expected the 64 the barrel refused"

say "a box with nothing routable refuses with 'there are no routable inventories' and charges nothing"
ctl setblock "$CHEST_X" "$SY" "$SZ" minecraft:air >/dev/null
ctl wait 4
line=$(insert_cmd "$SX" "$SY" "$SZ" minecraft:stone)
echo "insert stone into a scanner with no inventory in its box: $line"
echo "$line" | grep -q "^$SCANNER: there are no routable inventories (5000/$MAX_FE FE)$" || fail "the empty-box insert answered: $line"
energy_after=$(energy_of "$SX" "$SY" "$SZ")
held=$(count_item minecraft:stone)
echo "after the empty-box refusal: energy ${energy_after}, player stone ${held}"
[ "$energy_after" = 5000 ] || fail "the empty-box refusal charged ($energy_after)"
[ "$held" = 64 ] || fail "the empty-box refusal changed the player's stone to $held"

say "an insert on a block that is not a scanner is refused before anything is read"
ctl setblock "$CHEST_X" "$SY" "$SZ" minecraft:chest >/dev/null
ctl wait 4
line=$(insert_cmd "$CHEST_X" "$SY" "$SZ" minecraft:stone)
echo "insert on the chest: $line"
echo "$line" | grep -q '^minecraft:chest: not a storage scanner$' || fail "the chest took an insert: $line"
ctl setblock "$CHEST_X" "$SY" "$SZ" minecraft:air >/dev/null
ctl wait 2

say "THE EXPORT CHOICE: 'Export to current container' sends the in-slot stack only to the selected inventory"
# The GUI's exportToStarred choice (`StorageScannerData.exportC`): with `current`
# the tick schedules its GUI-slot stack into the one inventory the list's selected
# row names (`getInventoryForBlock`'s lastSelectedInventory) and into nothing else —
# upstream returns from that attempt with the remainder, so a full selected
# container leaves the stack in the slot instead of falling through to the walk.
# The rig is the star phase's: scanner at S, radius 2, two empty chests two away on
# different axes (A at S+2 on x, B at S+2 on z; B comes first in the x-major walk).
EXPORT_A=$((SX + 2))
EXPORT_B=$((SZ + 2))
for at in "$((SX + 1)):$SY:$SZ" "$((SX + 3)):$SY:$SZ" "$EXPORT_A:$SY:$SZ" "$SX:$SY:$EXPORT_B"; do
    IFS=: read -r ex ey ez <<<"$at"
    ctl setblock "$ex" "$ey" "$ez" minecraft:air >/dev/null
done
ctl setblock "$EXPORT_A" "$SY" "$SZ" minecraft:chest >/dev/null
ctl setblock "$SX" "$SY" "$EXPORT_B" minecraft:chest >/dev/null
ctl wait 4
line=$(radius_cmd "$SX" "$SY" "$SZ" 2)
echo "radius: $line"
seed_slots "$SX" "$SY" "$SZ" ''
# The saved inventory list (slice 23) may still hold this phase's A cell from
# the slice-5 scan's refresh, ahead of B — upstream's preservation rule. Reset
# it so the star refresh below materialises the box order this phase asserts
# (B first in the starred walk).
ctl command "data remove block $SX $SY $SZ inventories" >/dev/null
ctl wait 6
saved=$(data_reply "$SX" "$SY" "$SZ" inventories)
echo "saved inventories (reset): $saved"
case "$saved" in
    *"Found no elements"*) ;;
    *) fail "the saved inventories list did not reset: $saved" ;;
esac
line=$(routable_cmd "$SX" "$SY" "$SZ" "$EXPORT_A" "$SY" "$SZ" on)
echo "star A: $line"
line=$(routable_cmd "$SX" "$SY" "$SZ" "$SX" "$SY" "$EXPORT_B" on)
echo "star B: $line"
saved=$(data_reply "$SX" "$SY" "$SZ" exportc)
echo "saved exportc (default): $saved"
case "$saved" in
    *"Found no elements"*) ;;
    *) fail "a fresh scanner has an exportc flag: $saved" ;;
esac
line=$(export_cmd "$SX" "$SY" "$SZ" current)
echo "export current: $line"
echo "$line" | grep -q "^$SCANNER: export current$" || fail "the export command answered: $line"
saved=$(data_value "$SX" "$SY" "$SZ" exportc)
echo "saved exportc: $saved"
[ "$saved" = 1b ] || fail "the saved exportc is '$saved', expected 1b (exportC true)"
line=$(select_cmd "$SX" "$SY" "$SZ" "$SX" "$SY" "$EXPORT_B")
echo "select B: $line"
echo "$line" | grep -q "^$SCANNER: select $SX $SY $EXPORT_B$" || fail "the select command answered: $line"
saved=$(data_reply "$SX" "$SY" "$SZ" selected)
echo "saved selected (B): $saved"
case "$saved" in
    *"[I; $SX, $SY, $EXPORT_B]"*) ;;
    *) fail "the saved selection does not name B: $saved" ;;
esac
# The 64 stone goes to B and nowhere else: A (starred too) stays empty.
ctl command "data merge block $SX $SY $SZ {energy: 5000}" >/dev/null
seed_slots "$SX" "$SY" "$SZ" '{Slot: 0b, id: "minecraft:stone", count: 64}'
ctl wait 10
in_slot=$(slot_count "$SX" "$SY" "$SZ" 0)
a_total=$(inv_total "$EXPORT_A" "$SY" "$SZ")
b_total=$(inv_total "$SX" "$SY" "$EXPORT_B")
energy=$(energy_of "$SX" "$SY" "$SZ")
echo "export current, B selected: in-slot '${in_slot}', A ${a_total}, B ${b_total}, energy ${energy}"
[ "$in_slot" = "" ] || fail "the current-container export left $in_slot stone in the in-slot"
[ "$a_total" = 0 ] || fail "the current-container export also put $a_total stone in the unselected A"
[ "$b_total" = 64 ] || fail "the selected chest B holds $b_total, expected 64"
[ "$energy" = "$((5000 - 20))" ] || fail "the current-container export left $energy, expected one rfPerInsert off 5000"

if [ "$EXPORT_SELFTEST" = 1 ]; then
    say "EXPORT_SELFTEST: assert the current-container export did NOT send the stone to the selected B (must fail)"
    fail "the current-container export sent the 64 stone to the selected B (${b_total}) and left A empty (${a_total}) for one rfPerInsert (energy ${energy}), so this inverted assertion fails as it must"
fi

say "the selection follows the list's row: selecting A sends the next stack to A, B keeps its 64"
line=$(select_cmd "$SX" "$SY" "$SZ" "$EXPORT_A" "$SY" "$SZ")
echo "select A: $line"
echo "$line" | grep -q "^$SCANNER: select $EXPORT_A $SY $SZ$" || fail "the select command answered: $line"
ctl command "data merge block $SX $SY $SZ {energy: 5000}" >/dev/null
seed_slots "$SX" "$SY" "$SZ" '{Slot: 0b, id: "minecraft:stone", count: 64}'
ctl wait 10
in_slot=$(slot_count "$SX" "$SY" "$SZ" 0)
a_total=$(inv_total "$EXPORT_A" "$SY" "$SZ")
b_total=$(inv_total "$SX" "$SY" "$EXPORT_B")
echo "export current, A selected: in-slot '${in_slot}', A ${a_total}, B ${b_total}"
[ "$in_slot" = "" ] || fail "the A-selected export left $in_slot stone in the in-slot"
[ "$a_total" = 64 ] || fail "the selected chest A holds $a_total, expected 64"
[ "$b_total" = 64 ] || fail "the unselected chest B changed to $b_total"

say "the export choice and the selection are saved with the block and survive a relaunch"
ctl quit >/dev/null 2>&1 || true
sleep 5
rm -f "$SOCK"
launch "$GAME"
ctl wait 20 >/dev/null
saved=$(data_value "$SX" "$SY" "$SZ" exportc)
echo "saved exportc after the relaunch: $saved"
[ "$saved" = 1b ] || fail "the relaunch lost the export choice (saved '$saved')"
saved=$(data_reply "$SX" "$SY" "$SZ" selected)
echo "saved selected after the relaunch: $saved"
case "$saved" in
    *"[I; $EXPORT_A, $SY, $SZ]"*) ;;
    *) fail "the relaunch lost the selection on A: $saved" ;;
esac

say "a selected full barrel refuses without falling through to the walk: the in-slot keeps its 64"
# The barrel is in the box and not starred; the walk would pass it for the starred
# A or B (both have room), so a stack that stays proves the selected attempt
# returned instead of walking on. The tick charges rfPerInsert every tick while a
# refused stack stays, so the assertion is on the stack, not on the buffer.
EXPORT_BARREL_Z=$((SZ + 1))
ctl setblock "$SX" "$SY" "$EXPORT_BARREL_Z" minecraft:air >/dev/null
ctl setblock "$SX" "$SY" "$EXPORT_BARREL_Z" minecraft:barrel >/dev/null
ctl wait 4
seed_slots "$SX" "$SY" "$EXPORT_BARREL_Z" "$(full_slots minecraft:stone)"
ctl wait 4
line=$(select_cmd "$SX" "$SY" "$SZ" "$SX" "$SY" "$EXPORT_BARREL_Z")
echo "select the full barrel: $line"
echo "$line" | grep -q "^$SCANNER: select $SX $SY $EXPORT_BARREL_Z$" || fail "the select command answered: $line"
ctl command "data merge block $SX $SY $SZ {energy: 5000}" >/dev/null
seed_slots "$SX" "$SY" "$SZ" '{Slot: 0b, id: "minecraft:stone", count: 64}'
ctl wait 10
in_slot=$(slot_count "$SX" "$SY" "$SZ" 0)
barrel_last=$(slot_count "$SX" "$SY" "$EXPORT_BARREL_Z" 26)
a_total=$(inv_total "$EXPORT_A" "$SY" "$SZ")
b_total=$(inv_total "$SX" "$SY" "$EXPORT_B")
echo "selected full barrel: in-slot ${in_slot}, barrel slot 26 ${barrel_last}, A ${a_total}, B ${b_total}"
[ "$in_slot" = 64 ] || fail "a refusing selected barrel left the in-slot at '$in_slot', expected its 64 (no fall-through)"
[ "$barrel_last" = 64 ] || fail "the full barrel changed (slot 26 ${barrel_last})"
[ "$a_total" = 64 ] || fail "the selected full barrel fell through to A (${a_total})"
[ "$b_total" = 64 ] || fail "the selected full barrel fell through to B (${b_total})"

say "export first restores the starred walk, and the stack the barrel refused goes in"
line=$(export_cmd "$SX" "$SY" "$SZ" first)
echo "export first: $line"
echo "$line" | grep -q "^$SCANNER: export first$" || fail "the export command answered: $line"
saved=$(data_value "$SX" "$SY" "$SZ" exportc)
echo "saved exportc: $saved"
[ "$saved" = 0b ] || fail "the saved exportc is '$saved', expected 0b (the first routable container)"
ctl command "data merge block $SX $SY $SZ {energy: 5000}" >/dev/null
ctl wait 10
in_slot=$(slot_count "$SX" "$SY" "$SZ" 0)
a_total=$(inv_total "$EXPORT_A" "$SY" "$SZ")
b_total=$(inv_total "$SX" "$SY" "$EXPORT_B")
energy=$(energy_of "$SX" "$SY" "$SZ")
echo "export first: in-slot '${in_slot}', A ${a_total}, B ${b_total}, energy ${energy}"
[ "$in_slot" = "" ] || fail "the walk left $in_slot stone in the in-slot"
[ "$a_total" = 64 ] || fail "the walk changed A to $a_total"
[ "$b_total" = 128 ] || fail "the walk's first routable chest B holds $b_total, expected 64 + 64"
# The buffer is not asserted here: the tick charges rfPerInsert every tick while a
# refused stack stays (the barrel phase), so the exact figure depends on how many
# ticks the chat round trip cost. The first export phase pinned the charge (4,980).
# The barrel and the two chests leave the rig for the loot leg.
ctl setblock "$SX" "$SY" "$EXPORT_BARREL_Z" minecraft:air >/dev/null
ctl setblock "$EXPORT_A" "$SY" "$SZ" minecraft:air >/dev/null
ctl setblock "$SX" "$SY" "$EXPORT_B" minecraft:air >/dev/null
ctl wait 4

say "THE ROW CONTENTS VIEW: a row lists its own inventory; 'all' lists only the starred rows"
# `StorageScannerTileEntity.getInventoryForBlock(cpos)`: with a cell it lists that
# inventory's contents (`addItemsFromInventory`, no star test), and with the list's
# first "All routable" row — upstream's `(-1, -1, -1)` sentinel — only the starred
# inventories (`routable.contains`), the `countItems(..., starred = true)` half of
# the star. A listing is not a request: `getInventoryForBlock` never calls
# `consumeEnergy`, so the phase runs at buffer 0 and leaves it there.
CONTENTS_A=$((SX + 2))
CONTENTS_B=$((SZ + 2))
for at in "$((SX + 1)):$SY:$SZ" "$((SX + 3)):$SY:$SZ" "$CONTENTS_A:$SY:$SZ" "$SX:$SY:$CONTENTS_B"; do
    IFS=: read -r cx cy cz <<<"$at"
    ctl setblock "$cx" "$cy" "$cz" minecraft:air >/dev/null
done
ctl setblock "$CONTENTS_A" "$SY" "$SZ" minecraft:chest >/dev/null
ctl setblock "$SX" "$SY" "$CONTENTS_B" minecraft:chest >/dev/null
ctl wait 4
seed_slots "$CONTENTS_A" "$SY" "$SZ" '{Slot: 0b, id: "minecraft:stone", count: 64}'
seed_slots "$SX" "$SY" "$CONTENTS_B" '{Slot: 0b, id: "minecraft:stone", count: 64}, {Slot: 1b, id: "minecraft:stone", count: 64}'
line=$(radius_cmd "$SX" "$SY" "$SZ" 2)
echo "radius: $line"
seed_slots "$SX" "$SY" "$SZ" ''
line=$(routable_cmd "$SX" "$SY" "$SZ" "$CONTENTS_A" "$SY" "$SZ" on)
echo "star A: $line"
line=$(routable_cmd "$SX" "$SY" "$SZ" "$SX" "$SY" "$CONTENTS_B" on)
echo "star B: $line"
ctl command "data merge block $SX $SY $SZ {energy: 0}" >/dev/null
ctl wait 4
contents_line_b=$(contents_cmd "$SX" "$SY" "$SZ" "$SX" "$SY" "$CONTENTS_B")
echo "contents B: $contents_line_b"
b_total=$(inv_total "$SX" "$SY" "$CONTENTS_B")
echo "  B holds $b_total stone"
[ "$contents_line_b" = "$SCANNER: contents $SX $SY $CONTENTS_B: minecraft:stone $b_total" ] \
    || fail "the row view of B answered '$contents_line_b', expected its $b_total stone"
[ "$b_total" = 128 ] || fail "B holds $b_total stone, expected 64 + 64"

if [ "$CONTENTS_SELFTEST" = 1 ]; then
    say "CONTENTS_SELFTEST: assert the row view of B DID NOT list its 128 stone (must fail)"
    fail "the row view of B answered '$contents_line_b' for the $b_total stone it holds, so this inverted assertion fails as it must"
fi

contents_line_a=$(contents_cmd "$SX" "$SY" "$SZ" "$CONTENTS_A" "$SY" "$SZ")
echo "contents A: $contents_line_a"
a_total=$(inv_total "$CONTENTS_A" "$SY" "$SZ")
[ "$contents_line_a" = "$SCANNER: contents $CONTENTS_A $SY $SZ: minecraft:stone $a_total" ] \
    || fail "the row view of A answered '$contents_line_a', expected its $a_total stone"
[ "$a_total" = 64 ] || fail "A holds $a_total stone, expected 64"
energy=$(energy_of "$SX" "$SY" "$SZ")
echo "energy after two row listings: ${energy}/50000"
[ "$energy" = 0 ] || fail "a row listing was charged (energy $energy, expected 0 — a listing is not a request)"

say "the star filters the all row, not a single row: un-starring B leaves the all row with A's 64"
line=$(routable_cmd "$SX" "$SY" "$SZ" "$SX" "$SY" "$CONTENTS_B" off)
echo "un-star B: $line"
all_line=$(contents_all_cmd "$SX" "$SY" "$SZ")
echo "contents all (B unstarred): $all_line"
[ "$all_line" = "$SCANNER: contents all: minecraft:stone 64" ] || fail "the all row answered: $all_line"
unstarred_row=$(contents_cmd "$SX" "$SY" "$SZ" "$SX" "$SY" "$CONTENTS_B")
echo "contents B (unstarred): $unstarred_row"
[ "$unstarred_row" = "$SCANNER: contents $SX $SY $CONTENTS_B: minecraft:stone 128" ] \
    || fail "the un-starred row B answered '$unstarred_row': a row lists its own inventory whether or not it is starred"
line=$(routable_cmd "$SX" "$SY" "$SZ" "$CONTENTS_A" "$SY" "$SZ" off)
echo "un-star A: $line"
all_line=$(contents_all_cmd "$SX" "$SY" "$SZ")
echo "contents all (nothing starred): $all_line"
[ "$all_line" = "$SCANNER: contents all: empty" ] || fail "the all row with nothing starred answered: $all_line"
line=$(routable_cmd "$SX" "$SY" "$SZ" "$SX" "$SY" "$CONTENTS_B" on)
echo "star B again: $line"
all_line=$(contents_all_cmd "$SX" "$SY" "$SZ")
echo "contents all (B only): $all_line"
[ "$all_line" = "$SCANNER: contents all: minecraft:stone 128" ] \
    || fail "the all row with B starred answered: $all_line"

say "a cell the scan did not list is refused: outside the box, the scanner itself, an empty cell"
line=$(contents_cmd "$SX" "$SY" "$SZ" "$((SX + 3))" "$SY" "$SZ")
echo "contents at S+3 (outside radius 2): $line"
[ "$line" = "$SCANNER: $((SX + 3)) $SY $SZ is not an inventory in the scan box" ] \
    || fail "the outside cell answered: $line"
line=$(contents_cmd "$SX" "$SY" "$SZ" "$SX" "$SY" "$SZ")
echo "contents of the scanner itself: $line"
[ "$line" = "$SCANNER: $SX $SY $SZ is not an inventory in the scan box" ] \
    || fail "the scanner's own cell answered: $line"
line=$(contents_cmd "$SX" "$SY" "$SZ" "$((SX + 1))" "$SY" "$SZ")
echo "contents of an empty cell: $line"
[ "$line" = "$SCANNER: $((SX + 1)) $SY $SZ is not an inventory in the scan box" ] \
    || fail "the empty cell answered: $line"
energy=$(energy_of "$SX" "$SY" "$SZ")
echo "energy after three refusals: ${energy}/50000"
[ "$energy" = 0 ] || fail "a refused row listing was charged (energy $energy)"
# The rig leaves for the loot leg; the saved star (B) is inert once the scanner is
# broken, and the later legs reseed their own chests.
ctl setblock "$CONTENTS_A" "$SY" "$SZ" minecraft:air >/dev/null
ctl setblock "$SX" "$SY" "$CONTENTS_B" minecraft:air >/dev/null
ctl wait 4

say "THE CRAFTING GRID: the pattern's nine cells and the four craft buttons, out of the storage's own contents"
# Upstream's ghost panel: the nine cells are a recipe memory (CraftingGridInventory's
# slot limit is 0), and the four buttons (1/4/8/*) craft out of the player's
# inventory and then the (locked) storage. The pin has no ghost slot kind, so the
# memory is the block's saved `grid` key and the buttons are `/rftoolsstorage craft`.
CGX=$((X - 3))
CGZ=$((Z1 + 6))
ctl close >/dev/null 2>&1 || true
ctl command "clear @a" >/dev/null
ctl setblock "$CGX" "$((Y - 1))" "$CGZ" minecraft:stone >/dev/null
ctl give "$STORAGE" 1 >/dev/null || fail "cannot give a modular storage for the crafting rig"
ctl wait 6
ctl select 1 >/dev/null || true
ctl wait 6
place_held "$CGX" "$Y" "$CGZ" "$STORAGE"
seed_crafting_storage "$CGX" "$Y" "$CGZ" 8
line=$(reply info "$CGX" "$Y" "$CGZ")
echo "the crafting rig's storage: $line"
echo "$line" | grep -q "^$STORAGE: 8/6400 minecraft:oak_planks locked$" \
    || fail "the crafting rig's storage reads: $line"

line=$(grid_cmd "$CGX" "$Y" "$CGZ")
echo "pattern (fresh block): $line"
[ "$line" = "$STORAGE: pattern empty" ] || fail "a fresh pattern read: $line"
line=$(craft_cmd "$CGX" "$Y" "$CGZ" 1)
echo "craft with an empty pattern: $line"
[ "$line" = "$STORAGE: the pattern is empty" ] || fail "an empty pattern answered: $line"
[ "$(count_item minecraft:stick)" = 0 ] || fail "an empty pattern made sticks"

say "a cell of cobblestone is no recipe; one plank is the shapeless button — the game's own table matches"
line=$(grid_set "$CGX" "$Y" "$CGZ" 1 minecraft:cobblestone)
echo "grid 1 cobblestone: $line"
[ "$line" = "$STORAGE: pattern 1=minecraft:cobblestone -> no recipe" ] || fail "a cobblestone cell read: $line"
line=$(craft_cmd "$CGX" "$Y" "$CGZ" 1)
echo "craft with no recipe: $line"
[ "$line" = "$STORAGE: the pattern crafts nothing" ] || fail "a pattern no recipe matches crafted: $line"
[ "$(planks_at "$CGX" "$Y" "$CGZ")" = 8 ] || fail "a pattern no recipe matches took planks"
line=$(grid_set "$CGX" "$Y" "$CGZ" 1 minecraft:oak_planks)
echo "grid 1 oak_planks: $line"
[ "$line" = "$STORAGE: pattern 1=minecraft:oak_planks -> minecraft:oak_button x1" ] \
    || fail "one plank is the shapeless button recipe, and the readback answered: $line"

say "the stick recipe's shape (cells 1 and 4) makes 4 sticks; the pattern is the saved grid key"
line=$(grid_set "$CGX" "$Y" "$CGZ" 4 minecraft:oak_planks)
echo "grid 4 oak_planks: $line"
[ "$line" = "$STORAGE: pattern 1=minecraft:oak_planks, 4=minecraft:oak_planks -> minecraft:stick x4" ] \
    || fail "the stick pattern read: $line"
saved=$(data_block "$CGX" "$Y" "$CGZ" grid)
echo "saved grid key: $saved"
case "$saved" in
    *minecraft:oak_planks*) ;;
    *) fail "the pattern is not in the block's saved grid key: $saved" ;;
esac
line=$(craft_cmd "$CGX" "$Y" "$CGZ" 1)
echo "craft 1: $line"
[ "$line" = "$STORAGE: crafted 4 minecraft:stick" ] || fail "the craft answered: $line"
sticks=$(count_item minecraft:stick)
planks=$(planks_at "$CGX" "$Y" "$CGZ")
echo "after craft 1: sticks $sticks, storage planks $planks"
[ "$sticks" = 4 ] || fail "the player holds $sticks sticks, expected 4"
[ "$planks" = 6 ] || fail "the storage holds $planks planks, expected 6 (two consumed)"

if [ "$CRAFT_SELFTEST" = 1 ]; then
    say "CRAFT_SELFTEST: assert the craft did NOT make the sticks (must fail)"
    fail "the craft made 4 minecraft:stick from the planks in the pattern's cells 1 and 4 (sticks 0 -> $sticks) and the storage fell to $planks planks, so this inverted assertion fails as it must"
fi

say "the batch buttons: 4 is one set, 8 is two, '*' is a whole stack of results"
line=$(craft_cmd "$CGX" "$Y" "$CGZ" 4)
echo "craft 4: $line"
[ "$line" = "$STORAGE: crafted 4 minecraft:stick" ] || fail "craft 4 answered: $line"
[ "$(planks_at "$CGX" "$Y" "$CGZ")" = 4 ] || fail "craft 4 did not take one plank per cell"
line=$(craft_cmd "$CGX" "$Y" "$CGZ" 8)
echo "craft 8: $line"
[ "$line" = "$STORAGE: crafted 8 minecraft:stick" ] || fail "craft 8 answered: $line"
[ "$(planks_at "$CGX" "$Y" "$CGZ")" = 0 ] || fail "craft 8 did not take two planks per cell"
[ "$(count_item minecraft:stick)" = 16 ] || fail "the player holds $(count_item minecraft:stick) sticks, expected 16"

say "an empty storage answers what is missing per cell, and takes nothing"
line=$(craft_cmd "$CGX" "$Y" "$CGZ" stack)
echo "craft stack with nothing to pull: $line"
[ "$line" = "$STORAGE: missing cell 1: 16 minecraft:oak_planks, cell 4: 16 minecraft:oak_planks" ] \
    || fail "the missing report answered: $line"
[ "$(count_item minecraft:stick)" = 16 ] || fail "a refused batch still made sticks"
seed_crafting_storage "$CGX" "$Y" "$CGZ" 32
line=$(craft_cmd "$CGX" "$Y" "$CGZ" stack)
echo "craft stack from 32 planks: $line"
[ "$line" = "$STORAGE: crafted 64 minecraft:stick" ] || fail "craft stack answered: $line"
[ "$(planks_at "$CGX" "$Y" "$CGZ")" = 0 ] || fail "craft stack did not take 16 planks per cell (32)"
[ "$(count_item minecraft:stick)" = 80 ] || fail "the player holds $(count_item minecraft:stick) sticks, expected 80"

say "the player's inventory is the first source (upstream's InvWrapper order), the storage the second"
seed_crafting_storage "$CGX" "$Y" "$CGZ" 8
ctl give minecraft:oak_planks 2 >/dev/null || fail "cannot give the player planks"
ctl wait 8
held=$(count_item minecraft:oak_planks)
echo "the player holds $held planks, the storage 8"
[ "$held" = 2 ] || fail "the player holds $held planks, expected 2"
line=$(craft_cmd "$CGX" "$Y" "$CGZ" 1)
echo "craft 1: $line"
[ "$line" = "$STORAGE: crafted 4 minecraft:stick" ] || fail "the craft answered: $line"
held=$(count_item minecraft:oak_planks)
planks=$(planks_at "$CGX" "$Y" "$CGZ")
echo "after the craft: the player holds $held planks, the storage $planks"
[ "$held" = 0 ] || fail "the craft did not take the player's planks first ($held left)"
[ "$planks" = 8 ] || fail "the craft reached into the storage while the player had the planks ($planks)"

say "an unlocked storage hands nothing out: only the player's inventory is a source"
line=$(reply lock "$CGX" "$Y" "$CGZ")
echo "unlock: $line"
[ "$line" = "$STORAGE: unlocked" ] || fail "the unlock answered: $line"
line=$(craft_cmd "$CGX" "$Y" "$CGZ" 1)
echo "craft on an unlocked storage: $line"
[ "$line" = "$STORAGE: missing cell 1: 1 minecraft:oak_planks, cell 4: 1 minecraft:oak_planks" ] \
    || fail "an unlocked storage fed the craft: $line"
[ "$(planks_at "$CGX" "$Y" "$CGZ")" = 8 ] || fail "the unlocked storage lost planks"

say "the pattern's cells are the ghost ones: nothing is written while the storage is unlocked"
line=$(grid_set "$CGX" "$Y" "$CGZ" 2 minecraft:oak_planks)
echo "grid 2 while unlocked: $line"
[ "$line" = "$STORAGE: lock the storage to change the pattern" ] || fail "an unlocked pattern took a cell: $line"
line=$(reply lock "$CGX" "$Y" "$CGZ")
echo "lock again: $line"
[ "$line" = "$STORAGE: locked" ] || fail "the lock answered: $line"
line=$(grid_cmd "$CGX" "$Y" "$CGZ")
echo "pattern after the refused write: $line"
[ "$line" = "$STORAGE: pattern 1=minecraft:oak_planks, 4=minecraft:oak_planks -> minecraft:stick x4" ] \
    || fail "the refused write changed the pattern: $line"

say "the pattern is saved with the block: it survives a relaunch and still crafts"
ctl quit >/dev/null 2>&1 || true
sleep 5
rm -f "$SOCK"
launch "$GAME"
ctl wait 20 >/dev/null
line=$(grid_cmd "$CGX" "$Y" "$CGZ")
echo "pattern after the relaunch: $line"
[ "$line" = "$STORAGE: pattern 1=minecraft:oak_planks, 4=minecraft:oak_planks -> minecraft:stick x4" ] \
    || fail "the relaunch lost the pattern: $line"
seed_crafting_storage "$CGX" "$Y" "$CGZ" 2
line=$(craft_cmd "$CGX" "$Y" "$CGZ" 1)
echo "craft after the relaunch: $line"
[ "$line" = "$STORAGE: crafted 4 minecraft:stick" ] || fail "the craft after the relaunch answered: $line"
[ "$(count_item minecraft:stick)" = 88 ] || fail "the player holds $(count_item minecraft:stick) sticks, expected 88"

say "the pattern's cells clear, and a cleared pattern crafts nothing"
line=$(grid_clear "$CGX" "$Y" "$CGZ")
echo "grid clear: $line"
[ "$line" = "$STORAGE: pattern empty" ] || fail "grid clear answered: $line"
line=$(craft_cmd "$CGX" "$Y" "$CGZ" 1)
echo "craft after the clear: $line"
[ "$line" = "$STORAGE: the pattern is empty" ] || fail "a cleared pattern crafted: $line"
barrel=$((CGZ + 2))
ctl setblock "$CGX" "$Y" "$barrel" minecraft:barrel >/dev/null
ctl wait 4
line=$(craft_cmd "$CGX" "$Y" "$barrel" 1)
echo "craft on a barrel (not a modular storage): $line"
[ "$line" = "minecraft:barrel: not a modular storage" ] || fail "a barrel answered: $line"

say "SAVED RECIPES (slice 17): the GUI list's six slots, stored on the block"
# Upstream's CraftingGrid.storeRecipe overwrites recipe[index] with the nine ghost
# cells and their derived output; selectRecipe copies a saved recipe back into
# those cells. The pin cannot draw the panel, so the six slots are the block's
# saved `recipes` key and `recipes`/`save`/`load` are the surface.
line=$(recipes_cmd "$CGX" "$Y" "$CGZ")
echo "saved recipes (fresh block): $line"
[ "$line" = "$STORAGE: saved recipes 1=empty, 2=empty, 3=empty, 4=empty, 5=empty, 6=empty" ] \
    || fail "a fresh block's recipe list: $line"
line=$(load_cmd "$CGX" "$Y" "$CGZ" 1)
echo "load a slot with no saved recipe: $line"
[ "$line" = "$STORAGE: slot 1 is empty" ] || fail "an empty slot answered: $line"
line=$(grid_cmd "$CGX" "$Y" "$CGZ")
[ "$line" = "$STORAGE: pattern empty" ] || fail "a refused load changed the pattern: $line"

say "the ghost cells rule holds for the recipe list too: an unlocked storage refuses a write"
line=$(reply lock "$CGX" "$Y" "$CGZ")
echo "unlock: $line"
[ "$line" = "$STORAGE: unlocked" ] || fail "the unlock answered: $line"
line=$(grid_set "$CGX" "$Y" "$CGZ" 1 minecraft:oak_planks)
echo "grid 1 while unlocked: $line"
[ "$line" = "$STORAGE: lock the storage to change the pattern" ] \
    || fail "an unlocked pattern took a cell: $line"
line=$(reply lock "$CGX" "$Y" "$CGZ")
echo "lock again: $line"
[ "$line" = "$STORAGE: locked" ] || fail "the lock answered: $line"

say "Store overwrites one slot with the nine cells and the recipe table's output"
line=$(grid_set "$CGX" "$Y" "$CGZ" 1 minecraft:oak_planks)
echo "grid 1 oak_planks: $line"
line=$(grid_set "$CGX" "$Y" "$CGZ" 4 minecraft:oak_planks)
echo "grid 4 oak_planks: $line"
[ "$line" = "$STORAGE: pattern 1=minecraft:oak_planks, 4=minecraft:oak_planks -> minecraft:stick x4" ] \
    || fail "the stick pattern before Store: $line"
line=$(save_cmd "$CGX" "$Y" "$CGZ" 1)
echo "save slot 1: $line"
[ "$line" = "$STORAGE: saved slot 1: pattern 1=minecraft:oak_planks, 4=minecraft:oak_planks -> minecraft:stick x4" ] \
    || fail "Store answered: $line"
saved=$(data_block "$CGX" "$Y" "$CGZ" recipes)
echo "saved recipes key: $saved"
for part in Items Result Keep Int; do
    case "$saved" in
        *"$part"*) ;;
        *) fail "the saved recipes list has no $part key: $saved" ;;
    esac
done
line=$(recipes_cmd "$CGX" "$Y" "$CGZ")
echo "saved recipes after Store: $line"
[ "$line" = "$STORAGE: saved recipes 1=minecraft:stick x4, 2=empty, 3=empty, 4=empty, 5=empty, 6=empty" ] \
    || fail "the recipe list after Store: $line"
line=$(load_cmd "$CGX" "$Y" "$CGZ" 2)
echo "load another empty slot: $line"
[ "$line" = "$STORAGE: slot 2 is empty" ] || fail "an empty slot beside a filled one answered: $line"

say "a double-click on the filled row copies its cells back, and the craft consumes them"
line=$(grid_clear "$CGX" "$Y" "$CGZ")
echo "grid clear before load: $line"
[ "$line" = "$STORAGE: pattern empty" ] || fail "grid clear answered: $line"
line=$(load_cmd "$CGX" "$Y" "$CGZ" 1)
echo "load slot 1: $line"
[ "$line" = "$STORAGE: loaded slot 1: pattern 1=minecraft:oak_planks, 4=minecraft:oak_planks -> minecraft:stick x4" ] \
    || fail "Load answered: $line"
line=$(grid_cmd "$CGX" "$Y" "$CGZ")
echo "pattern after load: $line"
[ "$line" = "$STORAGE: pattern 1=minecraft:oak_planks, 4=minecraft:oak_planks -> minecraft:stick x4" ] \
    || fail "Load did not restore the cells: $line"
# The earlier grid phase finished its own craft with an empty storage; this leg
# seeds the two planks its loaded recipe will consume.
seed_crafting_storage "$CGX" "$Y" "$CGZ" 2
before_sticks=$(count_item minecraft:stick)
before_planks=$(planks_at "$CGX" "$Y" "$CGZ")
echo "before the craft: sticks $before_sticks, storage planks $before_planks"
[ "$before_planks" = 2 ] || fail "the rig's storage holds $before_planks planks, expected 2"
line=$(craft_cmd "$CGX" "$Y" "$CGZ" 1)
echo "craft the loaded recipe: $line"
[ "$line" = "$STORAGE: crafted 4 minecraft:stick" ] || fail "the loaded recipe's craft answered: $line"
sticks=$(count_item minecraft:stick)
planks=$(planks_at "$CGX" "$Y" "$CGZ")
echo "after the craft: sticks $sticks, storage planks $planks"
[ "$sticks" = $((before_sticks + 4)) ] \
    || fail "the loaded recipe made $sticks sticks, expected $((before_sticks + 4))"
[ "$planks" = 0 ] || fail "the loaded recipe's craft left $planks planks, expected 0 (two consumed)"

if [ "$SAVEDRECIPE_SELFTEST" = 1 ]; then
    say "SAVEDRECIPE_SELFTEST: assert the loaded recipe made NO sticks (must fail)"
    fail "the loaded recipe crafted 4 minecraft:stick (sticks $before_sticks -> $sticks) from the saved cells and the storage fell $before_planks -> $planks, so this inverted assertion fails as it must"
fi

say "the saved list is the block's data: it survives a relaunch"
ctl quit >/dev/null 2>&1 || true
sleep 5
rm -f "$SOCK"
launch "$GAME"
ctl wait 20 >/dev/null
line=$(recipes_cmd "$CGX" "$Y" "$CGZ")
echo "saved recipes after the relaunch: $line"
[ "$line" = "$STORAGE: saved recipes 1=minecraft:stick x4, 2=empty, 3=empty, 4=empty, 5=empty, 6=empty" ] \
    || fail "the relaunch lost the saved recipes: $line"
line=$(load_cmd "$CGX" "$Y" "$CGZ" 1)
echo "load slot 1 after the relaunch: $line"
[ "$line" = "$STORAGE: loaded slot 1: pattern 1=minecraft:oak_planks, 4=minecraft:oak_planks -> minecraft:stick x4" ] \
    || fail "the relaunch lost the saved recipe's cells: $line"

say "a second Store overwrites the slot; an empty pattern and an out-of-range slot refuse"
line=$(grid_clear "$CGX" "$Y" "$CGZ")
[ "$line" = "$STORAGE: pattern empty" ] || fail "grid clear after the relaunch: $line"
line=$(grid_set "$CGX" "$Y" "$CGZ" 1 minecraft:cobblestone)
echo "grid 1 cobblestone: $line"
line=$(save_cmd "$CGX" "$Y" "$CGZ" 1)
echo "overwrite slot 1: $line"
[ "$line" = "$STORAGE: saved slot 1: pattern 1=minecraft:cobblestone -> no recipe" ] \
    || fail "the overwrite answered: $line"
line=$(grid_clear "$CGX" "$Y" "$CGZ")
line=$(load_cmd "$CGX" "$Y" "$CGZ" 1)
echo "load the overwritten slot: $line"
[ "$line" = "$STORAGE: loaded slot 1: pattern 1=minecraft:cobblestone -> no recipe" ] \
    || fail "slot 1 was not overwritten: $line"
# A slot-range refusal is emitted by the command dispatcher with no block-id
# prefix, so it does not match `reply`'s prefixed-line filter: read the newest
# chat line directly for these two.
plain_reply() { ctl chat "/rftoolsstorage $*" >/dev/null; ctl wait 8 >/dev/null; ctl messages 1 | jq -r '.chat[0] // ""'; }
line=$(plain_reply save "$CGX" "$Y" "$CGZ" 7)
echo "save slot 7: $line"
[ "$line" = "the recipe list has slots 1 to 6" ] || fail "an out-of-range slot answered: $line"
line=$(plain_reply load "$CGX" "$Y" "$CGZ" 0)
echo "load slot 0: $line"
[ "$line" = "the recipe list has slots 1 to 6" ] || fail "slot 0 answered: $line"
line=$(grid_clear "$CGX" "$Y" "$CGZ")
line=$(save_cmd "$CGX" "$Y" "$CGZ" 4)
echo "save an empty pattern: $line"
[ "$line" = "$STORAGE: the pattern is empty" ] || fail "an empty pattern was stored: $line"
line=$(recipes_cmd "$CGX" "$Y" "$barrel")
echo "recipes on a barrel: $line"
[ "$line" = "minecraft:barrel: not a modular storage" ] || fail "a barrel's recipe list: $line"

say "ACCESS (slice 16): a container the caller may not use is neither read nor routed into"
# The finding: the scanner's box reaches 20 blocks, so "the caller may touch the
# scanner" is not an authorization for the cell it reaches. The engine's own
# per-container rule is the vanilla `lock` (`LockCode`): a container that opens
# only for a matching item in hand. The scanner can present no key, so a locked
# cell is skipped by every walk (the star list, the readouts, the pull and the
# push) and the tick. The rig: a starred dungeon chest (32 dirt) that is locked
# after the star, beside a starred open chest (64 stone). x-major walk order puts
# the locked chest first, so a walk that ignored the lock would fill it.
AX=$((X - 6))
AY=$Y
AZ=$((Z1 - 7))
LOCKED_X=$((AX + 2))
OPEN_Z=$((AZ + 2))
ctl command "clear @a" >/dev/null
ctl setblock "$AX" "$((AY - 1))" "$AZ" minecraft:stone >/dev/null
ctl give "$SCANNER" 1 >/dev/null || fail "cannot give a scanner for the access leg"
ctl wait 6
place_held "$AX" "$AY" "$AZ" "$SCANNER"
[ "$(block_name "$AX" "$AY" "$AZ")" = "$SCANNER" ] || fail "the access rig's scanner is $(block_name "$AX" "$AY" "$AZ")"
line=$(radius_cmd "$AX" "$AY" "$AZ" 2)
echo "access rig radius: $line"
fill_chest "$LOCKED_X" "$AY" "$AZ" minecraft:dirt 32
fill_chest "$AX" "$AY" "$OPEN_Z" minecraft:stone 64
line=$(routable_cmd "$AX" "$AY" "$AZ" "$LOCKED_X" "$AY" "$AZ" on)
echo "star the future locked chest: $line"
[ "$line" = "$SCANNER: routable $LOCKED_X $AY $AZ on" ] || fail "the star answered: $line"
line=$(routable_cmd "$AX" "$AY" "$AZ" "$AX" "$AY" "$OPEN_Z" on)
echo "star the open chest: $line"
[ "$line" = "$SCANNER: routable $AX $AY $OPEN_Z on" ] || fail "the star answered: $line"
# The saved star stays; the lock arrives afterwards, as another mod's or a
# player's sealed container would.
ctl command "data merge block $LOCKED_X $AY $AZ {lock: {items: \"minecraft:dirt\"}}" >/dev/null
ctl wait 4
locked_read=$(data_block "$LOCKED_X" "$AY" "$AZ" lock)
echo "the locked chest's saved lock: $locked_read"
case "$locked_read" in
    *items*|*minecraft:dirt*) ;;
    *) fail "the chest took no lock: '$locked_read'" ;;
esac
set_energy "$AX" "$AY" "$AZ" 5000

say "the scan does not list a cell the caller may not use (the locked chest's 32 dirt stays hidden)"
line=$(scan "$AX" "$AY" "$AZ")
buffer=$(energy_of "$AX" "$AY" "$AZ")
echo "scan: $line; buffer now $buffer"
case "$line" in
    *minecraft:dirt*) fail "the scan listed the locked chest's dirt: $line" ;;
    *) ;;
esac
echo "$line" | grep -q "minecraft:stone 64" || fail "the scan lost the open chest: $line"

if [ "$ACCESS_SELFTEST" = 1 ]; then
    say "ACCESS_SELFTEST: assert the scan DID list the locked chest's dirt (must fail)"
    fail "the scan listed the open chest's stone and NOT the locked chest's 32 dirt ($line), so this inverted assertion fails as it must"
fi

say "the locked cell's row is refused with the same generic line, and the open one lists"
line=$(contents_cmd "$AX" "$AY" "$AZ" "$LOCKED_X" "$AY" "$AZ")
echo "contents locked: $line"
[ "$line" = "$SCANNER: $LOCKED_X $AY $AZ is not an inventory in the scan box" ] \
    || fail "the locked chest's row answered: $line"
line=$(contents_cmd "$AX" "$AY" "$AZ" "$AX" "$AY" "$OPEN_Z")
echo "contents open: $line"
[ "$line" = "$SCANNER: contents $AX $AY $OPEN_Z: minecraft:stone 64" ] \
    || fail "the open chest's row answered: $line"
line=$(contents_all_cmd "$AX" "$AY" "$AZ")
echo "contents all: $line"
case "$line" in
    *minecraft:dirt*) fail "the all row listed the locked chest: $line" ;;
    *) ;;
esac

say "a request or a give for a kind only the locked chest holds pulls nothing and charges nothing"
before=$(energy_of "$AX" "$AY" "$AZ")
line=$(request_cmd "$AX" "$AY" "$AZ" minecraft:dirt 32)
echo "request dirt (only in the locked chest): $line"
[ "$line" = "$SCANNER: nothing to pull for minecraft:dirt ($before/$MAX_FE FE)" ] || fail "the request answered: $line"
[ "$(inv_total "$LOCKED_X" "$AY" "$AZ")" = 32 ] || fail "the locked chest lost dirt"
[ "$(energy_of "$AX" "$AY" "$AZ")" = "$before" ] || fail "a refused delivery charged the buffer"
line=$(give_cmd "$AX" "$AY" "$AZ" minecraft:dirt)
echo "give dirt: $line"
[ "$line" = "$SCANNER: nothing to give for minecraft:dirt ($before/$MAX_FE FE)" ] || fail "the give answered: $line"
[ "$(inv_total "$LOCKED_X" "$AY" "$AZ")" = 32 ] || fail "the give took the locked chest's dirt"

say "an insert skips the locked cell, fills the open one, and charges exactly one rfPerInsert"
ctl give minecraft:stone 64 >/dev/null || fail "cannot give the player stone"
ctl wait 8
line=$(insert_cmd "$AX" "$AY" "$AZ" minecraft:stone)
echo "insert: $line"
[ "$line" = "$SCANNER: inserted 64 minecraft:stone ($((before - 20))/$MAX_FE FE)" ] || fail "the insert answered: $line"
[ "$(inv_total "$LOCKED_X" "$AY" "$AZ")" = 32 ] || fail "the walk pushed stone into the locked chest"
[ "$(inv_total "$AX" "$AY" "$OPEN_Z")" = 128 ] || fail "the open chest did not take the stack ($(inv_total "$AX" "$AY" "$OPEN_Z"))"


say "a star on a locked cell is refused, so the list cannot be pointed at it"
after=$(energy_of "$AX" "$AY" "$AZ")
line=$(routable_cmd "$AX" "$AY" "$AZ" "$LOCKED_X" "$AY" "$AZ" on)
echo "routable on (locked): $line"
[ "$line" = "$SCANNER: $LOCKED_X $AY $AZ is not an inventory in the scan box" ] || fail "the locked cell took a star: $line"
saved=$(data_block "$AX" "$AY" "$AZ" routable)
echo "saved routable with the locked cell starred before its lock: $saved"
case "$saved" in
    *"$LOCKED_X, $AY, $AZ"*) ;;
    *) fail "the locked chest lost its pre-lock star before the removal leg: $saved" ;;
esac

say "but removing that star needs no target: the locked cell un-stars and the saved list drops it"
line=$(routable_cmd "$AX" "$AY" "$AZ" "$LOCKED_X" "$AY" "$AZ" off)
echo "routable off (locked): $line"
if [ "$OWNERLESS_SELFTEST" = 1 ]; then
    say "OWNERLESS_SELFTEST: assert the locked cell kept its star (must fail)"
    [ "$line" = "$SCANNER: $LOCKED_X $AY $AZ is not an inventory in the scan box" ] \
        || fail "routable off answered '$line' and removed the locked cell's star, so this inverted assertion fails as it must"
fi
[ "$line" = "$SCANNER: routable $LOCKED_X $AY $AZ off" ] || fail "the locked cell's star could not be removed: $line"
saved=$(data_block "$AX" "$AY" "$AZ" routable)
echo "saved routable after the locked cell un-starred: $saved"
case "$saved" in
    *"$LOCKED_X, $AY, $AZ"*) fail "the saved star list still names the locked cell: $saved" ;;
    *"$AX, $AY, $OPEN_Z"*) ;;
    *) fail "the saved star list lost the open chest's star too: $saved" ;;
esac
line=$(select_cmd "$AX" "$AY" "$AZ" "$LOCKED_X" "$AY" "$AZ")
echo "select (locked): $line"
[ "$line" = "$SCANNER: $LOCKED_X $AY $AZ is not an inventory in the scan box" ] || fail "the locked cell took the selection: $line"

say "the engine's own action permission decides too: an adventure caller may not use the box"
ctl command "gamemode adventure" >/dev/null
ctl wait 20
line=$(scan "$AX" "$AY" "$AZ")
echo "scan as an adventure player: $line"
case "$line" in
    *empty*) ;;
    *) fail "an adventure caller read the box: $line" ;;
esac
line=$(contents_cmd "$AX" "$AY" "$AZ" "$AX" "$AY" "$OPEN_Z")
echo "contents as an adventure player: $line"
[ "$line" = "$SCANNER: $AX $AY $OPEN_Z is not an inventory in the scan box" ] \
    || fail "an adventure caller listed the open chest: $line"
ctl command "gamemode creative" >/dev/null
ctl wait 20
line=$(scan "$AX" "$AY" "$AZ")
echo "scan again as a creative player (the differential): $line"
echo "$line" | grep -q "minecraft:stone 128" || fail "the creative scan did not list the chest: $line"
case "$line" in
    *minecraft:dirt*) fail "the creative scan read the locked chest: $line" ;;
    *) ;;
esac

say "the lock is what refused the cell: unlocked, the same scan lists it (the differential)"
ctl command "data remove block $LOCKED_X $AY $AZ lock" >/dev/null
ctl wait 6
line=$(scan "$AX" "$AY" "$AZ")
echo "scan after the unlock: $line"
echo "$line" | grep -q "minecraft:dirt 32" || fail "the unlocked chest's dirt is still not listed: $line"
echo "$line" | grep -q "minecraft:stone 128" || fail "the unlocked scan lost the open chest: $line"
echo "buffer after the access leg: $after"

say "a request with the out slot already holding the same kind gives the player exactly what was pulled"
# The out slot holds 5 stone; the chest holds 128. Requesting 10 must hand the
# player 10 — never the slot's own 5 on top (the delivery-counts finding) — and
# the out slot keeps its 5, the chest drops by exactly 10, one tenth-price paid.
ctl command "clear @a" >/dev/null
ctl wait 4
seed_slots "$AX" "$AY" "$AZ" '{Slot: 1b, id: "minecraft:stone", count: 5}'
ctl wait 6
out_before=$(data_block "$AX" "$AY" "$AZ" 'Items[0].count')
echo "out slot before the same-kind request: $out_before stone"
[ "$out_before" = "5" ] || fail "the out slot seeded $out_before stone, expected 5"
set_energy "$AX" "$AY" "$AZ" 5000
before=$(energy_of "$AX" "$AY" "$AZ")
line=$(request_cmd "$AX" "$AY" "$AZ" minecraft:stone 10)
echo "request 10 stone (out slot holds 5): $line"
[ "$line" = "$SCANNER: pulled 10 minecraft:stone ($((before - 10))/$MAX_FE FE)" ] || fail "the same-kind request answered: $line"
held=$(count_item minecraft:stone)
chest_after=$(inv_total "$AX" "$AY" "$OPEN_Z")
out_after=$(data_block "$AX" "$AY" "$AZ" 'Items[0].count')
energy_after=$(energy_of "$AX" "$AY" "$AZ")
echo "after: player stone $held, open chest $chest_after, out slot $out_after, buffer $energy_after"
[ "$held" = "10" ] || fail "the player holds $held stone, expected exactly the 10 pulled (not the out slot's own 5 on top)"
[ "$chest_after" = "118" ] || fail "the open chest holds $chest_after stone, expected 118 (128 - 10)"
[ "$out_after" = "5" ] || fail "the out slot holds $out_after stone after the player request, expected its own 5 untouched"
[ "$energy_after" = "$((before - 10))" ] || fail "the same-kind request charged to $energy_after, expected one tenth-price off $before"
[ "$(inv_total "$LOCKED_X" "$AY" "$AZ")" = "32" ] || fail "the same-kind request touched the dirt chest"

say "the scanner's loot table drops its own item on a survival break"
BX=$((X + 2))
BZ=$((Z1 + 5))
ctl command "clear @a" >/dev/null
ctl setblock "$BX" "$((Y - 1))" "$BZ" minecraft:stone >/dev/null
ctl give "$SCANNER" 1 >/dev/null || fail "cannot give a scanner to break"
ctl wait 6
ctl select 1 >/dev/null || true
ctl wait 6
place_held "$BX" "$Y" "$BZ" "$SCANNER"
ctl command "gamemode survival" >/dev/null
ctl wait 20 >/dev/null
ctl command "clear @a" >/dev/null
ctl give minecraft:diamond_pickaxe 1 >/dev/null || fail "cannot give the pickaxe"
ctl wait 6
ctl select minecraft:diamond_pickaxe >/dev/null || fail "cannot select the pickaxe"
ctl wait 6
ctl command "execute in minecraft:overworld run tp @s $((BX + 3)).5 $Y $((BZ + 1)).5" >/dev/null
ctl wait 8 >/dev/null
BREAK=$(ctl break "$BX" "$Y" "$BZ") || fail "the scanner did not break"
ctl wait 10 >/dev/null
[ "$(block_name "$BX" "$Y" "$BZ")" = "minecraft:air" ] || fail "the scanner is still there after mining"
echo "break: $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$BREAK")"
[ "$(jq -r --arg i "$SCANNER" '.drops[$i] // 0' <<<"$BREAK")" = 1 ] \
    || fail "the break dropped no $SCANNER: $(jq -c '.drops' <<<"$BREAK")"
ctl command "gamemode creative" >/dev/null
ctl wait 20 >/dev/null

say "the carried storage-scanner recipe is in the table; its frame is not in this build"
# The recipe is loaded and parsed by the game's own recipe manager: `recipe give`
# names it, and an unknown id is refused.
loaded=$(ctl command "recipe give @a rftoolsstorage:storage_scanner" 2>&1 || true)
echo "recipe give rftoolsstorage:storage_scanner: $loaded"
case "$loaded" in
    *'"error"'*) fail "the storage_scanner recipe is not loaded: $loaded" ;;
    *) ;;
esac
TX=$((X - 5))
TY=$Y
TZ=$((Z1 + 4))
ctl command "clear @a" >/dev/null
for item in minecraft:redstone_torch minecraft:gold_ingot minecraft:ender_pearl minecraft:stone; do
    ctl give "$item" 4 >/dev/null
done
ctl wait 8
open_table "$TX" "$TY" "$TZ"
# "ToT" / "gFg" / "ToT": torches 100/102/106/108, ender pearls 101/107, gold 103/105,
# and a stone block where `rftoolsbase:machine_frame` belongs (104).
place_one minecraft:redstone_torch 100
place_one minecraft:ender_pearl 101
place_one minecraft:redstone_torch 102
place_one minecraft:gold_ingot 103
place_one minecraft:stone 104
place_one minecraft:gold_ingot 105
place_one minecraft:redstone_torch 106
place_one minecraft:ender_pearl 107
place_one minecraft:redstone_torch 108
no_frame=$(craft_result)
echo "the scanner recipe with a stone block where rftoolsbase:machine_frame belongs: '$no_frame'"
[ "$no_frame" = "empty" ] || fail "a stone block crafted $no_frame in the machine frame's cell"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
frame=$(ctl give rftoolsbase:machine_frame 1 2>&1 || true)
echo "give rftoolsbase:machine_frame: $frame"
echo "$frame" | grep -q 'unknown item' || fail "this build has rftoolsbase:machine_frame, so the recipe is not blocked and must be crafted: $frame"

ctl close >/dev/null 2>&1 || true

say "== THE TABLET: the scanner's handheld remote (slice 18) =="
# The jar's StorageScannerTabletItem opens the scanner's GUI from the hand. Here
# the pin's item-keyed, blockless menu surface does the same: right click runs the
# very same priced scan helper and opens a menu whose title is that reply and
# whose nine slots show its rows. A tablet with no scanner in reach refuses.
TX=$((X - 7))
TY=$Y
TZ=$((Z1 + 6))
ctl command "clear @a" >/dev/null
ctl setblock "$TX" "$((TY - 1))" "$TZ" minecraft:stone >/dev/null
# The platform's floor is at y=100 and the player's feet at y=101; the chest
# sits two blocks to the scanner's side on the scanner's own floor level.
ctl setblock "$TX" "$((TY - 2))" "$((TZ + 2))" minecraft:stone >/dev/null
ctl setblock "$((TX + 2))" "$((TY - 1))" "$TZ" minecraft:stone >/dev/null
ctl give "$SCANNER" 1 >/dev/null || fail "cannot give a scanner for the tablet leg"
ctl wait 6
place_held "$TX" "$TY" "$TZ" "$SCANNER"
[ "$(block_name "$TX" "$TY" "$TZ")" = "$SCANNER" ] \
    || fail "the tablet rig's scanner is $(block_name "$TX" "$TY" "$TZ")"
line=$(radius_cmd "$TX" "$TY" "$TZ" 2)
echo "tablet rig radius: $line"
fill_chest "$((TX + 2))" "$TY" "$TZ" minecraft:stone 64
set_energy "$TX" "$TY" "$TZ" 5000
before=$(energy_of "$TX" "$TY" "$TZ")
ctl command "clear @a" >/dev/null
ctl give "$TABLET" 1 >/dev/null || fail "cannot give the tablet"
ctl wait 8
ctl select "$TABLET" >/dev/null || fail "cannot select the tablet"
ctl wait 6
ctl use-item >/dev/null || fail "the tablet's use did not run"
ctl wait 12
menu=$(ctl screen)
echo "tablet screen json: $(jq -c '{screen, title, rows: [.slots[]? | select(.slot >= 300 and ((.item // "") != "")) | {slot, item, count}]}' <<<"$menu")"
title=$(jq -r '[.title[]?.text] | join("")' <<<"$menu")
rows=$(jq -r '[.slots[]? | select(.slot >= 300 and ((.item // "") != "")) | "\(.item) x\(.count)"] | join(", ")' <<<"$menu")
after=$(energy_of "$TX" "$TY" "$TZ")
echo "tablet menu title: $title"
echo "tablet menu rows: $rows"
echo "tablet scan buffer: $before -> $after"
case "$title" in
    *"minecraft:stone 64"*) ;;
    *) fail "the tablet's menu did not name the stone: '$title'" ;;
esac
case "$title" in
    *"($((before - 100))/50000 FE)"*) ;;
    *) fail "the tablet did not charge one rfPerRequest (buffer $before -> $after): '$title'" ;;
esac
[ "$((before - after))" = 100 ] \
    || fail "the tablet charged $((before - after)) FE, not one rfPerRequest: '$title'"
case "$rows" in
    *"minecraft:stone x64"*) ;;
    *) fail "the tablet's nine slots did not show the scanned stack: '$rows'" ;;
esac
if [ "$TABLET_SELFTEST" = 1 ]; then
    say "TABLET_SELFTEST: assert the tablet saw dirt 32 and charged nothing (must fail)"
    case "$title" in
        *"minecraft:dirt 32"*) ;;
        *) fail "the tablet named '$title' and charged $((before - after)) FE, so this inverted assertion fails as it must" ;;
    esac
fi

say "the same scanner's own command answers the same scan for the next rfPerRequest"
ctl close >/dev/null 2>&1 || true
ctl wait 4
direct=$(scan "$TX" "$TY" "$TZ")
direct_after=$(energy_of "$TX" "$TY" "$TZ")
echo "direct scan: $direct; buffer now $direct_after"
case "$direct" in
    *"minecraft:stone 64"*) ;;
    *) fail "the direct scan lost the chest: $direct" ;;
esac
[ "$direct_after" = "$((after - 100))" ] \
    || fail "the direct scan charged $((after - direct_after)) FE, not the tablet's $((before - after))"

say "a tablet with no scanner in reach refuses instead of opening an empty screen"
ctl command "execute in minecraft:overworld run tp @s $((X + 30)).5 $Y $((Z1 + 30)).5" >/dev/null
ctl wait 8
ctl close >/dev/null 2>&1 || true
ctl command "clear @a" >/dev/null
ctl give "$TABLET" 1 >/dev/null || fail "cannot give the tablet for the refusal leg"
ctl wait 8
ctl select "$TABLET" >/dev/null || fail "cannot select the refusal tablet"
ctl wait 6
ctl use-item >/dev/null || fail "the tablet's use with no network did not run"
ctl wait 8
chat=$(ctl messages 10 | jq -r '.chat[]')
echo "tablet with no network: $(grep -m1 'no scanner network' <<<"$chat" || true)"
grep -q 'no scanner network in range' <<<"$chat" \
    || fail "an out-of-range tablet did not refuse: $(jq -c '.chat' <<<"$(ctl messages 6)")"
screen=$(ctl screen | jq -r '.screen // "unknown"')
echo "tablet with no network, screen: $screen"
[ "$screen" = "playing" ] || fail "an out-of-range tablet opened a screen: $screen"

say "== THE TABLET LINK: a linked tablet scans its scanner from far (slice 20) =="
# `/rftoolsstorage tablet <pos>` writes the scanner cell into the held tablet's
# custom_data; from the far position where the unlinked tablet above refused,
# the linked tablet now scans the linked cell for one rfPerRequest.
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
ctl command "execute in minecraft:overworld run tp @s $((TX + 4)).5 $TY $((TZ)).5" >/dev/null
ctl wait 8
set_energy "$TX" "$TY" "$TZ" 5000
ctl command "clear @a" >/dev/null
ctl give "$TABLET" 1 >/dev/null || fail "cannot give the tablet for the link leg"
ctl wait 8
ctl select "$TABLET" >/dev/null || fail "cannot select the tablet for the link leg"
ctl wait 6
wrong_link=$(reply "tablet $((TX + 2)) $TY $TZ")
echo "tablet link to a chest: $wrong_link"
case "$wrong_link" in
    *"minecraft:chest: not a storage scanner"*) ;;
    *) fail "linking a tablet to a chest was not refused as not a storage scanner: '$wrong_link'" ;;
esac
ctl give minecraft:stone 1 >/dev/null || fail "cannot give stone for the no-tablet link leg"
ctl wait 4
ctl select minecraft:stone >/dev/null || fail "cannot select stone for the no-tablet link leg"
ctl wait 4
no_tablet=$(reply "tablet $TX $TY $TZ")
echo "tablet link with stone held: $no_tablet"
case "$no_tablet" in
    *"hold a rftoolsstorage:tablet_scanner to link it"*) ;;
    *) fail "linking with no tablet held was not refused: '$no_tablet'" ;;
esac
ctl select "$TABLET" >/dev/null || fail "cannot re-select the tablet for the link leg"
ctl wait 4
link_line=$(reply "tablet $TX $TY $TZ")
echo "tablet link write: $link_line"
case "$link_line" in
    *"tablet linked to $TX $TY $TZ"*) ;;
    *) fail "the link write did not name the linked cell: '$link_line'" ;;
esac
ctl close >/dev/null 2>&1 || true
ctl command "execute in minecraft:overworld run tp @s $((TX + 30)).5 $TY $((TZ + 30)).5" >/dev/null
ctl wait 8
before_link=$(energy_of "$TX" "$TY" "$TZ")
ctl use-item >/dev/null || fail "the linked tablet's far use did not run"
ctl wait 12
menu=$(ctl screen)
echo "tabletlink screen json: $(jq -c '{screen, title, rows: [.slots[]? | select(.slot >= 300 and ((.item // "") != "")) | {slot, item, count}]}' <<<"$menu")"
link_title=$(jq -r '[.title[]?.text] | join("")' <<<"$menu")
link_rows=$(jq -r '[.slots[]? | select(.slot >= 300 and ((.item // "") != "")) | "\(.item) x\(.count)"] | join(", ")' <<<"$menu")
after_link=$(energy_of "$TX" "$TY" "$TZ")
echo "tabletlink menu title: $link_title"
echo "tabletlink menu rows: $link_rows"
echo "tabletlink scan buffer: $before_link -> $after_link"
case "$link_title" in
    *"minecraft:stone 64"*) ;;
    *) fail "the far linked tablet's menu did not name the linked scanner's stone: '$link_title'" ;;
esac
case "$link_title" in
    *"($((before_link - 100))/50000 FE)"*) ;;
    *) fail "the far linked tablet did not charge one rfPerRequest (buffer $before_link -> $after_link): '$link_title'" ;;
esac
[ "$((before_link - after_link))" = 100 ] \
    || fail "the far linked tablet charged $((before_link - after_link)) FE, not one rfPerRequest: '$link_title'"
case "$link_rows" in
    *"minecraft:stone x64"*) ;;
    *) fail "the far linked tablet's slots did not show the linked scan: '$link_rows'" ;;
esac
if [ "$TABLET_LINK_SELFTEST" = 1 ] || [ "$SELFTEST" = "tabletlink" ]; then
    say "TABLET_LINK_SELFTEST: assert the far linked scan saw dirt 32 and charged nothing (must fail)"
    case "$link_title" in
        *"minecraft:dirt 32"*) ;;
        *) fail "the far linked tablet named '$link_title' and charged $((before_link - after_link)) FE, so this inverted assertion fails as it must" ;;
    esac
fi

say "a stale tablet link refuses with no scan and no screen"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
ctl setblock "$TX" "$TY" "$TZ" minecraft:stone >/dev/null
ctl wait 6
[ "$(block_name "$TX" "$TY" "$TZ")" = "minecraft:stone" ] \
    || fail "the rig scanner is $(block_name "$TX" "$TY" "$TZ"), not the stone that makes the link stale"
ctl use-item >/dev/null || fail "the stale tablet's use did not run"
ctl wait 8
stale_chat=$(ctl messages 10 | jq -r '.chat[]')
echo "tabletlink stale: $(grep -m1 'not a storage scanner' <<<"$stale_chat" || true)"
grep -q 'minecraft:stone: not a storage scanner' <<<"$stale_chat" \
    || fail "a stale link did not refuse with the block now standing there: $(jq -c '.chat' <<<"$(ctl messages 6)")"
stale_screen=$(ctl screen | jq -r '.screen // "unknown"')
echo "tabletlink stale screen: $stale_screen"
[ "$stale_screen" = "playing" ] || fail "a stale link opened a screen: $stale_screen"

say "== THE TABLET CYCLE: the hotbar cycle walks the link list (slice 21) =="
# `IItemCycler.cycle`: two linked scanners with distinct scans, cycled from
# far. The first scanner (stone 64, 5,000 FE) is restored where the stale leg
# broke it to stone; the second (dirt 32, 6,000 FE) stands on the
# platform's east side, so a cycled scan's parsed title/rows name exactly one of them and only
# that scanner's buffer drops.
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
ctl command "execute in minecraft:overworld run tp @s $((TX + 4)).5 $TY $((TZ)).5" >/dev/null
ctl wait 8
ctl setblock "$TX" "$((TY - 1))" "$TZ" minecraft:stone >/dev/null
ctl setblock "$TX" "$TY" "$TZ" minecraft:air >/dev/null
ctl command "clear @a" >/dev/null
ctl give "$SCANNER" 1 >/dev/null || fail "cannot give a scanner for the cycle leg"
ctl wait 6
place_held "$TX" "$TY" "$TZ" "$SCANNER"
[ "$(block_name "$TX" "$TY" "$TZ")" = "$SCANNER" ] \
    || fail "the cycle rig's first scanner is $(block_name "$TX" "$TY" "$TZ")"
line=$(radius_cmd "$TX" "$TY" "$TZ" 2)
echo "tabletcycle first scanner radius: $line"
fill_chest "$((TX + 2))" "$TY" "$TZ" minecraft:stone 64
set_energy "$TX" "$TY" "$TZ" 5000
# The second scanner stands on the platform's east side (its floor is the
# platform itself; a far `fill` would run in an unloaded chunk): X+7, Z1-7,
# outside every earlier rig's box, its chest two blocks east at the edge.
CX=$((X + 7))
CY=$Y
CZ=$((Z1 - 7))
ctl setblock "$CX" "$((CY - 1))" "$CZ" minecraft:stone >/dev/null
ctl setblock "$CX" "$CY" "$CZ" minecraft:air >/dev/null
ctl give "$SCANNER" 1 >/dev/null || fail "cannot give a second scanner for the cycle leg"
ctl wait 6
place_held "$CX" "$CY" "$CZ" "$SCANNER"
[ "$(block_name "$CX" "$CY" "$CZ")" = "$SCANNER" ] \
    || fail "the cycle rig's second scanner is $(block_name "$CX" "$CY" "$CZ")"
line=$(radius_cmd "$CX" "$CY" "$CZ" 2)
echo "tabletcycle second scanner radius: $line"
fill_chest "$((CX + 2))" "$CY" "$CZ" minecraft:dirt 32
set_energy "$CX" "$CY" "$CZ" 6000
first_buffer=$(energy_of "$TX" "$TY" "$TZ")
second_buffer=$(energy_of "$CX" "$CY" "$CZ")
echo "tabletcycle rig buffers: first $first_buffer, second $second_buffer"

ctl command "execute in minecraft:overworld run tp @s $((TX + 4)).5 $TY $((TZ)).5" >/dev/null
ctl wait 8
ctl command "clear @a" >/dev/null
ctl give "$TABLET" 1 >/dev/null || fail "cannot give the tablet for the cycle leg"
ctl wait 8
ctl select "$TABLET" >/dev/null || fail "cannot select the tablet for the cycle leg"
ctl wait 6
no_link_cycle=$(reply cycle)
echo "tabletcycle with no link: $no_link_cycle"
case "$no_link_cycle" in
    *"no linked scanner to cycle"*) ;;
    *) fail "a tablet with no linked scanner cycled instead of refusing: '$no_link_cycle'" ;;
esac
ctl give minecraft:stone 1 >/dev/null || fail "cannot give stone for the no-tablet cycle leg"
ctl wait 4
ctl select minecraft:stone >/dev/null || fail "cannot select stone for the no-tablet cycle leg"
ctl wait 4
held_cycle=$(reply cycle)
echo "tabletcycle with stone held: $held_cycle"
case "$held_cycle" in
    *"hold a rftoolsstorage:tablet_scanner to cycle it"*) ;;
    *) fail "cycling with no tablet held was not refused: '$held_cycle'" ;;
esac
ctl select "$TABLET" >/dev/null || fail "cannot re-select the tablet for the cycle leg"
ctl wait 4
link_first=$(reply "tablet $TX $TY $TZ")
echo "tabletcycle link first: $link_first"
case "$link_first" in
    *"tablet linked to $TX $TY $TZ"*) ;;
    *) fail "linking the first scanner did not name its cell: '$link_first'" ;;
esac
link_second=$(reply "tablet $CX $CY $CZ")
echo "tabletcycle link second: $link_second"
case "$link_second" in
    *"tablet linked to $CX $CY $CZ"*) ;;
    *) fail "linking the second scanner did not name its cell: '$link_second'" ;;
esac
ctl close >/dev/null 2>&1 || true
ctl command "execute in minecraft:overworld run tp @s $((TX + 30)).5 $TY $((TZ + 30)).5" >/dev/null
ctl wait 8

far_tablet_scan() { # label
    ctl use-item >/dev/null || fail "the cycled tablet's use did not run ($1)"
    ctl wait 12
    menu=$(ctl screen)
    echo "tabletcycle $1 screen json: $(jq -c '{screen, title, rows: [.slots[]? | select(.slot >= 300 and ((.item // "") != "")) | {slot, item, count}]}' <<<"$menu")"
    cycle_title=$(jq -r '[.title[]?.text] | join("")' <<<"$menu")
    cycle_rows=$(jq -r '[.slots[]? | select(.slot >= 300 and ((.item // "") != "")) | "\(.item) x\(.count)"] | join(", ")' <<<"$menu")
    echo "tabletcycle $1 menu title: $cycle_title"
    echo "tabletcycle $1 menu rows: $cycle_rows"
}
assert_cycle_scan() { # label kind count expected-buffer-after other-before other-after
    local label=$1 kind=$2 count=$3 expected=$4 other_before=$5 other_after=$6
    case "$cycle_title" in
        *"$kind $count"*) ;;
        *) fail "the $label cycled scan did not name $kind $count: '$cycle_title'" ;;
    esac
    case "$cycle_title" in
        *"($expected/50000 FE)"*) ;;
        *) fail "the $label cycled scan's title did not name its buffer $expected: '$cycle_title'" ;;
    esac
    [ "$other_before" = "$other_after" ] \
        || fail "the $label cycled scan charged the other scanner ($other_before -> $other_after), not only its own"
    case "$cycle_rows" in
        *"$kind x$count"*) ;;
        *) fail "the $label cycled scan's slots did not show $kind x$count: '$cycle_rows'" ;;
    esac
    echo "tabletcycle $label buffers: scanned -> $expected, other $other_before -> $other_after"
}

say "cycle wraps from the second linked scanner back to the first, and the far scan follows"
cycle_reply=$(reply cycle)
echo "tabletcycle cycle to first: $cycle_reply"
case "$cycle_reply" in
    *"tablet cycled to $TX $TY $TZ (1/2)"*) ;;
    *) fail "the first cycle did not wrap to the first linked scanner: '$cycle_reply'" ;;
esac
before_first=$(energy_of "$TX" "$TY" "$TZ")
before_second=$(energy_of "$CX" "$CY" "$CZ")
far_tablet_scan first
after_first=$(energy_of "$TX" "$TY" "$TZ")
after_second=$(energy_of "$CX" "$CY" "$CZ")
assert_cycle_scan first minecraft:stone 64 4900 "$before_second" "$after_second"
[ "$((before_first - after_first))" = 100 ] \
    || fail "the first scanner charged $((before_first - after_first)) FE, not one rfPerRequest"
[ "$after_first" = 4900 ] || fail "the first scanner's buffer is $after_first, not 4900"
if [ "$TABLETCYCLE_SELFTEST" = 1 ] || [ "$SELFTEST" = "tabletcycle" ]; then
    say "TABLETCYCLE_SELFTEST: assert the first cycled scan saw dirt 32 and charged nothing (must fail)"
    case "$cycle_title" in
        *"minecraft:dirt 32"*) ;;
        *) fail "the first cycled scan named '$cycle_title' and charged $((before_first - after_first)) FE, so this inverted assertion fails as it must" ;;
    esac
fi

say "cycle to the second linked scanner switches the far scan to its dirt"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
cycle_reply=$(reply cycle)
echo "tabletcycle cycle to second: $cycle_reply"
case "$cycle_reply" in
    *"tablet cycled to $CX $CY $CZ (2/2)"*) ;;
    *) fail "the cycle did not switch to the second linked scanner: '$cycle_reply'" ;;
esac
before_second=$(energy_of "$CX" "$CY" "$CZ")
before_first=$(energy_of "$TX" "$TY" "$TZ")
far_tablet_scan second
after_second=$(energy_of "$CX" "$CY" "$CZ")
after_first=$(energy_of "$TX" "$TY" "$TZ")
assert_cycle_scan second minecraft:dirt 32 5900 "$before_first" "$after_first"
[ "$((before_second - after_second))" = 100 ] \
    || fail "the second scanner charged $((before_second - after_second)) FE, not one rfPerRequest"
[ "$after_second" = 5900 ] || fail "the second scanner's buffer is $after_second, not 5900"

say "cycle again wraps to the first linked scanner"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
cycle_reply=$(reply cycle)
echo "tabletcycle cycle wrap to first: $cycle_reply"
case "$cycle_reply" in
    *"tablet cycled to $TX $TY $TZ (1/2)"*) ;;
    *) fail "the wrapping cycle did not land on the first linked scanner: '$cycle_reply'" ;;
esac
before_first=$(energy_of "$TX" "$TY" "$TZ")
before_second=$(energy_of "$CX" "$CY" "$CZ")
far_tablet_scan wrap-first
after_first=$(energy_of "$TX" "$TY" "$TZ")
after_second=$(energy_of "$CX" "$CY" "$CZ")
assert_cycle_scan wrap-first minecraft:stone 64 4800 "$before_second" "$after_second"
[ "$after_first" = 4800 ] || fail "the first scanner's buffer is $after_first, not 4800 after the wrap scan"

say "cycle prev wraps back to the second linked scanner"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
cycle_reply=$(reply "cycle prev")
echo "tabletcycle cycle prev to second: $cycle_reply"
case "$cycle_reply" in
    *"tablet cycled to $CX $CY $CZ (2/2)"*) ;;
    *) fail "cycle prev did not wrap back to the second linked scanner: '$cycle_reply'" ;;
esac
before_second=$(energy_of "$CX" "$CY" "$CZ")
before_first=$(energy_of "$TX" "$TY" "$TZ")
far_tablet_scan prev-second
after_second=$(energy_of "$CX" "$CY" "$CZ")
after_first=$(energy_of "$TX" "$TY" "$TZ")
assert_cycle_scan prev-second minecraft:dirt 32 5800 "$before_first" "$after_first"
[ "$after_second" = 5800 ] || fail "the second scanner's buffer is $after_second, not 5800 after the prev scan"

say "== THE TABLET SCREEN CLICKS: a click on a menu row pulls from the linked scanner (slice 28) =="
# `GuiStorageScanner`'s item-row select -> `requestStack`: a plain click
# pulls a whole stack at the full rfPerRequest, a sneak-click (here the
# shift-click packet, the gesture the pin's menu click can hear) one item
# at the tenth price, either button the same. Far from two linked scanners
# the tablet is still selected with the second active; cycle back to the
# first, star its chest (the All-routable request walk), and click its row.
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
ctl command "execute in minecraft:overworld run tp @s $((TX + 4)).5 $TY $((TZ)).5" >/dev/null
ctl wait 8
line=$(routable_cmd "$TX" "$TY" "$TZ" "$((TX + 2))" "$TY" "$TZ" on)
echo "tabletclick star first chest: $line"
case "$line" in
    *": routable $((TX + 2)) $TY $TZ on") ;;
    *) fail "starring the first scanner's chest did not answer: '$line'" ;;
esac
fill_chest "$((TX + 2))" "$TY" "$TZ" minecraft:stone 64
set_energy "$TX" "$TY" "$TZ" 5000
second_rig_buffer=$(energy_of "$CX" "$CY" "$CZ")
echo "tabletclick rig: second scanner buffer $second_rig_buffer (must not move)"
cycle_reply=$(reply cycle)
echo "tabletclick cycle to first: $cycle_reply"
case "$cycle_reply" in
    *"tablet cycled to $TX $TY $TZ (1/2)"*) ;;
    *) fail "the click leg's cycle did not land on the first linked scanner: '$cycle_reply'" ;;
esac
ctl command "execute in minecraft:overworld run tp @s $((TX + 30)).5 $TY $((TZ + 30)).5" >/dev/null
ctl wait 8

open_tablet_menu() { # label
    ctl use-item >/dev/null || fail "the tablet's use did not run ($1)"
    ctl wait 12
    menu=$(ctl screen)
    echo "tabletclick $1 screen json: $(jq -c '{screen, title, rows: [.slots[]? | select(.slot >= 300 and ((.item // "") != "")) | {slot, item, count}]}' <<<"$menu")"
    click_title=$(jq -r '[.title[]?.text] | join("")' <<<"$menu")
    click_rows=$(jq -r '[.slots[]? | select(.slot >= 300 and ((.item // "") != "")) | "\(.item) x\(.count)"] | join(", ")' <<<"$menu")
    echo "tabletclick $1 menu title: $click_title"
    echo "tabletclick $1 menu rows: $click_rows"
}
assert_second_buffer() { # label
    local now_buffer
    now_buffer=$(energy_of "$CX" "$CY" "$CZ")
    [ "$now_buffer" = "$second_rig_buffer" ] \
        || fail "the $1 click leg moved the other scanner's buffer ($second_rig_buffer -> $now_buffer)"
    echo "tabletclick $1 other buffer: $now_buffer -> $now_buffer"
}
click_reply_line() { # needle — the click hook's told line, parsed from chat
    ctl wait 12 >/dev/null
    ctl messages 8 | jq -r '.chat[]' | grep -m1 "$1" || true
}

say "a plain click on the row pulls a whole stack at the full rfPerRequest"
stone_before=$(count_item minecraft:stone)
open_tablet_menu plain-open
case "$click_title" in
    *"minecraft:stone 64 (4900/50000 FE)"*) ;;
    *) fail "the click leg's menu did not name the first scanner's stone at 4900: '$click_title'" ;;
esac
case "$click_rows" in
    *"minecraft:stone x64"*) ;;
    *) fail "the click leg's row slots did not show stone x64: '$click_rows'" ;;
esac
ctl click-slot 300 >/dev/null || fail "the plain row click did not run"
pulled_line=$(click_reply_line 'pulled')
echo "tabletclick plain click: $pulled_line"
case "$pulled_line" in
    *"pulled 64 minecraft:stone (4800/50000 FE)"*) ;;
    *) fail "the plain row click did not pull a whole stack at the full price: '$pulled_line'" ;;
esac
first_after=$(energy_of "$TX" "$TY" "$TZ")
[ "$first_after" = 4800 ] || fail "the plain click left the first buffer at $first_after, not 4800 (4900 scan - 100 pull)"
stone_after=$(count_item minecraft:stone)
echo "tabletclick plain buffers/inventory: first 4900 -> $first_after, stone $stone_before -> $stone_after"
[ $((stone_after - stone_before)) = 64 ] \
    || fail "the plain click gave $((stone_after - stone_before)) stone, not a whole stack of 64"
chest_total=$(inv_total "$((TX + 2))" "$TY" "$TZ")
[ "$chest_total" = 0 ] || fail "the plain click left $chest_total stone in the chest, not 0"
menu=$(ctl screen)
click_rows=$(jq -r '[.slots[]? | select(.slot >= 300 and ((.item // "") != "")) | "\(.item) x\(.count)"] | join(", ")' <<<"$menu")
echo "tabletclick plain refreshed rows: '$click_rows'"
# Slice 29: the item rows refresh empty, but the storage-list rows below
# them (sentinel + chest) remain — a refresh repaints the whole menu.
case "$click_rows" in
    *"minecraft:stone x"*) fail "the item rows did not refresh empty after the plain pull: '$click_rows'" ;;
    *"minecraft:nether_star x1"*"minecraft:chest x1"*) ;;
    *) fail "the refreshed menu lost its storage-list rows: '$click_rows'" ;;
esac
assert_second_buffer plain
if [ "$TABLETCLICK_SELFTEST" = 1 ] || [ "$SELFTEST" = "tabletclick" ]; then
    say "TABLETCLICK_SELFTEST: assert the plain click pulled 1 at the tenth price (must fail)"
    case "$pulled_line" in
        *"pulled 1 minecraft:stone (4890/50000 FE)"*) ;;
        *) fail "the plain click pulled '$pulled_line' and charged $((4900 - first_after)) FE, so this inverted assertion fails as it must" ;;
    esac
fi

say "a shift-click on the row pulls one item at the tenth price"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
fill_chest "$((TX + 2))" "$TY" "$TZ" minecraft:stone 64
set_energy "$TX" "$TY" "$TZ" 5000
stone_before=$(count_item minecraft:stone)
open_tablet_menu shift-open
case "$click_rows" in
    *"minecraft:stone x64"*) ;;
    *) fail "the shift leg's row slots did not show stone x64: '$click_rows'" ;;
esac
ctl click-slot 300 shift >/dev/null || fail "the shift row click did not run"
pulled_line=$(click_reply_line 'pulled')
echo "tabletclick shift click: $pulled_line"
case "$pulled_line" in
    *"pulled 1 minecraft:stone (4890/50000 FE)"*) ;;
    *) fail "the shift row click did not pull one item at the tenth price: '$pulled_line'" ;;
esac
first_after=$(energy_of "$TX" "$TY" "$TZ")
[ "$first_after" = 4890 ] || fail "the shift click left the first buffer at $first_after, not 4890 (4900 scan - 10 pull)"
stone_after=$(count_item minecraft:stone)
echo "tabletclick shift buffers/inventory: first 4900 -> $first_after, stone $stone_before -> $stone_after"
[ $((stone_after - stone_before)) = 1 ] \
    || fail "the shift click gave $((stone_after - stone_before)) stone, not exactly 1"
chest_total=$(inv_total "$((TX + 2))" "$TY" "$TZ")
[ "$chest_total" = 63 ] || fail "the shift click left $chest_total stone in the chest, not 63"
menu=$(ctl screen)
click_rows=$(jq -r '[.slots[]? | select(.slot >= 300 and ((.item // "") != "")) | "\(.item) x\(.count)"] | join(", ")' <<<"$menu")
echo "tabletclick shift refreshed rows: '$click_rows'"
case "$click_rows" in
    *"minecraft:stone x63"*) ;;
    *) fail "the menu did not refresh to stone x63 after the single pull: '$click_rows'" ;;
esac
assert_second_buffer shift

say "a right-click on the row pulls a whole stack (upstream's widget ignores the button)"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
fill_chest "$((TX + 2))" "$TY" "$TZ" minecraft:stone 64
set_energy "$TX" "$TY" "$TZ" 5000
stone_before=$(count_item minecraft:stone)
open_tablet_menu right-open
ctl click-slot 300 right >/dev/null || fail "the right row click did not run"
pulled_line=$(click_reply_line 'pulled')
echo "tabletclick right click: $pulled_line"
case "$pulled_line" in
    *"pulled 64 minecraft:stone (4800/50000 FE)"*) ;;
    *) fail "the right row click did not pull a whole stack at the full price: '$pulled_line'" ;;
esac
stone_after=$(count_item minecraft:stone)
echo "tabletclick right inventory: stone $stone_before -> $stone_after"
[ $((stone_after - stone_before)) = 64 ] \
    || fail "the right click gave $((stone_after - stone_before)) stone, not a whole stack of 64"
assert_second_buffer right

say "a click the buffer cannot pay for refuses and moves/charges nothing"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
fill_chest "$((TX + 2))" "$TY" "$TZ" minecraft:stone 64
set_energy "$TX" "$TY" "$TZ" 5000
open_tablet_menu poor-open
set_energy "$TX" "$TY" "$TZ" 5
stone_before=$(count_item minecraft:stone)
ctl click-slot 300 >/dev/null || fail "the poor row click did not run"
refusal_line=$(click_reply_line 'not enough power')
echo "tabletclick poor click: $refusal_line"
case "$refusal_line" in
    *"not enough power for 64 minecraft:stone: costs 100, have 5/50000 FE"*) ;;
    *) fail "the click at 5 FE did not refuse at the stack price: '$refusal_line'" ;;
esac
first_after=$(energy_of "$TX" "$TY" "$TZ")
[ "$first_after" = 5 ] || fail "the refused click left the buffer at $first_after, not 5"
stone_after=$(count_item minecraft:stone)
[ "$stone_after" = "$stone_before" ] \
    || fail "the refused click moved the player's stone ($stone_before -> $stone_after)"
chest_total=$(inv_total "$((TX + 2))" "$TY" "$TZ")
[ "$chest_total" = 64 ] || fail "the refused click left $chest_total stone in the chest, not 64"
echo "tabletclick poor buffers/inventory: first 5 -> $first_after, stone $stone_before -> $stone_after, chest $chest_total"
assert_second_buffer poor
set_energy "$TX" "$TY" "$TZ" 5000
ctl close >/dev/null 2>&1 || true

say "== THE TABLET STORAGE LIST: the sentinel and per-inventory rows (slice 29) =="
# `GuiStorageScanner`'s left WidgetList over slice 18's tablet menu: the
# menu's second row carries the "All routable" sentinel slot first, then one
# slot a shown inventory with its block stack. A list click selects the row
# (`getInventoryForBlock`: the row's contents, free) and refreshes the item
# rows to them; an item click then pulls from the selected inventory alone.
# Rig: the first scanner (radius 2) with its starred chest (64 stone, TX+2)
# and a new unstarred barrel two blocks west holding 32 dirt.
ctl wait 4 >/dev/null
ctl command "execute in minecraft:overworld run tp @s $((TX + 4)).5 $TY $((TZ)).5" >/dev/null
ctl wait 8
BX=$((TX - 2))
BY=$TY
BZ=$TZ
ctl setblock "$BX" "$((BY - 1))" "$BZ" minecraft:stone >/dev/null
ctl setblock "$BX" "$BY" "$BZ" minecraft:barrel >/dev/null
ctl wait 4
ctl command "item replace block $BX $BY $BZ container.0 with minecraft:dirt 32" >/dev/null
ctl wait 4
barrel_n=$(data_block "$BX" "$BY" "$BZ" 'Items[0].count')
barrel_id=$(data_block "$BX" "$BY" "$BZ" 'Items[0].id')
echo "tabletlist barrel at $BX $BY $BZ: $barrel_n x $barrel_id"
[ "$barrel_n" = 32 ] && [ "$barrel_id" = "minecraft:dirt" ] \
    || fail "the list rig's barrel holds '$barrel_n x $barrel_id', not 32 dirt"
fill_chest "$((TX + 2))" "$TY" "$TZ" minecraft:stone 64
set_energy "$TX" "$TY" "$TZ" 5000
second_rig_buffer=$(energy_of "$CX" "$CY" "$CZ")
ctl command "execute in minecraft:overworld run tp @s $((TX + 30)).5 $TY $((TZ + 30)).5" >/dev/null
ctl wait 8
ctl use-item >/dev/null || fail "the tablet's use did not run (tabletlist open)"
ctl wait 12
menu=$(ctl screen)
echo "tabletlist open screen json: $(jq -c '{screen, title, rows: [.slots[]? | select(.slot >= 300 and ((.item // "") != "")) | {slot, item, count}]}' <<<"$menu")"
list_rows=$(jq -r '[.slots[]? | select(.slot >= 309 and .slot <= 317 and ((.item // "") != "")) | "\(.slot):\(.item) x\(.count)"] | join(", ")' <<<"$menu")
list_count=$(jq '[.slots[]? | select(.slot >= 309 and .slot <= 317 and ((.item // "") != ""))] | length' <<<"$menu")
echo "tabletlist list rows: $list_rows"
case "$list_rows" in
    "309:minecraft:nether_star x1,"*) ;;
    *) fail "the list section did not start with the sentinel at slot 309: '$list_rows'" ;;
esac
case "$list_rows" in
    *"minecraft:chest x1"*) ;;
    *) fail "the list section did not show the chest row: '$list_rows'" ;;
esac
case "$list_rows" in
    *"minecraft:barrel x1"*) ;;
    *) fail "the list section did not show the barrel row: '$list_rows'" ;;
esac
[ "$list_count" = 3 ] || fail "the list section showed $list_count rows, not sentinel + chest + barrel: '$list_rows'"
barrel_slot=$(jq -r '[.slots[]? | select(.item == "minecraft:barrel")] | first | .slot' <<<"$menu")
[ -n "$barrel_slot" ] && [ "$barrel_slot" != "null" ] || fail "no barrel row slot in the menu: '$list_rows'"
echo "tabletlist barrel row slot: $barrel_slot (buffer $(energy_of "$TX" "$TY" "$TZ"), scan paid)"

say "clicking the sentinel lists the starred inventories only, for free"
ctl click-slot 309 >/dev/null || fail "the sentinel click did not run"
sentinel_line=$(click_reply_line 'contents all')
echo "tabletlist sentinel click: $sentinel_line"
case "$sentinel_line" in
    *"contents all: minecraft:stone 64"*) ;;
    *) fail "the sentinel did not list the starred chest's stone: '$sentinel_line'" ;;
esac
case "$sentinel_line" in
    *dirt*) fail "the sentinel listed the unstarred barrel's dirt: '$sentinel_line'" ;;
    *) ;;
esac
buffer_now=$(energy_of "$TX" "$TY" "$TZ")
echo "tabletlist sentinel buffer: $buffer_now"
[ "$buffer_now" = 4900 ] || fail "the sentinel listing charged FE (buffer $buffer_now, expected 4900)"
assert_second_buffer sentinel

say "clicking the barrel row lists its own contents and refreshes the item rows, for free"
ctl click-slot "$barrel_slot" >/dev/null || fail "the barrel row click did not run"
barrel_line=$(click_reply_line 'contents')
echo "tabletlist barrel click: $barrel_line"
case "$barrel_line" in
    *"contents $BX $BY $BZ: minecraft:dirt 32"*) ;;
    *) fail "the barrel row did not list its 32 dirt: '$barrel_line'" ;;
esac
buffer_now=$(energy_of "$TX" "$TY" "$TZ")
echo "tabletlist barrel buffer: $buffer_now"
[ "$buffer_now" = 4900 ] || fail "the barrel listing charged FE (buffer $buffer_now, expected 4900)"
menu=$(ctl screen)
item_rows=$(jq -r '[.slots[]? | select(.slot >= 300 and .slot < 309 and ((.item // "") != "")) | "\(.item) x\(.count)"] | join(", ")' <<<"$menu")
echo "tabletlist barrel item rows: '$item_rows'"
case "$item_rows" in
    *"minecraft:dirt x32"*) ;;
    *) fail "the item rows did not refresh to the barrel's dirt: '$item_rows'" ;;
esac
case "$item_rows" in
    *stone*) fail "the barrel's item rows showed the chest's stone: '$item_rows'" ;;
    *) ;;
esac
if [ "$TABLETLIST_SELFTEST" = 1 ] || [ "$SELFTEST" = "tabletlist" ]; then
    say "TABLETLIST_SELFTEST: assert the barrel row listed the chest's stone (must fail)"
    case "$barrel_line" in
        *"minecraft:stone 64"*) ;;
        *) fail "the barrel row answered '$barrel_line' at buffer $buffer_now (no FE moved), so this inverted assertion fails as it must" ;;
    esac
fi

say "two rapid clicks on the barrel row are two selects (no double-click signal at this pin)"
ctl click-slot "$barrel_slot" >/dev/null || fail "the first rapid barrel click did not run"
ctl click-slot "$barrel_slot" >/dev/null || fail "the second rapid barrel click did not run"
ctl wait 12
menu=$(ctl screen)
rapid_screen=$(jq -r '.screen // "unknown"' <<<"$menu")
echo "tabletlist rapid clicks screen: $rapid_screen (buffer $(energy_of "$TX" "$TY" "$TZ"))"
[ "$rapid_screen" = "container" ] || fail "two rapid list clicks closed the menu ($rapid_screen); the pin sends no double-click this surface can hear, so they must stay two selects"
[ "$(energy_of "$TX" "$TY" "$TZ")" = 4900 ] || fail "the rapid list clicks charged FE (buffer $(energy_of "$TX" "$TY" "$TZ"), expected 4900)"

say "an item click after selecting the barrel pulls from the barrel alone"
dirt_before=$(count_item minecraft:dirt)
ctl click-slot 300 >/dev/null || fail "the dirt row click did not run"
pulled_line=$(click_reply_line 'pulled')
echo "tabletlist dirt pull: $pulled_line"
case "$pulled_line" in
    *"pulled 32 minecraft:dirt (4800/50000 FE)"*) ;;
    *) fail "the selected-barrel click did not pull its 32 dirt at the stack price: '$pulled_line'" ;;
esac
buffer_now=$(energy_of "$TX" "$TY" "$TZ")
dirt_after=$(count_item minecraft:dirt)
barrel_total=$(inv_total "$BX" "$BY" "$BZ")
chest_total=$(inv_total "$((TX + 2))" "$TY" "$TZ")
echo "tabletlist pull buffers/inventory: first 4900 -> $buffer_now, dirt $dirt_before -> $dirt_after, barrel $barrel_total, chest $chest_total"
[ "$buffer_now" = 4800 ] || fail "the barrel pull left the buffer at $buffer_now, not 4800 (4900 scan - 100 pull)"
[ $((dirt_after - dirt_before)) = 32 ] || fail "the barrel pull gave $((dirt_after - dirt_before)) dirt, not exactly the barrel's 32"
[ "$barrel_total" = 0 ] || fail "the barrel pull left $barrel_total dirt in the barrel, not 0"
[ "$chest_total" = 64 ] || fail "the barrel pull touched the chest's stone ($chest_total, expected 64)"
menu=$(ctl screen)
item_rows=$(jq -r '[.slots[]? | select(.slot >= 300 and .slot < 309 and ((.item // "") != "")) | "\(.item) x\(.count)"] | join(", ")' <<<"$menu")
echo "tabletlist post-pull item rows: '$item_rows'"
case "$item_rows" in
    *dirt*) fail "the refreshed item rows still showed the pulled dirt: '$item_rows'" ;;
    *) ;;
esac
assert_second_buffer list-pull
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null

say "THE ORDERING CONTROLS: up/top/down/bottom/remove over the scanner's saved inventories list"
# The GUI's U/T/D/B/R buttons (`StorageScannerTileEntity.moveUp/moveTop/
# moveDown/moveBottom/removeInventory`) over the saved `inventories` list:
# the walks follow that order, a refresh keeps still-valid rows in it and
# appends new finds, and a removed row stays out until a refresh re-finds it.
stand_at "$SX" "$SZ"
# A clean box: clear the radius-2 cube at and above the scanner's layer except
# its own cell, so the only inventories a refresh can find are the two chests
# this phase places (A on z is first in the x-major box walk, B on x second;
# two adjacent chests would be one double chest, so a gap cell separates them
# from each other and from the scanner).
for layer in "$SY" "$((SY + 1))" "$((SY + 2))"; do
    ctl command "fill $((SX - 2)) $layer $((SZ - 2)) $((SX - 1)) $layer $((SZ + 2)) minecraft:air" >/dev/null
    ctl command "fill $((SX + 1)) $layer $((SZ - 2)) $((SX + 2)) $layer $((SZ + 2)) minecraft:air" >/dev/null
    ctl command "fill $SX $layer $((SZ - 2)) $SX $layer $((SZ - 1)) minecraft:air" >/dev/null
    ctl command "fill $SX $layer $((SZ + 1)) $SX $layer $((SZ + 2)) minecraft:air" >/dev/null
done
ORDER_A_X=$SX
ORDER_A_Z=$((SZ + 2))
ORDER_B_X=$((SX + 2))
ORDER_B_Z=$SZ
ctl setblock "$ORDER_A_X" "$SY" "$ORDER_A_Z" minecraft:chest >/dev/null
ctl setblock "$ORDER_B_X" "$SY" "$ORDER_B_Z" minecraft:chest >/dev/null
ctl wait 6
line=$(radius_cmd "$SX" "$SY" "$SZ" 2)
echo "radius: $line"
# Reset any saved list earlier phases materialised, so the star refresh below
# materialises the box order [A, B].
ctl command "data remove block $SX $SY $SZ inventories" >/dev/null
ctl wait 6
saved=$(data_reply "$SX" "$SY" "$SZ" inventories)
echo "saved inventories (reset): $saved"
case "$saved" in
    *"Found no elements"*) ;;
    *) fail "the saved inventories list did not reset: $saved" ;;
esac
seed_slots "$SX" "$SY" "$SZ" ''
line=$(routable_cmd "$SX" "$SY" "$SZ" "$ORDER_A_X" "$SY" "$ORDER_A_Z" on)
echo "star A: $line"
echo "$line" | grep -q "^$SCANNER: routable $ORDER_A_X $SY $ORDER_A_Z on$" || fail "the star command answered: $line"
line=$(routable_cmd "$SX" "$SY" "$SZ" "$ORDER_B_X" "$SY" "$ORDER_B_Z" on)
echo "star B: $line"
echo "$line" | grep -q "^$SCANNER: routable $ORDER_B_X $SY $ORDER_B_Z on$" || fail "the star command answered: $line"
line=$(export_cmd "$SX" "$SY" "$SZ" first)
echo "export first: $line"
echo "$line" | grep -q "^$SCANNER: export first$" || fail "the export command answered: $line"
saved=$(data_reply "$SX" "$SY" "$SZ" inventories)
echo "saved inventories (box order): $saved"
case "$saved" in
    *"[I; $ORDER_A_X, $SY, $ORDER_A_Z]"*"[I; $ORDER_B_X, $SY, $ORDER_B_Z]"*) ;;
    *) fail "the refreshed saved list is not box order [A, B]: $saved" ;;
esac
# One tick leg: 64 stone from the in-slot at a fresh 5,000 FE, then read both
# chests and the buffer back. A full stack leaves in one tick, so the buffer
# assertion is tick-independent (exactly one rfPerInsert).
order_route() {
    set_energy "$SX" "$SY" "$SZ" 5000
    seed_slots "$SX" "$SY" "$SZ" '{Slot: 0b, id: "minecraft:stone", count: 64}'
    ctl wait 10
    in_slot=$(slot_count "$SX" "$SY" "$SZ" 0)
    a_total=$(inv_total "$ORDER_A_X" "$SY" "$ORDER_A_Z")
    b_total=$(inv_total "$ORDER_B_X" "$SY" "$ORDER_B_Z")
    a_first=$(slot_id "$ORDER_A_X" "$SY" "$ORDER_A_Z" 0)
    b_first=$(slot_id "$ORDER_B_X" "$SY" "$ORDER_B_Z" 0)
    energy=$(energy_of "$SX" "$SY" "$SZ")
}

say "export first follows the saved order: the box-first chest A takes the stack"
order_route
echo "baseline: in-slot '${in_slot}', A ${a_total} (Items[0] ${a_first}), B ${b_total}, energy ${energy}"
[ "$in_slot" = "" ] || fail "the baseline tick left $in_slot stone in the in-slot"
[ "$a_first" = "minecraft:stone" ] || fail "A's Items[0] is '$a_first', expected the routed stone"
[ "$a_total" = 64 ] || fail "the box-first chest A holds $a_total, expected 64"
[ "$b_total" = 0 ] || fail "chest B took $b_total stone before any move"
[ "$energy" = "$((5000 - 20))" ] || fail "the baseline tick left $energy, expected one rfPerInsert off 5000"

if [ "$SCANNERORDER_SELFTEST" = 1 ] || [ "$SELFTEST" = "scannerorder" ]; then
    say "SCANNERORDER_SELFTEST: assert the export-first stack did NOT land in A (must fail)"
    fail "the export-first stack landed in A (Items[0] ${a_first} x${a_total}, B ${b_total}) for one rfPerInsert (energy ${energy}), so this inverted assertion fails as it must"
fi

say "move B to the top: the same stack lands in B only, and a repeated top clamps"
line=$(order_cmd "$SX" "$SY" "$SZ" "$ORDER_B_X" "$SY" "$ORDER_B_Z" top)
echo "order B top: $line"
echo "$line" | grep -q "^$SCANNER: order $ORDER_B_X $SY $ORDER_B_Z top$" || fail "the order command answered: $line"
saved=$(data_reply "$SX" "$SY" "$SZ" inventories)
echo "saved inventories (B top): $saved"
case "$saved" in
    *"[I; $ORDER_B_X, $SY, $ORDER_B_Z]"*"[I; $ORDER_A_X, $SY, $ORDER_A_Z]"*) ;;
    *) fail "moving B to the top did not put B first in the saved list: $saved" ;;
esac
line=$(order_cmd "$SX" "$SY" "$SZ" "$ORDER_B_X" "$SY" "$ORDER_B_Z" top)
echo "order B top again (clamp): $line"
saved=$(data_reply "$SX" "$SY" "$SZ" inventories)
echo "saved inventories (clamped): $saved"
case "$saved" in
    *"[I; $ORDER_B_X, $SY, $ORDER_B_Z]"*"[I; $ORDER_A_X, $SY, $ORDER_A_Z]"*) ;;
    *) fail "a repeated top was not a no-op at the top of the list: $saved" ;;
esac
order_route
echo "B top: in-slot '${in_slot}', A ${a_total}, B ${b_total} (Items[0] ${b_first}), energy ${energy}"
[ "$in_slot" = "" ] || fail "the B-top tick left $in_slot stone in the in-slot"
[ "$b_first" = "minecraft:stone" ] || fail "B's Items[0] is '$b_first', expected the routed stone"
[ "$b_total" = 64 ] || fail "chest B holds $b_total, expected 64"
[ "$a_total" = 64 ] || fail "chest A changed to $a_total when B was on top"
[ "$energy" = "$((5000 - 20))" ] || fail "the B-top tick left $energy, expected one rfPerInsert off 5000"

say "down moves B back below A: the next stack goes to A again"
line=$(order_cmd "$SX" "$SY" "$SZ" "$ORDER_B_X" "$SY" "$ORDER_B_Z" down)
echo "order B down: $line"
echo "$line" | grep -q "^$SCANNER: order $ORDER_B_X $SY $ORDER_B_Z down$" || fail "the order command answered: $line"
saved=$(data_reply "$SX" "$SY" "$SZ" inventories)
echo "saved inventories (B down): $saved"
case "$saved" in
    *"[I; $ORDER_A_X, $SY, $ORDER_A_Z]"*"[I; $ORDER_B_X, $SY, $ORDER_B_Z]"*) ;;
    *) fail "moving B down did not put A first in the saved list: $saved" ;;
esac
order_route
echo "B down: in-slot '${in_slot}', A ${a_total}, B ${b_total}, energy ${energy}"
[ "$in_slot" = "" ] || fail "the B-down tick left $in_slot stone in the in-slot"
[ "$a_total" = 128 ] || fail "chest A holds $a_total, expected 64 + 64"
[ "$b_total" = 64 ] || fail "chest B changed to $b_total when A was first again"
[ "$energy" = "$((5000 - 20))" ] || fail "the B-down tick left $energy, expected one rfPerInsert off 5000"

say "bottom puts A last, then remove takes B out of the list: the next stack goes to A"
line=$(order_cmd "$SX" "$SY" "$SZ" "$ORDER_A_X" "$SY" "$ORDER_A_Z" bottom)
echo "order A bottom: $line"
echo "$line" | grep -q "^$SCANNER: order $ORDER_A_X $SY $ORDER_A_Z bottom$" || fail "the order command answered: $line"
saved=$(data_reply "$SX" "$SY" "$SZ" inventories)
echo "saved inventories (A bottom): $saved"
case "$saved" in
    *"[I; $ORDER_B_X, $SY, $ORDER_B_Z]"*"[I; $ORDER_A_X, $SY, $ORDER_A_Z]"*) ;;
    *) fail "moving A to the bottom did not put B first in the saved list: $saved" ;;
esac
line=$(order_cmd "$SX" "$SY" "$SZ" "$ORDER_B_X" "$SY" "$ORDER_B_Z" remove)
echo "order B remove: $line"
echo "$line" | grep -q "^$SCANNER: order $ORDER_B_X $SY $ORDER_B_Z remove$" || fail "the order command answered: $line"
saved=$(data_reply "$SX" "$SY" "$SZ" inventories)
echo "saved inventories (B removed): $saved"
case "$saved" in
    *"[I; $ORDER_A_X, $SY, $ORDER_A_Z]"*) ;;
    *) fail "the saved list lost A when B was removed: $saved" ;;
esac
case "$saved" in
    *"[I; $ORDER_B_X, $SY, $ORDER_B_Z]"*) fail "B is still in the saved list after remove: $saved" ;;
    *) ;;
esac
order_route
echo "B removed: in-slot '${in_slot}', A ${a_total}, B ${b_total}, energy ${energy}"
[ "$in_slot" = "" ] || fail "the B-removed tick left $in_slot stone in the in-slot"
[ "$a_total" = 192 ] || fail "chest A holds $a_total, expected 128 + 64"
[ "$b_total" = 64 ] || fail "the removed (still starred) chest B took stone: $b_total, expected its 64"
[ "$energy" = "$((5000 - 20))" ] || fail "the B-removed tick left $energy, expected one rfPerInsert off 5000"

say "the saved order survives a relaunch; a scan refresh re-finds B at the end, and up moves it to the top"
ctl quit >/dev/null 2>&1 || true
sleep 5
rm -f "$SOCK"
launch "$GAME"
ctl wait 20 >/dev/null
saved=$(data_reply "$SX" "$SY" "$SZ" inventories)
echo "saved inventories after the relaunch: $saved"
case "$saved" in
    *"[I; $ORDER_A_X, $SY, $ORDER_A_Z]"*) ;;
    *) fail "the relaunch lost A from the saved list: $saved" ;;
esac
case "$saved" in
    *"[I; $ORDER_B_X, $SY, $ORDER_B_Z]"*) fail "the relaunch resurrected the removed B: $saved" ;;
    *) ;;
esac
line=$(scan "$SX" "$SY" "$SZ")
echo "scan after the relaunch: $line"
case "$line" in
    *"minecraft:stone 256"*) ;;
    *) fail "the post-relaunch scan did not list both chests' stone: $line" ;;
esac
saved=$(data_reply "$SX" "$SY" "$SZ" inventories)
echo "saved inventories (refresh re-appended B): $saved"
case "$saved" in
    *"[I; $ORDER_A_X, $SY, $ORDER_A_Z]"*"[I; $ORDER_B_X, $SY, $ORDER_B_Z]"*) ;;
    *) fail "the refresh did not re-append B after A: $saved" ;;
esac
line=$(order_cmd "$SX" "$SY" "$SZ" "$ORDER_B_X" "$SY" "$ORDER_B_Z" up)
echo "order B up: $line"
echo "$line" | grep -q "^$SCANNER: order $ORDER_B_X $SY $ORDER_B_Z up$" || fail "the order command answered: $line"
saved=$(data_reply "$SX" "$SY" "$SZ" inventories)
echo "saved inventories (B up): $saved"
case "$saved" in
    *"[I; $ORDER_B_X, $SY, $ORDER_B_Z]"*"[I; $ORDER_A_X, $SY, $ORDER_A_Z]"*) ;;
    *) fail "moving B up did not put B first in the saved list: $saved" ;;
esac
order_route
echo "B up after the relaunch: in-slot '${in_slot}', A ${a_total}, B ${b_total} (Items[0] ${b_first}), energy ${energy}"
[ "$in_slot" = "" ] || fail "the B-up tick left $in_slot stone in the in-slot"
[ "$b_total" = 128 ] || fail "chest B holds $b_total, expected 64 + 64"
[ "$a_total" = 192 ] || fail "chest A changed to $a_total when B was moved up after the relaunch"
[ "$energy" = "$((5000 - 20))" ] || fail "the B-up tick left $energy, expected one rfPerInsert off 5000"
ctl setblock "$ORDER_A_X" "$SY" "$ORDER_A_Z" minecraft:air >/dev/null
ctl setblock "$ORDER_B_X" "$SY" "$ORDER_B_Z" minecraft:air >/dev/null
seed_slots "$SX" "$SY" "$SZ" ''
ctl wait 4

say "THE COMPACT: the modular storage GUI's z button over its hundred slots (locked only)"
# ModularStorageTileEntity.compact() (fc1b18a7 :332-347): if (!isLocked())
# return; lift every non-empty stack out in slot order, clear its slot, then
# re-insert each (ItemHandlerHelper.insertItem's first-fit walk; the wrapper
# tops up an equal stack part-way, GlobalStorageItemWrapper :141-159), and
# setChanged(). Seeded [10, 64, 20] stone that is [64, 30] out: the 64 tops
# slot 0 up by 54, its remainder 10 opens slot 1, then the 20 tops slot 1 up
# (94 items in 2 stacks, the card slot's module untouched).
COMPACT_X=$((X - 6))
COMPACT_Z=$((Z1 + 6))
ctl close >/dev/null 2>&1 || true
ctl command "clear @a" >/dev/null
ctl setblock "$COMPACT_X" "$((Y - 1))" "$COMPACT_Z" minecraft:stone >/dev/null
ctl give "$STORAGE" 1 >/dev/null || fail "cannot give a modular storage for the compact rig"
ctl wait 6
ctl select 1 >/dev/null || true
ctl wait 6
place_held "$COMPACT_X" "$Y" "$COMPACT_Z" "$STORAGE"
ctl command "data merge block $COMPACT_X $Y $COMPACT_Z {Items: [{Slot: 0b, id: \"minecraft:stone\", count: 10}, {Slot: 1b, id: \"minecraft:stone\", count: 64}, {Slot: 2b, id: \"minecraft:stone\", count: 20}, {Slot: 100b, id: \"rftoolsstorage:storage_module0\", count: 1}], locked: 1b}" >/dev/null
ctl wait 6
c0=$(storage_slot_count "$COMPACT_X" "$Y" "$COMPACT_Z" 0 "minecraft:stone")
c1=$(storage_slot_count "$COMPACT_X" "$Y" "$COMPACT_Z" 1 "minecraft:stone")
c2=$(storage_slot_count "$COMPACT_X" "$Y" "$COMPACT_Z" 2 "minecraft:stone")
echo "compact rig before: slot0 $c0 stone, slot1 $c1 stone, slot2 $c2 stone (Items parsed)"
[ "$c0" = 10 ] || fail "the seeded slot 0 holds $c0 stone, expected 10"
[ "$c1" = 64 ] || fail "the seeded slot 1 holds $c1 stone, expected 64"
[ "$c2" = 20 ] || fail "the seeded slot 2 holds $c2 stone, expected 20"
line=$(reply info "$COMPACT_X" "$Y" "$COMPACT_Z")
echo "compact rig readout: $line"
echo "$line" | grep -q "^$STORAGE: 94/6400 minecraft:stone locked$" || fail "the compact rig reads: $line"

say "an unlocked storage refuses the compact and changes nothing"
line=$(reply lock "$COMPACT_X" "$Y" "$COMPACT_Z")
echo "unlock: $line"
[ "$line" = "$STORAGE: unlocked" ] || fail "the unlock answered: $line"
before_items=$(data_reply "$COMPACT_X" "$Y" "$COMPACT_Z" Items)
echo "items before the refused compact: $before_items"
line=$(compact_cmd "$COMPACT_X" "$Y" "$COMPACT_Z")
echo "compact while unlocked: $line"
[ "$line" = "$STORAGE: lock the storage to compact" ] || fail "an unlocked compact answered: $line"
after_items=$(data_reply "$COMPACT_X" "$Y" "$COMPACT_Z" Items)
echo "items after the refused compact: $after_items"
[ "$after_items" = "$before_items" ] || fail "the refused compact changed the items: '$before_items' -> '$after_items'"

say "locked, the compact merges [10, 64, 20] first-fit to [64, 30]"
line=$(reply lock "$COMPACT_X" "$Y" "$COMPACT_Z")
echo "lock again: $line"
[ "$line" = "$STORAGE: locked" ] || fail "the re-lock answered: $line"
line=$(compact_cmd "$COMPACT_X" "$Y" "$COMPACT_Z")
echo "compact: $line"
[ "$line" = "$STORAGE: compacted" ] || fail "the compact answered: $line"
c0=$(storage_slot_count "$COMPACT_X" "$Y" "$COMPACT_Z" 0 "minecraft:stone")
c1=$(storage_slot_count "$COMPACT_X" "$Y" "$COMPACT_Z" 1 "minecraft:stone")
c2=$(storage_slot_count "$COMPACT_X" "$Y" "$COMPACT_Z" 2 "minecraft:stone")
c100=$(storage_slot_count "$COMPACT_X" "$Y" "$COMPACT_Z" 100 "rftoolsstorage:storage_module0")
after_items=$(data_reply "$COMPACT_X" "$Y" "$COMPACT_Z" Items)
echo "compact rig after: slot0 $c0 stone, slot1 $c1 stone, slot2 $c2 stone, card slot $c100 module"
echo "items after the compact: $after_items"
[ "$c0" = 64 ] || fail "slot 0 holds $c0 stone after the compact, expected 64 (10 + 54 of the 64)"
[ "$c1" = 30 ] || fail "slot 1 holds $c1 stone after the compact, expected 30 (remainder 10 + 20)"
[ "$c2" = 0 ] || fail "slot 2 still holds $c2 stone after the compact, expected empty"
[ "$c100" = 1 ] || fail "slot 100 holds $c100 modules after the compact, expected the module kept"
line=$(reply info "$COMPACT_X" "$Y" "$COMPACT_Z")
echo "compact rig readout after: $line"
echo "$line" | grep -q "^$STORAGE: 94/6400 minecraft:stone locked$" || fail "the compacted storage reads: $line"

if [ "$COMPACT_SELFTEST" = 1 ] || [ "$SELFTEST" = "compact" ]; then
    say "COMPACT_SELFTEST: assert the compact did NOT merge (must fail)"
    fail "the compact merged stone [10, 64, 20] to slot0 $c0 / slot1 $c1 / slot2 $c2 (94 total, module kept), so this inverted assertion fails as it must"
fi

say "the compacted slots survive a relaunch in the reopened grid"
ctl quit >/dev/null 2>&1 || true
sleep 5
rm -f "$SOCK"
launch "$GAME"
ctl wait 20 >/dev/null
c0=$(storage_slot_count "$COMPACT_X" "$Y" "$COMPACT_Z" 0 "minecraft:stone")
c1=$(storage_slot_count "$COMPACT_X" "$Y" "$COMPACT_Z" 1 "minecraft:stone")
c2=$(storage_slot_count "$COMPACT_X" "$Y" "$COMPACT_Z" 2 "minecraft:stone")
c100=$(storage_slot_count "$COMPACT_X" "$Y" "$COMPACT_Z" 100 "rftoolsstorage:storage_module0")
echo "after the relaunch: slot0 $c0 stone, slot1 $c1 stone, slot2 $c2 stone, card slot $c100 module (Items parsed)"
[ "$c0" = 64 ] || fail "the relaunch lost slot 0's merged stack ($c0)"
[ "$c1" = 30 ] || fail "the relaunch lost slot 1's merged stack ($c1)"
[ "$c2" = 0 ] || fail "the relaunch resurrected slot 2 ($c2)"
[ "$c100" = 1 ] || fail "the relaunch lost the card slot's module ($c100)"
line=$(reply info "$COMPACT_X" "$Y" "$COMPACT_Z")
echo "readout after the relaunch: $line"
echo "$line" | grep -q "^$STORAGE: 94/6400 minecraft:stone locked$" || fail "the relaunched storage reads: $line"
stand_at "$COMPACT_X" "$((COMPACT_Z + 2))"
ctl interact "$COMPACT_X" "$Y" "$COMPACT_Z" >/dev/null || fail "the storage did not take the reopen click"
ctl wait 12
menu=$(ctl screen)
echo "compact reopened grid: $(jq -c '{screen, slots: [.slots[]? | select(.slot >= 300 and .slot <= 302 or .slot == 400)]}' <<<"$menu")"
g0=$(jq -r '[.slots[]? | select(.slot == 300)] | first | "\(.item // "") x\(.count // 0)"' <<<"$menu")
g1=$(jq -r '[.slots[]? | select(.slot == 301)] | first | "\(.item // "") x\(.count // 0)"' <<<"$menu")
g2=$(jq -r '[.slots[]? | select(.slot == 302)] | first | "\(.item // "") x\(.count // 0)"' <<<"$menu")
echo "reopened grid: slot300 '$g0', slot301 '$g1', slot302 '$g2'"
[ "$g0" = "minecraft:stone x64" ] || fail "the reopened grid's slot 300 is '$g0', expected minecraft:stone x64"
[ "$g1" = "minecraft:stone x30" ] || fail "the reopened grid's slot 301 is '$g1', expected minecraft:stone x30"
case "$g2" in
    " x0"|"null x0") ;;
    *) fail "the reopened grid's slot 302 is '$g2', expected empty" ;;
esac
ctl close >/dev/null 2>&1 || true
ctl wait 4

say "THE TIERS AUDIT (slice 25): tiers 2-4 and the remote module are blocked at 11cd443 (notes.md Slice 25); tier 1 is unchanged"
# Per-part verdicts (verify-first.log in tiers-11cd443/): the container is
# declared once per BLOCK (Registrar::block_container(&BlockKey, ...), at
# most 256 slots, menu type 1..256 own slots beside the player's 36), so a
# 200/300/500-slot tier cannot bind to the module in the card slot of the
# one modular_storage block; the jar's tier recipes name the foreign
# mcjtylib:copy_components serializer (unread at the pin); module6 has no
# recipe and no remote link surface. Assert the boundary where a player
# would meet it: the items do not exist here, and tier 1 still caps at 6400.
for tier_item in rftoolsstorage:storage_module1 rftoolsstorage:storage_module2 rftoolsstorage:storage_module3 rftoolsstorage:storage_module6; do
    got=$(ctl give "$tier_item" 1 2>&1 || true)
    echo "tiers give $tier_item: $got"
    echo "$got" | grep -q "unknown item $tier_item" || fail "the build accepted $tier_item ($got); the tiers audit expected it unknown (blocked at 11cd443)"
    n=$(count_item "$tier_item")
    echo "tiers inventory $tier_item: $n"
    [ "$n" = 0 ] || fail "the player holds $n x $tier_item, expected 0 (no tier items in this build)"
done
line=$(reply info "$COMPACT_X" "$Y" "$COMPACT_Z")
echo "tiers rig readout (tier-1 capacity unchanged): $line"
echo "$line" | grep -q "^$STORAGE: 94/6400 minecraft:stone locked$" || fail "the tier-1 readout after the audit reads: $line, expected the 6400 cap"

if [ "$TIERS_SELFTEST" = 1 ] || [ "$SELFTEST" = "tiers" ]; then
    say "TIERS_SELFTEST: assert the tier items ARE carried (must fail)"
    fail "storage_module1 is unknown to this build (give refused, parsed above) and the tier-1 readout still caps at 6400, so the tiers-carried assertion fails as it must"
fi

say "THE DUMP MODULE (slice 26): the jar's crafting_shaped recipe crafts in a real table, and the linked module dumps the player's shown stacks into the scanner"
# DumpModuleItem (fc1b18a7): a Screen module for the storage scanner, NOT a
# modular-storage card. useOn links it to a clicked IStorageScanner (and
# clears it on anything else); DumpScreenModule.mouseClick (button area)
# injects every shown player stack (28 ghost stacks by item id, plus a
# common tag when matchingTag is on) through injectStackFromScreen — one
# rfPerInsert charged only when a stack emptied. This port has no Screen
# block: the button, ghost cells and tag switch ride the held-item
# /rftoolsstorage dump commands (slices 8/9/21 convention).
DUMP_ITEM=rftoolsstorage:dump_module
loaded=$(ctl command "recipe give @a rftoolsstorage:dump_module" 2>&1 || true)
echo "recipe give rftoolsstorage:dump_module: $loaded"
case "$loaded" in
    *'"error"'*) fail "the dump_module recipe is not loaded: $loaded" ;;
    *) ;;
esac
ctl close >/dev/null 2>&1 || true
ctl command "clear @a" >/dev/null
for item in minecraft:oak_button minecraft:iron_ingot minecraft:redstone; do
    ctl give "$item" 2 >/dev/null || fail "cannot give $item for the dump recipe"
done
ctl wait 8
DTX=$((X - 5))
DTY=$Y
DTZ=$((Z1 + 4))
open_table "$DTX" "$DTY" "$DTZ"
# " X " / "rir" / " X ": buttons 101/107, redstone 103/105, iron 104.
# The pin's shaped matcher anchors the pattern as written (a trimmed
# placement at column 0 crafts nothing; measured in slice 26's probe).
place_one minecraft:oak_button 101
place_one minecraft:redstone 103
place_one minecraft:iron_ingot 104
place_one minecraft:redstone 105
place_one minecraft:oak_button 107
dump_result=$(craft_result)
echo "dump recipe in the table: result '$dump_result'"
[ "$dump_result" = "rftoolsstorage:dump_module x1" ] \
    || fail "the table made '$dump_result', expected rftoolsstorage:dump_module x1"
ctl click-slot 200 shift >/dev/null || fail "taking the dump module result failed"
ctl wait 8
echo "after taking the result: dump_module $(count_item "$DUMP_ITEM"), oak_button $(count_item minecraft:oak_button), iron_ingot $(count_item minecraft:iron_ingot), redstone $(count_item minecraft:redstone) (inventory parsed)"
[ "$(count_item "$DUMP_ITEM")" = 1 ] || fail "the taken dump module is not in the inventory"
[ "$(count_item minecraft:oak_button)" = 0 ] || fail "the two oak buttons were not consumed"
[ "$(count_item minecraft:iron_ingot)" = 1 ] || fail "exactly one iron ingot should remain (2 given, 1 consumed), found $(count_item minecraft:iron_ingot)"
[ "$(count_item minecraft:redstone)" = 0 ] || fail "the two redstone were not consumed"
ctl close >/dev/null 2>&1 || true
ctl wait 4

say "the dump rig: a scanner two blocks from an empty starred chest, buffer 5,000"
DX=$((X - 8))
DY=$Y
DZ=$((Z1 - 6))
DCHEST_X=$((DX + 2))
ctl setblock "$DX" "$((DY - 1))" "$DZ" minecraft:stone >/dev/null
ctl command "clear @a" >/dev/null
ctl give "$SCANNER" 1 >/dev/null || fail "cannot give a scanner for the dump rig"
ctl wait 6
ctl select 1 >/dev/null || true
ctl wait 6
place_held "$DX" "$DY" "$DZ" "$SCANNER"
line=$(radius_cmd "$DX" "$DY" "$DZ" 2)
echo "dump rig radius: $line"
ctl setblock "$DCHEST_X" "$DY" "$DZ" minecraft:chest >/dev/null
ctl wait 2 >/dev/null
seed_slots "$DCHEST_X" "$DY" "$DZ" ''
line=$(routable_cmd "$DX" "$DY" "$DZ" "$DCHEST_X" "$DY" "$DZ" on)
echo "dump rig star: $line"
set_energy "$DX" "$DY" "$DZ" 5000

say "unlinked, the dump button refuses; with stone held, the ghost cell refuses"
ctl command "clear @a" >/dev/null
ctl give "$DUMP_ITEM" 1 >/dev/null || fail "cannot give the dump module for the dump rig"
ctl wait 8
ctl select "$DUMP_ITEM" >/dev/null || fail "cannot select the dump module"
ctl wait 6
line=$(reply dump)
echo "dump unlinked: $line"
echo "$line" | grep -q "^$DUMP_ITEM: Module is not linked to storage scanner!$" \
    || fail "an unlinked dump answered: $line"
ctl give minecraft:stone 1 >/dev/null
ctl wait 4
ctl select minecraft:stone >/dev/null || fail "cannot select stone for the no-module ghost leg"
ctl wait 4
line=$(reply "dump 1 minecraft:stone")
echo "ghost cell with stone held: $line"
echo "$line" | grep -q "^$DUMP_ITEM: hold a $DUMP_ITEM to set its dump cell$" \
    || fail "a ghost write with stone held answered: $line"
ctl select "$DUMP_ITEM" >/dev/null || fail "cannot re-select the dump module"
ctl wait 4
line=$(reply "dump 29 minecraft:stone")
echo "ghost cell 29: $line"
echo "$line" | grep -q "^$DUMP_ITEM: the dump module has cells 1 to 28$" \
    || fail "ghost cell 29 answered: $line"
line=$(reply "dump 1 minecraft:stone")
echo "ghost cell 1: $line"
echo "$line" | grep -q "^$DUMP_ITEM: dump cell 1 shows minecraft:stone$" \
    || fail "ghost cell 1 answered: $line"

say "right-clicking the scanner with the module held links it (the dump effect below is the proof)"
stand_at "$DX" "$((DZ + 2))"
ctl interact "$DX" "$DY" "$DZ" >/dev/null || fail "the dump link click on the scanner did not run"
ctl wait 12
chat=$(ctl messages 10 | jq -r '.chat[]')
echo "dump link click messages: $(grep -m1 "set to block" <<<"$chat" || true)"

say "the dump: the shown 64 stone go into the chest for one rfPerInsert; the dirt stays"
ctl give minecraft:stone 64 >/dev/null || fail "cannot give stone for the dump leg"
ctl give minecraft:dirt 32 >/dev/null || fail "cannot give dirt for the dump leg"
ctl wait 8
[ "$(count_item minecraft:stone)" = 65 ] || fail "the player holds $(count_item minecraft:stone) stone before the dump, expected 65 (the ghost-leg stone plus 64)"
[ "$(count_item minecraft:dirt)" = 32 ] || fail "the player holds $(count_item minecraft:dirt) dirt before the dump, expected 32"
line=$(reply dump)
echo "dump: $line"
echo "$line" | grep -q "^$SCANNER: dumped minecraft:stone x65 (4960/50000 FE)$" \
    || fail "the dump answered: $line"
chest_total=$(inv_total "$DCHEST_X" "$DY" "$DZ")
chest_first_id=$(slot_id "$DCHEST_X" "$DY" "$DZ" 0)
chest_first_n=$(slot_count "$DCHEST_X" "$DY" "$DZ" 0)
after_energy=$(energy_of "$DX" "$DY" "$DZ")
echo "dump rig after: chest Items[0] ${chest_first_n} x ${chest_first_id}, chest total ${chest_total}, buffer ${after_energy}, player stone $(count_item minecraft:stone), dirt $(count_item minecraft:dirt)"
[ "$chest_first_id" = "minecraft:stone" ] || fail "the chest's first slot is '$chest_first_id', expected minecraft:stone"
[ "$chest_first_n" = 64 ] || fail "the chest's first slot holds $chest_first_n stone, expected 64"
[ "$chest_total" = 65 ] || fail "the chest holds $chest_total items, expected the dumped 65 (64 in slot 0, 1 carried stock in slot 1)"
[ "$after_energy" = 4960 ] || fail "the dump left $after_energy FE, expected two rfPerInsert off 5000 (the 65 stone were two stacks: the ghost leg's 1 and the 64)"
[ "$(count_item minecraft:stone)" = 0 ] || fail "the dumped stone is still with the player"
[ "$(count_item minecraft:dirt)" = 32 ] || fail "the unshown dirt moved (player holds $(count_item minecraft:dirt))"

if [ "$DUMP_SELFTEST" = 1 ] || [ "$SELFTEST" = "dumpmodule" ]; then
    say "DUMP_SELFTEST: assert the shown stone did NOT dump (must fail)"
    fail "the dump moved minecraft:stone x65 into the chest (Items[0] ${chest_first_n} x ${chest_first_id}, buffer ${after_energy}), so this inverted assertion fails as it must"
fi

say "a cleared ghost cell dumps nothing"
line=$(reply "dump 1 minecraft:air")
echo "ghost cell 1 clear: $line"
echo "$line" | grep -q "^$DUMP_ITEM: dump cell 1 cleared$" || fail "clearing ghost cell 1 answered: $line"
line=$(reply dump)
echo "dump with no shown stacks: $line"
echo "$line" | grep -q "^$SCANNER: nothing to dump (4960/50000 FE)$" || fail "the empty dump answered: $line"
[ "$(inv_total "$DCHEST_X" "$DY" "$DZ")" = 65 ] || fail "the empty dump changed the chest"
[ "$(count_item minecraft:dirt)" = 32 ] || fail "the empty dump moved the player's dirt"

say "matching-tag on: birch planks dump under an oak-planks ghost (a common tag); off, they stay"
line=$(reply "dump 1 minecraft:oak_planks")
echo "$line" | grep -q "^$DUMP_ITEM: dump cell 1 shows minecraft:oak_planks$" || fail "ghost cell 1 (oak) answered: $line"
line=$(reply "dump tag on")
echo "dump tag on: $line"
echo "$line" | grep -q "^$DUMP_ITEM: matching tag on$" || fail "the tag switch answered: $line"
ctl give minecraft:birch_planks 16 >/dev/null || fail "cannot give birch planks for the tag leg"
ctl wait 8
line=$(reply dump)
echo "dump (tag on): $line"
echo "$line" | grep -q "^$SCANNER: dumped minecraft:birch_planks x16, minecraft:dirt x32 (4920/50000 FE)$" \
    || fail "the tag dump answered: $line"
[ "$(count_item minecraft:birch_planks)" = 0 ] || fail "the tag-matched birch planks stayed with the player"
# Measured: the player's dirt also shares a tag with the oak-planks ghost at
# this pin, so the common-tag rule dumps it too (16 + 32, two charges).
[ "$(count_item minecraft:dirt)" = 0 ] || fail "the tag-matched dirt stayed with the player (it shares a tag with the ghost, measured)"
birch_id=$(data_block "$DCHEST_X" "$DY" "$DZ" 'Items[2].id')
echo "chest Items[2]: $birch_id (parsed)"
[ "$birch_id" = "minecraft:birch_planks" ] || fail "the chest's third slot is '$birch_id', expected minecraft:birch_planks"
line=$(reply "dump tag off")
echo "dump tag off: $line"
echo "$line" | grep -q "^$DUMP_ITEM: matching tag off$" || fail "the tag switch-off answered: $line"
ctl give minecraft:birch_planks 8 >/dev/null || fail "cannot give birch planks for the tag-off leg"
ctl wait 8
line=$(reply dump)
echo "dump (tag off): $line"
echo "$line" | grep -q "^$SCANNER: nothing to dump (4920/50000 FE)$" || fail "the tag-off dump answered: $line"
[ "$(count_item minecraft:birch_planks)" = 8 ] || fail "the tag-off dump moved the birch planks"

say "below one rfPerInsert the shown stack refuses with the price line and stays"
set_energy "$DX" "$DY" "$DZ" 19
line=$(reply "dump 1 minecraft:birch_planks")
echo "$line" | grep -q "^$DUMP_ITEM: dump cell 1 shows minecraft:birch_planks$" || fail "ghost cell 1 (birch) answered: $line"
line=$(reply dump)
echo "dump at 19 FE with birch shown: $line"
echo "$line" | grep -q "^$SCANNER: not enough power for 8 minecraft:birch_planks: costs 20, have 19/50000 FE$" \
    || fail "the 19 FE dump answered: $line"
[ "$(count_item minecraft:birch_planks)" = 8 ] || fail "the refused dump moved the player's birch planks"
[ "$(energy_of "$DX" "$DY" "$DZ")" = 19 ] || fail "the refused dump charged FE"

say "right-clicking a non-scanner clears the link; the dump then refuses as unlinked"
stand_at "$DCHEST_X" "$((DZ + 2))"
ctl interact "$DCHEST_X" "$DY" "$DZ" >/dev/null || fail "the dump clear click on the chest did not run"
ctl wait 12
chat=$(ctl messages 10 | jq -r '.chat[]')
echo "dump clear click messages: $(grep -m1 "is cleared" <<<"$chat" || true)"
line=$(reply dump)
echo "dump after the clear click: $line"
echo "$line" | grep -q "^$DUMP_ITEM: Module is not linked to storage scanner!$" \
    || fail "the cleared dump answered: $line"

say "relinked, a broken scanner makes the link stale and the dump refuses before any move"
stand_at "$DX" "$((DZ + 2))"
ctl interact "$DX" "$DY" "$DZ" >/dev/null || fail "the dump relink click did not run"
ctl wait 12
ctl setblock "$DX" "$DY" "$DZ" minecraft:stone >/dev/null
ctl wait 6
line=$(reply dump)
echo "dump with a stale link: $line"
echo "$line" | grep -q "^minecraft:stone: not a storage scanner$" \
    || fail "the stale dump answered: $line"
[ "$(count_item minecraft:birch_planks)" = 8 ] || fail "the stale dump moved the player's birch planks"

say "the dump never touched the modular storage: the compact rig still reads 94/6400"
line=$(reply info "$COMPACT_X" "$Y" "$COMPACT_Z")
echo "storage readout after the dump legs: $line"
echo "$line" | grep -q "^$STORAGE: 94/6400 minecraft:stone locked$" || fail "the storage readout after the dump legs reads: $line"

say "THE TAG SORT (slice 27): scan ordered by each kind's largest tag (findLargestTag, defect-fixed)"
# GuiStorageScanner.findLargestTag (fc1b18a7) at its intent: the tag with the
# most members wins (the shipped loop breaks after its first tag - the first
# of a HashSet, an arbitrary tag; this port fixes that upstream defect, notes
# deviation 31). Largest tags derived pre-play from the prepared 26.3 tag
# data (tagsort-11cd443/verify-first.log): candle->candles(17),
# coal->coals(2, tie with furnace_minecart_fuel, first by name),
# egg->eggs(3), iron_pickaxe->enchantable/vanishing(92, not its first tag
# breaks_decorated_pots 37), apple->horse_food(8), lantern->lanterns(10),
# oak_slab->slabs(101), storage_module0->own id (in no tag). Tag order differs
# from Name order (apple first) and from first-tag order (iron_pickaxe first).
GX=$((X - 9))
GY=$Y
GZ=$((Z1 - 6))
ctl setblock "$GX" "$((GY - 1))" "$GZ" minecraft:stone >/dev/null
# The stand spot south of the rig is the platform's edge column; hosted under
# Xvfb the player falls past reach before the place lands if that column's
# floor is missing, so lay the rig's floor patch explicitly (feet at 101).
ctl command "fill $((GX - 3)) 100 $((GZ - 3)) $((GX + 3)) 100 $((GZ + 3)) minecraft:stone" >/dev/null
ctl wait 4 >/dev/null
ctl command "clear @a" >/dev/null
ctl give "$SCANNER" 1 >/dev/null || fail "cannot give a scanner for the tag-sort rig"
ctl wait 6
ctl select 1 >/dev/null || true
ctl wait 6
place_held "$GX" "$GY" "$GZ" "$SCANNER"
line=$(radius_cmd "$GX" "$GY" "$GZ" 2)
echo "tag-sort rig radius: $line"
TAG_A_X=$((GX + 2)); TAG_A_Z=$((GZ - 2))
TAG_B_X=$((GX - 2)); TAG_B_Z=$((GZ - 2))
TAG_C_X=$((GX + 2)); TAG_C_Z=$((GZ + 2))
TAG_D_X=$((GX - 2)); TAG_D_Z=$((GZ + 2))
TAG_E_X=$((GX + 2))
TAG_F_X=$((GX - 2))
TAG_H_Z=$((GZ - 2))
say "the tag-sort rig: seven chests in the radius-2 box, eight kinds, buffer 5,000"
fill_chest "$TAG_A_X" "$GY" "$TAG_A_Z" minecraft:apple 4
ctl command "item replace block $TAG_A_X $GY $TAG_A_Z container.1 with minecraft:candle 3" >/dev/null
ctl wait 2 >/dev/null
fill_chest "$TAG_B_X" "$GY" "$TAG_B_Z" minecraft:coal 5
fill_chest "$TAG_C_X" "$GY" "$TAG_C_Z" minecraft:egg 2
fill_chest "$TAG_D_X" "$GY" "$TAG_D_Z" minecraft:iron_pickaxe 1
fill_chest "$TAG_E_X" "$GY" "$GZ" minecraft:lantern 6
fill_chest "$TAG_F_X" "$GY" "$GZ" minecraft:oak_slab 7
fill_chest "$GX" "$GY" "$TAG_H_Z" rftoolsstorage:storage_module0 1
stand_at "$GX" "$((GZ + 3))"
set_energy "$GX" "$GY" "$GZ" 5000
line=$(sort_cmd "$GX" "$GY" "$GZ" Tag)
echo "sort Tag: $line"
echo "$line" | grep -q "^$SCANNER: sort Tag$" || fail "the sort Tag command answered: $line"
saved_sort=$(data_block "$GX" "$GY" "$GZ" sortMode)
echo "saved sortMode: $saved_sort"
[ "$saved_sort" = TAG ] || fail "the saved sortMode is '$saved_sort', expected TAG"
TAG_ORDER="minecraft:candle 3, minecraft:coal 5, minecraft:egg 2, minecraft:iron_pickaxe 1, minecraft:apple 4, minecraft:lantern 6, minecraft:oak_slab 7, rftoolsstorage:storage_module0 1"
line=$(scan "$GX" "$GY" "$GZ")
spent=$(energy_of "$GX" "$GY" "$GZ")
echo "scan Tag: $line; buffer now $spent"
echo "$line" | grep -q "^$SCANNER: $TAG_ORDER (4900/$MAX_FE FE)$" \
    || fail "the Tag scan answered: $line (expected order: $TAG_ORDER)"
[ "$spent" = 4900 ] || fail "the Tag scan left $spent FE, expected 4900"

if [ "$TAGSORT_SELFTEST" = 1 ] || [ "$SELFTEST" = "tagsort" ]; then
    say "TAGSORT_SELFTEST: assert the scan did NOT order by largest tag (must fail)"
    fail "the Tag scan ordered $TAG_ORDER ($line), so this inverted assertion fails as it must"
fi

say "the Name order on the same rig starts at apple - the differential for the Tag order"
line=$(sort_cmd "$GX" "$GY" "$GZ" Name)
echo "sort Name: $line"
echo "$line" | grep -q "^$SCANNER: sort Name$" || fail "the sort Name command answered: $line"
line=$(scan "$GX" "$GY" "$GZ")
echo "scan Name: $line"
echo "$line" | grep -q "^$SCANNER: minecraft:apple 4, minecraft:candle 3, minecraft:coal 5, minecraft:egg 2, minecraft:iron_pickaxe 1, minecraft:lantern 6, minecraft:oak_slab 7, rftoolsstorage:storage_module0 1 (4800/$MAX_FE FE)$" \
    || fail "the Name scan on the tag rig answered: $line"

say "Tag again restores the largest-tag order, and the row contents view follows it for free"
line=$(sort_cmd "$GX" "$GY" "$GZ" Tag)
echo "sort Tag again: $line"
line=$(scan "$GX" "$GY" "$GZ")
echo "scan Tag again: $line"
echo "$line" | grep -q "^$SCANNER: $TAG_ORDER (4700/$MAX_FE FE)$" \
    || fail "the second Tag scan answered: $line"
tag_row=$(contents_cmd "$GX" "$GY" "$GZ" "$TAG_A_X" "$GY" "$TAG_A_Z")
echo "contents of the apple+candle chest under Tag: $tag_row"
[ "$tag_row" = "$SCANNER: contents $TAG_A_X $GY $TAG_A_Z: minecraft:candle 3, minecraft:apple 4" ] \
    || fail "the Tag-sorted row view answered '$tag_row', expected candle (candles) before apple (horse_food)"
[ "$(energy_of "$GX" "$GY" "$GZ")" = 4700 ] || fail "the contents listing charged FE (buffer $(energy_of "$GX" "$GY" "$GZ"), expected 4700)"

say "THE SCANNER'S SERVER CONFIG: the carried keys change the price and the delivery"
# The mod registers `rftoolsstorage-server.toml` (ConfigKind::Server): the game
# writes upstream's defaults there when the file is missing, and polls the
# loaded file's mtime once a second, so a rewrite mid-run reaches the next
# command. Only the keys this port acts on are carried; notes.md has the rest.
mapfile -t CFG < <(find "$SCRATCH" -name 'rftoolsstorage-server.toml' -type f 2>/dev/null)
[ ${#CFG[@]} -gt 0 ] || fail "the mod wrote no rftoolsstorage-server.toml under $SCRATCH"
echo "config file(s): ${CFG[*]}"
grep -q '^rfPerRequest = 100$' "${CFG[0]}" || fail "the default text does not carry rfPerRequest = 100: $(cat "${CFG[0]}")"
grep -q '^rfPerInsert = 20$' "${CFG[0]}" || fail "the default text does not carry rfPerInsert = 20"
grep -q '^requestStraightToInventory = true$' "${CFG[0]}" || fail "the default text does not carry requestStraightToInventory = true"
rewrite_config() { # text
    local f
    for f in "${CFG[@]}"; do printf '%s\n' "$1" > "$f"; done
}
rewrite_config '[storagescanner]
rfPerRequest = 250
rfPerInsert = 30
requestStraightToInventory = false'
# Nothing in the slots, so no tick charges in between: the buffer only moves
# by the commands this phase runs.
seed_slots "$GX" "$GY" "$GZ" ''
ctl wait 60
set_energy "$GX" "$GY" "$GZ" 5000
line=$(scan "$GX" "$GY" "$GZ")
after_scan=$(energy_of "$GX" "$GY" "$GZ")
echo "configured scan: $line; buffer $after_scan"
[ "$after_scan" = 4750 ] || fail "rfPerRequest = 250 should cost 250 (buffer $after_scan, expected 4750)"
if [ "$CONFIG_SELFTEST" = 1 ] || [ "$SELFTEST" = "config" ]; then
    say "CONFIG_SELFTEST: assert the scan cost the default 100, not the configured 250 (must fail)"
    [ "$after_scan" = 4900 ] || fail "the scan cost $((5000 - after_scan)) with rfPerRequest = 250, so this inverted assertion fails as it must (selftest: must fail)"
fi
# requestStraightToInventory = false: the pulled stack goes to the out slot,
# not the player (upstream's alternative to its straight-to-inventory default).
CONF_CHEST_X=$((GX + 2))
radius_cmd "$GX" "$GY" "$GZ" 3 >/dev/null
ctl setblock "$CONF_CHEST_X" "$GY" "$GZ" minecraft:air >/dev/null
ctl setblock "$CONF_CHEST_X" "$GY" "$GZ" minecraft:chest >/dev/null
ctl wait 2
fill_chest "$CONF_CHEST_X" "$GY" "$GZ" minecraft:stone 64
routable_cmd "$GX" "$GY" "$GZ" "$CONF_CHEST_X" "$GY" "$GZ" on >/dev/null
seed_slots "$GX" "$GY" "$GZ" ''
player_before=$(count_item minecraft:stone)
line=$(request_cmd "$GX" "$GY" "$GZ" minecraft:stone 32)
after_request=$(energy_of "$GX" "$GY" "$GZ")
# The out slot is the only entry in the saved list (the in slot is empty), so it
# is Items[0] carrying `Slot: 1b` - the same sparse-list shape the give leg reads.
out_slot_tag=$(data_value "$GX" "$GY" "$GZ" 'Items[0].Slot')
out_id=$(slot_id "$GX" "$GY" "$GZ" 0)
out=$(slot_count "$GX" "$GY" "$GZ" 0)
player_after=$(count_item minecraft:stone)
echo "configured request: $line; out slot $out_slot_tag/$out_id x$out; player $player_before -> $player_after; buffer $after_request"
[ "$out_slot_tag" = "1b" ] || fail "the out-slot entry carries Slot '$out_slot_tag', expected 1b"
[ "$out_id" = "minecraft:stone" ] || fail "the out slot holds '$out_id', expected minecraft:stone"
[ "$out" = 32 ] || fail "the request left $out in the out slot, expected 32"
[ "$player_after" = "$player_before" ] || fail "with requestStraightToInventory = false the request still reached the player ($player_before -> $player_after)"
[ "$after_request" = 4725 ] || fail "an explicit 32 costs a tenth of 250 = 25 (buffer $after_request, expected 4725)"
# rfPerInsert = 30: one inject attempt costs 30, not the default 20. The
# export choice is `current` and the selected cell is the chest the request
# just filled, so the GUI slot's 64 goes to exactly one inventory: one
# attempt, one charge (a walk with a remainder would charge per attempt).
export_cmd "$GX" "$GY" "$GZ" current >/dev/null
select_cmd "$GX" "$GY" "$GZ" "$CONF_CHEST_X" "$GY" "$GZ" >/dev/null
set_energy "$GX" "$GY" "$GZ" 5000
seed_slots "$GX" "$GY" "$GZ" '{Slot: 0b, id: "minecraft:stone", count: 64}'
ctl wait 10
after_tick=$(energy_of "$GX" "$GY" "$GZ")
echo "configured tick: buffer $after_tick"
[ "$after_tick" = 4970 ] || fail "rfPerInsert = 30 should charge 30 (buffer $after_tick, expected 4970)"
# ... and the defaults come back when the file does: the differential.
rewrite_config '[storagescanner]
rfPerRequest = 100
rfPerInsert = 20
requestStraightToInventory = true'
ctl wait 60
set_energy "$GX" "$GY" "$GZ" 5000
line=$(scan "$GX" "$GY" "$GZ")
after_restore=$(energy_of "$GX" "$GY" "$GZ")
echo "restored scan: $line; buffer $after_restore"
[ "$after_restore" = 4900 ] || fail "the restored default should cost 100 (buffer $after_restore, expected 4900)"

echo "PASS: the storage scanner places and reads back with its facing; a fresh one has no power (no power (0/50000 FE)) and reads nothing; at its default radius 1 it finds nothing two blocks away; /rftoolsstorage radius 2 widens the box and the scan answers minecraft:stone 64 for a chest two blocks away while the chest three away (minecraft:dirt 32) is outside it; radius 3 lists both, one entry a kind; every scan costs rfPerRequest (5,000 -> 4,900 -> 4,800 -> 4,700, printed in the reply); THE SCAN FILTER (the GUI's search box) keeps '@minecraft' listing both kinds, narrows 'dirt' to minecraft:dirt 32 and 'stone' to minecraft:stone 64, answers 'empty' for '@nomatch' with the price still paid (4,600), and leaves the unfiltered scan listing both (4,500) as the differential; THE SORT CHOICE orders the list (Amount- = dirt 64, stone 32, Amount+ = stone 32, dirt 64, Name = dirt 64, stone 32, Mod puts rftoolsstorage:storage_module0 after both minecraft kinds), and the saved AMOUNT_DESCENDING mode orders the list after a relaunch too (stone 64, dirt 32); an emptied buffer refuses with no power and reads nothing, and charging it again makes the scan answer again; scan and radius refuse a chest and the modular storage (not a storage scanner); the radius and the buffer survive a relaunch; THE INJECT TICK pushes 64 stone from the in-slot into the empty chest two blocks away so its Items[0] reads minecraft:stone x64 while the buffer drops by exactly one rfPerInsert (5000 -> 4980), and with the buffer at 0 the next stack stays in the slot and the chest keeps its 64, recharging proving the stall was the power (chest 128); the auto slot routes too (chest 160); items the game puts in the container are routed for one rfPerInsert; a stack nothing accepts is still charged one attempt (20 FE pays one, 19 pays none) and stays in the slot; the walk passes a full barrel for the chest behind it; the tick never writes the out slot; THE REQUEST PATH pulls 32 stone from a chest of 128 into the player's inventory (the reference's straight-to-inventory default), leaving the chest at 96 and the buffer at 4,990 for an explicit count, refuses a kind nothing holds and charges nothing, refuses below the price with the price line (costs 10, have 9), sends a ctl command's 16-stone request straight to the player too, and refuses a request whose out slot holds another kind without pulling or charging; THE INSERT PATH pushes the player's 64 stone into the chest two blocks away so its Items[0] reads minecraft:stone x64 and empties the player's stack for exactly one rfPerInsert (5000 -> 4980), inserts an explicit 10 of 64 for one more rfPerInsert, takes only the 32 a nearly-full barrel has room for and charges NOTHING for the partial insert, moves nothing and charges nothing against a full barrel (the player keeps 64), refuses a box with no routable inventory (there are no routable inventories, no charge) and refuses a chest (not a storage scanner); THE GIVE PATH hands the whole stack (64) straight to the player from a chest of 64, empties the chest and charges the FULL rfPerRequest (5000 -> 4900) with the out slot still holding the request counterfactual's dirt (it has no out slot), hands exactly one item with [single] (chest 3 -> 2, buffer 4900 -> 4800), refuses a kind nothing holds and charges nothing, and refuses below the full price with the price line (costs 100, have 99) without touching the chest, and a give on a chest is refused as not a storage scanner; the loot table drops the scanner on a survival break; the modular storage still answers 0/0 empty no module; a barrel answers not a storage scanner to the same commands; and THE ROUTABLE STAR LIST starts empty (a fresh scanner's tick routes its 64 stone nowhere and still pays one rfPerInsert), routes only the starred chest (B takes 64 while the un-starred A stays empty), still lists the un-starred A's 32 dirt in the scan (the star filters routing, not the list), restores the walk when A is re-starred (A 96), and survives a relaunch (the saved list names A, which then takes another stack, 160); THE EXPORT CHOICE (the GUI's 'Export to current container') sends the in-slot's 64 stone only to the selected inventory (B 64, A 0) for one rfPerInsert, follows the list's row (selecting A makes A 64 while B keeps its 64), saves the choice and the selection with the block so both survive a relaunch, does not fall through to the walk from a selected full barrel (the in-slot keeps its 64 and A and B stay at 64), and 'export first' restores the starred walk, which routes the same stack to B (128); THE ROW CONTENTS VIEW (the GUI list's per-row contents) answers 'contents B' with B's 128 stone and 'contents A' with A's 64 at buffer 0 and leaves the buffer at 0 (a listing is not a request), lists only the starred inventories in 'contents all' (un-starring B leaves A's 64 while B's own row still lists its 128, with nothing starred the all row is 'empty', and starring B alone lists 128), and refuses a cell outside the box, the scanner's own cell and an empty cell with 'is not an inventory in the scan box', also free; THE CRAFTING GRID (the jar's ghost pattern and its four craft buttons, carried as the grid and craft commands) reads a fresh block's pattern as empty and refuses a craft, matches the game's own recipe table (a cobblestone cell is no recipe and takes nothing, one plank is the shapeless oak button, two planks in the stick shape are minecraft:stick x4 and the saved grid key holds the two cells), crafts 4 sticks out of the storage for one set and takes exactly one plank a cell (8 -> 6, player 0 -> 4), takes one set for 4 (4 planks) and two for 8 (0 planks, 16 sticks), answers 'missing cell 1: 16 minecraft:oak_planks, cell 4: 16 minecraft:oak_planks' on an empty storage without taking anything and then crafts a whole stack (64 sticks) from 32 planks, takes the player's 2 planks before the storage's 8 (upstream's first-source order) and leaves the storage at 8, refuses an unlocked storage (missing 1 a cell, the storage keeps its 8) and refuses a cell write while unlocked ('lock the storage to change the pattern'), keeps the pattern and crafts again after a relaunch (4 more sticks), and clears with grid clear (the pattern is empty again); THE ACCESS RULE (slice 16: a scanner belongs to whoever placed it, and every cell a walk touches must be one the caller may act at and must carry no vanilla lock) hides a starred but locked chest from the scan, from the all row and from its own row (refused as is not an inventory in the scan box), refuses to star or select it, pulls nothing from it for a request or a give (nothing to pull, nothing to give, chest and buffer unchanged), routes the insert past it into the open chest (64 -> 128, one rfPerInsert) while it keeps its 32 dirt, refuses every cell to an adventure caller (scan empty, the row refused) and lists them again for a creative one, and lists the chest's 32 dirt only after the lock is removed (the differential), with a failed delivery leaving items and FE whole; and THE SIX SAVED RECIPES (slice 17: the GUI list's storeRecipe/selectRecipe slots, the block's recipes key and recipes/save/load) list six empty slots on a fresh storage and refuse a load of an empty one, obey the ghost cells' locked-only rule, store the stick pattern (nine cells, derived output, NBT Items/Result/Keep/Int) into slot 1, name it in the readout, restore the exact cells on load, craft 4 sticks out of the two planks the loaded recipe consumes (sticks 88 -> 92, planks 2 -> 0), keep the list and the cells across a relaunch, overwrite slot 1 with a cobblestone pattern, and refuse an empty pattern, slots 0 and 7 and a barrel; and THE OWNERLESS FIX (slice 19) un-stars a chest that was locked after it was starred (routable off answers while locked and the saved list drops the cell, while routable on stays refused), and a request whose out slot already holds 5 of the same kind hands the player exactly the 10 pulled (chest 128 -> 118, out slot keeps its 5, one tenth-price); and THE TABLET LINK (slice 20) writes a scanner link into the held tablet and, from far where an unlinked tablet refuses, scans the linked cell for one rfPerRequest (title and rows name minecraft:stone 64, buffer 5000 -> 4900), while a stale link — the linked scanner broken to stone — refuses with minecraft:stone: not a storage scanner and opens no screen; and THE TABLET CYCLE (slice 21, the jar IItemCycler hotbar cycle) links two scanners in order (stone 64 at 5,000 FE, dirt 32 at 6,000 FE on the platform east side), refuses a cycle with no link and with stone held, then from far cycles the active scanner (wrap to the first, (1/2)) and each far right click scans exactly the cycled-to scanner for one rfPerRequest with the other buffer untouched (first: title minecraft:stone 64 (4900/50000 FE), rows minecraft:stone x64; second: minecraft:dirt 32 (5900/50000 FE), rows minecraft:dirt x32, first still 4900; wrap to first again (1/2) at 4800; cycle prev wraps back to the second (2/2) at 5800, first still 4800; and THE ORDERING CONTROLS (slice 23, the GUI's up/top/down/bottom/remove over the saved inventories list) refresh to box order [A, B] on a star, send export first's stack to A (Items[0] minecraft:stone, buffer -20 exactly, B empty), clamp a repeated top, then after moving B to the top send the same stack to B only (Items[0] parsed, buffer -20 exactly, A untouched at 64), move B down (A takes the next stack, 128), bottom A, remove B (the next stack goes to A, 192, while the removed-but-starred B keeps its 64), survive a relaunch in the saved list, re-append B at the end on the scan refresh, and move it up to take the next stack (B 128, A 192); and THE COMPACT (slice 24, the modular storage GUI's z button) merges a locked storage's [10, 64, 20] stone first-fit to slot0=64, slot1=30, slot2 empty (Items entries parsed, total still 94, card-slot module kept), refuses an unlocked storage with its Items bit-identical (lock the storage to compact), and keeps the merged slots across a relaunch in the reopened grid (menu slots 300/301 parsed); and THE TIERS AUDIT (slice 25, no version change) refuses storage_module1, storage_module2, storage_module3 and storage_module6 as unknown items (parsed ctl errors) while the tier-1 readout still caps at 6400, recording the per-part blocked verdicts at 11cd443 instead of shipping inert tier items; and THE DUMP MODULE (slice 26) crafts rftoolsstorage:dump_module x1 in a real crafting table (oak buttons, iron and redstone consumed exact, parsed), refuses the dump unlinked (Module is not linked to storage scanner!) and a ghost write without the module held, links on a scanner right-click and dumps the shown 64+1 stone (two stacks, two emptied charges: buffer 5000 -> 4960, chest Items parsed, the unshown dirt stays), dumps nothing on a cleared ghost cell, dumps birch planks (and the dirt, which shares a tag with the oak ghost at this pin) under an oak-planks ghost with matching tag on (4920 FE after) and nothing with it off, refuses the shown stack below one rfPerInsert with the price line (costs 20, have 19), clears the link on a non-scanner right-click (unlinked refusal again), refuses a stale link as minecraft:stone: not a storage scanner, and leaves the compact rig's modular storage reading 94/6400 untouched; and THE TAG SORT (slice 27, the GUI list's Tag order by each kind's largest tag, the shipped first-tag loop defect fixed) saves TAG and scans candle, coal, egg, iron_pickaxe (enchantable/vanishing, not its first tag), apple, lantern, oak_slab, storage_module0 (own-id fallback) in that exact parsed order at 4900 FE, answers item-id order under sort Name on the same rig (apple first, 4800 FE), restores the Tag order on the second Tag scan (4700 FE), and orders the apple+candle chest's row contents candle before apple for free; and THE TABLET SCREEN CLICKS (slice 28, GuiStorageScanner's item-row select over slice 18's tablet menu) parse the far tablet's row slots (slot 300 minecraft:stone x64, title naming the linked scanner at 4900/50000 FE), pull a whole stack on a plain click for the full rfPerRequest (pulled 64 minecraft:stone, buffer 4900 -> 4800, player stone +64, item rows refreshed empty with the storage-list rows left), pull one item on a shift-click at the tenth price (pulled 1, 4900 -> 4890, rows refreshed to x63), pull a whole stack on a right click too (upstream's widget ignores the button; stone +64), refuse a click the buffer cannot pay for at the stack price with nothing moved or charged (costs 100, have 5/50000 FE), and leave the second linked scanner's buffer untouched throughout (5800); and THE TABLET STORAGE LIST (slice 29, GuiStorageScanner's left WidgetList over the tablet menu) parses the far menu's list rows exact (slot 309 minecraft:nether_star sentinel, then minecraft:chest and minecraft:barrel block stacks), answers the sentinel click with contents all listing only the starred chest's stone 64 for free (no dirt, buffer 4900 unchanged), answers the barrel row click with its own contents (contents TX-2 TY TZ: minecraft:dirt 32) for free and refreshes the item rows to dirt x32, keeps two rapid list clicks as two selects with the menu open (no double-click signal at this pin), then pulls the selected barrel's 32 dirt on an item click at the full price (4800, barrel 0, chest stone 64 untouched, the other scanner's buffer untouched); and THE SCANNER'S SERVER CONFIG (rfPerRequest, rfPerInsert, requestStraightToInventory: the pin's ConfigKind::Server file rewritten mid-run) charges 250 a scan (4750) and 30 a tick (4970), sends an explicit request to the out slot instead of the player (buffer 4725, the player unchanged), and answers 100 again after the file is restored (4900)"
