# RFTools Storage for Horizon — validation

Slice 1 (the `modular_storage` block with a tier-1 storage module).

**Version 0.2.27 is the current SDK package (2026-12-12):** one flat `.hmod`, SDK
nightly `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`, mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. **§0zc is slice 29's evidence (the
tablet's storage list)**; **§0zb is slice 28's evidence (the
tablet's screen clicks)**; **§0za is slice 27's evidence (the
Tag scan sort)**; **§0z is slice 26's evidence (the
dump module)**; **§0y is slice 25's evidence (the
storage tiers 2–4 and remote module re-derived; no version change)**;
**§0x is slice 24's evidence (the
modular storage's compact)**; **§0w is slice 23's evidence (the
scanner list's ordering controls)**; **§0v is slice 22's evidence (the
scanner GUI list controls re-derived; no version change)**; **§0u is slice 21's
evidence (the tablet hotbar cycle)**; **§0t is slice 20's evidence (the
tablet's linked-block readback)**; **§0s is slice 19's evidence (the ownerless
and target authorization fix, PR #1670)**; **§0r is the handheld
tablet)**; **§0q is slice 17's evidence (the six saved
recipes)**; **§0p is slice 16's evidence (the reviewer's blocked access finding)**; **§0o is slice 15's
(the crafting grid's pattern and craft-from-storage)**; **§0n is
slice 14's evidence (the scanner list's row contents view)**, **§0l is
slice 12's evidence (the scanner's routable star list)**, **§0m is
slice 13's (the scanner's export choice)**; §0k is slice
11's (the scan list's sort choice), §0j is slice 10's
(the scan's search filter), §0i is
slice 9's (the scanner's insert-from-screen path), §0h slice 8's (the
give-from-screen path), §0f slice 7's (the request path), §0e
slice 6's (the scanner's slots and inject tick), §0d slice 5's (the scanner's block
and scan), §0c slice 3's (the card slot), §0b slice 2's (the menu) and §0 the 0.2.0
migration;
§1–§6 are the retired 0.1.0 `.hnmod` run (pin `1d63e0a5…` / `5a64af93…`), kept as
history. The 0.2.x `tools/e2e.sh` runs on a launcher-built game
(`ports/tools/launcher-game.sh`).

Every command below ran through `ports/tools/build-slot.sh` (a lease per step);
in 0.1.0 compile steps forwarded to the second machine and game legs ran locally
because the script uses `--offscreen`.

## 0zc. The tablet's storage list — version 0.2.27 (2026-12-12, pin 11cd443)

Slice 29 closes slice 28's next-slice gap (derivation first, deviation 33
and traps in `notes.md`, "Slice 29"): the tablet menu's second row is
`GuiStorageScanner`'s left `WidgetList` over slice 18's menu — slot 309 the
"All routable" sentinel, then one slot a shown inventory with its block
stack. A list click selects the row (`getInventoryForBlock`: that row's
contents, free) and refreshes the item rows; an item click then pulls from
the selected inventory alone, an unstarred one included. The widget's
labels/star choice/scroll stay `blocked(no list widget)` and its
double-click `blocked(no double-click signal)` per part.

| Step | Command | Result | Log |
|---|---|---|---|
| derivation | upstream `GuiStorageScanner`/`StorageScannerTileEntity`/`PacketGetInventoryInfo`/`PacketReturnInventoryInfo` at `fc1b18a7`, pin surface (widget counts 0 in `surface.json`, `open_menu`/`menu_set_items`/`menu_clicked`, `inventory_input.rs` double-click gate) | per-part verdicts cited; rows/select/scoped pull carried, widget remainder and double-click `blocked(...)`; clone deleted after recording | `tabletlist-11cd443/verify-first.log` |
| red proof (rules) | `cargo test` with `tablet_list_click`/`tablet_list_row` stubbed to `None` | **FAILED. 106 passed; 2 failed**, `TEST_EXIT:101` | `tabletlist-11cd443/slice29-red.log` |
| tests | `cargo test` (slot, remote forwarded, `BUILD_LOCAL` unset) | **108 passed**, 0 failed, `TEST_EXIT:0`; `sdk-test.log` refreshed | `tabletlist-11cd443/slice29-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` (slot, remote forwarded) | `CLIPPY_EXIT:0`, 0 warnings | `tabletlist-11cd443/slice29-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` (local pass) | `FMT_EXIT:0` | — |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`, local) | `TREE_CHECK_EXIT:0` | `tabletlist-11cd443/slice29-build.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice in one slot run (`BUILD_LOCAL=1`, local) | **161,365 B**, SHA-256 `c93c0ba68259190c6e5263d71affc3600ff7170fae1a7dad67b8f95d180f0ab3`, **`cmp`-identical** | `tabletlist-11cd443/slice29-build.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.27 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **161,365 bytes**, `FILE_CHECK_EXIT:0` | `tabletlist-11cd443/slice29-build.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **76 files**, no `Cargo.lock` | `tabletlist-11cd443/slice29-build.log` |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` | `11cd443  made for`, `FITS_PIN_EXIT:0` | `tabletlist-11cd443/slice29-build.log` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `FITS_OTHER_EXIT:1` — correctly refused | `tabletlist-11cd443/slice29-build.log` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | exit 0 (`native-11cd443-89819da69571`, 0.2.27 package) | `tabletlist-11cd443/slice29-launcher-build.log` |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`) | **PASS** + `EXIT:0` — far tablet: list rows parsed exact (309:nether_star, 310:chest, 311:barrel); sentinel click `contents all: minecraft:stone 64` free (4900 unchanged, no dirt); barrel click `contents 11 102 6: minecraft:dirt 32` free with item rows refreshed to dirt x32; two rapid clicks stay selects (menu open, 4900); scoped pull `pulled 32 minecraft:dirt (4800/50000 FE)`, barrel 0, chest 64, second scanner 5800 throughout; every earlier phase green in the same run | `rftoolsstorage-e2e/e2e-tabletlist.log` |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `rftoolsstorage-e2e/e2e-tabletlist-control.log` |
| selftest | `SELFTEST=tabletlist` (asserts the barrel row listed the chest's stone) | **FAIL** + `EXIT:1` — *"the barrel row answered '… contents 11 102 6: minecraft:dirt 32' at buffer 4900 (no FE moved), so this inverted assertion fails as it must"* | `rftoolsstorage-e2e/e2e-tabletlist-selftest.log` |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict`; `check-e2e-logs.py rftoolsstorage --strict` | `logs=96 ok=96` and `logs=14 ok=14`, both exit 0 | — |
| slice gate | `check-slice.py rftoolsstorage --strict` | `ok rftoolsstorage: pin, ladder, both verdicts, notes`, exit 0 | — |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `108 passed` via refreshed `sdk-test.log`, R9) | — |
| recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 | — |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS, exit 0 | — |

Scoped `BUILD_LOCAL=1` steps: `cargo horizon-mod check/build/fits`, the
launcher build, and the e2e legs. Unit tests and clippy ran forwarded to
the remote slot with `BUILD_LOCAL` unset (2026-12-12 ruling); fmt is the
local `rustfmt` pass on the three sources.

## 0zb. The tablet's screen clicks — version 0.2.26 (2026-12-12, pin 11cd443)

Slice 28 closes slice 27's next-slice gap (derivation first, deviation 32
and traps in `notes.md`, "Slice 28"): far from a linked scanner, the
tablet menu's rows answer clicks — a plain or right pickup pulls a whole
stack for one `rfPerRequest`, a shift-click pulls one item at the tenth
price, a below-price click refuses with nothing moved, and a delivery
refreshes the rows for free. The list/GUI/screen-module/craftable parts
stay `blocked(...)` per part. Finish-only respawns adopted the verified
derivation/TDD/package and the three game legs without redoing them;
this section and the fresh strict gates are the completion pass.

| Step | Command | Result | Log |
|---|---|---|---|
| derivation | upstream `TabletItem` (RFToolsBase @ `40884671`) + `StorageControlModuleItem.openGui` + `GuiStorageScanner`/`StorageScannerContainer`/`requestStack` at `fc1b18a7`, McJtyLib `BlockRender` @ `68c94f26`, pin surface (`menu_clicked`, `MenuRef::slot`, `menu_set_items`) | per-part verdicts cited; item-row click carried, list/GUI/screen-module/craftable parts `blocked(...)`; clones deleted after recording | `tabletclick-11cd443/verify-first.log` |
| red proof (rules) | `cargo test` with `tablet_click` stubbed to `None` | **FAILED. 104 passed; 1 failed**, `TEST_EXIT:101` — `left: None` against `Some(Stack)` | `tabletclick-11cd443/slice28-red.log` |
| tests | `cargo test` (slot, remote forwarded, `BUILD_LOCAL` unset) | **105 passed**, 0 failed, `TEST_EXIT:0`; `sdk-test.log` refreshed | `tabletclick-11cd443/slice28-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` (slot, remote forwarded) | `CLIPPY_EXIT:0`, 0 warnings | `tabletclick-11cd443/slice28-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` (slot, remote forwarded) | `FMT_EXIT:0` | `tabletclick-11cd443/slice28-fmt.log` |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`, local) | `TREE_CHECK_EXIT:0` — *"…uses 637 items of the API … Made for 11cd443."* | `tabletclick-11cd443/slice28-build.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice in one slot run (`BUILD_LOCAL=1`, local) | **157,658 B**, SHA-256 `6f005e152f040f213c2ecd2446961bff6ad1041673bba1f7dd7e3002cb0708c4`, **`cmp`-identical** | `tabletclick-11cd443/slice28-build.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.26 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **157,658 bytes**, `FILE_CHECK_EXIT:0` | `tabletclick-11cd443/slice28-build.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **76 files**, no `Cargo.lock` | `tabletclick-11cd443/slice28-build.log` |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` | `11cd443  made for`, `FITS_PIN_EXIT:0` | `tabletclick-11cd443/slice28-build.log` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `FITS_OTHER_EXIT:1` — 9 items removed at that build; correctly refused | `tabletclick-11cd443/slice28-build.log` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | exit 0 (`native-11cd443-6f005e152f04…`, game built 19:32 from the 0.2.26 package) | `tabletclick-11cd443/slice28-build.log` (notes §Verification) |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`) | **PASS** + `EXIT:0` — far tablet: `ctl screen` slot 300 stone x64 parsed exact; plain click pulled 64 (4800 FE, stone +64, rows refreshed empty), shift-click pulled 1 (4890, rows x63), right-click pulled 64 (stone +64), poor click refused at the stack price (costs 100, have 5; nothing moved), second scanner 5800 throughout; every earlier phase green in the same run | `rftoolsstorage-e2e/e2e-tabletclick.log` |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `rftoolsstorage-e2e/e2e-tabletclick-control.log` |
| selftest | `SELFTEST=tabletclick` (asserts the plain click pulled 1 at the tenth price) | **FAIL** + `EXIT:1` — *"the plain click pulled '… pulled 64 minecraft:stone (4800/50000 FE)' and charged 100 FE, so this inverted assertion fails as it must"* | `rftoolsstorage-e2e/e2e-tabletclick-selftest.log` |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict`; `check-e2e-logs.py rftoolsstorage --strict` | `logs=93 ok=93` and `logs=11 ok=11`, both exit 0 (re-run fresh in the finish-only pass) | — |
| slice gate | `check-slice.py rftoolsstorage --strict` | `ok rftoolsstorage: pin, ladder, both verdicts, notes`, exit 0 (fresh) | — |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `105 passed` via refreshed `sdk-test.log`, R9) | — |
| recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 | — |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS, exit 0 | — |

Scoped `BUILD_LOCAL=1` steps: `cargo horizon-mod check/build/fits`, the
launcher build, and the e2e legs. Unit tests, clippy and fmt ran forwarded
to the remote slot with `BUILD_LOCAL` unset (2026-12-12 ruling).

## 0za. The Tag scan sort — version 0.2.25 (2026-12-12, pin 11cd443)

Slice 27 closes slice 26's next-slice gap (derivation first, deviation 31
and traps in `notes.md`, "Slice 27"): `SortingMode::Tag` re-derived at
`11cd443`. Upstream's `findLargestTag` (`GuiStorageScanner.java:397-419` at
`fc1b18a7`) counts each tag's members and keeps the strict maximum — but
its shipped loop `break`s after the first tag, so it returns an arbitrary
`HashSet`-first tag; this port fixes that upstream defect and carries the
intended most-members pick through the pin's `Tags::item_tags` (name-sorted
enumeration), `Tags::items` sizes and `Tags::name`, with an untagged kind
sorting by its own id. The in-game rig's eight kinds and largest tags were
derived pre-play from the prepared 26.3 tag data; the scan answers that
exact order (iron_pickaxe fourth by `enchantable/vanishing`, not first by
its first tag), `Name` on the same rig starts at apple, and the row
contents view follows the same order for free. Scanner verdicts stand
(slice 22); tiers stay blocked (slice 25); the dump Screen stays blocked
(slice 26); XNet out.

| Step | Command | Result | Log |
|---|---|---|---|
| derivation | upstream `findLargestTag`/`compareByTag`/`SortingMode` at `fc1b18a7` + McJtyLib `TagTools` @ `ef393e60` + jar class strings (sha256 `4fe6241d…81e6`) + pin `Tags` trait/host impl + prepared-26.3 tag expansion | per-part verdicts cited; the shipped first-tag `break` proved and fixed as an upstream defect; clones deleted after recording | `tagsort-11cd443/verify-first.log` |
| red proof (rules) | `cargo test` with `largest_tag` stubbed to the first tag, `sort_found_by_tag` to the Name order, a saved `TAG` reading as `NAME` | **FAILED. 100 passed; 3 failed**, `TEST_EXIT:101` | `tagsort-11cd443/slice27-red.log` |
| tests | `cargo test` (slot, remote forwarded, `BUILD_LOCAL` unset) | **103 passed**, 0 failed, `TEST_EXIT:0` (101 + 2 runtime); `sdk-test.log` refreshed | `tagsort-11cd443/slice27-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` (slot, remote forwarded) | `CLIPPY_EXIT:0`, 0 warnings (first run caught one needless-borrow lint in the new test, fixed) | `tagsort-11cd443/slice27-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` (slot, remote forwarded; the formatted tree is the local `rustfmt` pass after the first check's diffs, all in the new code) | `FMT_EXIT:0` | `tagsort-11cd443/slice27-fmt.log` |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`, local) | `TREE_CHECK_EXIT:0` — *"…uses 614 items of the API … Made for 11cd443."* | `tagsort-11cd443/slice27-build.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice in one slot run (`BUILD_LOCAL=1`, local) | **154,139 B**, SHA-256 `80a44bcd6a343a5f95c9a7a0a6ff800d31dbb5c10c98181cc9148175c80391b4`, **`cmp`-identical**; README and manifest edited before the build, gate says `package matches the tree` | `tagsort-11cd443/slice27-build.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.25 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **154,139 bytes**, `FILE_CHECK_EXIT:0` | `tagsort-11cd443/slice27-build.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **76 files**, no `Cargo.lock` | `tagsort-11cd443/slice27-build.log` |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` | `11cd443  made for`, `FITS_PIN_EXIT:0` | `tagsort-11cd443/slice27-build.log` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `FITS_OTHER_EXIT:1` — 9 items removed at that build (incl. `Tags::item_tags`, `Tags::name`); correctly refused | `tagsort-11cd443/slice27-build.log` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | exit 0 (`native-11cd443-80dca8e93404`; attempts 1–2 exit 10 on a concurrent native-build lock) | `tagsort-11cd443/slice27-launcher-build.log` |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`) | **PASS** + `EXIT:0` — Tag legs parsed (saved `TAG`, exact derived order candle/coal/egg/iron_pickaxe/apple/lantern/oak_slab/module0 at 4900, Name differential at 4800, Tag again at 4700, contents candle-before-apple free), every earlier phase green in the same run | `rftoolsstorage-e2e/e2e-tagsort.log` |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `rftoolsstorage-e2e/e2e-tagsort-control.log` |
| selftest | `SELFTEST=tagsort` (asserts the Tag order did NOT happen) | **FAIL** + `EXIT:1` — *"the Tag scan ordered minecraft:candle 3, … so this inverted assertion fails as it must"* | `rftoolsstorage-e2e/e2e-tagsort-selftest.log` |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict`; `check-e2e-logs.py rftoolsstorage --strict` | `logs=90 ok=90` and `logs=11 ok=11`, both exit 0 | — |
| slice gate | `check-slice.py rftoolsstorage --strict` | `ok rftoolsstorage: pin, ladder, both verdicts, notes`, exit 0 | — |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `103 passed` via refreshed `sdk-test.log`, R9) | — |
| recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 | — |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS, exit 0 | — |

Scoped `BUILD_LOCAL=1` steps: `cargo horizon-mod check/build/fits`, the
launcher build, and the e2e legs. Unit tests, clippy and fmt ran forwarded
to the remote slot with `BUILD_LOCAL` unset.

## 0z. The dump module — version 0.2.24 (2026-12-12, pin 11cd443)

Slice 26 closes slice 25's next-slice gap (derivation first, deviation 30
and traps in `notes.md`, "Slice 26"): the jar's `DumpModuleItem` is a
*screen module for the storage scanner*, not a modular-storage card — its
shaped recipe (` X /rir/ X `, wooden buttons/iron/redstone) crafts in a
real table, `useOn` links it to a clicked scanner (anything else clears),
and its button injects every shown player stack (28 ghost cells by item
id, plus a common tag when matching-tag is on) into the linked scanner at
one `rfPerInsert` per emptied stack. Carried as the item + recipe +
held-item commands (`dump`, `dump <cell> <item>`, `dump tag <on|off>`);
the Screen install/render/validate stays `blocked(no Screen module
block)`. Two harness expectations corrected against measured behaviour
during the slice: the pin's shaped matcher anchors the pattern as
written (centre column crafts, trimmed column does not), and dirt shares
a tag with the oak-planks ghost at this pin, so the tag dump takes it too
(4920 FE after, parsed). Scanner verdicts stand (slice 22); tiers stay
blocked (slice 25); XNet out.

| Step | Command | Result | Log |
|---|---|---|---|
| derivation | jar census (recipe/model/lang/class strings, jar sha256 `4fe6241d…81e6`) + upstream `DumpModuleItem`/`DumpScreenModule`/`injectStackFromScreen` at `fc1b18a7` + pin surface greps | per-part verdicts, cited; the brief's storage-card premise corrected by the artefact; clone deleted after recording | `dumpmodule-11cd443/verify-first.log` |
| red proof (rules) | `cargo test` with the four dump rules stubbed to the pre-slice behaviour | **FAILED. 96 passed; 4 failed**, `TEST_EXIT:101` | `dumpmodule-11cd443/slice26-red.log` |
| tests | `cargo test` (slot, remote forwarded, `BUILD_LOCAL` unset) | **101 passed**, 0 failed, `TEST_EXIT:0` (96 + 4 runtime + 1 glue); `sdk-test.log` refreshed | `dumpmodule-11cd443/slice26-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` (slot, remote forwarded) | `CLIPPY_EXIT:0`, 0 warnings | `dumpmodule-11cd443/slice26-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` (slot, remote forwarded; the formatted tree is the local `rustfmt` pass after the first check's diffs) | `FMT_EXIT:0` | `dumpmodule-11cd443/slice26-fmt.log` |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`, local) | `TREE_CHECK_EXIT:0` — *"…uses 614 items of the API … Made for 11cd443."* | `dumpmodule-11cd443/slice26-build.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice in one slot run (`BUILD_LOCAL=1`, local) | **152,081 B**, SHA-256 `de205280f487b873d3d27bd37332794925f455fb5b56382827bff98043132d45`, **`cmp`-identical**; README and manifest edited before the build, gate says `package matches the tree` | `dumpmodule-11cd443/slice26-build.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.24 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **152,081 bytes**, `FILE_CHECK_EXIT:0` | `dumpmodule-11cd443/slice26-build.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **76 files**, no `Cargo.lock` | `dumpmodule-11cd443/slice26-build.log` |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` | `11cd443  made for`, `FITS_PIN_EXIT:0` | `dumpmodule-11cd443/slice26-build.log` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `FITS_OTHER_EXIT:1` — 9 items removed at that build (incl. `Tags::item_tags`, new at this pin); correctly refused | `dumpmodule-11cd443/slice26-build.log` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | exit 0 (`native-11cd443-e655bb823033`) | `dumpmodule-11cd443/slice26-launcher-build.log` |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`) | **PASS** + `EXIT:0` — dump legs parsed (recipe result ×1 + ingredients consumed exact, unlinked/gate/range/link/clear/stale refusals, dumped x65 (4960) + birch/dirt tag dump (4920) + 19 FE price refusal, storage readout still `94/6400`), every earlier phase green in the same run | `rftoolsstorage-e2e/e2e-dumpmodule.log` |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `rftoolsstorage-e2e/e2e-dumpmodule-control.log` |
| selftest | `SELFTEST=dumpmodule` (asserts the shown stone did NOT dump) | **FAIL** + `EXIT:1` — *"the dump moved minecraft:stone x65 into the chest (Items[0] 64 x minecraft:stone, buffer 4960), so this inverted assertion fails as it must"* | `rftoolsstorage-e2e/e2e-dumpmodule-selftest.log` |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict`; `check-e2e-logs.py rftoolsstorage --strict` | `logs=87 ok=87` and `logs=11 ok=11`, both exit 0 | — |
| slice gate | `check-slice.py rftoolsstorage --strict` | `ok rftoolsstorage: pin, ladder, both verdicts, notes`, exit 0 | — |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `101 passed` via refreshed `sdk-test.log`, R9) | — |
| recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 | — |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS, exit 0 | — |

Scoped `BUILD_LOCAL=1` steps: `cargo horizon-mod check/build/fits`, the
launcher build, and the e2e legs. Unit tests, clippy and fmt ran forwarded
to the remote slot with `BUILD_LOCAL` unset.

## 0y. The storage tiers re-derived — no version change (2026-12-12, pin 11cd443)

Slice 25 closes slice 24's next-slice gap: the storage tiers 2–4 and the
remote module re-derived at `11cd443` before any code (jar census: tier
recipes wrap `mcjtylib:copy_components`, module6 has no recipe nor a
`remote_storage` block id; pin greps in `tiers-11cd443/verify-first.log`).
Every part stays blocked with its symbol — `blocked(container per block)`
(tier 2), `blocked(256-slot menu/container cap)` (tiers 3/4),
`blocked(mcjtylib:copy_components recipe serializer)`,
`blocked(no remote module link)` — so there is no 0.2.24 and no product
change: the package rebuilt byte-identical at 0.2.23. The new in-game
audit phase (`e2e-tiers.log`) parses each tier item's unknown-item refusal
and the unchanged tier-1 `94/6400` readout, with `SELFTEST=tiers`
inverting it. Scanner verdicts stand (slice 22); XNet out.

| Step | Command | Result | Log |
|---|---|---|---|
| derivation | jar census (recipes/lang/class strings) + `surface.json` + pin source greps | per-part blocked verdicts, cited; clone of upstream source not needed (jar is the artefact) | `verify-first.log` |
| tests | `cargo test` (slot, remote forwarded, `BUILD_LOCAL` unset) | **96 passed**, 0 failed, `TEST_EXIT:0` (no Rust change this slice) | `slice25-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` (slot, remote forwarded) | `CLIPPY_EXIT:0`, 0 warnings | `slice25-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` (slot, remote forwarded) | `FMT_EXIT:0` | `slice25-fmt.log` |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`, local) | **TREE_CHECK_EXIT:0** — *"…uses 602 items of the API … Made for 11cd443."* | `slice25-tree-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice in one slot run (`BUILD_LOCAL=1`, local) | **143,750 B**, SHA-256 `a86acbae74d1d936957ede44e8ddcd4c62d3520993a7e2a498b4a9e47cb2c140`, **`cmp`-identical** — byte-identical to 0.2.23, so no new version | `slice25-build.log` |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438…38be` | `11cd443  made for`, `FITS_PIN_EXIT:0`; vs `0b14f8a` refused (`FITS_OTHER_EXIT:1`) | `slice25-build.log` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | exit 0 | `slice25-launcher-build.log` |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`) | **PASS** + `EXIT:0` — tiers audit legs parsed (module1/2/3/6 unknown-item refusals, counts 0, tier-1 readout still `94/6400`), all earlier phases green same run | `rftoolsstorage-e2e/e2e-tiers.log` |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `rftoolsstorage-e2e/e2e-tiers-control.log` |
| selftest | `SELFTEST=tiers` (asserts the tier items ARE carried) | **FAIL** + `EXIT:1` — inverted assertion as required | `rftoolsstorage-e2e/e2e-tiers-selftest.log` |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict`; `check-e2e-logs.py rftoolsstorage --strict` | `logs=84 ok=84` and `logs=11 ok=11`, both exit 0 | — |
| slice gate | `check-slice.py rftoolsstorage --strict` | `ok rftoolsstorage: pin, ladder, both verdicts, notes`, exit 0 | — |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `96 passed` via refreshed `sdk-test.log`, R9) | — |
| recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 | — |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS, exit 0 | — |

Scoped `BUILD_LOCAL=1` steps: `cargo horizon-mod check/build/fits`, the
launcher build, and the e2e legs. Unit tests, clippy and fmt ran forwarded
to the remote slot with `BUILD_LOCAL` unset.

## 0x. The modular storage's compact — version 0.2.23 (2026-12-12, pin 11cd443)

Slice 24 closes slice 23's next-slice gap (per-piece verdicts, deviation 29
and traps in `notes.md`, "Slice 24"): `GuiModularStorage`'s "z" button →
`ModularStorageTileEntity.compact()` at `fc1b18a7` (locked only; lift in
slot order, clear, re-insert first-fit), derived first from the tile
entity, the wrapper, `StorageInfo` and NeoForge's `ItemHandlerHelper`
(evidence `compact-11cd443/verify-first.log`, clone deleted). All five
pieces are carried — no `blocked(<symbol>)` verdicts:
`/rftoolsstorage compact <pos>` over the hundred slots. The derivation
corrected the proposal's [30, 64] to upstream's [64, 30] (the wrapper's
partial top-up); slice 22's scanner verdicts stand.

| Step | Command | Result | Log |
|---|---|---|---|
| derivation | upstream files at `fc1b18a7` + NeoForge helper + jar strings + tree grep | per-piece carried verdicts, cited; [64, 30] correction recorded; clone deleted | `verify-first.log` |
| red proof (rules) | `cargo test` with `compact`/`compact_line` stubbed | **FAILED. 93 passed; 3 failed**, `TEST_EXIT:101` | `slice24-red.log` |
| tests | `cargo test` (slot, remote forwarded) | **96 passed**, 0 failed, `TEST_EXIT:0` | `slice24-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` (slot, remote forwarded) | `CLIPPY_EXIT:0`, 0 warnings | `slice24-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` (slot, remote forwarded) | `FMT_EXIT:0` (first check listed wrap diffs, formatted, re-run green) | `slice24-fmt.log` |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`, local) | **TREE_CHECK_EXIT:0** — *"…uses 602 items of the API … Made for 11cd443."* | `slice24-tree-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice in one slot run (`BUILD_LOCAL=1`, local) | **143,750 B**, SHA-256 `a86acbae74d1d936957ede44e8ddcd4c62d3520993a7e2a498b4a9e47cb2c140`, **`cmp`-identical** | `slice24-build.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.23 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **143,750 bytes**, `FILE_CHECK_EXIT:0` | `slice24-build.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **71 files**, no `Cargo.lock` | `slice24-build.log` |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438…38be` | `11cd443  made for`, `FITS_PIN_EXIT:0` | `slice24-build.log` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8ac…ca4` | **FITS_OTHER_EXIT:1** — items removed; correctly refused | `slice24-build.log` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | exit 0, attempt 2 (attempt 1: concurrent native build's lock) | `slice24-launcher-build.log` |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`) | **PASS** + `EXIT:0` — compact legs parsed (seed [10, 64, 20] → unlocked refusal bit-identical → [64, 30] parsed `Items`, total 94, module kept → relaunch + reopened grid slots 300/301), all earlier phases green same run | `rftoolsstorage-e2e/e2e-compact.log` |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `rftoolsstorage-e2e/e2e-compact-control.log` |
| selftest | `SELFTEST=compact` (asserts the compact did NOT merge) | **FAIL** + `EXIT:1` — inverted assertion as required | `rftoolsstorage-e2e/e2e-compact-selftest.log` |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict`; `check-e2e-logs.py rftoolsstorage --strict` | `logs=81 ok=81` and `logs=11 ok=11`, both exit 0 | — |
| slice gate | `check-slice.py rftoolsstorage --strict` | `ok rftoolsstorage: pin, ladder, both verdicts, notes`, exit 0 | — |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `96 passed` via refreshed `sdk-test.log`, R9) | — |
| recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 | — |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS, exit 0 | — |

Scoped `BUILD_LOCAL=1` steps: `cargo horizon-mod check/build/fits`, the
launcher build, and the e2e legs. Unit tests, clippy and fmt ran forwarded
to the remote slot with `BUILD_LOCAL` unset.

## 0w. The scanner list's ordering controls — version 0.2.22 (2026-12-12, pin 11cd443)

Slice 23 closes slice 22's next-slice gap (per-control verdicts, deviations
26–28 and traps in `notes.md`, "Slice 23"): the GUI's
up/top/down/bottom/remove buttons over the scanner's saved `inventories`
list, derived first from `StorageScannerTileEntity.java:619-690` +
`findInventories` `:704-766` + `PacketGetInventoryInfo` at `fc1b18a7` (jar
strings cross-checked; evidence
`ports/_shared/evidence/rftoolsstorage/scannerorder-11cd443/verify-first.log`,
clone deleted). All five controls and the refresh lifecycle are carried —
no `blocked(<symbol>)` verdicts: `/rftoolsstorage order <pos> <target>
<up|top|down|bottom|remove>`, refreshes on the list-surface commands, every
walk following the saved order.

| Step | Command | Result | Log |
|---|---|---|---|
| derivation | upstream files at `fc1b18a7` + jar strings + tree grep | per-control carried verdicts, cited; clone deleted | `verify-first.log` |
| red proof (rules) | `cargo test` with the four ordering rules stubbed to the pre-slice behaviour | **FAILED. 87 passed; 4 failed**, `TEST_EXIT:101` | `slice23-red.log` |
| tests | `cargo test` (slot, remote forwarded) | **92 passed**, 0 failed, `TEST_EXIT:0` | `slice23-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` (slot, remote forwarded) | `CLIPPY_EXIT:0`, 0 warnings | `slice23-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `slice23-fmt.log` |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`, local) | **TREE_CHECK_EXIT:0** — *"…uses 602 items of the API … Made for 11cd443."* | `slice23-tree-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice in one slot run (`BUILD_LOCAL=1`, local) | **141,182 B**, SHA-256 `cacc96770528823e3127ed8e8f1f409a47454db7642ec4586e282f594ae0bed9`, **`cmp`-identical** | `slice23-build.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.22 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **141,182 bytes**, `FILE_CHECK_EXIT:0` | `slice23-build.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **71 files**, no `Cargo.lock` | `slice23-build.log` |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438…38be` | `11cd443  made for`, `FITS_PIN_EXIT:0` | `slice23-build.log` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8ac…ca4` | **FITS_OTHER_EXIT:1** — items removed; correctly refused | `slice23-build.log` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | exit 0 | `slice23-launcher-build.log` |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`) | **PASS** + `EXIT:0` — ordering legs parsed (baseline A → top B → down A → bottom/remove A with B excluded → relaunch/refresh/up B), all earlier phases green same run | `rftoolsstorage-e2e/e2e-scannerorder.log` |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `rftoolsstorage-e2e/e2e-scannerorder-control.log` |
| selftest | `SELFTEST=scannerorder` (asserts the export-first stack did NOT land in A) | **FAIL** + `EXIT:1` — inverted assertion as required | `rftoolsstorage-e2e/e2e-scannerorder-selftest.log` |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict`; `check-e2e-logs.py rftoolsstorage --strict` | `logs=78 ok=78` and `logs=11 ok=11`, both exit 0 | — |
| slice gate | `check-slice.py rftoolsstorage --strict` | `ok rftoolsstorage: pin, ladder, both verdicts, notes`, exit 0 | — |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `92 passed` via refreshed `sdk-test.log`, R9) | — |
| recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 | — |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS, exit 0 | — |

Scoped `BUILD_LOCAL=1` steps: `cargo horizon-mod check/build/fits`, the
launcher build, and the e2e legs. Unit tests, clippy and fmt ran forwarded
to the remote slot with `BUILD_LOCAL` unset.

## 0v. The scanner GUI list controls, re-derived — no version change (2026-12-12, pin 11cd443)

Slice 22 closes slice 21's next-slice gap by re-deriving the three named
families from `GuiStorageScanner` at `fc1b18a7` (full citations and verdicts in
`notes.md`, "Slice 22"; evidence `scannergui-11cd443/verify-first.log`): compact
and cycle do not exist on the scanner GUI (compact is the modular storage's
merge op; its cycle body is a commented-out stub), and visible-size is the
`wideview` client layout toggle with no server-observable behaviour. All three
are `blocked(no list widget)`; no code changed, so 0.2.22 was not cut and the
package rebuilds byte-identical to 0.2.21. The genuine remaining scanner-list
family is the up/top/down/bottom/remove ordering over a saved `inventories`
list (next slice, notes.md).

| Step | Command | Result | Log |
|---|---|---|---|
| derivation | upstream files at `fc1b18a7` + jar strings + tree grep | per-control `blocked(no list widget)` verdicts, cited | `verify-first.log` |
| tests | `cargo test` (slot, remote forwarded) | **87 passed**, 0 failed, `TEST_EXIT:0` | `slice22-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` (slot, remote forwarded) | `CLIPPY_EXIT:0`, 0 warnings | `slice22-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `slice22-fmt.log` |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`, local) | **TREE_CHECK_EXIT:0** — *"…uses 599 items of the API … Made for 11cd443."* | `slice22-tree-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice in one slot run (`BUILD_LOCAL=1`, local) | **135,098 B**, SHA-256 `9c1201d078efe593fe4fc0b79a5a7518a3e7d664ed184f6418182e7be9d38492`, **`cmp`-identical**, byte-identical to 0.2.21 | `slice22-build.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.21 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, `FILE_CHECK_EXIT:0` | `slice22-build.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **71 files**, no `Cargo.lock` | `slice22-build.log` |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438…38be` | `11cd443  made for`, `FITS_PIN_EXIT:0` | `slice22-build.log` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8ac…ca4` | **FITS_OTHER_EXIT:1** — 7 items removed; correctly refused | `slice22-build.log` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | tag `native-11cd443-f9f1b58d75ce`, exit 0 | `slice22-launcher-build.log` |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`) | **PASS** + `EXIT:0` — all earlier phases incl. slices 19/20/21 green same run | `rftoolsstorage-e2e/e2e-scannergui.log` |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `rftoolsstorage-e2e/e2e-scannergui-control.log` |
| selftest | `SELFTEST=tabletcycle` | **FAIL** + `EXIT:1` — inverted assertion as required | `rftoolsstorage-e2e/e2e-scannergui-selftest.log` |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict`; `check-e2e-logs.py rftoolsstorage --strict` | `logs=75 ok=75` and `logs=11 ok=11`, both exit 0 | — |
| slice gate | `check-slice.py rftoolsstorage --strict` | `ok rftoolsstorage: pin, ladder, both verdicts, notes`, exit 0 | — |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 | — |
| recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 | — |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS, exit 0 | — |

Scoped `BUILD_LOCAL=1` steps: `cargo horizon-mod check/build/fits`, the
launcher build, and the e2e legs. Unit tests and clippy ran forwarded to the
remote slot with `BUILD_LOCAL` unset.

## 0u. The tablet hotbar cycle — version 0.2.21 (2026-12-12, pin 11cd443)

Slice 21 closes slice 20's next-slice gap (per-piece verdicts, upstream
`IItemCycler.cycle` citations and the list schema decision in `notes.md`,
"Slice 21"): the tablet's linked scanners become a saved list in its
`custom_data` (`scanners` + `scanner_current`, with the slice-20 `scanner`
cell kept as the active mirror), linking appends and activates, and
`/rftoolsstorage cycle` (with `cycle prev`) steps the active index with
wrap, so the next far right click scans the cycled-to scanner. Evidence
under `ports/_shared/evidence/rftoolsstorage/tabletcycle-11cd443/` and
`ports/_shared/evidence/rftoolsstorage-e2e/e2e-tabletcycle*.log`.

| Step | Command | Result | Log |
|---|---|---|---|
| red proof (rules) | `cargo test` with the six cycle rules stubbed to the pre-slice behaviour | **FAILED. 81 passed; 7 failed**, `TEST_EXIT:101` | `slice21-red.log` |
| tests | `cargo test` (slot, remote) | **87 passed**, 0 failed (81 − 1 replaced glue test + 6 runtime + 1 glue) | `slice21-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` (slot, remote) | `CLIPPY_EXIT:0`, 0 warnings | `slice21-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `slice21-fmt.log` |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`, local SDK base) | **TREE_CHECK_EXIT:0** — *"…uses 599 items of the API … Made for 11cd443."* | `slice21-tree-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice in one slot run | **135,098 B**, SHA-256 `9c1201d078efe593fe4fc0b79a5a7518a3e7d664ed184f6418182e7be9d38492`, **`cmp`-identical**; README and manifest edited before the build | `slice21-build.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.21 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **135,098 bytes**, `9c1201d0…8492`, `FILE_CHECK_EXIT:0` | `slice21-build.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **71 files**, no `Cargo.lock` | `slice21-build.log` |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438…38be` | `11cd443  made for`, `FITS_PIN_EXIT:0` | `slice21-build.log` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8ac…ca4` | **FITS_OTHER_EXIT:1** — 7 items removed at that build; correctly refused | `slice21-build.log` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, tag `native-11cd443-f9f1b58d75ce`, `LAUNCHER_BUILD_EXIT:0` | `slice21-launcher-build.log` |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`: the script names the campaign-root absolute path) | **PASS** + `EXIT:0` — cycle refusals parsed, far scans switch stone 64 (4900) → dirt 32 (5900) → wrap (4800) → prev (5800), other buffer untouched | `rftoolsstorage-e2e/e2e-tabletcycle.log` |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `rftoolsstorage-e2e/e2e-tabletcycle-control.log` |
| selftest | `SELFTEST=tabletcycle` (asserts the first cycled scan saw dirt 32 and charged nothing) | **FAIL** + `EXIT:1` — *"the first cycled scan named '… minecraft:stone 64 (4900/50000 FE)' and charged 100 FE …"* | `rftoolsstorage-e2e/e2e-tabletcycle-selftest.log` |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict`; `check-e2e-logs.py rftoolsstorage --strict` | `logs=72 ok=72` and `logs=8 ok=8`, both exit 0 | — |
| slice gate | `check-slice.py rftoolsstorage --strict` | `ok rftoolsstorage: pin, ladder, both verdicts, notes`, exit 0 | — |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `87 passed` via refreshed `sdk-test.log`, R9) | — |
| recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 | — |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS, exit 0 | — |

Scoped `BUILD_LOCAL=1` steps: `cargo horizon-mod check/build/fits` (the SDK
base is a local absolute path the remote runner cannot use), the launcher
build, and the e2e legs (`tools/e2e.sh` names `/home/adlf/Desktop/...`).
Unit tests and clippy ran forwarded to the remote slot with `BUILD_LOCAL`
unset.

## 0t. The tablet's linked-block readback — version 0.2.20 (2026-12-11, pin 11cd443)

Slice 20 closes slice 19's next-slice gap (per-piece verdicts in `notes.md`,
"Slice 20"): the link **read** path and far linked routing were live, the
link **write** surface was missing, and a stale link was refused only as a
fall-through behind the wrong gate. `/rftoolsstorage tablet <pos>` writes
the link into the held tablet's `custom_data`; `runtime::tablet_target`
resolves a live link from far, a stale link refuses before any scan with no
fallback, and slice 19's `scanner_open`/`target_open` composition is
unchanged on the linked path. Evidence under
`ports/_shared/evidence/rftoolsstorage/tabletlink-11cd443/` and
`ports/_shared/evidence/rftoolsstorage-e2e/e2e-tabletlink*.log`.

| Step | Command | Result | Log |
|---|---|---|---|
| red proof (rules) | `cargo test` with `tablet_target`/`tablet_stale_line`/`tablet_link_line`/the link patch stubbed to the pre-slice behaviour | **FAILED. 78 passed; 3 failed**, `TEST_EXIT:101` | `slice20-red.log` |
| tests | `cargo test` (slot, remote) | **81 passed**, 0 failed (75 + 5 runtime + 1 glue) | `slice20-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` (slot, remote) | **CLIPPY_EXIT:0**, 0 warnings | `slice20-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | **FMT_EXIT:0** | — |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`, local SDK base) | **TREE_CHECK_EXIT:0** — *"…uses 598 items of the API … Made for 11cd443."* | `slice20-tree-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice in one slot run | **131,532 B**, SHA-256 `106ad5bff9588967fc97208fe0de8253a91bf82ef7e9fb4ad8c1845037ad1d14`, **`cmp`-identical**; README and manifest edited before the build | `slice20-build.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.20 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **131,532 bytes**, `106ad5bf…d14`, `FILE_CHECK_EXIT:0` | `slice20-check.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **71 files**, no `Cargo.lock` | `slice20-build.log` |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438…38be` | `11cd443  made for`, `FITS_PIN_EXIT:0` | `slice20-fits.log` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8ac…ca4` | **FITS_OTHER_EXIT:1** — 7 items removed at that build (`profiling::guard`, `MenuScreenEvent` and friends); correctly refused | `slice20-fits.log` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, tag `native-11cd443-22724e810f92`, `LAUNCHER_BUILD_EXIT:0` (first attempt refused exit 10 by a concurrent native build's lock; retry green on the same package) | `slice20-launcher-build.log` |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`: the script names the campaign-root absolute path) | **PASS** + `EXIT:0` — write refusals and answer parsed, far linked scan `minecraft:stone 64` buffer 5000 -> 4900, stale refusal `minecraft:stone: not a storage scanner` with `screen: playing` | `rftoolsstorage-e2e/e2e-tabletlink.log` |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `e2e-tabletlink-control.log` |
| selftest | `SELFTEST=tabletlink` (asserts the far linked scan saw dirt 32 and charged nothing) | **FAIL** + `EXIT:1` — *"the far linked tablet named '… minecraft:stone 64 (4900/50000 FE)' and charged 100 FE …"* | `e2e-tabletlink-selftest.log` |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=69 ok=69 missing-exit=0 bad-exit=0`, exit 0 | — |
| slice gate | `check-slice.py rftoolsstorage --strict` | `ok rftoolsstorage: pin, ladder, both verdicts, notes`, exit 0 | — |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `81 passed`, R9) | — |
| recipe types | `check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 | — |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS, exit 0 | — |

Scoped `BUILD_LOCAL=1` steps: `cargo horizon-mod check/build/fits` (the SDK
base is a local absolute path the remote runner cannot use), the launcher
build, and the e2e legs (`tools/e2e.sh` names `/home/adlf/Desktop/...`).
Unit tests and clippy ran forwarded to the remote slot with `BUILD_LOCAL`
unset — the same scoping as slice 19.

## 0s. The ownerless and target authorization fix — version 0.2.19 (2026-12-11, pin 11cd443)

Slice 19 closes the PR #1670 reviewer blockers left after slice 16, each
re-verified against the current tree first (per-blocker verdict table in
`notes.md`, "Slice 19"): ownerless scanners deny non-operators,
`target_open` gains the reach/operator authorization `mayUseItemAt` lacks at
this pin, a same-kind out slot no longer donates its stack to the requesting
player (`delivery_counts`), a saved star can be removed when its target is
unavailable, and star lookups use a per-walk set. The package is re-cut at
pin `11cd443`. Evidence under `ports/_shared/evidence/rftoolsstorage/repin-11cd443/`
and `ports/_shared/evidence/rftoolsstorage-e2e/e2e-ownerless*.log`.

| Step | Command | Result | Log |
|---|---|---|---|
| red proof (rules) | `cargo test` with the three rules stubbed to the old behaviour | **FAILED. 72 passed; 3 failed**, `TEST_EXIT:101` | `slice19-red.log` |
| tests | `cargo test` (slot, remote) | **75 passed**, 0 failed | `slice19-test.log`, `sdk-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` (slot, remote) | **CLIPPY_EXIT:0**, 0 warnings | `slice19-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | **FMT_EXIT:0** | — |
| SDK gate | `cargo horizon-mod check` (`BUILD_LOCAL=1`, local SDK base) | **TREE_CHECK_EXIT:0** — *"…uses 594 items of the API … Made for 11cd443."* | `slice19-tree-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **128,685 B**, SHA-256 `40a927d850cb5c3577c1f0136f6d759f7d643ce4864ab89edd7063169b355706`, **`cmp`-identical**; docs edited before the build | `slice19-build-1.log`, `slice19-build-2.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.19 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, **128,685 bytes**, `40a927d8…5706`, `FILE_CHECK_EXIT:0` | `slice19-build-2.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **71 files**, no `Cargo.lock` | — |
| fits, the pin | `cargo horizon-mod fits … --build 11cd4438…38be` | `11cd443  made for`, **FITS_PIN_EXIT:0** | `slice19-build-2.log` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8ac…ca4` | **FITS_OTHER_EXIT:1** — items removed since that build (`MenuScreenEvent.menu`, `profiling::Guard`); correctly refused | `slice19-build-2.log` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, tag `native-11cd443-877d9165219d`, `LAUNCHER_BUILD_EXIT:0` | `slice19-launcher-build.log` |
| in game | `build-slot.sh e2e … -- bash tools/e2e.sh` (`CONTROL_GAME=`, `BUILD_LOCAL=1`: the script names the campaign-root absolute path) | **PASS** + `EXIT:0` | `rftoolsstorage-e2e/e2e-ownerless.log` |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `e2e-ownerless-control.log` |
| selftest | `OWNERLESS_SELFTEST=1` (asserts the locked cell's star could NOT be removed) | **FAIL** + `EXIT:1` | `e2e-ownerless-selftest.log` |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=66 ok=66 missing-exit=0 bad-exit=0`, exit 0 | — |
| slice gate | `check-slice.py rftoolsstorage --strict` | exit 0 | — |

Scoped `BUILD_LOCAL=1` steps: `cargo horizon-mod check/build/fits` (the SDK
base is a local absolute path the remote runner cannot use — its first
forwarded attempt tried to download the SDK and was refused), the launcher
build, and the e2e legs (`tools/e2e.sh` names `/home/adlf/Desktop/...`).
Unit tests and clippy ran forwarded to the remote slot with `BUILD_LOCAL`
unset.

## 0r. The handheld tablet — version 0.2.18 (2026-11-25)

Slice 18 closes the gate 0.2.17's `### Next slice` left open: the jar's
`rftoolsstorage:tablet_scanner` is a real remote screen. The pin's item-keyed,
blockless menu surface is measured in `notes.md`, slice 18, and the plan is at
`ports/_shared/evidence/rftoolsstorage/SLICE-18-PLAN.md`. The tablet's right click
runs the **same** `scan_readout` a `/rftoolsstorage scan` runs (one `rfPerRequest`),
and opens a menu whose title is that reply and whose slots show its rows.
`PlayerRef::open_mod_menu` opened a server window but no client screen (the pin's
`native_screen` is block-bound), so the shipped surface is `ServerHost::open_menu`'s
typed title and item rows — deviation 20 in `notes.md`.

| Step | Command | Result | Log |
|---|---|---|---|
| red proof (rules) | `cargo test` with the four new rules stubbed | **FAILED. 70 passed; 4 failed**, `TEST_EXIT:101` | `slice18-red.log` |
| tests | `cargo test` | `running 74 tests` → **74 passed**, 0 failed (62 runtime + 8 glue + 4 new) | `sdk-test.log`, `slice18-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | **CLIPPY_EXIT:0**, 0 warnings | `slice18-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | **FMT_EXIT:0** | `slice18-fmt.log` |
| SDK gate | `cargo horizon-mod check` | **TREE_CHECK_EXIT:0** — *"… Made for 0a875da."* | `slice18-tree-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **126,777 B**, SHA-256 `1803baae4731657b0df53f0e5739f4af3b8d6353ac6839e3c0d8f665796d427b`, **`cmp`-identical**; docs edited before the build | `slice18-build-1.log`, `slice18-build-2.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.18 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **126,777 bytes**, `1803baae…427b`, `FILE_CHECK_EXIT:0` | `slice18-check.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **71 files**, no `Cargo.lock` | — |
| fits, the pin | `cargo horizon-mod fits … --build 0a875da91…51a` | `0a875da  made for`, **FITS_PIN_EXIT:0** (full SHA) | `slice18-fits.log` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8ac…ca4` | `0b14f8a  fits`, **FITS_OTHER_EXIT:0** | `slice18-fits.log` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, `LAUNCHER_BUILD_EXIT:0`, no stale `native-*` tag carrying this mod | `slice18-launcher-build.log` |
| in game | `build-slot.sh run … --step e2e -- … tools/e2e.sh` | **PASS** + `EXIT:0` | `rftoolsstorage-e2e/e2e-tablet.log` |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `e2e-tablet-control.log` |
| selftest | `TABLET_SELFTEST=1` (asserts the tablet saw dirt 32 and paid nothing) | **FAIL** + `EXIT:1` — *"the tablet named '… minecraft:stone 64 (4900/50000 FE)' and charged 100 FE …"* | `e2e-tablet-selftest.log` |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=52  ok=52  missing-exit=0  bad-exit=0`, exit 0 | — |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `74 passed`, R9) | — |
| recipe types | `python3 ports/tools/check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 | — |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS | — |

The TABLET phase's transcript (abridged; every `ctl` reply is in the log):

```
tablet rig radius: rftoolsstorage:storage_scanner: radius 2
tablet menu title: rftoolsstorage:storage_scanner: minecraft:stone 64 (4900/50000 FE)
tablet menu rows: minecraft:stone x64
tablet scan buffer: 5000 -> 4900
direct scan: rftoolsstorage:storage_scanner: minecraft:stone 64 (4800/50000 FE); buffer now 4800
tablet with no network: no scanner network in range
tablet with no network, screen: playing
```

The rig: scanner at radius 2, a chest two blocks away with 64 stone, buffer 5,000; the
tablet is given and selected, `ctl use-item` right-clicks it, and the title and slot 300
are parsed from `ctl screen` — the output id/count and the FE are asserted, not the
absence of an error. A direct `/rftoolsstorage scan` on the same scanner charges the same
100 FE for the same row (the differential); with the player 30 blocks away the tablet
answers `no scanner network in range` and no screen opens. The inverted
`TABLET_SELFTEST=1` asserts dirt 32 and no charge, and ends `FAIL:` + `EXIT:1`.

## 0q. The six saved recipes — version 0.2.17 (2026-11-24)

Slice 17 closes the gap `notes.md` carried since slice 15: the jar's
`CraftingGrid.recipes` — six saved recipes written by `storeRecipe`, loaded by
`selectRecipe` — are the modular storage's `recipes` compound (upstream's
`{Items, Result, Keep, Int}` shape for each of six slots), read and written by
`/rftoolsstorage recipes|save|load`. The visual ghost panel stays out (the pin has
no ghost slot kind). The artefact's rules and the gate measurement are in
`notes.md`, slice 17, and the plan is at
`ports/_shared/evidence/rftoolsstorage/SLICE-17-PLAN.md`.

| Step | Command | Result | Log |
|---|---|---|---|
| red proof (rules) | `cargo test` with the four new rules stubbed | **FAILED. 66 passed; 4 failed**, `TEST_EXIT:101` | `slice17-red.log` |
| tests | `cargo test` | `running 70 tests` → **70 passed**, 0 failed (62 runtime + 8 glue) | `sdk-test.log`, `slice17-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | **CLIPPY_EXIT:0**, 0 warnings | `slice17-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | **FMT_EXIT:0** | `slice17-fmt.log` |
| SDK gate | `cargo horizon-mod check` | **TREE_CHECK_EXIT:0** — *"…uses 564 items of the API (… 175 methods, 29 traits, 120 types). Made for 0a875da."* | `slice17-tree-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **120,267 B**, SHA-256 `1ddb0fe919428f04951bab900899ed3bd51e4377415a9c598091abb194c46bee`, **`cmp`-identical**; docs edited before the build | `slice17-build-1.log`, `slice17-build-2.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.17 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **120,267 bytes**, `1ddb0fe9…46bee`, **FILE_CHECK_EXIT:0** | `slice17-check.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical (`8c0d7d0c767b`) | — |
| fits, the pin | `cargo horizon-mod fits … --build 0a875da91…51a` | `0a875da  made for`, **FITS_PIN_EXIT:0** (full SHA: the GitHub releases API answered 404 for short names) | `slice17-fits.log` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8ac…ca4` | `0b14f8a  fits`, **FITS_OTHER_EXIT:0** | `slice17-fits.log` |
| launcher build | `ports/tools/launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, tag `native-0a875da-6c29106fa385`, exit 0 | `slice17-launcher-build.log` |
| in game | `build-slot.sh run --job W1-rftoolsstorage --port ports/rftoolsstorage --step e2e -- … tools/e2e.sh` | **PASS** + `EXIT:0` | `rftoolsstorage-e2e/e2e-savedrecipe.log` |
| control | the same leg on the Nightly without the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `e2e-savedrecipe-control.log` |
| selftest | `SAVEDRECIPE_SELFTEST=1` (asserts the loaded recipe made NO sticks) | **FAIL** + `EXIT:1` — *"sticks 88 -> 92 … so this inverted assertion fails as it must"* | `e2e-savedrecipe-selftest.log` |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=49  ok=49  missing-exit=0  bad-exit=0`, exit 0 | — |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `70 passed`, R9) | — |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | PASS | — |

The SAVEDRECIPE phase's transcript (abridged; every `ctl` reply is in the log):

```
saved recipes (fresh block): rftoolsstorage:modular_storage: saved recipes 1=empty, …, 6=empty
load a slot with no saved recipe: … slot 1 is empty
save slot 1: … saved slot 1: pattern 1=minecraft:oak_planks, 4=minecraft:oak_planks -> minecraft:stick x4
saved recipes key: [{Keep: 0b, Items: [{count: 1, id: "minecraft:oak_planks"}, {}, {}, {…}, …], Int: 0b, Result: {count: 4, id: "minecraft:stick"}}, {}, {}, {}, {}, {}]
load slot 1: … loaded slot 1: pattern 1=minecraft:oak_planks, 4=minecraft:oak_planks -> minecraft:stick x4
before the craft: sticks 88, storage planks 2
craft the loaded recipe: … crafted 4 minecraft:stick
after the craft: sticks 92, storage planks 0
saved recipes after the relaunch: … saved recipes 1=minecraft:stick x4, 2=empty, …, 6=empty
overwrite slot 1: … saved slot 1: pattern 1=minecraft:cobblestone -> no recipe
save slot 7: the recipe list has slots 1 to 6
recipes on a barrel: minecraft:barrel: not a modular storage
```

## 0p. The access fix — version 0.2.16 (2026-11-23)

Slice 16 is the registry reviewer's **blocked finding** (harmful code): the packaged `src/support.rs`
of 0.2.6–0.2.12 let the storage scanner **read, pull from and push into another player's inventory
without authorization**, and a delivery that failed could lose the items while still charging the FE.
The cited line in the published 0.2.12 archive is inside `on_run_mod_command` (the dispatcher that
takes a player-chosen `pos`); the code it describes is the walks' use of a neighbour's `ITEMS`
capability (`scan_found`/`cell_entries`, `pull_request`/`pull_to_player`,
`insert_to_inventories`/`inject_stack`), gated only by "within 8 blocks of the scanner" — while the box
reaches 20 blocks.

Fixed with what the pin exposes (measured in `ports/_shared/sdk/0a875da/api-source`):

- **the scanner's owner**: the placer's UUID saved as `owner` at `on_block_placed_by`; only the owner
  or an operator drives it in its level, and a scanner with no owner (`setblock`, a piston, a
  pre-0.2.16 block) keeps the reach rule (`runtime::scanner_open`);
- **the target**: every cell a walk touches must pass `Player.mayUseItemAt` for the caller and must
  carry no vanilla `Lock` (`BlockEntityRef::lock` — the engine's own per-container rule; it opens only
  for a matching item in hand, and a scanner presents none), `runtime::target_open`;
- **atomic delivery**: `runtime::Delivery` makes the request's price a function of what was
  **delivered**, and the pull, the give and the out-slot write run in **one** transaction, so a
  refused delivery keeps every item and leaves the buffer untouched.

No claim/ownership **query** exists at the pin (`can_entity_destroy` is a cancellable hook) and vanilla
containers have no owner, so the owner + `mayUseItemAt` + vanilla lock are the only authorization
primitives available; `can_unlock` (whether a held item matches a lock) is not exposed either, so a
locked container is closed to the scanner even for its key holder (recorded as deviation 18). The
0.2.13, 0.2.14 and 0.2.15 archives have the same pattern (the same helpers, `may_touch` as the only
gate); only 0.2.16 fixes it, and 0.2.6–0.2.12 stay removed from the entry at the reviewer's request.

| Step | Command | Result | Log |
|---|---|---|---|
| red proof (rules) | `cargo test` with `target_open` → `true`, `scanner_open` → the reach rule and `request_charge` ignoring `Delivery` | **FAILED. 62 passed; 3 failed**, `TEST_EXIT:101` | `slice16-red.log` |
| red proof (in game) | the `ACCESS` phase on the **0.2.15** game | **FAIL** + `EXIT:1` — *"the scan listed the locked chest's dirt: … minecraft:dirt 32, minecraft:stone 64 …"* | `rftoolsstorage-e2e/e2e-access-red.log` |
| tests | `cargo test` | `running 66 tests` → **66 passed**, 0 failed (58 runtime + 8 glue) | `sdk-test.log`, `slice16-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | **CLIPPY_EXIT:0**, 0 warnings | `slice16-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | **FMT_EXIT:0** | `slice16-fmt.log` |
| SDK gate | `cargo horizon-mod check` | **TREE_CHECK_EXIT:0** — *"… uses 562 items of the API (… 174 methods, 29 traits, 120 types). Made for 0a875da."* | `slice16-tree-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **115,966 B**, SHA-256 `68620ecd44b0b2a5422db08185daa6898bb2eeb534dc47fd44ad7656e1427f16`, **`cmp`-identical**; the README and the manifest were edited before the build | `slice16-build-1.log`, `slice16-build-2.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.16 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **115,966 bytes**, `68620ecd…7f16`, **FILE_CHECK_EXIT:0** | `slice16-check.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical (`d04480ab0847`) | — |
| fits, the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, **FITS_PIN_EXIT:0** | `slice16-fits.log` |
| fits, another build | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, **FITS_OTHER_EXIT:0** (after the local `Driver::Command` variant became `Caller` — the variant name false-failed `fits`, notes.md trap 5) | `slice16-fits.log` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, tag `native-0a875da-3034e5efc5e3`, exit 0 | `slice16-launcher-build.log` |
| in game | `build-slot.sh run --job W1-rftoolsstorage --port ports/rftoolsstorage --step e2e -- bash ports/rftoolsstorage/tools/e2e.sh` (`CONTROL_GAME=`) | **PASS** + `EXIT:0` | `rftoolsstorage-e2e/e2e-access.log` |
| control | the same leg on the Nightly **without** the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `e2e-access-control.log` |
| selftest (this slice) | `ACCESS_SELFTEST=1` (asserts the scan DID list the locked chest's dirt) | **FAIL** + `EXIT:1` — *"the scan listed the open chest's stone and NOT the locked chest's 32 dirt …"* | `e2e-access-selftest.log` |
| e2e gate | `python3 ports/tools/check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=46  ok=46  missing-exit=0  bad-exit=0`, exit 0 | — |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (`package matches the tree`, `66 passed`) | — |
| recipe types | `python3 ports/tools/check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 | — |
| skills gate | `python3 ports/tools/check-skills.py --notes ports/rftoolsstorage --strict` | PASS | — |

The ACCESS phase's transcript (abridged; the log has every `ctl` reply):

```
the locked chest's saved lock: {items: "minecraft:dirt"}
scan: rftoolsstorage:storage_scanner: minecraft:stone 64 (4900/50000 FE)          <- the locked chest's 32 dirt is hidden
contents locked: rftoolsstorage:storage_scanner: 16 102 -11 is not an inventory in the scan box
contents open: rftoolsstorage:storage_scanner: contents 14 102 -9: minecraft:stone 64
request dirt (only in the locked chest): … nothing to pull for minecraft:dirt (4900/50000 FE)
give dirt: … nothing to give for minecraft:dirt (4900/50000 FE)
insert: rftoolsstorage:storage_scanner: inserted 64 minecraft:stone (4880/50000 FE)   <- the open chest 64 -> 128, the locked one stays 32
routable off (locked): … 16 102 -11 is not an inventory in the scan box
select (locked): … 16 102 -11 is not an inventory in the scan box
scan as an adventure player: rftoolsstorage:storage_scanner: empty (4780/50000 FE)     <- mayUseItemAt refuses every cell
scan again as a creative player (the differential): … minecraft:stone 128 (4680/50000 FE)
scan after the unlock: … minecraft:dirt 32, minecraft:stone 128 (4580/50000 FE)       <- the lock, not a mood, hid it
```

The scanner-owner half is **unit-tested only** (`the_scanner_belongs_to_whoever_placed_it`): the
harness plays one player and that player is the single-player host, an operator, so no in-game leg can
produce a non-operator caller (notes.md, Slice 16 trap 3).

## 0o. The crafting grid's pattern and craft-from-storage — version 0.2.15 (2026-11-23)

Slice 15: the jar's **crafting grid** (`CraftingGridInventory` + `StorageCraftingTools`), whose nine
cells and output are **ghost** slots (a recipe memory: `getSlotLimit()` is 0). Measured at the pin:
there is **no ghost slot kind** (a mod menu declares `slots`/`data_slots`/`results`; `ModContainer`
has `slots`/`faces`/`inputs`/`outputs`/`menu`; `menu_slot_rules` answers only `may_place`/`max_stack`
on a real backing slot) and a mod menu has **no post-take hook** (`menu_clicked` is server menus and
fires only when nothing moved), so a real grid whose result slot consumes the grid cannot be
expressed. The slice carries the jar's own mechanic over the port's command surface (as slices
10–14 carry the scanner's GUI controls): the pattern is the block's saved `grid` key, read by
`/rftoolsstorage grid <pos>` (with the result `LevelRef::recipe_for` makes of it) and written cell by
cell (`grid <pos> <cell> <item>`, `grid <pos> clear`) — **locked storage only**, as the ghost cells
are — and the four craft buttons are `/rftoolsstorage craft <pos> <1|4|8|stack>`
(`StorageCraftingTools.craftItems`): upstream's count maths, the pattern matched by the game's own
recipe table, the ingredients taken from the **player's inventory first and then the locked
storage's** hundred slots (`InventoriesItemSource`'s order), every take and the give in one
transaction, the result (and the recipe's remainders, one a set) handed straight to the player, and a
cell the sources cannot fill failing the whole batch with `missing cell 1: …`. The slice plan, with
the ghost-slot measurement and the upstream reading, is
`ports/_shared/evidence/rftoolsstorage/SLICE-15-PLAN.md`. Ladder and package logs:
`ports/_shared/evidence/rftoolsstorage/`; game legs:
`ports/_shared/evidence/rftoolsstorage-e2e/`.

| Step | Command | Result | Log |
|---|---|---|---|
| red proof | `cargo test` with `craft_sets` 0, `pattern_needs` empty, `craft_plan` `Missing([])` and the five lines `""` | **FAILED. 57 passed; 4 failed**, `TEST_EXIT:101` | `slice15-red.log` |
| tests | `cargo test` | `running 62 tests` → **62 passed**, 0 failed, `TEST_EXIT:0` (55 runtime + 7 glue) | `sdk-test.log`, `slice15-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | `Finished`, **CLIPPY_EXIT:0**, 0 warnings | `slice15-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` after the wrapped test asserts and imports were formatted | `slice15-fmt.log` |
| SDK gate | `cargo horizon-mod check` | **TREE_CHECK_EXIT:0** — *"… 550 items of the API (5 Part kinds, 2 capabilitys, 154 fields or variants, 18 hooks, 52 hook arguments, 2 macros, 170 methods, 29 traits, 118 types). Made for 0a875da."* | `slice15-tree-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **110,241 B**, SHA-256 `ce7599e3f3c73f1f48b064d81b17427ee3131a25bb4f0679b93991fc1befc4ad`, **`cmp`-identical** (the README and the manifest description were edited before this build; the gate reads `package matches the tree`; a last `rustfmt` pass changed only `missing_line`'s layout, and the delivered file is the rebuild from that tree, with the ladder and all three legs re-run) | `slice15-build-1.log`, `slice15-build-2.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.15 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **110,241 bytes**, `ce7599e3…c4ad`, **FILE_CHECK_EXIT:0** | `slice15-check.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical in tree and package (`8fae404dd866`) | — |
| fits, the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, **FITS_PIN_EXIT:0** | `slice15-fits.log` |
| fits, another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, **FITS_OTHER_EXIT:0** | `slice15-fits.log` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` (no stale `native-*` tag carried this mod) | `Compiling rftoolsstorage (1 of 1)`, tag `native-0a875da-c98622f9c9b7`, **LAUNCHER_BUILD_EXIT:0** | `slice15-launcher-build.log` |
| in game | `build-slot.sh run --job W1-rftoolsstorage --port ports/rftoolsstorage --step e2e -- bash ports/rftoolsstorage/tools/e2e.sh` (`CONTROL_GAME=`) | **PASS** + `EXIT:0` | `rftoolsstorage-e2e/e2e-crafting.log` |
| control | the same leg on the Nightly **without** the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `e2e-crafting-control.log` |
| selftest (this slice) | `CRAFT_SELFTEST=1` (asserts the craft DID make the sticks) | **FAIL** + `EXIT:1` — *"the craft made 4 minecraft:stick from the planks in the pattern's cells 1 and 4 (sticks 0 -> 4) and the storage fell to 6 planks …"* | `e2e-crafting-selftest.log` |
| e2e gate | `python3 ports/tools/check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=42  ok=42  missing-exit=0  bad-exit=0`, exit 0 | — |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 (the nine checks, `package matches the tree` included) | — |
| recipe types | `python3 ports/tools/check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 | — |
| skills gate | `python3 ports/tools/check-skills.py --notes ports/rftoolsstorage --strict` | PASS | — |

The default leg's crafting phase (abridged; the log has every `ctl` reply):

```
the crafting rig's storage: rftoolsstorage:modular_storage: 8/6400 minecraft:oak_planks locked
pattern (fresh block): rftoolsstorage:modular_storage: pattern empty
craft with an empty pattern: rftoolsstorage:modular_storage: the pattern is empty
grid 1 cobblestone: rftoolsstorage:modular_storage: pattern 1=minecraft:cobblestone -> no recipe
craft with no recipe: rftoolsstorage:modular_storage: the pattern crafts nothing
grid 1 oak_planks: rftoolsstorage:modular_storage: pattern 1=minecraft:oak_planks -> minecraft:oak_button x1
grid 4 oak_planks: rftoolsstorage:modular_storage: pattern 1=minecraft:oak_planks, 4=minecraft:oak_planks -> minecraft:stick x4
saved grid key: [{count: 1, id: "minecraft:oak_planks"}, {}, {}, {count: 1, id: "minecraft:oak_planks"}, {}, {}, {}, {}, {}]
craft 1: rftoolsstorage:modular_storage: crafted 4 minecraft:stick
after craft 1: sticks 4, storage planks 6
craft 4: rftoolsstorage:modular_storage: crafted 4 minecraft:stick
craft 8: rftoolsstorage:modular_storage: crafted 8 minecraft:stick
craft stack with nothing to pull: rftoolsstorage:modular_storage: missing cell 1: 16 minecraft:oak_planks, cell 4: 16 minecraft:oak_planks
craft stack from 32 planks: rftoolsstorage:modular_storage: crafted 64 minecraft:stick
the player holds 2 planks, the storage 8
craft 1: rftoolsstorage:modular_storage: crafted 4 minecraft:stick
after the craft: the player holds 0 planks, the storage 8
unlock: rftoolsstorage:modular_storage: unlocked
craft on an unlocked storage: rftoolsstorage:modular_storage: missing cell 1: 1 minecraft:oak_planks, cell 4: 1 minecraft:oak_planks
grid 2 while unlocked: rftoolsstorage:modular_storage: lock the storage to change the pattern
lock again: rftoolsstorage:modular_storage: locked
pattern after the refused write: rftoolsstorage:modular_storage: pattern 1=minecraft:oak_planks, 4=minecraft:oak_planks -> minecraft:stick x4
pattern after the relaunch: rftoolsstorage:modular_storage: pattern 1=minecraft:oak_planks, 4=minecraft:oak_planks -> minecraft:stick x4
craft after the relaunch: rftoolsstorage:modular_storage: crafted 4 minecraft:stick
grid clear: rftoolsstorage:modular_storage: pattern empty
craft after the clear: rftoolsstorage:modular_storage: the pattern is empty
craft on a barrel (not a modular storage): minecraft:barrel: not a modular storage
```

The phase's rig: a fresh modular storage seeded through `/data merge block` with eight oak planks in
storage slot 0, a `storage_module0` in the card slot (100) and `locked: 1b`; the player's inventory
cleared. The player's planks go before the storage's (upstream's first source), the storage is inert
unlocked, the pattern survives a relaunch and a `clear`, and a barrel is refused. `CRAFT_SELFTEST=1`
inverts the first craft's assertion and the run ends `FAIL:` + `EXIT:1`.

## 0n. The scanner list's row contents view — version 0.2.14 (2026-11-23)

Slice 14: the list's **per-row contents** (`StorageScannerTileEntity.getInventoryForBlock`),
reached as `/rftoolsstorage contents <pos> <target>` and `/rftoolsstorage contents <pos> all`.
A cell lists that one inventory's contents — starred or **not**, because the single-row branch has no
`isRoutable` test; `all` is the list's first **"All routable"** line (upstream's `(-1, -1, -1)`
sentinel) and lists **only the starred** inventories, the `countItems(…, starred = true)` half of the
star. A listing is **not a request**: `getInventoryForBlock` never calls `consumeEnergy`, so
`contents` costs **no FE** and answers at an empty buffer, while `scan` stays the priced request
substitute (slice 5's deviation 1). The rows are the cells the scan found (in the box, not the
scanner, an item capability), so an outside cell, the scanner's own cell and an empty cell are
refused with `… is not an inventory in the scan box`. The saved sort orders the listing; the search
box stays `scan`'s typed argument. `scan` still lists the whole box (unchanged). Ladder and package
logs: `ports/_shared/evidence/rftoolsstorage/`; game legs:
`ports/_shared/evidence/rftoolsstorage-e2e/`.

| Step | Command | Result | Log |
|---|---|---|---|
| red proof | `cargo test` with `in_scan_box`/`contents_row` false and `contents_line`/`contents_refused_line` empty | **FAILED. 54 passed; 3 failed**, `TEST_EXIT:101` | `slice14-red.log` |
| tests | `cargo test` | `running 57 tests` → **57 passed**, 0 failed, `TEST_EXIT:0` (51 runtime + 6 glue) | `sdk-test.log`, `slice14-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | `Finished`, **CLIPPY_EXIT:0**, 0 warnings (the first run flagged `cloned_ref_to_slice_refs` in a new test; fixed with `std::slice::from_ref`) | `slice14-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` after the wrapped `contents_readout` match arm was formatted | `slice14-fmt.log` |
| SDK gate | `cargo horizon-mod check` | **TREE_CHECK_EXIT:0** — *"… 540 items of the API (5 Part kinds, 2 capabilitys, 149 fields or variants, 18 hooks, 52 hook arguments, 2 macros, 168 methods, 29 traits, 115 types). Made for 0a875da."* | `slice14-tree-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **101,409 B**, SHA-256 `4fde9c1eff9f97aea14f1324981d3c872e1b8d41d2155117dbe8d8bf22b53463`, **`cmp`-identical** (the first delivered build, 101,395 B / `8d839714…`, was rebuilt after the README's "What is not ported" line was corrected; `verify-sdk-package` had caught it as `differs: README.md`) | `slice14-build-1.log`, `slice14-build-2.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.14 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **101,409 bytes**, `4fde9c1e…3463`, **FILE_CHECK_EXIT:0** | `slice14-check.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical in tree and package (`2badcc21abb7`) | — |
| fits, the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, **FITS_PIN_EXIT:0** | `slice14-fits.log` |
| fits, another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, **FITS_OTHER_EXIT:0** | `slice14-fits.log` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` (the two stale `native-*` tags carrying 0.2.13 removed first) | `Compiling rftoolsstorage (1 of 1)`, tag `native-0a875da-3123db72eda1`, **LAUNCHER_BUILD_EXIT:0** | `slice14-launcher-build.log` |
| in game | `build-slot.sh run --job e2e-rftoolsstorage --step e2e -- bash ports/rftoolsstorage/tools/e2e.sh` (`CONTROL_GAME=`) | **PASS** + `EXIT:0` | `rftoolsstorage-e2e/e2e-contents.log` |
| control | the same leg on the Nightly **without** the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `e2e-contents-control.log` |
| selftest (this slice) | `CONTENTS_SELFTEST=1` (asserts the row view of B DID list 128) | **FAIL** + `EXIT:1` — *"the row view of B answered 'rftoolsstorage:storage_scanner: contents 13 102 0: minecraft:stone 128' for the 128 stone it holds …"* | `e2e-contents-selftest.log` |
| e2e gate | `python3 ports/tools/check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=39  ok=39  missing-exit=0  bad-exit=0`, exit 0 | — |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 | — |
| recipe types | `python3 ports/tools/check-recipe-types.py rftoolsstorage` | `rftoolsstorage: ok`, exit 0 | — |
| skills gate | `python3 ports/tools/check-skills.py --notes ports/rftoolsstorage --strict` | PASS | — |

The default leg's contents phase (abridged; the log has every `ctl` reply):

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

The brief's rig: scanner at S = 13,102,10, radius 2, A at S+2 on **x** holding 64 stone, B at S+2 on
**z** holding 128 stone, both starred, buffer **0**. The two rows answer differently (128 vs 64), so
the target selects the inventory; the buffer never moves (0 before and after two listings and three
refusals), which is the fail-capable half of "a listing is not a request"; un-starring B drops it from
the all row while **B's own row still lists its 128**, the single-row branch's missing `isRoutable`
test; with nothing starred the all row is `empty` and starring B alone lists 128; and an outside
cell, the scanner's own cell and an empty cell are each refused with the same reason.
`CONTENTS_SELFTEST=1` inverts the first assertion and the run ends `FAIL:` + `EXIT:1`.

## 0m. The scanner's export choice — version 0.2.13 (2026-11-23)

Slice 13: the GUI's "Export to current container" choice (`StorageScannerData.exportC`,
the saved `exportc` flag) reached as `/rftoolsstorage export <pos> <current|first>`, plus
the list's selected row (`getInventoryForBlock`'s `lastSelectedInventory`) reached as
`/rftoolsstorage select <pos> <target>`. Under `current` the tick's **GUI-slot** stack goes
only into the selected inventory and, as upstream's `injectStackInternal` returns there,
never falls through to the starred walk; `first` (the default) is that walk. The selection
is saved with the block — upstream's field is transient, so a relaunch would silently
change where items go (notes.md, deviation 11) — under the port's `selected` key, in the
`{c: [I; x, y, z]}` shape a star entry has; the mode uses upstream's own `exportc` key.
The selected row does not change the readout: `scan` still lists the whole box (the list
widget remains a gap). The slice plan, with the gap line and the upstream reading, is
`ports/_shared/evidence/rftoolsstorage/SLICE-13-PLAN.md`. Ladder and package logs:
`ports/_shared/evidence/rftoolsstorage/`; game legs:
`ports/_shared/evidence/rftoolsstorage-e2e/`.

| Step | Command | Result | Log |
|---|---|---|---|
| red proof | `cargo test` with `word`/`from_word`/`export_line`/`selection_line` stubbed, `saved` false, `from_saved` always `First`, `export_route` always `Walk` | **FAILED. 50 passed; 3 failed**, `TEST_EXIT:101` | `slice13-red.log` |
| tests | `cargo test` | `running 54 tests` → **54 passed**, 0 failed, `TEST_EXIT:0` (48 runtime + 6 glue) | `sdk-test.log`, `slice13-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | `Finished`, **CLIPPY_EXIT:0**, 0 warnings | `slice13-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` after the import wrapping and one join were formatted | `slice13-fmt.log` |
| SDK gate | `cargo horizon-mod check` | **TREE_CHECK_EXIT:0** — *"… 540 items of the API (5 Part kinds, 2 capabilitys, 149 fields or variants, 18 hooks, 52 hook arguments, 2 macros, 168 methods, 29 traits, 115 types). Made for 0a875da."* | `slice13-tree-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **98,817 B**, SHA-256 `f89f5974f411cf012a7c5a28242185e630bd6c9ffa726939863ceb1197baeb83`, **`cmp`-identical** (the packed README was corrected after the first leg; `slice13-readme-delta.log` proves that rebuild changed only `README.md`, and the three legs were re-run on the delivered file) | `slice13-build-1.log`, `slice13-build-2.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.13 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **98,817 bytes**, `f89f5974…eb83`, **FILE_CHECK_EXIT:0** | `slice13-check.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical in tree and package (`9af88f59eccb`) | — |
| fits, the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, **FITS_PIN_EXIT:0** | `slice13-fits.log` |
| fits, another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, **FITS_OTHER_EXIT:0** | `slice13-fits.log` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, tag `native-0a875da-f2d820a6f1ad`, **LAUNCHER_BUILD_EXIT:0** | `slice13-launcher-build.log` |
| in game | `build-slot.sh run --job e2e-rftoolsstorage --step e2e -- bash ports/rftoolsstorage/tools/e2e.sh` (`CONTROL_GAME=`) | **PASS** + `EXIT:0` | `rftoolsstorage-e2e/e2e-export.log` |
| control | the same leg on the Nightly **without** the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `e2e-export-control.log` |
| selftest (this slice) | `EXPORT_SELFTEST=1` (asserts the selected chest DID take the stack) | **FAIL** + `EXIT:1` — *"the current-container export sent the 64 stone to the selected B (64) and left A empty (0) for one rfPerInsert (energy 4980) …"* | `e2e-export-selftest.log` |
| e2e gate | `python3 ports/tools/check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=36  ok=36  missing-exit=0  bad-exit=0`, exit 0 | — |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 | — |
| skills gate | `python3 ports/tools/check-skills.py --notes ports/rftoolsstorage --strict` | PASS | — |

The default leg's export phase (abridged; the log has every `ctl` reply):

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

The brief's rig: scanner at S, radius 2, two empty chests two blocks away — A at S+2 on x,
B at S+2 on z (B first in the x-major walk), both starred. The flag is absent on a fresh
scanner and `1b` after `export current`; the first tick puts the 64 stone in the selected
B only (A 0) for exactly one `rfPerInsert` (5,000 → 4,980); `select A` sends the next
stack to A while B keeps its 64; the mode and the selection survive quit + re-entry
(`exportc` 1b, `selected` = A) and still route; a **selected full barrel** leaves the 64
in the slot with A and B unchanged (no fall-through — a walk would have taken it); and
`export first` saves `0b` and routes that same stack to the walk's first starred cell
(B 128). `EXPORT_SELFTEST=1` inverts the first assertion and the run ends `FAIL:` +
`EXIT:1`; the first reaching run is kept as `e2e-export-first-run.log` because its extra
buffer assertion found the tick-charge trap.

## 0l. The scanner's routable star list — version 0.2.12 (2026-11-23)

Slice 12: the GUI's per-inventory star (`GuiStorageScanner.addStorageLine`'s
"Routable: Yes/No") reached as `/rftoolsstorage routable <pos> <target> <on|off>`.
The set is upstream's `routable` list in the scanner's saved compound, one
`{c: [I; x, y, z]}` compound a starred cell, and it starts **empty**
(`StorageScannerTileEntity`'s `routable = new HashSet<>()`): a fresh scanner routes
nothing until an inventory is starred, while `scan` still lists every inventory in
the box (`getInventoryForBlock`/`countItems` pass `starred = false`). Every routing
walk (`scan_targets`: the tick, the request, the give and the insert's
`checkForRoutableInventories`) filters by the set. The XNet per-path
`InventoryAccessSettings` stay a gap. The slice plan, with the gap line and the
upstream reading, is `ports/_shared/evidence/rftoolsstorage/SLICE-12-PLAN.md`.
Ladder and package logs: `ports/_shared/evidence/rftoolsstorage/`; game legs:
`ports/_shared/evidence/rftoolsstorage-e2e/`.

| Step | Command | Result | Log |
|---|---|---|---|
| red proof | `cargo test` with `is_routable`/`star`/`routable_line` stubbed and `routing_target` ignoring the star | **FAILED. 46 passed; 3 failed**, `TEST_EXIT:101` | `slice12-red.log` |
| tests | `cargo test` | `running 50 tests` → **50 passed**, 0 failed, `TEST_EXIT:0` (45 runtime + 5 glue) | `sdk-test.log`, `slice12-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | `Finished`, **CLIPPY_EXIT:0**, 0 warnings | `sdk-clippy.log`, `slice12-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` after the two wrapping diffs the first check listed were formatted | `slice12-fmt.log` |
| SDK gate | `cargo horizon-mod check` | **TREE_CHECK_EXIT:0** — *"… 540 items of the API (5 Part kinds, 2 capabilitys, 149 fields or variants, 18 hooks, 52 hook arguments, 2 macros, 168 methods, 29 traits, 115 types). Made for 0a875da."* | `slice12-tree-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **95,274 B**, SHA-256 `d194c73b31d2d3e2b3bf60e9ed3b727a2feac90e26ff33cf2234fbd3df47991b`, **`cmp`-identical** | `slice12-build-1.log`, `slice12-build-2.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.12 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **95,274 bytes**, `d194c73b…991b`, **FILE_CHECK_EXIT:0** | `slice12-check.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical in tree and package (`7522c53c…a7c`) | — |
| fits, the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, **FITS_PIN_EXIT:0** | `slice12-fits.log` |
| fits, another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, **FITS_OTHER_EXIT:0** | `slice12-fits.log` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, tag `native-0a875da-d4df6925a64a`, **LAUNCHER_BUILD_EXIT:0** | `slice12-launcher-build.log` |
| in game | `build-slot.sh run --job e2e-rftoolsstorage --step e2e -- bash ports/rftoolsstorage/tools/e2e.sh` (`CONTROL_GAME=`) | **PASS** + `EXIT:0` | `rftoolsstorage-e2e/e2e-routable.log` |
| control | the same leg on the Nightly **without** the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `e2e-routable-control.log` |
| selftest (this slice) | `ROUTABLE_SELFTEST=1` (asserts the un-starred chest DID take the stack) | **FAIL** + `EXIT:1` — *"the un-starred chest A stayed empty (0) and the starred B took the 64 stone (energy 4980) …"* | `e2e-routable-selftest.log` |
| e2e gate | `python3 ports/tools/check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=32  ok=32  missing-exit=0  bad-exit=0`, exit 0 | — |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 | — |
| skills gate | `python3 ports/tools/check-skills.py --notes ports/rftoolsstorage --strict` | PASS | — |

The default leg's star phase (abridged; the log has every `ctl` reply):

```
saved routable (default): Found no elements matching routable
no star: in-slot 64, A 0, B 0, energy 0
star B: rftoolsstorage:storage_scanner: routable 12 102 3 on
star A: rftoolsstorage:storage_scanner: routable 14 102 1 on
un-star A: rftoolsstorage:storage_scanner: routable 14 102 1 off
saved routable (B only): 12, 102, 1 has the following block data: [{c: [I; 12, 102, 3]}]
B starred, A unstarred: in-slot '', A 0, B 64, energy 4980
scan with A unstarred: rftoolsstorage:storage_scanner: minecraft:dirt 32, minecraft:stone 64 (4900/50000 FE)
A re-starred, B unstarred: in-slot '', A 96, B 64, energy 4980
saved routable after the relaunch: 12, 102, 1 has the following block data: [{c: [I; 14, 102, 1]}]
after the relaunch: in-slot '', A 160, B 64, energy 4980
```

The brief's rig: scanner at S, radius 2, two empty chests two blocks away — A at
S+2 on x, B at S+2 on z (different axes, so they do not join into a double chest;
B is first in the x-major walk). The default set is empty, so the tick's one paid
attempt (`energy: 20` → 0) moves nothing; starring B and un-starring A routes the
very stack that stayed to B (64) for one `rfPerInsert` (5,000 → 4,980); A's 32
dirt, seeded after the walk, is still in the scan (the star filters routing, not
the list); re-starring A and un-starring B makes A the recipient (96) while B stays
64; and the saved list (`[{c: [I; 14, 102, 1]}]`, A only) and the walk both
survive a relaunch (A 160). `ROUTABLE_SELFTEST=1` inverts the routing assertion and
the run ends `FAIL:` + `EXIT:1`.

## 0k. The scan list's sort choice — version 0.2.11 (2026-11-23)

Slice 11: `SortingMode` reached as `/rftoolsstorage sort <pos> <mode>` — the GUI
list's sort, saved in the scanner's compound under upstream's `sortMode` key and
applied by `scan`. `Amount+`/`Amount-` sort by the merged count and are stable
(equal counts keep the walk's first-seen order); `Mod` groups the namespace then
the item id; `Name` is the id order and the default; `Tag` is
`blocked(no item-tag enumeration)` — the SDK's `Tags` service answers only
item-in-named-tag membership, not an item's tags, which `findLargestTag` needs.
The slice plan, with the gap line and the upstream reading, is
`ports/_shared/evidence/rftoolsstorage/SLICE-11-PLAN.md`. Ladder and package
logs: `ports/_shared/evidence/rftoolsstorage/`; game legs:
`ports/_shared/evidence/rftoolsstorage-e2e/`.

| Step | Command | Result | Log |
|---|---|---|---|
| red proof | `cargo test` with `description`/`serialized_name`/`from_description`/`from_saved`/`available`/`sort_found` stubbed | **FAILED. 42 passed; 4 failed**, `TEST_EXIT:101` | `slice11-red.log` |
| tests | `cargo test` | `running 46 tests` → **46 passed**, 0 failed, `TEST_EXIT:0` (42 runtime + 4 glue) | `sdk-test.log`, `slice11-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | `Finished`, **CLIPPY_EXIT:0**, 0 warnings | `sdk-clippy.log`, `slice11-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `slice11-fmt.log` |
| SDK gate | `cargo horizon-mod check` | **TREE_CHECK_EXIT:0** — *"… 537 items of the API (5 Part kinds, 2 capabilitys, 147 fields or variants, 18 hooks, 52 hook arguments, 2 macros, 167 methods, 29 traits, 115 types). Made for 0a875da."* | `slice11-tree-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **91,952 B**, SHA-256 `7820eeccb3d40fba47ef72041bce5c39a216d700dd1cd43756c10af7ba4979a8`, **`cmp`-identical** | `slice11-build-1.log`, `slice11-build-2.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.11 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **91,952 bytes**, `7820eecc…79a8`, **FILE_CHECK_EXIT:0** | `sdk-check.log`, `slice11-check.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical in tree and package (`2417ab53a2fb`) | — |
| fits, the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, **FITS_PIN_EXIT:0** | `sdk-fits.log`, `slice11-fits.log` |
| fits, another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, **FITS_OTHER_EXIT:0** | `sdk-fits.log`, `slice11-fits.log` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, tag `native-0a875da-a6e0d2c73be2`, **LAUNCHER_BUILD_EXIT:0** | `slice11-launcher-build.log` |
| in game | `build-slot.sh run --job e2e-rftoolsstorage --step e2e -- bash ports/rftoolsstorage/tools/e2e.sh` (`CONTROL_GAME=`) | **PASS** + `EXIT:0` | `rftoolsstorage-e2e/e2e-sort.log` |
| control | the same leg on the Nightly **without** the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `e2e-sort-control.log` |
| selftest (this slice) | `SORT_SELFTEST=1` (asserts the `Amount-` reply did start with stone) | **FAIL** + `EXIT:1` — *"the Amount- scan started with minecraft:dirt 64 and not the stone 32 …"* | `e2e-sort-selftest.log` |
| e2e gate | `python3 ports/tools/check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=28  ok=28`, exit 0 | — |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 | — |
| skills gate | `python3 ports/tools/check-skills.py --notes ports/rftoolsstorage --strict` | PASS | — |

The default leg's sort phase (abridged; the log has every `ctl` reply):

```
== THE SORT CHOICE: the GUI list's sort — Amount+, Amount-, Mod, Name (Tag is blocked at this pin) ==
  chest at 18,102,-6: 32 x minecraft:stone
  chest at 19,102,-6: 64 x minecraft:dirt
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

The brief's rig: a chest at S+2 holding 32 stone, one at S+3 holding 64 dirt, the
buffer at 5,000, radius 3. The same two chests answer dirt-first under `Amount-`
and stone-first under `Amount+` (the order is the mode, not the rig); `Name`
answers the dirt first again (the differential against `Amount+`); and the third
chest's `rftoolsstorage:storage_module0` sorts after both `minecraft:` kinds under
`Mod`. The saved compound reads `AMOUNT_DESCENDING`, and the relaunch leg sets
`Amount-` on the restored search rig, quits and re-enters, and reads
`minecraft:stone 64, minecraft:dirt 32` back with `sortMode` still
`AMOUNT_DESCENDING`.

## 0j. The scan's search filter — version 0.2.10 (2026-11-23)

Slice 10: `StorageScannerTileEntity.getMatcher` / `makeSearchPredicate` reached as
`/rftoolsstorage scan <pos> [query]` — the GUI list's search box. Every
whitespace-separated word must match (upstream ANDs the predicates): `@modid` is a
**prefix** test on the item's namespace (`startsWith`), anything else a
case-insensitive contains on the item's name; an empty query matches everything.
The price is unchanged — one `rfPerRequest`, charged before the walk and also when
the query matches nothing (`empty`). The slice plan, with the gap line and the
upstream reading, is `ports/_shared/evidence/rftoolsstorage/SLICE-10-PLAN.md`.
Ladder and package logs: `ports/_shared/evidence/rftoolsstorage/`; game legs:
`ports/_shared/evidence/rftoolsstorage-e2e/`.

| Step | Command | Result | Log |
|---|---|---|---|
| red proof | `cargo test` with `matches_search`, `search_namespace`, `search_name` stubbed | **FAILED. 39 passed; 4 failed**, `TEST_EXIT:101` | `slice10-red.log` |
| tests | `cargo test` | `running 43 tests` → **43 passed**, 0 failed, `TEST_EXIT:0` (39 runtime + 4 glue) | `sdk-test.log`, `slice10-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | `Finished`, **CLIPPY_EXIT:0**, 0 warnings | `sdk-clippy.log`, `slice10-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `slice10-fmt.log` |
| SDK gate | `cargo horizon-mod check` | **TREE_CHECK_EXIT:0** — *"… 537 items of the API (5 Part kinds, 2 capabilitys, 147 fields or variants, 18 hooks, 52 hook arguments, 2 macros, 167 methods, 29 traits, 115 types). Made for 0a875da."* | `slice10-tree-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **88,702 B**, SHA-256 `1aadf54d967054073d7b0898e1c6b60005829440d54105bb69296543d494f868`, **`cmp`-identical** | `slice10-build-1.log`, `slice10-build-2.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.10 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **88,702 bytes**, `1aadf54d…f868`, **FILE_CHECK_EXIT:0** | `sdk-check.log`, `slice10-check.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical in tree and package (`be8bc239…20a3`) | `sdk-sha256.txt` |
| fits, the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, **FITS_PIN_EXIT:0** (sha printed in the log) | `sdk-fits.log`, `slice10-fits.log` |
| fits, another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, **FITS_OTHER_EXIT:0** | `sdk-fits.log`, `slice10-fits.log` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, tag `native-0a875da-7094a7593c52`, **LAUNCHER_BUILD_EXIT:0** | `slice10-launcher-build.log` |
| in game | `build-slot.sh run --job W1-rftoolsstorage --step e2e -- bash ports/rftoolsstorage/tools/e2e.sh` (`CONTROL_GAME=`) | **PASS** + `EXIT:0` | `rftoolsstorage-e2e/e2e-scanfilter.log` |
| control | the same leg on the Nightly **without** the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `e2e-scanfilter-control.log` |
| selftest (this slice) | `SCAN_SELFTEST=1` (asserts the `dirt` query did list the stone) | **FAIL** + `EXIT:1` — *"the 'dirt' query listed only minecraft:dirt 32 and not the stone 64 two blocks away …"* | `e2e-scanfilter-selftest.log` |
| e2e gate | `python3 ports/tools/check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=25  ok=25`, exit 0 | — |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 | — |
| skills gate | `python3 ports/tools/check-skills.py --notes ports/rftoolsstorage --strict` | PASS | — |

The default leg's filter phase (abridged; the log has every `ctl` reply):

```
== THE SCAN FILTER: the GUI list's search box — every word is '@modid' (a namespace prefix) or a case-insensitive name contains ==
scan @minecraft: rftoolsstorage:storage_scanner: minecraft:dirt 32, minecraft:stone 64 (4900/50000 FE); buffer now 4900
scan dirt: rftoolsstorage:storage_scanner: minecraft:dirt 32 (4800/50000 FE); buffer now 4800
scan stone: rftoolsstorage:storage_scanner: minecraft:stone 64 (4700/50000 FE); buffer now 4700
scan @nomatch: rftoolsstorage:storage_scanner: empty (4600/50000 FE); buffer now 4600
== the unfiltered scan still lists both — the differential for the filter ==
scan (no query): rftoolsstorage:storage_scanner: minecraft:dirt 32, minecraft:stone 64 (4500/50000 FE); buffer now 4500
```

The rig is the brief's: the scanner at S with radius 3, a chest at S+2 holding 64
stone, a chest at S+3 holding 32 dirt, the buffer reset to 5,000. `@minecraft`
lists both kinds while `dirt` and `stone` each list one, the buffer falls by
exactly 100 for every query (including the `empty` one), and the unfiltered scan
after them lists both again — the differential that proves the filter did the
removal. The fail-capable assertion is the inverted leg:

```
== SCAN_SELFTEST: assert the 'dirt' query DID list the stone (must fail) ==
FAIL: the 'dirt' query listed only minecraft:dirt 32 and not the stone 64 two blocks away (rftoolsstorage:storage_scanner: minecraft:dirt 32 (4800/50000 FE)), so this inverted assertion fails as it must
EXIT:1
```

## 0i. The scanner's insert-from-screen path — version 0.2.9 (2026-11-22)

Slice 9: `StorageScannerTileEntity.injectStackFromScreen` reached as
`/rftoolsstorage insert <pos> <item> [count]` — the player's stack pushed into the
scanned inventories in scan order, `rfPerInsert` (20 FE) charged **only when the
stack emptied**, `checkForRoutableInventories` refusing a box with no inventory,
the win checked before the walk and **no out slot at all** (the path is the player's
inventory). The slice plan, with the gap line and the upstream reading, is
`ports/_shared/evidence/rftoolsstorage/SLICE-9-PLAN.md`. Ladder and package logs:
`ports/_shared/evidence/rftoolsstorage/`; game legs:
`ports/_shared/evidence/rftoolsstorage-e2e/`.

| Step | Command | Result | Log |
|---|---|---|---|
| red proof | `cargo test` with `insert_price`, `insert_amount`, `insert_charge` and the four reply lines stubbed | **FAILED. 37 passed; 2 failed**, `TEST_EXIT:101` | `slice9-red.log` |
| tests | `cargo test` | `running 39 tests` → **39 passed**, 0 failed, `TEST_EXIT:0` (35 runtime + 4 glue) | `sdk-test.log`, `slice9-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | `Finished`, **CLIPPY_EXIT:0**, 0 warnings | `sdk-clippy.log`, `slice9-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `slice9-fmt.log` |
| SDK gate | `cargo horizon-mod check` | **TREE_CHECK_EXIT:0** — *"… 533 items of the API (5 Part kinds, 2 capabilitys, 147 fields or variants, 18 hooks, 52 hook arguments, 2 macros, 163 methods, 29 traits, 115 types). Made for 0a875da."* | `slice9-tree-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **86,850 B**, SHA-256 `f6db89ae783957109af86c926f3a8db592401b77f39cce7eed5a2763189e46ef`, **`cmp`-identical** | `slice9-build-1.log`, `slice9-build-2.log` |
| package, reproduced | a third build of the delivered tree `cmp`ed against the delivered file (2026-11-23) | same **86,850 B** / `f6db89ae…46ef`, `CMP:identical` | `slice9-rebuild-cmp.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.9 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **86,850 bytes**, `f6db89ae…46ef`, **FILE_CHECK_EXIT:0** | `sdk-check.log`, `slice9-check.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical in tree and package (`72720fac…d9cb`) | `sdk-sha256.txt` |
| fits, the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, **FITS_EXIT:0** (sha printed in the log) | `sdk-fits.log`, `slice9-fits.log` |
| fits, another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, **FITS_EXIT:0** | `sdk-fits.log`, `slice9-fits.log` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, tag `native-0a875da-aa79a9d1a5ef`, **LAUNCHER_BUILD_EXIT:0** | `slice9-launcher-build.log` |
| in game | `build-slot.sh run --job W1-rftoolsstorage --step e2e -- bash ports/rftoolsstorage/tools/e2e.sh` (`CONTROL_GAME=`) | **PASS** + `EXIT:0` | `rftoolsstorage-e2e/e2e-insert.log` |
| control | the same leg on the Nightly **without** the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `e2e-insert-control.log` |
| selftest (this slice) | `INSERT_SELFTEST=1` (asserts the insert did not move the stone) | **FAIL** + `EXIT:1` — *"the insert moved 64 stone from the player into the chest (player 64 -> 0, chest 0 -> 64) and charged one rfPerInsert (5000 -> 4980) …"* | `e2e-insert-selftest.log` |
| e2e gate | `python3 ports/tools/check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=22  ok=22`, exit 0 | — |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 | — |
| skills gate | `python3 ports/tools/check-skills.py --notes ports/rftoolsstorage --strict` | PASS | — |

The default leg's insert phases (abridged; the log has every `ctl` reply):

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

The fail-capable assertion is the inverted leg:

```
== INSERT_SELFTEST: assert the insert did NOT move the stone into the chest (must fail) ==
FAIL: the insert moved 64 stone from the player into the chest (player 64 -> 0, chest 0 -> 64) and charged one rfPerInsert (5000 -> 4980), so this inverted assertion fails as it must
EXIT:1
```

## 0h. The scanner's give-from-screen path — version 0.2.8 (2026-11-22)

Slice 8: `StorageScannerTileEntity.giveToPlayerFromScreen` reached as
`/rftoolsstorage give <pos> <item> [single]` — the **whole** `rfPerRequest` for one
item or a stack, the item's own stack size (or exactly one with `single`), the scan
walk's pull, and the stack handed straight to the player with **no out slot at all**
(no guard, no fallback). The slice plan, with the gap line and the upstream reading,
is `ports/_shared/evidence/rftoolsstorage/SLICE-8-PLAN.md`. Ladder and package logs:
`ports/_shared/evidence/rftoolsstorage/`; game legs:
`ports/_shared/evidence/rftoolsstorage-e2e/`.

| Step | Command | Result | Log |
|---|---|---|---|
| red proof | `cargo test` with `give_price`, `give_amount` and the two reply lines stubbed | **FAILED. 35 passed; 2 failed**, `TEST_EXIT:101` | `slice8-red.log` |
| tests | `cargo test` | `running 37 tests` → **37 passed**, 0 failed, `TEST_EXIT:0` | `sdk-test.log`, `slice8-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | `Finished`, **CLIPPY_EXIT:0**, 0 warnings | `sdk-clippy.log`, `slice8-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `slice8-fmt.log` |
| SDK gate | `cargo horizon-mod check` | **TREE_CHECK_EXIT:0** — *"… 531 items of the API (5 Part kinds, 2 capabilitys, 146 fields or variants, 18 hooks, 52 hook arguments, 2 macros, 162 methods, 29 traits, 115 types). Made for 0a875da."* | `slice8-tree-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **83,938 B**, SHA-256 `150e9784930d2ce7e5ee010219587338bee217b188f37d77ec63e4a6da4ddec8`, **`cmp`-identical** (`CMP:identical`) | `slice8-build-1.log`, `slice8-build-2.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.8 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **83,938 bytes**, `150e9784…ddec8`, **CHECK_EXIT:0** | `sdk-check.log`, `slice8-check.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical in tree and package (`2bf370d9a5a9`) | `sdk-sha256.txt` |
| fits, the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, **FITS_PIN_EXIT:0** | `sdk-fits.log`, `slice8-fits.log` |
| fits, another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, **FITS_OTHER_EXIT:0** | `sdk-fits.log`, `slice8-fits.log` |
| launcher build | `BUILD_LOCAL=1 ports/tools/launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, tag `native-0a875da-6ba7644ca185`, **LAUNCHER_BUILD_EXIT:0** | `slice8-launcher-build.log` |
| in game | `build-slot.sh run --job W1-rftoolsstorage --step e2e -- bash ports/rftoolsstorage/tools/e2e.sh` | **PASS** + `EXIT:0` | `rftoolsstorage-e2e/e2e-give.log` |
| control | the same leg on the Nightly **without** the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `e2e-give-control.log` |
| selftest (this slice) | `GIVE_SELFTEST=1` (asserts the give did not hand the stone over) | **FAIL** + `EXIT:1` — *"the give handed 64 stone to the player (chest 64 -> 0, player holds 64) and charged 100 FE (5000 -> 4900) …"* | `e2e-give-selftest.log` |
| e2e gate | `python3 ports/tools/check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=19  ok=19`, exit 0 | — |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 | — |
| skills gate | `python3 ports/tools/check-skills.py --notes ports/rftoolsstorage --strict` | PASS | — |

The default leg's give phases (abridged; the log has every `ctl` reply):

```
== THE GIVE PATH: /rftoolsstorage give <pos> minecraft:stone hands the stack straight to the player ==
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

The out slot is the differential: the same dirt that makes a `request` answer *"the out
slot holds minecraft:dirt; request refused"* is not even consulted by the give, which is
the `giveToPlayerFromScreen` path the slice carries. The inverted assertion:

```
== GIVE_SELFTEST: assert the give did NOT hand the stone over (must fail) ==
FAIL: the give handed 64 stone to the player (chest 64 -> 0, player holds 64) and charged 100 FE (5000 -> 4900), so this inverted assertion fails as it must
EXIT:1
```

## 0f. The scanner's request path — version 0.2.7 (2026-11-22)

Slice 7: `StorageScannerTileEntity.requestStack` reached as
`/rftoolsstorage request <pos> <item> [<count>]` — the price (an explicit count a
tenth of `rfPerRequest`, a whole stack the full price), the out slot's guard, the
scan walk's pull, the charge only when something came out, and the reference's
straight-to-inventory default (`give_stack`, as `/give`). Ladder and package logs:
`ports/_shared/evidence/rftoolsstorage/`; game legs:
`ports/_shared/evidence/rftoolsstorage-e2e/`. The slice plan, with the gap line
and the upstream reading, is
`ports/_shared/evidence/rftoolsstorage/SLICE-7-PLAN.md`.

| Step | Command | Result | Log |
|---|---|---|---|
| red proof | `cargo test` with the four request rules stubbed | **FAILED. 32 passed; 3 failed**, `TEST_EXIT:101` | `slice7-red.log` |
| tests | `cargo test` | `running 35 tests` → **35 passed**, 0 failed, `TEST_EXIT:0` | `sdk-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | `Finished`, **CLIPPY_EXIT:0**, 0 warnings | `sdk-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `slice7-fmt.log` |
| SDK gate | `cargo horizon-mod check` | **TREE_CHECK_EXIT:0** — *"… 526 items of the API (5 Part kinds, 2 capabilitys, 142 fields or variants, 18 hooks, 52 hook arguments, 2 macros, 162 methods, 29 traits, 114 types). Made for 0a875da."* | `slice7-tree-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **82,134 B**, SHA-256 `bf1094cef2e24b7aba521f74b103b672836eddc3209d5664167942c911391057`, **`cmp`-identical** (`CMP:identical`) | `slice7-build-1.log`, `slice7-build-2.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.7 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **82,134 bytes**, `bf1094ce…1057`, **CHECK_EXIT:0** | `sdk-check.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical in tree and package (`0b9899ac95c6`) | `sdk-sha256.txt` |
| fits, the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, **FITS_PIN_EXIT:0** | `sdk-fits.log` |
| fits, another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, **FITS_OTHER_EXIT:0** | `sdk-fits.log` |
| launcher build | `ports/tools/launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, **LAUNCHER_BUILD_EXIT:0** | `slice7-launcher-build.log` |
| in game | `build-slot.sh run --job W1-rftoolsstorage --step e2e -- bash ports/rftoolsstorage/tools/e2e.sh` | **PASS** + `EXIT:0` | `rftoolsstorage-e2e/e2e-request.log` |
| control | the same leg on the Nightly **without** the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `e2e-request-control.log` |
| selftest (slice 6) | `SELFTEST=1` (asserts the tick did not move the stone) | **FAIL** + `EXIT:1` | `e2e-request-selftest.log` |
| selftest (this slice) | `REQUEST_SELFTEST=1` (asserts the request did not pull) | **FAIL** + `EXIT:1` — *"the request pulled 32 stone out of the chest (128 -> 96) and charged 10 FE (5000 -> 4990) …"* | `e2e-request-selftest-request.log` |
| e2e gate | `python3 ports/tools/check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=16  ok=16`, exit 0 | — |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 | — |
| skills gate | `python3 ports/tools/check-skills.py --notes ports/rftoolsstorage --strict` | PASS | — |

The default leg's transcript (abridged; the log has every `ctl` reply):

```
== THE REQUEST PATH: /rftoolsstorage request <pos> minecraft:stone 32 pulls from the chest ==
before the request: chest 128 stone, energy 5000, player stone 0
request 32 stone: rftoolsstorage:storage_scanner: pulled 32 minecraft:stone (4990/50000 FE)
after the request: chest 96 stone, energy 4990, player stone 32
== a request for a kind nothing holds refuses and charges nothing ==
request 32 dirt: rftoolsstorage:storage_scanner: nothing to pull for minecraft:dirt (4990/50000 FE)
after the refused dirt request: chest 96 stone, energy 4990, player dirt 0
== with the buffer below the price the same request is refused with the price line ==
request 32 stone at 9 FE: rftoolsstorage:storage_scanner: not enough power for 32 minecraft:stone: costs 10, have 9/50000 FE
after the 9-FE refusal: chest 96 stone, energy 9, player stone 32
== the same request through ctl command goes straight to the player too (the reference's default) ==
command request 16 stone: {"chat":["rftoolsstorage:storage_scanner: pulled 16 minecraft:stone (4990/50000 FE)"],"ok":true}
after the command request: out slot reply 'Found no elements matching Items', chest 80 stone, energy 4990, player stone 48
== counterfactual: an out slot holding another kind refuses the request and leaves the chest alone ==
request 32 stone with a dirt out slot: rftoolsstorage:storage_scanner: the out slot holds minecraft:dirt; request refused (5000/50000 FE)
after the out-slot counterfactual: chest 80 stone, energy 5000, player stone 48
```

The inverted assertion that proves the slice's own family can fail:

```
== REQUEST_SELFTEST: assert the request did NOT pull the stone (must fail) ==
FAIL: the request pulled 32 stone out of the chest (128 -> 96) and charged 10 FE (5000 -> 4990), so this inverted assertion fails as it must
EXIT:1
```

## 0e. The scanner's item slots and its inject tick — version 0.2.6 (2026-11-22)

Slice 6: `StorageScannerContainer`'s three slots (in 0, out 1, auto-in 2) and the
`StorageScannerTileEntity.tickServer` path that pushes the two input slots into the scanned
inventories, one `rfPerInsert` attempt each. Ladder and package logs:
`ports/_shared/evidence/rftoolsstorage/`; game legs: `ports/_shared/evidence/rftoolsstorage-e2e/`.
The slice plan, with the gap line and the upstream reading, is
`ports/_shared/evidence/rftoolsstorage/SLICE-6-PLAN.md`.

| Step | Command | Result | Log |
|---|---|---|---|
| red proof | `cargo test` with `inject_plan`/`injectable_at` stubbed | **FAILED. 29 passed; 2 failed**, `TEST_EXIT:101` | `slice6-red.log` |
| tests | `cargo test` | `running 32 tests` → **32 passed**, 0 failed, `TEST_EXIT:0` | `sdk-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | `Finished`, **CLIPPY_EXIT:0**, 0 warnings | `sdk-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `sdk-test.log` |
| SDK gate | `cargo horizon-mod check` | **CHECK_EXIT:0** — *"RFTools Storage uses 524 items of the API (5 Part kinds, 2 capabilitys, 141 fields or variants, 18 hooks, 52 hook arguments, 2 macros, 161 methods, 29 traits, 114 types). Made for 0a875da."* | `sdk-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **78,799 B**, SHA-256 `5a034f0ac023bb31dd107c98c439943842a8a722a6f94d9917006df43156996b`, **`cmp`-identical** (`CMP_EXIT:0`) | `slice6-build.log`, `sdk-check.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.6 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **78,799 bytes**, `5a034f0a…996b`, **FILE_CHECK_EXIT:0** | `sdk-check.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical in tree and package (`1336fe99312c`) | `sdk-check.log` |
| fits, the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da91dbb…` | `0a875da  made for`, **FITS_PIN_EXIT:0**, sha `5a034f0a…996b` before and after | `sdk-fits.log` |
| fits, another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8acfd…` | `0b14f8a  fits`, **FITS_OTHER_EXIT:0**, sha `5a034f0a…996b` | `sdk-fits.log` |
| launcher build | `ports/tools/launcher-game.sh build rftoolsstorage` | `Compiling rftoolsstorage (1 of 1)`, **LAUNCHER_BUILD_EXIT:0** | `slice6-launcher-build.log` |
| in game | `build-slot.sh run --job W1-rftoolsstorage --step e2e -- bash ports/rftoolsstorage/tools/e2e.sh` | **PASS** + `EXIT:0` | `rftoolsstorage-e2e/e2e-inject.log` |
| control | the same leg on the Nightly **without** the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `e2e-inject-control.log` |
| counterfactual | a vanilla barrel where the scanner would be | **PASS** + `EXIT:0` — `scan`/`radius` answer `not a storage scanner` | `e2e-inject-counterfactual.log` |
| selftest | `SELFTEST=1` (asserts the tick did not move the stone) | **FAIL** + `EXIT:1` — *"the tick moved 64 stone from the in-slot into the chest two blocks away (energy 4980) …"* | `e2e-inject-selftest.log` |
| e2e gate | `python3 ports/tools/check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=12  ok=12`, exit 0 | — |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 | — |
| skills gate | `python3 ports/tools/check-skills.py --notes ports/rftoolsstorage --strict` | `Skills line present`, PASS | — |

The default leg's transcript (abridged; the log has every `ctl` reply):

```
== THE INJECT TICK: 64 stone in the in-slot goes to the chest two blocks away, for one rfPerInsert ==
radius: rftoolsstorage:storage_scanner: radius 2
before the seed: in-slot '' chest total 0 energy 5000
after the seed: in-slot  energy 4980
after 10 ticks: in-slot '', chest Items[0] = 64 x minecraft:stone, energy 4980
== counterfactual: buffer 0, another 64 stone in the in-slot -> the chest keeps 64 and the slot keeps the stone ==
buffer 0: in-slot 64, chest total 64, energy 0
== recharged, the same stack goes: the stall was the power, not the walk ==
recharged: in-slot '', chest total 128, energy 4980
== the automation input (slot 2) routes through the same tick ==
auto slot: '', chest total 160, energy 4960
== items the game puts in the container are routed too (ctl container -> the tick) ==
container path: chest 160 -> 163, energy 4960 -> 4940
== a stack nothing accepts still costs its attempt: 20 FE pays one, 19 pays none ==
the full barrel holds 64 x 27 slots of stone
20 FE: in-slot 64 dirt, energy 0
19 FE: in-slot 64 dirt, energy 19
== the walk passes a refusing inventory for the one behind it (a full barrel at S+1, a chest at S+2) ==
walk: in-slot '', barrel 64..64 stone, chest 64 x minecraft:dirt
== the out slot (1) is declared and never written by the tick ==
out slot reply: Found no elements matching Items
scanner container: {"slots":[null,null,null]}
```

The selftest keeps the scenario and inverts the slice's own assertion:

```
== THE INJECT TICK: 64 stone in the in-slot goes to the chest two blocks away, for one rfPerInsert ==
after 10 ticks: in-slot '', chest Items[0] = 64 x minecraft:stone, energy 4980
== SELFTEST: assert the tick did NOT push the stone into the chest (must fail) ==
FAIL: the tick moved 64 stone from the in-slot into the chest two blocks away (energy 4980), so this inverted assertion fails as it must
EXIT:1
```

The control leg (the same rig on the Nightly without the package) fails on the game's own
refusal, so the PASS is not vacuous:

```
control give: {"error":"unknown item rftoolsstorage:storage_scanner"}
FAIL: without the package there is no rftoolsstorage:storage_scanner to place or scan with, so nothing of this scenario can run
EXIT:1
```

## 0d. The storage scanner — version 0.2.5 (2026-11-21)

Slice 5: `rftoolsstorage:storage_scanner` — the block, its block entity, its 50,000 FE buffer and
`/rftoolsstorage scan <pos>` (the inventories in a `pos ± radius` box, one entry a kind) with
`/rftoolsstorage radius <pos> <n>` as the GUI's radius slider. Ladder and package logs:
`ports/_shared/evidence/rftoolsstorage/`; game legs: `ports/_shared/evidence/rftoolsstorage-e2e/`.

| Step | Command | Result | Log |
|---|---|---|---|
| red proof | `cargo test` with the scanner's new rules stubbed | **FAILED. 24 passed; 5 failed**, `TEST_EXIT:101` | `slice5-red.log` |
| tests | `cargo test` | `running 29 tests` → **29 passed**, 0 failed, `TEST_EXIT:0` | `sdk-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | `Finished`, **CLIPPY_EXIT:0**, 0 warnings | `sdk-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `sdk-test.log` |
| SDK gate | `cargo horizon-mod check` | **CHECK_EXIT:0** — *"RFTools Storage uses 498 items of the API (5 Part kinds, 2 capabilitys, 135 fields or variants, 16 hooks, 47 hook arguments, 2 macros, 152 methods, 28 traits, 111 types). Made for 0a875da."* | `sdk-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **74,447 B**, SHA-256 `48a860378bfafddcf78e4e5d6fcc2eb055de475bfd91713aa0bcfe4600546776`, **`cmp`-identical** | `sdk-build.log`, `sdk-sha256.txt` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.5 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **74,447 bytes**, `48a86037…6776`, **FILE_CHECK_EXIT:0** | `sdk-fits.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **67 files**, no `Cargo.lock`; `src/runtime.rs` byte-identical in tree and package | `sdk-sha256.txt` |
| fits, the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da91dbb…` | `0a875da  made for`, **FITS_PIN_EXIT:0**, sha `48a86037…6776` before and after | `sdk-fits.log` |
| fits, another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8acfd…` | `0b14f8a  fits`, **FITS_OTHER_EXIT:0**, sha `48a86037…6776` | `sdk-fits.log` |
| in game | `build-slot.sh run --job e2e-rftoolsstorage --step e2e -- bash tools/e2e.sh` | **PASS** + `EXIT:0` | `rftoolsstorage-e2e/e2e-scanner.log` |
| control | the same leg on the Nightly **without** the package | **FAIL** + `EXIT:1` (`{"error":"unknown item rftoolsstorage:storage_scanner"}`) | `e2e-scanner-control.log` |
| counterfactual | a vanilla barrel where the scanner would be | **PASS** + `EXIT:0` — `scan`/`radius` answer `not a storage scanner` | `e2e-scanner-counterfactual.log` |
| selftest | `SELFTEST=1` (asserts the scan did not find the stone) | **FAIL** + `EXIT:1` — *"the scan found minecraft:stone 64 in the chest two blocks away …"* | `e2e-scanner-selftest.log` |
| e2e gate | `python3 ports/tools/check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=8  ok=8`, exit 0 | — |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 | — |
| skills gate | `python3 ports/tools/check-skills.py --notes ports/rftoolsstorage --strict` | `Skills line present`, PASS | — |

The default leg's transcript (abridged; the log has every `ctl` reply):

```
== a fresh scanner has no power: the scan refuses and reads nothing ==
scan: rftoolsstorage:storage_scanner: no power (0/50000 FE)
== a chest two blocks away holds 64 stone; one three away holds 32 dirt ==
  chest at 15,102,1: 64 x minecraft:stone
  chest at 16,102,1: 32 x minecraft:dirt
scan: rftoolsstorage:storage_scanner: empty (4900/50000 FE); buffer now 4900
== /rftoolsstorage radius 2 widens the box (the GUI's radius slider) ==
radius: rftoolsstorage:storage_scanner: radius 2
saved radius: 2
== THE SLICE'S ASSERTION: the scan answers the chest two blocks away (minecraft:stone 64) ==
scan: rftoolsstorage:storage_scanner: minecraft:stone 64 (4800/50000 FE); buffer now 4800
== radius 3 brings the chest three away too: both kinds, one entry each ==
scan: rftoolsstorage:storage_scanner: minecraft:dirt 32, minecraft:stone 64 (4700/50000 FE); buffer now 4700
== an emptied buffer refuses the scan with no power, and reads nothing ==
scan: rftoolsstorage:storage_scanner: no power (0/50000 FE); buffer now 0
== charged again, the same scan answers again ==
scan: rftoolsstorage:storage_scanner: minecraft:dirt 32, minecraft:stone 64 (4900/50000 FE); buffer now 4900
== a scan of a block that is not a scanner is refused, and changes nothing ==
scan of the chest: minecraft:chest: not a storage scanner
scan of the modular storage: rftoolsstorage:modular_storage: not a storage scanner
== the radius and the buffer survive a relaunch, and the scan still answers ==
relaunch: buffer 4900 -> 4900, radius 3; scan: rftoolsstorage:storage_scanner: minecraft:dirt 32, minecraft:stone 64 (4800/50000 FE)
== the scanner's loot table drops its own item on a survival break ==
break: {"drops":{"rftoolsstorage:storage_scanner":1},"picked_up":{},"items_left_on_ground":1}
== the carried storage-scanner recipe is in the table; its frame is not in this build ==
recipe give rftoolsstorage:storage_scanner: {"chat":["Unlocked 1 recipe(s) for Player83869"],"ok":true}
the scanner recipe with a stone block where rftoolsbase:machine_frame belongs: 'empty'
give rftoolsbase:machine_frame: {"error":"unknown item rftoolsbase:machine_frame"}
```

**The one miss:** the brief asked for a second leg that *crafts* the scanner's recipe. The jar's
recipe needs `rftoolsbase:machine_frame`, and this harness builds the Nightly plus **one** package;
the campaign's `rftoolsbase` port pins `0b14f8a`, so both cannot be built into one `0a875da` game.
The leg proves the recipe is loaded and parsed and that the frame's cell is what blocks it; the
coverage row is `blocked(rftoolsbase:machine_frame)`.

## 0. The SDK package (0.2.0) — the migration (history)

All steps in one lease (`--job sdk-rfs --step check`), then a repeat
`--step build`; logs in `ports/_shared/evidence/rftoolsstorage/sdk-*.log`.

| Step | Command | Result | Log |
|---|---|---|---|
| tests | `cargo test` | `running 14 tests` → **14 passed**, 0 failed (`TEST_EXIT:0`) — 13 runtime + 1 glue readout | `sdk-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | `Finished`, **CLIPPY_EXIT:0**, 0 warnings | `sdk-clippy.log` |
| format | `rustfmt --edition 2024 --check src/lib.rs src/support.rs src/runtime.rs` | `FMT_EXIT:0` | `sdk-fmt.log` |
| SDK gate | `cargo horizon-mod check` | **CHECK_EXIT:0** — *"RFTools Storage uses 244 items of the API (5 Part kinds, 1 capability, 47 fields or variants, 6 hooks, 7 hook arguments, 2 macros, 83 methods, 21 traits, 72 types). Made for 0b14f8a."* + the `ModContainer` compatibility note | `sdk-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` | `Built ./target/horizon-mod/rftoolsstorage.hmod`, **BUILD_EXIT:0** | `sdk-build.log` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.0 (native-mod, format native-1/0b14f8a/e59da90, for 26.3)` / **45,351 bytes**, SHA-256 `d3f57e1e…e1de`, unsigned / **FILE_CHECK_EXIT:0** | `sdk-file-check.log` |
| uses | `cargo horizon-mod check rftoolsstorage.hmod --uses` | 244 entries, **USES_EXIT:0** | `sdk-uses.json` |
| fits | `cargo horizon-mod fits rftoolsstorage.hmod --build nightly` | `RFTools Storage:` / `0b14f8a  made for`, **FITS_EXIT:0** | `sdk-fits.log` |
| package hash | `sha256sum rftoolsstorage.hmod` | `d3f57e1e2b7b728e6dedaacc2729704f107f54f106f1fcfbcb3b0ea62d65e1de`; a second build of the same tree produced the same bytes | `sdk-sha256.txt` |
| runtime identical | `unzip -p rftoolsstorage.hmod src/runtime.rs \| sha256sum` | `01691fc1bd47ebd4d3c2f12112068820a59123a1cfd7f12598e2924e118615f4` = the retired `mixins/rftoolsstorage/runtime.rs` (`cmp` clean) | `sdk-sha256.txt` |
| package entries | `unzip -l rftoolsstorage.hmod` | **57 files**: 48 content (`assets/`+`data/`), `horizon-mod.toml`, `Cargo.toml`, `src/{lib,runtime,support}.rs`, `uses.json`, `LICENSE`, `LICENSE-NOTICE.md`, `README.md`; no `Cargo.lock` | `sdk-sha256.txt` |
| skills gate | `python3 ports/tools/check-skills.py --notes ports/rftoolsstorage --strict` | `Skills line present`, **SKILLS GATE: PASS**, exit 0 | — |

**Superseded:** this 0.2.0 run had no in-game leg (no `horizon-launcher` was
installed then). The launcher wrapper `ports/tools/launcher-game.sh` later built
and exported a game carrying the package, and §0b has the in-game legs for
0.2.2. The 0.1.0 logs in §4 stay as history.

## 0c. The card slot — version 0.2.3 (2026-11-21)

Slice 3: the menu's **card slot** (`ModularStorageContainer.SLOT_STORAGE_MODULE`) — the module
item lives in container slot 100, so it can be put in and taken back out. Ladder and package
logs: `ports/_shared/evidence/rftoolsstorage/`; game legs:
`ports/_shared/evidence/rftoolsstorage-e2e/`.

| Step | Command | Result | Log |
|---|---|---|---|
| red proof | `cargo test` with `slot_accepts`/`card_accepts` stubbed | **FAILED. 18 passed; 3 failed**, `TEST_EXIT:101` | `slice3-red.log` |
| red proof, the detach/hide rules | the same, first design | **FAILED. 16 passed; 5 failed**, `TEST_EXIT:101` | `slice3-red-first-design.log` |
| tests | `cargo test` | `running 21 tests` → **21 passed**, 0 failed, `TEST_EXIT:0` | `sdk-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | `Finished`, **CLIPPY_EXIT:0**, 0 warnings | `sdk-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `sdk-test.log` |
| SDK gate | `cargo horizon-mod check` | **CHECK_EXIT:0** — *"RFTools Storage uses 395 items of the API (5 Part kinds, 1 capability, 101 fields or variants, 13 hooks, 33 hook arguments, 2 macros, 119 methods, 25 traits, 96 types). Made for 0a875da."* | `sdk-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **57,648 B**, SHA-256 `7e0709577e4e29761207c95b163ceb8a1e30ff0bf829bfb52f54fc3aacba2f3f`, **`cmp`-identical** | `sdk-sha256.txt` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.3 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **57,648 bytes**, `7e070957…2f3f`, **FILE_CHECK_EXIT:0** | `sdk-check.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **58 files**, no `Cargo.lock`; the packaged `src/lib.rs`, `src/support.rs`, `src/runtime.rs` and `data/.../menu/modular_storage.json` are byte-identical to the tree | `sdk-sha256.txt` |
| fits, the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, **FITS_PIN_EXIT:0** | `sdk-check.log` |
| fits, another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, **FITS_OTHER_EXIT:0** | `sdk-check.log` |
| in game | `build-slot.sh run --job W1-rftoolsstorage --step e2e -- bash tools/e2e.sh` | **PASS** + `EXIT:0` | `rftoolsstorage-e2e/e2e-cardslot.log` |
| control | the same leg on the Nightly **without** the package | **PASS** + `EXIT:0` (`{"error":"unknown item rftoolsstorage:modular_storage"}`) | `e2e-cardslot-control.log` |
| counterfactual | a vanilla barrel in the same rig | **PASS** + `EXIT:0` — 27 slots, no card slot at 400, its first slot takes the stack | `e2e-cardslot-counterfactual.log` |
| selftest | `SELFTEST=1` (asserts a 27-slot menu on the storage) | **FAIL** + `EXIT:1` — *"the storage's menu shows 101 slots, not 27: the card-slot assertion is alive"* | `e2e-cardslot-selftest.log` |
| negative | `NEGATIVE=1` (asserts the card slot took the stone) | **FAIL** + `EXIT:1` — *"the card slot refused the stone (…), so this inverted assertion fails as it must"* | `e2e-cardslot-negative.log` |
| e2e gate | `python3 ports/tools/check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=11  ok=11`, exit 0 | — |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 | — |
| skills gate | `python3 ports/tools/check-skills.py --notes ports/rftoolsstorage --strict` | `Skills line present`, PASS | — |

The default leg's transcript (abridged; the log has every `ctl` reply):

```
== a fresh block: no module, and the readout says so ==
readout: rftoolsstorage:modular_storage: 0/0 empty no module
== the plain click opens the storage's menu: 100 storage slots and the card slot ==
panel origin 30,15; the menu shows 101 container slots; the card slot: 'empty'
== CONTROL A: the card slot refuses a stack that is not a storage module ==
the click left the open menu showing 'minecraft:stone'; the server reads: … 0/0 empty no module; stone in the inventory: 64
reopened, the card slot is 'empty'
== a storage module goes into the card slot (upstream's SLOT_STORAGE_MODULE) ==
readout: … 0/6400 empty unlocked; modules in the inventory: 0
the reopened menu's card slot: '1 rftoolsstorage:storage_module0'
== …and it comes back out through the card slot (nothing could take it out before) ==
the card slot after taking the module out: 'empty'
readout: … 0/0 empty no module; modules in the inventory: 1
== a storage module in the hand still installs (the sneak gesture, now into the slot) ==
action bar: 'Modular Storage: module installed, 100 slots'; readout: … 0/6400 empty unlocked; modules in the hand: 0
the gesture left the module in the card slot: 'rftoolsstorage:storage_module0'
== CONTROL B: unlocked, the menu's grid still refuses a stack ==
the click left the open menu showing '0' in slot 300; the server reads: … 0/6400 empty unlocked
== the panel's padlock seals it (upstream's lockButton) ==
action bar: 'Modular Storage: locked'; readout: … 0/6400 empty locked
== a locked storage stores the stack put into a grid slot ==
stored: 64 (the server); stone in the hand: 0
the re-synced grid's slot 300: '64 minecraft:stone'
== while locked, the card slot takes no module (the sneak gesture says so) ==
action bar: 'Modular Storage: locked — unlock it first'; …; modules in the hand: 1
== the module comes out of the card slot, and the block keeps its contents ==
the card slot after taking the module out: 'empty'
readout with the module out: … 0/0 empty no module; modules in the inventory: 1
== …and the module back in the card slot finds the 64 stone it left ==
readout after the module came back: … 64/6400 minecraft:stone locked
== one kind a slot: dirt is refused by the stone's slot ==
after the dirt click on the stone's slot: … 64/6400 minecraft:stone locked
…and takes the grid's last one: the re-synced grid's slot 399 holds: '64 minecraft:dirt'
…
== the contents, the lock, the grid and the module's slot survive a relaunch ==
relaunch: 6400 -> 6400 (state locked); the reopened grid shows 64 in slot 300, the card slot 'rftoolsstorage:storage_module0'
== the carried storage-module recipe crafts in a real crafting table ==
the grid's result: 'rftoolsstorage:storage_module0 x1'
the module recipe with a stick instead of iron: 'empty'
the storage recipe with a stone block where rftoolsbase:machine_frame belongs: 'empty'
PASS: … EXIT:0
```

**Not run:** a client screenshot of the card slot (`--offscreen` + `ctl screenshot`: the panel is
asserted through `ctl screen`/`ctl ui`, not by pixels), and the 0.2.2 module migration in a real
world (it needs a 0.2.2-saved block; its rule is unit-tested, see `notes.md` § Slice 3 coverage).

## 0d. The contents travel on the item — version 0.2.4 (2026-11-21)

Slice 4: a player's break that drops the block moves the container's stacks aside before the
removal and the block's own item carries them as vanilla `minecraft:block_entity_data`; placing it
back restores the contents, the lock and the card slot's module, clamped. Ladder and package logs:
`ports/_shared/evidence/rftoolsstorage/`; game legs: `ports/_shared/evidence/rftoolsstorage-e2e/`.
The 0.2.3 logs are in `retired-0.2.3/` (both evidence directories).

| Step | Command | Result | Log |
|---|---|---|---|
| red proof | `cargo test` with `carried_slot_in`/`restored_count` stubbed | **FAILED. 21 passed; 1 failed**, `TEST_EXIT:101` | `slice4-red.log` |
| tests | `cargo test` | `running 24 tests` → **24 passed**, 0 failed, `TEST_EXIT:0` | `sdk-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | **CLIPPY_EXIT:0**, 0 warnings | `sdk-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `sdk-test.log` |
| SDK gate | `cargo horizon-mod check` | **CHECK_EXIT:0** — *"RFTools Storage uses 458 items of the API (5 Part kinds, 1 capability, 123 fields or variants, 16 hooks, 47 hook arguments, 2 macros, 135 methods, 26 traits, 103 types). Made for 0a875da."* | `sdk-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **64,513 B**, SHA-256 `a2d6add422d7442671aa9ae79d9d66a678e88141b7ed20305a8cc794f7d90d60`, **`cmp`-identical**, 58 entries, no `Cargo.lock` | `sdk-build.log`, `sdk-sha256.txt` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.4 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **64,461 bytes**, **FILE_CHECK_EXIT:0** | `sdk-check.log` |
| fits, the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da91dbb…` (the pin, by its full commit: the short name needs GitHub's release list, rate-limited at the re-run) | `0a875da  made for`, **FITS_PIN_EXIT:0**, sha `a2d6add4…d90d60` | `sdk-fits.log` |
| fits, another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8acfd…` | `0b14f8a  fits`, **FITS_OTHER_EXIT:0**, sha `a2d6add4…d90d60` | `sdk-fits.log` |
| in game | `build-slot.sh run --step e2e -- bash tools/e2e.sh` | **PASS** + `EXIT:0` | `e2e-carried.log` |
| control | the same rig on the Nightly **without** the package | **FAIL** + `EXIT:1` (*"without the package there is no rftoolsstorage:modular_storage…"*) | `e2e-carried-control.log` |
| counterfactual | a vanilla barrel in the same rig | **PASS** + `EXIT:0` — 27 slots, its first slot takes the stack | `e2e-carried-counterfactual.log` |
| selftest | `SELFTEST=1` (asserts the break *spilled* the contents) | **FAIL** + `EXIT:1` — *"the survival break carried the storage's contents on the block's item (1 drop(s) on the ground, 0 stone spilled), so this inverted assertion fails as it must"* | `e2e-carried-selftest.log` |
| e2e gate | `check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=4  ok=4`, exit 0 | — |
| package gate | `verify-sdk-package.py rftoolsstorage` | `1/1 package(s) verified`, exit 0 | — |
| skills gate | `check-skills.py --notes ports/rftoolsstorage --strict` | `Skills line present`, PASS | — |

The default leg's new transcript (abridged; the log has every `ctl` reply):

```
== a survival break carries the storage's contents on its own item ==
readout before the break: rftoolsstorage:modular_storage: 64/6400 minecraft:stone locked
  break: {"drops":{"rftoolsstorage:modular_storage":1},"picked_up":{},"items_left_on_ground":1}
the break's drops: {"rftoolsstorage:modular_storage":1}; on the ground: 1
== the dropped storage's item carries the contents, and never Items ==
  the dropped rftoolsstorage:modular_storage: Player… has the following entity data: {components:
  {"minecraft:block_entity_data": {carried: [{count: 64, Slot: 0b, id: "minecraft:stone"},
  {count: 1, Slot: 100b, id: "rftoolsstorage:storage_module0"}], module: -1,
  id: "rftoolsstorage:storage_block_entity", locked: 1b}}, count: 1, id: "rftoolsstorage:modular_storage"}
== placing it back restores the 64 stone, the lock and the card slot's module ==
the placed block's saved data: Items[0] = 64 x minecraft:stone, Items[1] (slot 100) = rftoolsstorage:storage_module0, carried = []
readout after placing it back: rftoolsstorage:modular_storage: 64/6400 minecraft:stone locked
the reopened menu: slot 300 holds 64, the card slot 'rftoolsstorage:storage_module0'
== a doctored payload comes back clamped to the slot ==
a payload naming 200 stone places 64 and reads: rftoolsstorage:modular_storage: 64/6400 minecraft:stone locked
== counterfactual: a level-side break spills the contents and carries nothing ==
the level-side break spilled: stone 64, modules 1, storage items 1
  the spilled storage item: Player… has the following entity data: {count: 1, id: "rftoolsstorage:modular_storage"}
the placed block after a level-side break: rftoolsstorage:modular_storage: 0/0 empty no module
the same block with its module back: rftoolsstorage:modular_storage: 0/6400 empty unlocked
PASS: … EXIT:0
```

**Not run:** a real 0.2.3-saved block that a refused removal leaves with a stash (`adopt_carried`):
the recovery path shares the 0.2.2 migration's code and its rule is unit-tested; forcing a refused
`Level.removeBlock` needs a harness the campaign does not have.

## 0b. The menu — version 0.2.2 (2026-11-21)

Slice 2: the block's own menu (a 100-slot grid opened by a right click), the screen
and the padlock. Ladder and package logs: `ports/_shared/evidence/rftoolsstorage/`;
game legs: `ports/_shared/evidence/rftoolsstorage-e2e/`.

| Step | Command | Result | Log |
|---|---|---|---|
| red proof | `cargo test` with `slot_accepts`/`lock_press` stubbed | **FAILED. 15 passed; 2 failed**, `TEST_EXIT:101` | `slice2-red.log` |
| tests | `cargo test` | `running 17 tests` → **17 passed**, 0 failed, `TEST_EXIT:0` | `sdk-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | `Finished`, **CLIPPY_EXIT:0**, 0 warnings | `sdk-test.log` |
| format | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `sdk-test.log` |
| SDK gate | `cargo horizon-mod check` | **CHECK_EXIT:0** — *"RFTools Storage uses 372 items of the API (5 Part kinds, 1 capability, 93 fields or variants, 12 hooks, 31 hook arguments, 2 macros, 113 methods, 24 traits, 91 types). Made for 0a875da."* | `sdk-check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | 53,878 B, SHA-256 `fd5d7213bc29cd1ee3fb6bacc3b16a9d5115d58f36d9793ceaa9777125c8fc82`, **`cmp`-identical** | `sdk-sha256.txt` |
| package check | `cargo horizon-mod check rftoolsstorage.hmod` | `rftoolsstorage 0.2.2 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **53,878 bytes**, **FILE_CHECK_EXIT:0** | `sdk-check.log` |
| entries | `unzip -l rftoolsstorage.hmod` | **58 files**, no `Cargo.lock`; `src/runtime.rs` in the tree and in the package are the same bytes (`3445c570…`) | `sdk-sha256.txt` |
| fits, the pin | `cargo horizon-mod fits rftoolsstorage.hmod --build 0a875da` | `0a875da  made for`, **FITS_PIN_EXIT:0** | `sdk-check.log` |
| fits, another build | `cargo horizon-mod fits rftoolsstorage.hmod --build 0b14f8a` | `0b14f8a  fits`, **FITS_OTHER_EXIT:0** | `sdk-check.log` |
| in game | `build-slot.sh run --job e2e-rftoolsstorage --step e2e -- bash tools/e2e.sh` | **PASS** + `EXIT:0` | `rftoolsstorage-e2e/e2e-menu.log` |
| control | the same leg on the Nightly **without** the package | **PASS** + `EXIT:0` (`{"error":"unknown item rftoolsstorage:modular_storage"}`) | `e2e-menu-control.log` |
| counterfactual | a vanilla barrel in the same rig | **PASS** + `EXIT:0` — a 27-slot chest menu, its slot takes the stack | `e2e-menu-counterfactual.log` |
| selftest | `SELFTEST=1` (asserts a 27-slot menu on the storage) | **FAIL** + `EXIT:1` — *"the storage's menu shows 100 slots, not 27: the grid assertion is alive"* | `e2e-menu-selftest.log` |
| e2e gate | `python3 ports/tools/check-e2e-logs.py rftoolsstorage-e2e --strict` | `logs=6  ok=6`, exit 0 | — |

The default leg's transcript (abridged; the log has every `ctl` reply):

```
== CONTROL A: the plain click opens the storage's menu, and with no module it stores nothing ==
panel origin 30,15; the menu shows 100 container slots
slot 300 after the click with no module: '0' (the stack stays on the cursor)
action bar: 'Modular Storage: no storage module'; stored: 0; stone in the hand: 64
== a storage module installs from the hand (sneak click) ==
action bar: 'Modular Storage: module installed, 100 slots'; readout: … 0/6400 empty unlocked
== CONTROL B: unlocked, the menu's grid still refuses a stack ==
slot 300 after the unlocked click: '0'
== the panel's padlock seals it (upstream's lockButton) ==
action bar: 'Modular Storage: locked'; readout: … 0/6400 empty locked
== a locked storage stores the stack put into a grid slot ==
slot 300 now: '64 minecraft:stone'
== one kind a slot: dirt is refused by the stone's slot and takes the grid's last one ==
slot 300 after the dirt click: 'minecraft:stone' (stone keeps its slot)
slot 399 (the last of the grid) now holds 64 dirt
== a click on a filled grid slot takes the stack back ==
stored: 64; stone in the inventory: 64
== fill the storage to its tier-1 capacity (6,400) and watch the grid refuse more ==
the harness filled 99 slots
readout: … 6400/6400 minecraft:stone locked
slot 300 with the storage full: '64 minecraft:stone' (nothing fits, the stack stays on the cursor)
== …and takes it again once one stack is withdrawn through the grid ==
the grid gave 64 (6400 -> 6336); the gesture took it back: stored 6400
== the contents, the lock and the grid survive a relaunch ==
relaunch: 6400 -> 6400 (state locked)
the reopened grid shows 64 in slot 300
== the carried storage-module recipe crafts in a real crafting table ==
the grid's result: 'rftoolsstorage:storage_module0 x1'
crafted modules in the inventory: 1
== control: a stick in the iron's cell, and a block where the machine frame goes, craft nothing ==
the module recipe with a stick instead of iron: 'empty'
the storage recipe with a stone block where rftoolsbase:machine_frame belongs: 'empty'
PASS: … EXIT:0
```

**Not run:** a *client* screenshot of the panel (`--offscreen` + `ctl screenshot`) —
the layout is asserted through `ctl screen`/`ctl ui` (100 container slots, the panel
origin from the window size), not by pixels. The screen's drawn padlock is proven by
the press it answers, not by its colour.

## 1. The pure runtime (TDD)

Red first: the two core rules (`Storage::insert`, `Storage::extract_first`) were
removed on purpose and the suite run — **8 of 13 failed** (`FAILED. 4 passed; 8
failed`), so the tests exercise the rules and not their absence. Restored, then:

```
cd ports/rftoolsstorage && cargo test --offline
running 13 tests
test result: ok. 13 passed; 0 failed; 0 ignored
```

```
cargo clippy --all-targets --offline -- -D warnings   # Finished, no warnings
cargo fmt --check                                    # clean
```

The run is kept at `ports/_shared/evidence/rftoolsstorage/ladder-runtime.log`
(`running 13 tests` / `test result: ok. 13 passed; 0 failed` / clippy
`Finished` / `FMT_OK`).

## 2. The staged ladder

| Step | Command | Result |
|---|---|---|
| stage | `python3 ports/rftoolsstorage/tools/horizon.py stage` | `staging_seconds` 94-102 s, 7 injections, 2 modules, sha-verified pin |
| check | `… check` | `cargo_exit 0`, **0 warnings** (`evidence/…/ladder-check.log`) |
| test | `… test` (`--lib`, filter `game::rftoolsstorage`) | `test result: ok. 17 passed; 0 failed; 1240 filtered out` (13 runtime + 4 glue; `ladder-test.log`) |
| build | `… build` (`--profile fast`) | `cargo_exit 0` (`ladder-build.log`) |

The first `check` run had four warnings (`unused import`, `unused variable`, a
test-only constructor, three unused rules); all four were fixed in the source
(`Kind::plain` moved into the tests, the `is_full_for` rule wired into the
refusal readout, the other two annotated with their reason) and the re-run is
clean.

## 3. Packages

```
content/rftoolsstorage.hmod  size=20762 sha256=51cfef738e560ca955f8e6f7c38ecee7b7dc53c85957d6042638a8ef7292f274 entries=49
rftoolsstorage.hnmod         size=29549 sha256=8c43840a410d5f2d0f75f734ccd7ddbc0826f7082f53f1e1b435301a411e8d82 entries=14
```

`cargo horizon-mod check content/rftoolsstorage.hmod` →
`rftoolsstorage 0.1.0 (mod, API 0.2, both) … no code: content only, nothing to
run`. The `.hnmod` carries `horizon-native.json`, `mixins/rftoolsstorage/`
(plan + 9 `.rs` + `LICENSE` + `LICENSE-NOTICE.md`) and
`mixins/rftoolsstorage/data/rftoolsstorage-content.hmod`, the 20,762 B built
content — one file installs both halves (the AE2 pattern).

## 4. The in-game e2e (five legs, all in `ports/_shared/evidence/rftoolsstorage/`)

Each leg is a fresh scratch home, a seeded Overworld platform at y=100, and the
block placed from its item. The scale of the assertion is the jar's own tier
table: 100 slots × 64 = 6,400.

| Leg | Log | Verdict |
|---|---|---|
| default (`--dev-mod content/`) | `e2e.log` | **PASS** + `EXIT:0` |
| embedded (`.hnmod` alone, no `--dev-mod`) | `e2e-embedded.log` | **PASS** + `EXIT:0` |
| control (embedded leg with `.horizon-cache` a plain file) | `e2e-control.log` | **PASS** + `EXIT:0` |
| counterfactual (a vanilla barrel in the same phases) | `e2e-counterfactual.log` | **PASS** + `EXIT:0` |
| `SELFTEST=1` (asserts the barrel's 64-item capacity on the storage) | `e2e-selftest.log` | **FAIL** + `EXIT:1` |

What the default leg asserts, in order:

1. the block places (`rftoolsstorage:modular_storage[amount=none,facing=south,type=none]`),
   and reads `0/0 empty no module`;
2. **control A** — with no module a stack is refused: `stored 0`, 64 stone still
   in the hand, the action bar says `no storage module`;
3. a `storage_module0` in hand installs (`module installed, 100 slots`), the
   readout becomes `0/6400 empty unlocked`, the module leaves the hand;
4. **control B** — unlocked, the same stack is refused (upstream's
   `if (!isLocked()) return stack`), still `stored 0`, 64 in the hand;
5. an empty-hand click seals it (`0/6400 empty locked`), and a right-click then
   stores the whole 64-stack (`64/6400 minecraft:stone`, hand empty);
6. `/rftoolsstorage lock` unlocks it (`unlocked`) and locks it again (`locked`),
   contents unchanged — the module-swap path;
7. a second stack takes a second slot (`128`), which a barrel cannot;
8. dirt takes its own slot (`192/6400 minecraft:stone`, 2 kinds);
9. an empty-hand click gives a stack of the first kind back
   (`took 64 minecraft:stone (128/6400 minecraft:stone)`), the stone lands in the
   inventory and the dirt is untouched;
10. filled to `6400/6400` (the harness fills the block entity's own container
    slots), a stack is refused — `full, nothing fits (6400/6400 …)`, `stored
    6400`, 64 still in the hand — and **after one stack is withdrawn**
    (`6400 → 6336`) the same click is accepted again (`6400`): the control is
    inside the same block;
11. quitting and relaunching the same world keeps `6400` and `locked`;
12. the counterfactual leg puts a vanilla barrel in the same rig: the readout is
    `minecraft:barrel: not a modular storage`, the click opens a chest menu
    instead of storing, and all 64 stone stay in the hand — so the behaviour is
    this port's code, not the scenario.

The embedded leg launches the bundle **without `--dev-mod`** and asserts the
written `.horizon-cache/rftoolsstorage-embedded-content.hmod` is byte-identical
to `content/rftoolsstorage.hmod` (20,762 B) before running the same scenario.
The control leg replaces `.horizon-cache` with a plain file so the helper cannot
write its content: the game then has **no** storage item and the block id is
unknown (`minecraft:air`), which is the positive proof that the embedded file is
what supplies them.

The selftest keeps the scenario and asserts the barrel's 64-item capacity:

```
== SELFTEST: assert the barrel's 64-item capacity on the storage (must fail) ==
FAIL: the storage holds 6400, not 64: the capacity assertion is alive
EXIT:1
```

## 5. Gates

```
python3 ports/tools/check-e2e-logs.py rftoolsstorage --strict
ok       rftoolsstorage  e2e-control.log          PASS + EXIT:0
ok       rftoolsstorage  e2e-counterfactual.log   PASS + EXIT:0
ok       rftoolsstorage  e2e-embedded.log         PASS + EXIT:0
ok       rftoolsstorage  e2e-selftest.log         FAIL + EXIT:1
ok       rftoolsstorage  e2e.log                  PASS + EXIT:0
logs=5  ok=5  missing-exit=0  bad-exit=0        # exit 0

python3 ports/tools/check-skills.py --notes ports/rftoolsstorage
ok  rftoolsstorage/notes.md: Skills line present   # SKILLS GATE: PASS, exit 0

python3 ports/tools/upstream_ready.py rftoolsstorage --include-blocked --ignore-parents
READY    rftoolsstorage    MIT                     # exit 0
```

The plain `upstream_ready.py rftoolsstorage` reports two blockers that are not
this port's to fix (and that the brief forbids editing): the ledger row is
still `pending` (the orchestrator records the status), and `rftoolsbase` — its
own upstream-declared required parent, ported here as `ported-partial` — is not
in `ports/_shared/horizon-mods/registry-ids.txt`. With those two acknowledged
(`--include-blocked --ignore-parents`), every other gate passes: licence
reviewable (jar), the `.hnmod` delivered in the port root, built after its
sources, `notes.md` with the `Skills:` line, pinned to `1d63e0a5`, and an e2e
log with `PASS + EXIT:0`.

> **0.2.0 note (2026-11-18):** `upstream_ready.py` still inspects the retired
> layout (`content/*.hmod`, `*.hnmod`, `compatibility.json`), so it reports
> `blocked` for this port even though the SDK gate is green (§0). The tool is
> campaign-level, outside this port's write ownership; the gate that applies now
> is `cargo horizon-mod check` + `fits`.

## 6. Harness facts learned here

- `right_click_block` fires **once per hand**, and the off hand's empty call
  follows the main hand's in the same click: the port ignores the off-hand call
  (0.1.0: `Game::hand == Hand::Off`; 0.2.0: `event.click.hand != Hand::Main`),
  otherwise a module install was immediately followed by a "seal" from the empty
  off hand.
- `--game-dir` makes the game its own folder (`set_current_dir`), so a mod's
  `.horizon-cache/` is inside the game dir, not the launch directory — the
  control leg has to block *that* path.
- Sneak held through `horizon-ctl` (`key shift down`) did not reach the player's
  sneak state in an offscreen run, so the lock gesture is the empty-hand click
  (and the command), not sneak-click.
- `ctl script --keep-going` still exits with the last failure; a fill script
  that runs past "container is full" needs `|| true` and an assertion on the
  readout instead.
- `ctl container X Y Z item count` writes into the first empty slot of a mod
  block entity's container — the cheapest honest way to fill 100 slots.
- **`Flow::Cancel` alone is not "handled".** The SDK's cancellation answers with
  `cancellation_result`, and the default is `Pass` — the block's own use is
  skipped but the held item's still runs (a block in hand would be placed behind
  the insert). Set `InteractionResult::Success` as well, on the client's copy too
  (the hook fires on both sides, once per hand). This port's 0.2.0 click does;
  `extradisks`, `enderstorage` and `tiab` are the same shape.
- Building anywhere but the port's own scratch (`--game-dir`) leaves the game's
  cache where the helper expects it; `find`-based probes of the cache path are
  wrong as soon as `--game-dir` is used.
