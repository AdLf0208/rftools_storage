//! The game glue of the modular storage block: its block entity, its container,
//! its menu (the screen, the padlock and the grid's slot rules), the player's
//! click and the readout command.
//!
//! In the SDK layout this is an ordinary module of the mod crate. The rules —
//! the module's slot count, one kind a slot, 64 a slot, the lock — live in
//! [`crate::runtime`], which has no `mod_api` types; this module only reads the
//! game, calls the runtime and writes the result back.
//!
//! The storage *is* the block entity's container slots: the pin saves a mod
//! block entity's `Items` with its chunk, so a relaunch keeps them. `module` and
//! `locked` ride the same saved compound, so the module and the lock survive a
//! relaunch too.
//!
//! A **player's break** that drops the block moves the container's stacks aside
//! into the same saved data before the removal (so the engine's own container
//! spill finds nothing), the block's drop carries them as vanilla's
//! `minecraft:block_entity_data` (`on_block_drops`), and placing the item writes
//! them back (`StorageItem`). A break the port cannot carry (creative, a refused
//! tool, a piston, water, an explosion) keeps the vanilla spill.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use mod_api::item::containers::{ModBlockEntityFields, ModEnergyBuffer};
use mod_api::{
    self, BlockDropsEvent, BlockEntityEvent, BlockEntityPart, BlockEntityRef, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockFace, BlockKey, BlockPart, ClientHost,
    Command, CommandArgumentValue, CommandSource, Compound, Flow, Hand, Host, HostSide,
    HostTransaction, ITEMS, Identifier, InteractionResult, ItemKey, ItemPart, ItemResource,
    ItemStack, LevelHost, LevelRef, LevelSide, MenuButtonEvent, MenuClickedEvent, MenuClosedEvent,
    MenuContainer, MenuPart, MenuReplace, MenuSlotRulesEvent, ModContainer, OnBlockPlacedByEvent,
    OnDestroyedByPlayerEvent, PermissionLevel, PlayerContainerOpenEvent, PlayerRef, RecipeInput,
    RecipeMatch, RegisterCommandsEvent, Registrar, RegistrationContext, RightClickBlockEvent,
    RunModCommandEvent, Screen, ScreenClickEvent, ScreenDrawEvent, ScreenEvent, ServerHost, Tag,
    TagKey, Text, Transaction, UseItemEvent,
};

use crate::runtime::{
    Batch, CompactPress, CraftPlan, DUMP_CELLS, Delivery, ExportMode, ExportRoute, Found,
    GiveAmount, Held, INSPECT_RANGE, InjectSlot, InsertCharge, Kind, LEVEL_ADMINS, LockPress,
    OrderMove, PATTERN_CELLS, RequestCharge, SAVED_RECIPES, SCANNER_AUTO_SLOT, SCANNER_IN_SLOT,
    SCANNER_MAX_ENERGY, SCANNER_OUT_SLOT, SCANNER_RECEIVE_PER_TICK, SCANNER_SLOTS, SLOT_LIMIT,
    STORAGE_SCANNER, SavedRecipe, ScannerConfig, Slot, SortingMode, Storage, TARGET_RANGE,
    TabletTarget, apply_order_move, card_accepts, carried_slot_in, clamp_radius, compact_line,
    contents_line, contents_refused_line, contents_row, craft_failed_line, craft_plan, craft_sets,
    crafted_line, delivery_counts, dump_cell_line, dump_dumped_line, dump_is_shown,
    dump_not_linked_line, dump_nothing_line, dump_set_cell, dump_tag_line, empty_pattern_line,
    export_line, export_route, gave_line, give_amount, give_nothing_line, give_price, in_scan_box,
    inject_plan, injectable_at, insert_amount, insert_charge, insert_line, insert_nothing_line,
    insert_partial_line, insert_price, is_dump_module, is_modular_storage, is_routable,
    is_storage_scanner, largest_tag, loaded_recipe_line, lock_press, matches_search, may_inspect,
    merge_counts, merge_saved_order, missing_line, module_id, module_tier, no_power_line,
    no_recipe_line, no_routable_line, no_saved_recipe_line, order_line, out_slot_room,
    parse_scanner_config, pattern_line, pattern_locked_line, pattern_needs, request_amount,
    request_charge, request_line, request_no_power_line, request_nothing_line,
    request_out_slot_line, request_price, restored_count, routable_line, routing_target,
    saved_recipes_line, scan_line, scan_positions, scanner_config_text, scanner_open,
    scanner_radius, search_name, search_namespace, select_recipe, selection_line, slot_accepts,
    sort_found, sort_found_by_tag, spend_power, star, store_recipe, stored_recipe_line,
    tablet_active_link, tablet_click, tablet_click_explicit, tablet_cycle_index, tablet_cycle_line,
    tablet_link_line, tablet_link_list, tablet_linked_pos, tablet_list_append, tablet_list_click,
    tablet_list_row, tablet_rows, tablet_stale_line, tablet_target, target_open,
};

/// The block this slice implements, exactly as the content declares it.
const BLOCK: &str = crate::runtime::MODULAR_STORAGE;
/// The block-entity type this mod declares for that block.
const BE_TYPE: &str = "rftoolsstorage:storage_block_entity";
/// The scanner's block-entity type: the scanner's own saved compound (its FE
/// buffer and its scan radius) and nothing else.
const SCANNER_BE_TYPE: &str = "rftoolsstorage:storage_scanner_block_entity";
/// This mod's id, the namespace and the config owner's name.
pub const MOD_ID: &str = "rftoolsstorage";

/// The registered config's file name, relative to the game's `config/`
/// folder (or a world's `serverconfig/`, where that copy was read): the
/// pin's `<mod id>-server.toml` for this mod's `ConfigKind::Server` file.
pub const CONFIG_FILE: &str = "rftoolsstorage-server.toml";

/// The saved compound key of the scanner's radius (`StorageScannerData.radius`).
const KEY_RADIUS: &str = "radius";
/// The saved compound key of the scanner list's sort choice (`SortingMode`):
/// upstream's own `Value.createEnum("sortMode", …)` key, so the order survives a
/// relaunch. The value is the enum's serialized name (`AMOUNT_DESCENDING`).
const KEY_SORT: &str = "sortMode";
/// The saved compound key of the scanner's routable set: upstream's
/// `routable` list, one `{c: [I; x, y, z]}` compound a starred inventory
/// (`BlockPosTools.write`). Nothing writes it until the player stars a cell, so
/// a fresh scanner has no routable inventory at all.
const KEY_ROUTABLE: &str = "routable";
/// The saved compound key of the GUI's export choice: upstream's
/// `StorageScannerData.exportC` codec field name (`exportc`), a byte. `false`
/// (the first routable container) is `StorageScannerData.DEFAULT`.
const KEY_EXPORT: &str = "exportc";
/// The saved compound key of the inventory the GUI's list selected
/// (`getInventoryForBlock`'s `lastSelectedInventory`), one
/// `{c: [I; x, y, z]}` compound — the same cell shape as one `routable` entry.
/// Upstream keeps that field transient; this port saves it with the block so a
/// relaunch does not silently change where items go (notes.md, deviation 11).
const KEY_SELECTED: &str = "selected";
/// The saved compound key of the scanner's inventory list: upstream's
/// `inventories` list (`StorageScannerTileEntity.inventories`, saved under
/// `"inventories"` and loaded back in list order), one `{c: [I; x, y, z]}`
/// compound a cell. It is the walk order every routing path follows, and the
/// list the GUI's up/top/down/bottom/remove buttons reorder (slice 23). The
/// key is absent until the first refresh materialises it.
const KEY_INVENTORIES: &str = "inventories";
/// The saved compound key of a machine's FE buffer: the name the game's own
/// energy handler reads and writes (`ModEnergyBuffer`).
const KEY_ENERGY: &str = "energy";

/// The scanner settings in force: parsed from the loaded config by the
/// `config_loading`/`config_reloading` hooks in `lib.rs`, read by every
/// scanner path. A static because the block entity Parts are registered
/// values the game owns, not the `Hooks` value.
static SCANNER_SETTINGS: Mutex<ScannerConfig> = Mutex::new(ScannerConfig::DEFAULT);

/// The scanner settings in force right now.
pub fn scanner_settings() -> ScannerConfig {
    *SCANNER_SETTINGS
        .lock()
        .expect("the settings slot is not poisoned")
}

/// Store the settings parsed from a loaded config file's text.
pub fn load_config(text: &str) {
    *SCANNER_SETTINGS
        .lock()
        .expect("the settings slot is not poisoned") = parse_scanner_config(text);
}

/// A server config unloaded (its world stopped): back to the defaults until
/// the next world's config loads.
pub fn unload_config() {
    *SCANNER_SETTINGS
        .lock()
        .expect("the settings slot is not poisoned") = ScannerConfig::DEFAULT;
}

/// The default text registered for the config file: the carried keys at
/// upstream's defaults.
pub fn config_default_text() -> String {
    scanner_config_text(ScannerConfig::DEFAULT)
}
/// The saved compound key of the installed module's tier. Only a block saved
/// before the card slot (0.2.2) has it: [`adopt_legacy_module`] moves it into the
/// slot, and every write clears it, so a removed module cannot come back.
const KEY_MODULE: &str = "module";
/// The saved compound key of the lock (a byte, as upstream's lockable entity).
const KEY_LOCKED: &str = "locked";
/// The saved compound key of the **scanner's owner**: the UUID of the player who
/// placed the block, as two longs (`[hi, lo]`). Upstream keeps no owner — it leaves
/// "may this player use this machine" to claim mods (slice 5's
/// `blocked(no permission query)`) — and the pin has no claim query, so the placer
/// is the only recorded authority a block can carry. The key is absent on a scanner
/// placed by `setblock`, a piston or a pre-0.2.16 block, which keeps the old reach
/// rule (`runtime::scanner_open`).
const KEY_OWNER: &str = "owner";
/// No module recorded in the saved compound. A stored sentinel rather than a
/// missing key: `merge_data` sets a key but cannot remove one, and the round trip
/// is internal — [`legacy_tier`] reads any value outside `0..=3` as no module.
const NO_MODULE: i32 = -1;
/// The container's storage slots: the tier-1 module's 100 (`TIER_SLOTS[0]`). A
/// block's container is declared once per block, not per instance, so only the
/// tier this slice carries is wired (notes.md, deviation 4); the menu declares
/// the same hundred plus the card slot and the screen places them in its grid.
const STORAGE_SLOTS: usize = 100;
/// The card slot, after the storage slots: upstream's `SLOT_STORAGE_MODULE`, which
/// holds the module item itself. Hoppers never reach it ([`register`] leaves it out
/// of the faces and of `inputs`/`outputs`, as upstream's card handler is not the
/// block's item capability).
const MODULE_SLOT: usize = STORAGE_SLOTS;
/// The container's slot count: the storage's hundred and the card slot.
const CONTAINER_SLOTS: usize = STORAGE_SLOTS + 1;
/// The action-bar prefix every readout carries.
const READOUT: &str = "Modular Storage: ";
/// The menu type the carried content declares
/// (`data/rftoolsstorage/horizon/menu/modular_storage.json`), named by the
/// block's container so that using the block opens it — upstream's GUI.
const MENU: &str = "rftoolsstorage:modular_storage";
/// The jar's handheld scanner tablet (`StorageScannerTabletItem`): a remote screen
/// for the storage scanner. The item, its model and the menu type it opens are
/// carried content; only its behaviour is this port's.
const TABLET: &str = "rftoolsstorage:tablet_scanner";
/// The jar's dump screen module (`DumpModuleItem`): a screen module that dumps
/// the player's shown stacks into a linked storage scanner. Its link, ghost
/// list and matching-tag switch ride its `minecraft:custom_data`
/// (`rftoolsstorage.dump_scanner` / `dump_shows` / `dump_matching_tag`), the
/// tablet's link shape; there is no Screen block to install it in here.
const DUMP: &str = crate::runtime::DUMP_MODULE;
/// The nine slots the tablet shows: the jar's `StorageControlScreenModule` has a
/// nine-item monitor; here the scan reply's rows fill them.
const TABLET_SLOTS: usize = 9;
/// The tablet menu's own slots: the nine item rows and, in the menu's second
/// row, the storage list (slice 29) — the "All routable" sentinel first, then
/// one slot per shown inventory. The menu is two rows (18 slots), as slice 18
/// opened it; the list section is what its second row was padding before.
const TABLET_MENU_SLOTS: usize = 18;
/// The first slot of the tablet menu's storage-list section, right after the
/// item rows.
const TABLET_LIST_FIRST: usize = TABLET_SLOTS;
/// The most inventories the list section shows (the sentinel plus eight);
/// upstream's `WidgetList` scrolls past that, the pin's chest menu cannot,
/// so a ninth inventory is off-screen until the menu is reopened (slice 29).
const TABLET_LIST_MAX: usize = 8;
/// The stack the list's sentinel slot shows: upstream's row is a star icon
/// (`ImageLabel`, `GuiStorageScanner.addStorageLine`), and a star is the
/// closest vanilla stack a chest-menu slot can carry (slice 29, deviation).
const TABLET_SENTINEL: &str = "minecraft:nether_star";
/// The vanilla component an item's linked block position rides in, as the jar's
/// tablet data does. The array is `rftoolsstorage.scanner = [x, y, z]`.
const KEY_CUSTOM_DATA: &str = "minecraft:custom_data";
/// The menu's one data slot: 1 while the storage is locked. It is not saved, so
/// it is filled when the menu opens and on every padlock press.
const DATA_LOCK: usize = 0;
/// The padlock button's id: `screen_click` answers it, the game sends the press
/// to `menu_button` (`AbstractContainerMenu.clickMenuButton`).
const BUTTON_LOCK: i32 = 0;
/// The panel: the tier-1 storage's 10 x 10 grid on the left and the player's
/// inventory to its right, so the whole screen is 210 px tall — under a vanilla
/// double chest's 222, the tallest screen the smallest vanilla GUI (240 px)
/// holds. Drawing slot by slot beats scrolling: the pin's screen layout is fixed
/// when the menu opens, so a scroll could not move a slot.
const SCREEN_WIDTH: f32 = 366.0;
const SCREEN_HEIGHT: f32 = 210.0;
const GRID_COLS: usize = 10;
const GRID_X: f32 = 8.0;
const GRID_Y: f32 = 26.0;
const SLOT_PITCH: f32 = 18.0;
const INVENTORY_X: f32 = 200.0;
const INVENTORY_Y: f32 = 26.0;
/// The card slot's top left, above the grid's first column (upstream's GUI keeps
/// it at the panel's left edge, `(5, 157)` in its own layout).
const MODULE_SLOT_AT: [f32; 2] = [GRID_X, 4.0];
/// The padlock button's rectangle, relative to the panel's top left: beside the
/// card slot, so the title clears both.
const LOCK_BUTTON: [f32; 4] = [32.0, 6.0, 46.0, 16.0];
/// The saved compound key a broken storage's contents wait under until its item
/// carries them: the container's stacks, in vanilla's `Items` shape, moved aside
/// before the removal so the engine's own container spill finds nothing to
/// scatter (`notes.md`, slice 4).
const KEY_CARRIED: &str = "carried";
/// The vanilla component that moves a block entity's saved data on its item
/// (`BlockEntity.applyComponentsFromItemStack`, `TypedEntityData.loadInto`).
const BLOCK_ENTITY_DATA: &str = "minecraft:block_entity_data";

/// The block key the click compares the loaded block against. A `BlockKey` only
/// names itself through a host, so it is asked for once, at registration.
static BLOCK_KEY: OnceLock<BlockKey> = OnceLock::new();
/// The scanner's block key, asked for once at registration for the same reason.
static SCANNER_KEY: OnceLock<BlockKey> = OnceLock::new();
/// The block's own item, resolved once at registration: `block_drops` runs with a
/// read-only level host, which cannot name an item, and only this block's own
/// drop takes the carried contents.
static ITEM_KEY: OnceLock<ItemKey> = OnceLock::new();
/// What an open tablet menu remembers (slices 28–29): its window id, the
/// inventories its storage-list section showed (in display order, the cells
/// behind the list slots), and the row the player selected there (`None` is
/// the "All routable" sentinel) — upstream's transient `lastSelectedInventory`
/// for this menu, forgotten when it closes.
#[derive(Clone)]
struct TabletWindow {
    window: i32,
    cells: Vec<[i32; 3]>,
    selected: Option<[i32; 3]>,
}

/// The window id of each player's open tablet menu, recorded when the tablet
/// opens it and forgotten when it closes (slice 28): `menu_clicked` hears
/// clicks in every menu a mod opened, so only the recorded window is this
/// tablet's. Transient by nature — a relaunch forgets it, and the next right
/// click opens (and records) a fresh menu.
static TABLET_WINDOWS: OnceLock<Mutex<HashMap<u128, TabletWindow>>> = OnceLock::new();

fn tablet_windows() -> &'static Mutex<HashMap<u128, TabletWindow>> {
    TABLET_WINDOWS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn record_tablet_window(uuid: u128, window: i32, cells: Vec<[i32; 3]>) {
    tablet_windows()
        .lock()
        .expect("tablet window registry lock poisoned")
        .insert(
            uuid,
            TabletWindow {
                window,
                cells,
                selected: None,
            },
        );
}

fn forget_tablet_window(uuid: u128, window: i32) {
    let mut windows = tablet_windows()
        .lock()
        .expect("tablet window registry lock poisoned");
    if windows
        .get(&uuid)
        .is_some_and(|state| state.window == window)
    {
        windows.remove(&uuid);
    }
}

/// The remembered state of the tablet menu `window`, or `None` when the
/// click is not in this tablet's recorded menu.
fn tablet_window_state(uuid: u128, window: i32) -> Option<TabletWindow> {
    let windows = tablet_windows()
        .lock()
        .expect("tablet window registry lock poisoned");
    let state = windows.get(&uuid)?;
    (state.window == window).then(|| state.clone())
}

/// Records the storage-list row a tablet menu click selected (`None` is the
/// sentinel), for the clicks that follow in the same menu.
fn set_tablet_selection(uuid: u128, window: i32, selected: Option<[i32; 3]>) {
    let mut windows = tablet_windows()
        .lock()
        .expect("tablet window registry lock poisoned");
    if let Some(state) = windows.get_mut(&uuid)
        && state.window == window
    {
        state.selected = selected;
    }
}

fn block_key() -> BlockKey {
    *BLOCK_KEY
        .get()
        .expect("registration runs before every hook")
}

fn scanner_key() -> BlockKey {
    *SCANNER_KEY
        .get()
        .expect("registration runs before every hook")
}

// --- registration ----------------------------------------------------------

/// Declare the block-entity type, attach its Part, declare the block's
/// container (100 slots, every face, inputs and outputs) and the menu it opens.
pub(crate) fn register(registrar: &mut dyn Registrar, _cx: &RegistrationContext) {
    let block = registrar.block_key(BLOCK);
    let _ = BLOCK_KEY.set(block);
    let kind = registrar
        .block_entity_type(BE_TYPE)
        .blocks(&[BLOCK])
        .build();
    registrar
        .block_entity_part(&kind, StorageBlock)
        .expect("one Part per block-entity type");
    registrar.menu_part(MENU, StorageMenu);
    // The block's own item: a placed storage takes back the contents a broken one
    // put on it (`minecraft:block_entity_data`), upstream's contents-in-the-block.
    let item = registrar.item_key(BLOCK);
    let _ = ITEM_KEY.set(item);
    registrar.item_part(item, StorageItem);
    let storage: Vec<usize> = (0..STORAGE_SLOTS).collect();
    // Upstream's `CapType.ITEMS` handler answers every side with the storage slots
    // only (its cards are a separate handler the capability never exposes), and a
    // hopper may both fill and empty it.
    // `..Default::default()` keeps a field a later game build adds from breaking
    // this literal (`cargo horizon-mod check` asks for it).
    #[expect(
        clippy::needless_update,
        reason = "the update is for a field a later game build may add"
    )]
    let container = ModContainer {
        slots: CONTAINER_SLOTS,
        faces: std::array::from_fn(|_| storage.clone()),
        inputs: storage.clone(),
        outputs: storage,
        // The block's use opens this menu, as a chest's does: the mod's own
        // surface instead of the slice-1 right-click substitute.
        menu: Some(MENU.to_owned()),
        ..ModContainer::default()
    };
    registrar.block_container(&block, container);
    register_scanner(registrar);
    // The handheld tablet: its use runs the scanner's own readout and opens the
    // blockless menu that shows it. No block entity, container or menu part is
    // needed — the menu type is carried content.
    let tablet = registrar.item_key(TABLET);
    registrar.item_part(tablet, TabletItem);
}

/// The scanner's declarations: its block-entity type and Part, its FE buffer
/// (`StorageScannerConfiguration`'s 50,000 / 500 a tick) and its container — the
/// GUI's in and out slots and the automation slot the tick routes
/// (`StorageScannerContainer`). The menu itself stays a gap: the pin's screen is a
/// fixed slot layout and the list widget is the next slice's, so the slots' consumer
/// here is the tick, not a screen.
fn register_scanner(registrar: &mut dyn Registrar) {
    let scanner = registrar.block_key(STORAGE_SCANNER);
    let _ = SCANNER_KEY.set(scanner);
    let kind = registrar
        .block_entity_type(SCANNER_BE_TYPE)
        .blocks(&[STORAGE_SCANNER])
        .build();
    registrar
        .block_entity_part(&kind, ScannerBlock)
        .expect("one Part per block-entity type");
    // `GenericEnergyStorage(this, true, MAXENERGY, RECEIVEPERTICK)`: filled from
    // any side up to 500 a move, never drained from outside (the machine spends
    // its own buffer), and the amount is the saved compound's `energy`.
    #[expect(
        clippy::needless_update,
        reason = "the update is for a field a later game build may add"
    )]
    let energy = ModEnergyBuffer {
        capacity: 50_000,
        max_insert: i32::try_from(SCANNER_RECEIVE_PER_TICK).unwrap_or(i32::MAX),
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
        ..ModEnergyBuffer::default()
    };
    registrar.block_energy(&scanner, energy);
    registrar.block_container(&scanner, scanner_container());
    // The scanner's own item: its placement records the owner (slice 16's access
    // rule), so a scanner belongs to whoever put it down.
    let item = registrar.item_key(STORAGE_SCANNER);
    registrar.item_part(item, ScannerItem);
}

/// `StorageScannerContainer`: three slots — the GUI's input, the out slot a request
/// fills and the automation input — with the jar's own capability policy:
/// `GenericItemHandler…insertable(slot(SLOT_IN_AUTO))`, so automation inserts into
/// the auto slot only, and McJtyLib's `extractable` default `(slot, stack) -> true`,
/// so every slot may be pulled from. No menu: the GUI's list is a later slice, and
/// the slots' consumer here is the tick.
fn scanner_container() -> ModContainer {
    let all = (0..SCANNER_SLOTS).collect::<Vec<_>>();
    #[expect(
        clippy::needless_update,
        reason = "the update is for a field a later game build may add"
    )]
    ModContainer {
        slots: SCANNER_SLOTS,
        faces: std::array::from_fn(|_| all.clone()),
        inputs: vec![SCANNER_AUTO_SLOT],
        outputs: vec![SCANNER_IN_SLOT, SCANNER_OUT_SLOT, SCANNER_AUTO_SLOT],
        menu: None,
        ..ModContainer::default()
    }
}

/// The scanner's Part: its block entity (the saved compound the FE buffer and the
/// radius live in) and the tick that routes its two input slots into the
/// inventories its scan finds.
struct ScannerBlock;

#[mod_api::horizon_part]
impl BlockPart for ScannerBlock {}

#[mod_api::horizon_part]
impl BlockEntityPart for ScannerBlock {
    /// The scanner gets a block entity with empty saved data; `energy` and `radius`
    /// are written by the game's energy handler, by `/rftoolsstorage radius` and by
    /// the inject tick.
    fn block_entity(
        &self,
        _level: LevelSide<'_>,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// `EntityBlock.getTicker`: the scanner ticks (upstream's `TickingTileEntity`),
    /// which is what turns its input slots into pushes. Never clear a value an
    /// earlier mod set.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick (`StorageScannerTileEntity.tickServer`): the GUI input, then
    /// the automation input, each a `rfPerInsert` attempt into the scanned
    /// inventories. The block entity is out of the world during the call, so its own
    /// slots and the buffer go through the payload; the neighbours are written
    /// through their `ITEMS` capability.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        if event.entity.items.len() != SCANNER_SLOTS {
            event.entity.items.resize(SCANNER_SLOTS, None);
        }
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let items = &mut event.entity.items;
        let changed = tick_scanner(host, event.pos, &mut saved, items);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The Part of the mod's one block-entity type: the modular storage declares a
/// block entity, and nothing else about it is per-block.
struct StorageBlock;

#[mod_api::horizon_part]
impl BlockPart for StorageBlock {
    /// A player's break that will drop the block (`IBlockExtension.onDestroyedByPlayer`,
    /// asked before the removal): the contents move aside into the block entity's saved
    /// data, so the engine's container spill finds an empty container, and
    /// [`carried_payload`] puts them on the block's own drop.
    ///
    /// A break that drops nothing (a creative break, a tool the block refuses) keeps the
    /// vanilla spill: the contents are not put on an item that will not be there.
    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        if event.will_harvest {
            stash_carried(host, event.pos);
        }
        None
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for StorageBlock {
    /// The block gets a block entity with empty saved data; `Items` are the
    /// container's, and `module`/`locked` are written by the clicks.
    fn block_entity(
        &self,
        _level: LevelSide<'_>,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The storage's menu layout (`native_screen`): the 100 slots of the grid,
    /// then the player's inventory beside it.
    fn screen(&self, _host: &dyn Host, _event: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(menu_screen())
    }

    /// The padlock, drawn over the panel; the grid and its frames are the
    /// engine's (`own_background` is false).
    fn screen_draw(&self, _host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        draw_screen(event);
    }

    /// A press on the padlock names the menu button the game sends to the
    /// server; a press anywhere else is none of ours.
    fn screen_click(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenClickEvent<'_>,
    ) -> Option<i32> {
        let [x, y, width, height] = LOCK_BUTTON;
        let [at_x, at_y] = event.at;
        // A widget takes the left button only (`AbstractWidget.isValidClickButton`).
        (!event.right && (x..x + width).contains(&at_x) && (y..y + height).contains(&at_y))
            .then_some(BUTTON_LOCK)
    }

    /// The padlock's press, on the server (`clickMenuButton`).
    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        press_lock(host, event);
    }
}

/// The block's own item: a storage placed from a stack takes back the contents a
/// broken one carried on it (`minecraft:block_entity_data`), as upstream's block
/// finds the contents the module keyed.
pub(crate) struct StorageItem;

#[mod_api::horizon_part]
impl ItemPart for StorageItem {
    /// `BlockItemExtension.onBlockPlacedBy`, after the engine applied the item's
    /// `minecraft:block_entity_data` to the new block entity: write the carried
    /// stacks back into its slots, clamped, and clear the key so they travel once.
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let block = event.state.block().id(&*host);
        if block != BLOCK {
            return;
        }
        restore_carried(host, event.pos);
    }
}

/// The storage scanner's own item: placing it records who placed it, so the block
/// knows whose scanner it is (`runtime::scanner_open`). Upstream keeps no owner —
/// it leaves the question to claim mods — and the pin has no claim query, so the
/// placer is the only recorded authority a machine can carry. A scanner placed by
/// anything but a player (`setblock`, a piston, a dispenser) keeps no owner and
/// is **ownerless**: only an operator may drive it (`runtime::scanner_open`).
pub(crate) struct ScannerItem;

#[mod_api::horizon_part]
impl ItemPart for ScannerItem {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let block = event.state.block().id(&*host);
        if block != STORAGE_SCANNER {
            return;
        }
        let Some(placer) = event.placer else {
            return;
        };
        let Some(uuid) = placer.entity().uuid(host) else {
            return;
        };
        let Some(entity) = entity_at(&*host, event.pos) else {
            return;
        };
        let mut data = Compound::new();
        data.insert(KEY_OWNER.into(), owner_tag(uuid));
        let _ = entity.merge_data(host, data);
    }
}

/// The jar's `StorageScannerTabletItem`: a right click is the remote scanner's
/// screen. The pin has no item-scoped screen hook, but it has a stamped item use
/// (`ItemPart::use_item`) and a blockless mod menu (`PlayerRef::open_mod_menu`), so
/// the tablet calls the very same scan helper a `/rftoolsstorage scan` calls and
/// shows the reply in a menu it opens from the item.
pub(crate) struct TabletItem;

#[mod_api::horizon_part]
impl ItemPart for TabletItem {
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        tablet_use(host, event)
    }
}

/// The tablet's right click, on the authoritative side only. The client's copy of
/// the event carries the held stack too (the client-held-stack read the item-keyed
/// menu route needs), but only the server may spend FE or open a menu.
/// A message from an item's use goes to the player directly: the command
/// feedback channel has no source outside a command hook.
fn tablet_tell(host: &mut dyn ServerHost, player: PlayerRef, line: &str) {
    let _ = player.tell(host, Text::literal(line));
}

fn tablet_use(host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
    let HostSide::Server(host) = host else {
        return None;
    };
    // One gesture per click: the off hand follows the main hand in the same use.
    if event.hand != Hand::Main {
        return None;
    }
    let player = host.player(event.player)?;
    let level = host.level(host.dimension())?;
    let permission =
        PermissionLevel::from_level(i32::from(player.permission_level(&*host).unwrap_or(0)));
    let source = CommandSource::Player { player, permission };
    // A linked position in the tablet wins; a tablet with none reaches the
    // nearest scanner the caller may drive, exactly as the reach rule does for
    // `/rftoolsstorage scan <pos>`. The resolution is `runtime::tablet_target`:
    // a live link scans its cell from any distance the scanner's own rule
    // allows, and a stale link — the linked cell no longer holds a scanner —
    // refuses here, before any scan is priced, with no fallback to the
    // nearest scanner.
    let linked = tablet_link(event.stack);
    let linked_is_scanner = linked.is_some_and(|pos| is_scanner(&*host, pos));
    let nearest = if linked.is_none() {
        nearest_scanner(host, player, &source, level)
    } else {
        None
    };
    let Some(target) = tablet_target(linked, linked_is_scanner, nearest) else {
        tablet_tell(host, player, "no scanner network in range");
        return Some(InteractionResult::Fail);
    };
    let at = match target {
        TabletTarget::Linked(at) | TabletTarget::Nearest(at) => at,
        TabletTarget::Stale(at) => {
            let line = tablet_stale_line(&block_id_at(&*host, at));
            tablet_tell(host, player, &line);
            return Some(InteractionResult::Fail);
        }
    };
    if !may_touch(host, &source, level, at) {
        tablet_tell(
            host,
            player,
            &format!(
                "You must be an operator or within {:.0} blocks of the storage.",
                INSPECT_RANGE
            ),
        );
        return Some(InteractionResult::Fail);
    }
    // The same call the command makes: one `rfPerRequest`, the same saved radius,
    // sort and search, the same refusal at an empty buffer and the same reply.
    let reply = scan_readout(host, &source, at, "");
    if reply.contains("not a storage scanner") || reply.contains("no power") {
        tablet_tell(host, player, &reply);
        return Some(InteractionResult::Fail);
    }
    // The menu's second row is the storage list (slice 29): the sentinel
    // first, then one slot a shown inventory carrying that inventory's
    // block item — upstream's row panel renders `c.block()` the same way.
    // `scan_readout` just refreshed and saved the inventory order, so the
    // walk's list is the order the rows show.
    let cells = tablet_list_cells(host, at);
    let mut slots: Vec<Option<ItemStack>> = vec![None; TABLET_MENU_SLOTS];
    for (slot, (id, count)) in tablet_rows(&reply, TABLET_SLOTS).into_iter().enumerate() {
        slots[slot] = stack_of(&*host, &id, count);
    }
    slots[TABLET_LIST_FIRST] = stack_of(&*host, TABLET_SENTINEL, 1);
    for (index, cell) in cells.iter().enumerate() {
        let block = block_id_at(&*host, *cell);
        slots[TABLET_LIST_FIRST + 1 + index] = stack_of(&*host, &block, 1);
    }
    // The pin's blockless mod-menu path (`PlayerRef::open_mod_menu`) opens a
    // server window but binds no client screen: `native_screen` is asked for a
    // block, and a tablet has none, so the client closes it again. The stamped
    // item-keyed surface that does show a screen here is `open_menu`: a typed
    // title and typed item rows, in one call, with no block to bind.
    let opened = host.open_menu(
        event.player,
        2,
        Text::literal(reply.clone()),
        slots,
        MenuReplace::CloseFirst,
    );
    match opened {
        Ok(Some(window)) => {
            // The click hook hears every native menu; only clicks in this
            // recorded window are the tablet screen's row clicks (slice 28),
            // its list rows (slice 29) included.
            record_tablet_window(event.player, window, cells);
            Some(InteractionResult::Success)
        }
        _ => {
            tablet_tell(host, player, "the tablet could not open its screen");
            Some(InteractionResult::Fail)
        }
    }
}

/// A `tablet_scanner` stack in the player's inventory, for the click hook:
/// the selected slot's tablet first (the one that opened the menu), else the
/// first tablet found. `None` when the player carries no tablet at all.
fn tablet_in_inventory(host: &dyn Host, player: PlayerRef) -> Option<ItemStack> {
    let selected = player.selected_slot(host);
    let mut fallback = None;
    for (at, stack) in player.inventory_slots(host)? {
        if stack.item().id(host) != TABLET {
            continue;
        }
        if selected == usize::try_from(at).ok() {
            return Some(stack);
        }
        fallback.get_or_insert(stack);
    }
    fallback
}

/// An item stack of `id` × `count`, or `None` when the id names no item the
/// game knows — the display stacks of the tablet menu (slice 29).
fn stack_of(host: &dyn Host, id: &str, count: u32) -> Option<ItemStack> {
    let key = Identifier::parse(id)
        .ok()
        .and_then(|id| host.item_key(&id))?;
    ItemStack::new(key, count)
}

/// The inventories the tablet menu's storage-list section shows for the
/// scanner at `at`, in display order: the walk order the open-time scan
/// refreshed and saved (slice 23), capped at [`TABLET_LIST_MAX`] and limited
/// to cells whose block has an item stack to show — upstream's row renders
/// the inventory's block, so a cell with no block item has no row here.
fn tablet_list_cells(host: &mut dyn ServerHost, at: [i32; 3]) -> Vec<[i32; 3]> {
    let Some(entity) = scanner_entity(&*host, at) else {
        return Vec::new();
    };
    let data = entity.data(&*host);
    let radius = saved_radius(data.as_ref());
    let Some(level) = host.level(host.dimension()) else {
        return Vec::new();
    };
    let mut cells = Vec::new();
    for cell in walk_candidates(host, level, at, radius, data.as_ref()) {
        if cells.len() >= TABLET_LIST_MAX {
            break;
        }
        if stack_of(&*host, &block_id_at(&*host, cell), 1).is_some() {
            cells.push(cell);
        }
    }
    cells
}

/// The full slot vector of the tablet menu: the item rows from `found`, the
/// sentinel, then one block stack a shown inventory (slice 29).
fn tablet_menu_slots(
    host: &dyn Host,
    found: &[Found],
    cells: &[[i32; 3]],
) -> Vec<Option<ItemStack>> {
    let mut slots: Vec<Option<ItemStack>> = vec![None; TABLET_MENU_SLOTS];
    for (slot, entry) in found.iter().take(TABLET_SLOTS).enumerate() {
        slots[slot] = stack_of(host, &entry.item, entry.count);
    }
    slots[TABLET_LIST_FIRST] = stack_of(host, TABLET_SENTINEL, 1);
    for (index, cell) in cells.iter().enumerate() {
        let block = block_id_at(host, *cell);
        slots[TABLET_LIST_FIRST + 1 + index] = stack_of(host, &block, 1);
    }
    slots
}

/// The scanner a click in the tablet menu acts on, with the same refusals
/// `tablet_use` answers: the linked cell in the carried tablet (its list and
/// active cell, slices 20/21), else the nearest scanner in reach, gated by
/// `may_touch`. `None` — after telling the player why — when there is no
/// tablet, no scanner, a stale link or no permission.
fn resolve_tablet_scanner(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    player: PlayerRef,
    level: LevelRef,
) -> Option<[i32; 3]> {
    let tablet = tablet_in_inventory(&*host, player)?;
    let linked = tablet_link(&tablet);
    let linked_is_scanner = linked.is_some_and(|pos| is_scanner(&*host, pos));
    let nearest = if linked.is_none() {
        nearest_scanner(host, player, source, level)
    } else {
        None
    };
    let Some(target) = tablet_target(linked, linked_is_scanner, nearest) else {
        tablet_tell(host, player, "no scanner network in range");
        return None;
    };
    let at = match target {
        TabletTarget::Linked(at) | TabletTarget::Nearest(at) => at,
        TabletTarget::Stale(at) => {
            let line = tablet_stale_line(&block_id_at(&*host, at));
            tablet_tell(host, player, &line);
            return None;
        }
    };
    if !may_touch(host, source, level, at) {
        tablet_tell(
            host,
            player,
            &format!(
                "You must be an operator or within {:.0} blocks of the storage.",
                INSPECT_RANGE
            ),
        );
        return None;
    }
    Some(at)
}

/// One storage-list row's contents as sorted kinds: `getInventoryForBlock`'s
/// two branches (slice 14's `contents_readout` without its line) — a cell
/// lists its own contents, the sentinel lists only the starred inventories.
/// A cell the caller may not use lists nothing.
fn row_found(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    pos: [i32; 3],
    target: Option<[i32; 3]>,
) -> Vec<Found> {
    let Some(entity) = scanner_entity(&*host, pos) else {
        return Vec::new();
    };
    let data = entity.data(&*host);
    let radius = saved_radius(data.as_ref());
    let sort = saved_sort(data.as_ref());
    let Some(level) = host.level(host.dimension()) else {
        return Vec::new();
    };
    let entries = match target {
        Some(at) => {
            if may_use_target(host, Driver::Caller(source), level, at) {
                cell_entries(host, level, at)
            } else {
                Vec::new()
            }
        }
        None => {
            let routable = saved_routable(data.as_ref());
            let candidates = walk_candidates(host, level, pos, radius, data.as_ref());
            let mut entries = Vec::new();
            for at in scan_targets(
                &mut *host,
                level,
                pos,
                &routable,
                &candidates,
                Driver::Caller(source),
            ) {
                entries.extend(cell_entries(host, level, at));
            }
            entries
        }
    };
    sorted_found(host, sort, &merge_counts(&entries))
}

/// A click in a menu a mod opened (`menu_clicked`, slices 28–29): the pin's
/// native menus move nothing on a click — each reaches the mod — so a click
/// on a tablet item-row slot runs the GUI's own item-row rule
/// (`GuiStorageScanner`'s `select` → `requestStack`: a plain click a whole
/// stack at `rfPerRequest`, a shift-click one item at the tenth price),
/// scoped to the storage-list row the player selected in this menu (the
/// sentinel keeps the starred walk), and a click on a list slot runs the
/// list's `select` → `getInventoryOnServer`: the row's contents, told to the
/// player for free, and the item rows refreshed to them. Only the tablet's
/// recorded window is heard; clicks in any other menu, on the player's own
/// slots, or in a mode with no row action do nothing.
pub(crate) fn on_menu_clicked(host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
    let Some(state) = tablet_window_state(event.uuid, event.window) else {
        return;
    };
    let TabletWindow {
        cells, selected, ..
    } = state;
    let Some(player) = host.player(event.uuid) else {
        return;
    };
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let permission =
        PermissionLevel::from_level(i32::from(player.permission_level(&*host).unwrap_or(0)));
    let source = CommandSource::Player { player, permission };
    if let Some(click) = tablet_click(event.slot, event.button, event.mode, TABLET_SLOTS) {
        let Ok(slot) = usize::try_from(event.slot) else {
            return;
        };
        let Some(menu) = host.menu(event.uuid, event.window) else {
            return;
        };
        let Some(Some(stack)) = menu.slot(&*host, slot) else {
            return;
        };
        let Some(at) = resolve_tablet_scanner(host, &source, player, level) else {
            return;
        };
        // The GUI's row click is `requestStack` (slice 7's command path): the
        // plain/shift choice is only its amount — no count (whole stack, full
        // price) or one item (the tenth price) — and every refusal it answers
        // (no power, out slot, nothing to pull) charges and moves nothing.
        // `selected` is this menu's list row: a cell scopes the pull to that
        // inventory alone, the sentinel to the starred walk.
        let line = request_readout(
            host,
            &source,
            at,
            &stack,
            tablet_click_explicit(click),
            selected,
        );
        tablet_tell(host, player, &line);
        if line.contains(": pulled ") {
            refresh_tablet_menu(
                host,
                &source,
                at,
                event.uuid,
                event.window,
                selected,
                &cells,
            );
        }
        return;
    }
    let shown = cells.len() + 1;
    let Some(row) = tablet_list_click(
        event.slot,
        event.button,
        event.mode,
        TABLET_LIST_FIRST,
        shown,
    ) else {
        return;
    };
    let Some(target) = tablet_list_row(row, &cells) else {
        return;
    };
    let Some(at) = resolve_tablet_scanner(host, &source, player, level) else {
        return;
    };
    // The list's select is `getInventoryForBlock` (slice 14): a listing is
    // not a request, so it charges nothing. A refused row (the cell left
    // the box since the menu opened) changes no selection.
    let line = contents_readout(host, &source, at, target);
    tablet_tell(host, player, &line);
    if line.contains("is not an inventory in the scan box") {
        return;
    }
    set_tablet_selection(event.uuid, event.window, target);
    refresh_tablet_menu(host, &source, at, event.uuid, event.window, target, &cells);
}

/// The tablet menu after a list select or a row click pulled something: a
/// free recount of the selected row (a listing is not a request — upstream's
/// GUI refreshes its list after `requestItem` without a second charge)
/// written back through `menu_set_items`, so the item rows name what the
/// selected row holds and the list rows stay. The title keeps the open-time
/// scan reply and its FE; the buffer's truth is the saved compound and the
/// `pulled …` line the click answered.
fn refresh_tablet_menu(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    at: [i32; 3],
    uuid: u128,
    window: i32,
    selected: Option<[i32; 3]>,
    cells: &[[i32; 3]],
) {
    let found = row_found(host, source, at, selected);
    let slots = tablet_menu_slots(&*host, &found, cells);
    let _ = host.menu_set_items(uuid, window, slots);
}

/// The tablet menu closed: forget its window so a later menu that reuses the
/// id is not mistaken for the tablet screen.
pub(crate) fn on_menu_closed(_host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
    forget_tablet_window(event.uuid, event.window);
}

/// The tablet's saved link state from its `minecraft:custom_data`
/// (`rftoolsstorage` compound): the ordered `scanners` list, the
/// `scanner_current` index and the legacy single `scanner` cell of a
/// pre-list (0.2.20) tablet. A stack carrying none of them reads as empty.
fn tablet_state(stack: &ItemStack) -> (Vec<[i32; 3]>, usize, Option<[i32; 3]>) {
    let Some(components) = stack.components() else {
        return (Vec::new(), 0, None);
    };
    let Some(custom) = field(Some(components.as_nbt()), KEY_CUSTOM_DATA) else {
        return (Vec::new(), 0, None);
    };
    let Tag::Compound(custom) = custom else {
        return (Vec::new(), 0, None);
    };
    let Some(rfs) = field(Some(custom), "rftoolsstorage") else {
        return (Vec::new(), 0, None);
    };
    let Tag::Compound(rfs) = rfs else {
        return (Vec::new(), 0, None);
    };
    let legacy = match field(Some(rfs), "scanner") {
        Some(Tag::IntArray(xyz)) => tablet_linked_pos(xyz),
        _ => None,
    };
    let cells = match field(Some(rfs), "scanners") {
        Some(Tag::IntArray(flat)) => tablet_link_list(flat),
        _ => Vec::new(),
    };
    let current = match field(Some(rfs), "scanner_current") {
        Some(Tag::Int(index)) => usize::try_from(*index).unwrap_or(0),
        _ => 0,
    };
    (cells, current, legacy)
}

/// The effective link list a write starts from: the saved list when present,
/// else a pre-list tablet's single legacy cell as a one-cell list (its first
/// write materialises `scanners`/`scanner_current`), else empty.
fn tablet_cells(stack: &ItemStack) -> Vec<[i32; 3]> {
    let (cells, _, legacy) = tablet_state(stack);
    if cells.is_empty() {
        legacy.into_iter().collect()
    } else {
        cells
    }
}

/// The scanner position linked into the tablet's own `minecraft:custom_data`
/// component and currently active, when the stack carries one: the list
/// entry at `scanner_current`, with the legacy `rftoolsstorage.scanner`
/// cell as the fallback a 0.2.20 tablet still reads through
/// (`runtime::tablet_active_link`).
fn tablet_link(stack: &ItemStack) -> Option<[i32; 3]> {
    let (cells, current, legacy) = tablet_state(stack);
    tablet_active_link(&cells, current, legacy)
}

/// The component patch that saves a tablet's whole link list (slice 21): the
/// active `scanner` cell (the slice-20 mirror a single-cell reader still
/// understands), the ordered `scanners` list and the `scanner_current`
/// index — written by the link write and by a cycle alike, so the three keys
/// can never disagree about which scanner is active. The inverse of
/// [`tablet_state`]; an empty list or an out-of-range index writes nothing.
fn tablet_links_patch(cells: &[[i32; 3]], current: usize) -> Compound {
    let Some(at) = cells.get(current).copied() else {
        return Compound::new();
    };
    let flat: Vec<i32> = cells.iter().flatten().copied().collect();
    let custom = Tag::compound([(
        "rftoolsstorage",
        Tag::compound([
            ("scanner", Tag::IntArray(at.to_vec())),
            ("scanners", Tag::IntArray(flat)),
            (
                "scanner_current",
                Tag::Int(i32::try_from(current).unwrap_or(i32::MAX)),
            ),
        ]),
    )]);
    Compound::from_iter([(KEY_CUSTOM_DATA.into(), custom)])
}

/// `/rftoolsstorage tablet <pos>`: link the caller's held `tablet_scanner` to
/// the scanner at `pos`, writing the cell into its `minecraft:custom_data`
/// (the shape [`tablet_link`] reads back on the next right click). The cell
/// joins the tablet's link list and becomes its active scanner
/// (`runtime::tablet_list_append`); a pre-list tablet's single saved cell
/// seeds the list, so linking a second scanner keeps the first cycable.
/// The dispatcher's `may_touch` gate at `pos` has already run — for a scanner
/// that is the owner/operator rule — and a cell that is not a scanner is
/// refused here, so a link can only go stale by the scanner leaving its cell
/// afterwards. Holding anything but the tablet refuses without writing.
fn tablet_link_readout(host: &mut dyn ServerHost, source: &CommandSource, pos: [i32; 3]) -> String {
    let block = block_id_at(&*host, pos);
    if !is_storage_scanner(&block) {
        return format!("{block}: not a storage scanner");
    }
    let refusal = format!("{block}: hold a {TABLET} to link it");
    let CommandSource::Player { player, .. } = source else {
        return refusal;
    };
    let player = *player;
    let Some(held) = held_stack(&*host, player) else {
        return refusal;
    };
    if held.item().id(&*host) != TABLET {
        return refusal;
    }
    let Some(slot) = player.selected_slot(host) else {
        return format!("{block}: the tablet could not be linked");
    };
    let mut linked = held.clone();
    let (cells, current) = tablet_list_append(&tablet_cells(&held), pos);
    let patch = tablet_links_patch(&cells, current);
    if linked.apply_components(&patch).is_err()
        || player
            .set_inventory_slot(host, u32::try_from(slot).unwrap_or(u32::MAX), Some(linked))
            .is_err()
    {
        return format!("{block}: the tablet could not be linked");
    }
    tablet_link_line(&block, pos)
}

/// `/rftoolsstorage cycle [prev]`: upstream's `IItemCycler.cycle` over the
/// held tablet's saved link list — step the active index forward (or back
/// with `prev`), wrapping at both ends (`runtime::tablet_cycle_index`), and
/// rewrite the list with the new active cell mirrored into `scanner`, so the
/// next right click scans that scanner. A tablet with no linked scanner
/// refuses without writing, as does any caller not holding the tablet. The
/// cycle gates only the held tablet, never the active cell: cycling is how a
/// player moves off a stale link, whose refusal stays slice 20's.
fn tablet_cycle_readout(host: &mut dyn ServerHost, source: &CommandSource, next: bool) -> String {
    let refusal = format!("{TABLET}: hold a {TABLET} to cycle it");
    let CommandSource::Player { player, .. } = source else {
        return refusal;
    };
    let player = *player;
    let Some(held) = held_stack(&*host, player) else {
        return refusal;
    };
    if held.item().id(&*host) != TABLET {
        return refusal;
    }
    let cells = tablet_cells(&held);
    if cells.is_empty() {
        return format!("{TABLET}: no linked scanner to cycle");
    }
    let (_, current, _) = tablet_state(&held);
    let Some(new_current) = tablet_cycle_index(cells.len(), current, next) else {
        return format!("{TABLET}: no linked scanner to cycle");
    };
    let Some(at) = cells.get(new_current).copied() else {
        return format!("{TABLET}: no linked scanner to cycle");
    };
    let Some(slot) = player.selected_slot(host) else {
        return format!("{TABLET}: the tablet could not be cycled");
    };
    let mut cycled = held.clone();
    let patch = tablet_links_patch(&cells, new_current);
    if cycled.apply_components(&patch).is_err()
        || player
            .set_inventory_slot(host, u32::try_from(slot).unwrap_or(u32::MAX), Some(cycled))
            .is_err()
    {
        return format!("{TABLET}: the tablet could not be cycled");
    }
    tablet_cycle_line(TABLET, at, new_current, cells.len())
}

/// The dump module's saved state from its `minecraft:custom_data`
/// (`rftoolsstorage` compound): the linked scanner cell, the 28 ghost cells
/// as item ids (upstream's `DumpScreenModule.stacks`, matched by item alone),
/// and the matching-tag switch. Absent keys read as upstream's `DEFAULT`:
/// no link, every ghost empty, tag matching off.
fn dump_state(stack: &ItemStack) -> (Option<[i32; 3]>, Vec<Option<String>>, bool) {
    let mut shows: Vec<Option<String>> = vec![None; DUMP_CELLS];
    let Some(components) = stack.components() else {
        return (None, shows, false);
    };
    let Some(custom) = field(Some(components.as_nbt()), KEY_CUSTOM_DATA) else {
        return (None, shows, false);
    };
    let Tag::Compound(custom) = custom else {
        return (None, shows, false);
    };
    let Some(rfs) = field(Some(custom), "rftoolsstorage") else {
        return (None, shows, false);
    };
    let Tag::Compound(rfs) = rfs else {
        return (None, shows, false);
    };
    let linked = match field(Some(rfs), "dump_scanner") {
        Some(Tag::IntArray(xyz)) => tablet_linked_pos(xyz),
        _ => None,
    };
    if let Some(Tag::List(entries)) = field(Some(rfs), "dump_shows") {
        for (cell, entry) in entries.iter().take(DUMP_CELLS).enumerate() {
            if let Tag::String(id) = entry {
                let id = id.to_string_lossy().to_owned();
                if !id.is_empty() {
                    shows[cell] = Some(id);
                }
            }
        }
    }
    let matching = matches!(field(Some(rfs), "dump_matching_tag"), Some(Tag::Byte(1)));
    (linked, shows, matching)
}

/// The component patch that saves a dump module's whole state (slice 26):
/// the linked scanner cell (absent when unlinked — upstream's INVALID),
/// the 28 ghost cells as item-id strings (empty string a cleared cell) and
/// the matching-tag switch — written by the link click, the cell command
/// and the tag toggle alike, so the three keys can never disagree. The
/// inverse of [`dump_state`].
fn dump_patch(linked: Option<[i32; 3]>, shows: &[Option<String>], matching_tag: bool) -> Compound {
    let mut rfs = vec![(
        "dump_shows",
        Tag::List(
            (0..DUMP_CELLS)
                .map(|cell| {
                    Tag::String(
                        shows
                            .get(cell)
                            .and_then(Option::as_deref)
                            .unwrap_or("")
                            .into(),
                    )
                })
                .collect(),
        ),
    )];
    if let Some(at) = linked {
        rfs.push(("dump_scanner", Tag::IntArray(at.to_vec())));
    }
    rfs.push(("dump_matching_tag", Tag::Byte(i8::from(matching_tag))));
    let custom = Tag::compound([("rftoolsstorage", Tag::compound(rfs))]);
    Compound::from_iter([(KEY_CUSTOM_DATA.into(), custom)])
}

/// Rewrite the caller's held dump module through `edit`, the tablet link
/// write's gate: a player holding anything but the dump module (or no
/// player at all) gets `refusal` and nothing is written.
#[allow(clippy::too_many_arguments)]
fn dump_edit_held(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    refusal: &str,
    edit: impl Fn(&mut Option<[i32; 3]>, &mut Vec<Option<String>>, &mut bool),
) -> Result<(), String> {
    let CommandSource::Player { player, .. } = source else {
        return Err(refusal.to_owned());
    };
    let player = *player;
    let Some(held) = held_stack(&*host, player) else {
        return Err(refusal.to_owned());
    };
    if !is_dump_module(&held.item().id(&*host)) {
        return Err(refusal.to_owned());
    }
    let Some(slot) = player.selected_slot(host) else {
        return Err(format!("{DUMP}: the dump module could not be written"));
    };
    let (mut linked, mut shows, mut matching) = dump_state(&held);
    edit(&mut linked, &mut shows, &mut matching);
    let mut written = held.clone();
    let patch = dump_patch(linked, &shows, matching);
    if written.apply_components(&patch).is_err()
        || player
            .set_inventory_slot(host, u32::try_from(slot).unwrap_or(u32::MAX), Some(written))
            .is_err()
    {
        return Err(format!("{DUMP}: the dump module could not be written"));
    }
    Ok(())
}

/// `/rftoolsstorage dump <cell> <item>`: one of the dump module GUI's 28
/// ghost stacks (`createGui`'s `ghostStack`), as a command on the held
/// module — the pin has no ghost slot kind to show it in. `minecraft:air`
/// clears the cell, as the crafting grid's cells do.
fn dump_cell_readout(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    cell: usize,
    item: &ItemStack,
) -> String {
    let refusal = format!("{DUMP}: hold a {DUMP} to set its dump cell");
    if !(1..=DUMP_CELLS).contains(&cell) {
        return format!("{DUMP}: the dump module has cells 1 to {DUMP_CELLS}");
    }
    let ghost = (item.item().id(&*host) != "minecraft:air" && item.count() > 0)
        .then(|| item.item().id(&*host));
    match dump_edit_held(host, source, &refusal, |_, shows, _| {
        dump_set_cell(shows, cell, ghost.clone());
    }) {
        Ok(()) => format!("{DUMP}: {}", dump_cell_line(cell, ghost.as_deref())),
        Err(line) => line,
    }
}

/// `/rftoolsstorage dump tag <on|off>`: the dump module GUI's matching-tag
/// toggle ("If enabled use common tags to match items").
fn dump_tag_readout(host: &mut dyn ServerHost, source: &CommandSource, on: bool) -> String {
    let refusal = format!("{DUMP}: hold a {DUMP} to switch its matching tag");
    match dump_edit_held(host, source, &refusal, |_, _, matching| {
        *matching = on;
    }) {
        Ok(()) => format!("{DUMP}: {}", dump_tag_line(on)),
        Err(line) => line,
    }
}

/// `/rftoolsstorage dump`: `DumpScreenModule.mouseClick` with the screen
/// button replaced by the command (slices 8/9/21's convention) — every shown
/// stack in the player's inventory goes through the linked scanner's
/// `injectStackFromScreen` (the insert walk, one `rfPerInsert` charged only
/// when a stack emptied), and the rest stay. The scanner is the one linked
/// into the held module; a stale link refuses before anything moves, and the
/// dispatcher's scanner gate (`may_touch`: owner or operator) runs first.
fn dump_trigger_readout(host: &mut dyn ServerHost, source: &CommandSource) -> String {
    let refusal = format!("{DUMP}: hold a {DUMP} to dump with it");
    let CommandSource::Player { player, .. } = source else {
        return refusal;
    };
    let player = *player;
    let Some(held) = held_stack(&*host, player) else {
        return refusal;
    };
    if !is_dump_module(&held.item().id(&*host)) {
        return refusal;
    }
    let (linked, shows, matching) = dump_state(&held);
    let Some(linked) = linked else {
        return format!("{DUMP}: {}", dump_not_linked_line());
    };
    let block = block_id_at(&*host, linked);
    if !is_storage_scanner(&block) {
        return tablet_stale_line(&block);
    }
    let Some(entity) = scanner_entity(&*host, linked) else {
        return tablet_stale_line(&block);
    };
    let Some(level) = host.level(host.dimension()) else {
        return tablet_stale_line(&block);
    };
    if !may_touch(host, source, level, linked) {
        return format!(
            "You must be an operator or within {:.0} blocks of the storage.",
            INSPECT_RANGE
        );
    }
    let data = entity.data(&*host);
    let mut stored = saved_count(data.as_ref(), KEY_ENERGY);
    let radius = saved_radius(data.as_ref());
    let routable = saved_routable(data.as_ref());
    let candidates = walk_candidates(&mut *host, level, linked, radius, data.as_ref());
    // `matchingTag`: a stack is also shown when it shares a tag with a ghost
    // stack's item (`hasCommonTag`). The tags service enumerates an item's
    // tags at this pin (`Tags::item_tags`); unavailable tags match nothing.
    let ghost_tags: Vec<_> = if matching {
        shows
            .iter()
            .flatten()
            .filter_map(|id| Identifier::parse(id).ok())
            .filter_map(|id| host.item_key(&id))
            .flat_map(|key| host.tags().item_tags(key).unwrap_or_default())
            .collect()
    } else {
        Vec::new()
    };
    let is_shown = |host: &dyn Host, stack: &ItemStack| -> bool {
        let item = stack.item().id(host);
        dump_is_shown(&shows, &item)
            || (matching
                && host
                    .tags()
                    .item_tags(stack.item())
                    .is_some_and(|tags| tags.iter().any(|tag| ghost_tags.contains(tag))))
    };
    let Some(inventory) = player.inventory_slots(&*host) else {
        return format!("{block}: {}", dump_nothing_line(stored));
    };
    let shown: Vec<(u32, ItemStack)> = inventory
        .into_iter()
        .filter(|(_, stack)| stack.count() > 0 && is_shown(&*host, stack))
        .collect();
    if shown.is_empty() {
        return format!("{block}: {}", dump_nothing_line(stored));
    }
    let price = insert_price(scanner_settings().rf_per_insert);
    if stored >= price
        && !has_routable(host, Driver::Caller(source), linked, &routable, &candidates)
    {
        return format!("{block}: {}", no_routable_line(stored));
    }
    let mut dumped: Vec<(String, u32)> = Vec::new();
    let mut power_refused: Option<(u32, String)> = None;
    for (slot, stack) in &shown {
        if stored < price {
            power_refused.get_or_insert((stack.count(), stack.item().id(&*host)));
            continue;
        }
        let resource = ItemResource::of(stack);
        let Some(inserted) = insert_to_inventories(
            host,
            Driver::Caller(source),
            player,
            *slot,
            stack,
            &Insertion {
                own: linked,
                routable: &routable,
                candidates: &candidates,
                resource: &resource,
                amount: stack.count(),
            },
        ) else {
            continue;
        };
        if inserted.moved == 0 {
            continue;
        }
        match insert_charge(stored, price, inserted.emptied) {
            InsertCharge::NoPower => {
                power_refused.get_or_insert((stack.count(), stack.item().id(&*host)));
            }
            InsertCharge::Free(after) => stored = after,
            InsertCharge::Paid(after) => {
                let mut spent = Compound::new();
                spent.insert(
                    KEY_ENERGY.into(),
                    Tag::Int(i32::try_from(after).unwrap_or(i32::MAX)),
                );
                let _ = entity.merge_data(&mut *host, spent);
                stored = after;
            }
        }
        let item = stack.item().id(&*host);
        if let Some((_, count)) = dumped.iter_mut().find(|(id, _)| *id == item) {
            *count += inserted.moved;
        } else {
            dumped.push((item, inserted.moved));
        }
    }
    if !dumped.is_empty() {
        return format!("{block}: {}", dump_dumped_line(&dumped, stored));
    }
    match power_refused {
        Some((count, item)) => format!(
            "{block}: {}",
            request_no_power_line(stored, price, count, &item)
        ),
        None => format!("{block}: {}", dump_nothing_line(stored)),
    }
}

/// The nearest scanner within the reach rule that the caller may drive. The
/// tablet is a remote *screen*, not a remote arm: it cannot reach past the same
/// eight blocks a direct `/rftoolsstorage scan` may use.
fn nearest_scanner(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    source: &CommandSource,
    level: LevelRef,
) -> Option<[i32; 3]> {
    let at = player.entity().position(host)?;
    let feet = [at[0] as i32, at[1] as i32, at[2] as i32];
    let radius = INSPECT_RANGE as i32;
    let mut best: Option<(f64, [i32; 3])> = None;
    for x in (feet[0] - radius)..=(feet[0] + radius) {
        for y in (feet[1] - radius)..=(feet[1] + radius) {
            for z in (feet[2] - radius)..=(feet[2] + radius) {
                let cell = [x, y, z];
                if !is_scanner(&*host, cell) || !may_touch(&mut *host, source, level, cell) {
                    continue;
                }
                let distance = (0..3)
                    .map(|axis| (f64::from(cell[axis]) + 0.5 - at[axis]).powi(2))
                    .sum::<f64>();
                if best.is_none_or(|(nearest, _)| distance < nearest) {
                    best = Some((distance, cell));
                }
            }
        }
    }
    best.map(|(_, cell)| cell)
}

/// The menu's layout: slot `index` of the grid at its column and row, then the
/// card slot above it, and the player's inventory to the right.
fn menu_screen() -> Screen {
    let mut slots: Vec<Option<[f32; 2]>> = (0..STORAGE_SLOTS)
        .map(|index| {
            let column = index % GRID_COLS;
            let row = index / GRID_COLS;
            Some([
                GRID_X + column as f32 * SLOT_PITCH,
                GRID_Y + row as f32 * SLOT_PITCH,
            ])
        })
        .collect();
    slots.push(Some(MODULE_SLOT_AT));
    Screen {
        width: SCREEN_WIDTH,
        height: SCREEN_HEIGHT,
        slots,
        inventory_y: INVENTORY_Y,
        inventory_x: INVENTORY_X,
        // The panel's title, the inventory's label, the card slot's frame and the
        // padlock are drawn here, so the engine leaves its own labels out.
        own_labels: true,
        own_background: false,
        ..Screen::default()
    }
}

/// Draws the title, the inventory's label and the padlock (red while locked,
/// green while open). The padlock's state is the menu's one data slot.
fn draw_screen(event: &mut ScreenDrawEvent<'_>) {
    let locked = event.data.get(DATA_LOCK).copied().unwrap_or(0) != 0;
    let [x, y] = event.origin;
    let draw = &mut *event.draw;
    // The jar's own name for the block (`block.rftoolsstorage.modular_storage`);
    // the pin's text helper takes a literal, and the mod's lang file has it.
    draw.text(
        "Modular Storage",
        [x + LOCK_BUTTON[0] + LOCK_BUTTON[2] + 8.0, y + 10.0],
        0xff40_4040,
        false,
    );
    draw.text(
        "Inventory",
        [x + INVENTORY_X, y + INVENTORY_Y - 11.0],
        0xff40_4040,
        false,
    );
    let [bx, by, width, height] = LOCK_BUTTON;
    draw.fill(
        [x + bx, y + by, width, height],
        if locked { 0xff8b_0000 } else { 0xff00_6400 },
    );
    let label = if locked { "Unlock" } else { "Lock" };
    let text_width = draw.text_width(label);
    draw.text(
        label,
        [
            x + bx + (width - text_width) / 2.0,
            y + by + (height - 8.0) / 2.0,
        ],
        0xffff_ffff,
        false,
    );
}

/// The padlock press: flip the lock of a storage that has a module, push the
/// new state into the menu's data slot (so the button redraws) and say what
/// happened on the action bar.
fn press_lock(host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
    if event.context.id != BUTTON_LOCK {
        return;
    }
    let fields = &mut *event.entity;
    // A 0.2.2 block's module moves into the card slot here, so the padlock acts on
    // it (and the open menu shows it).
    adopt_legacy_fields(&*host, fields);
    let module = fields
        .items
        .get(MODULE_SLOT)
        .and_then(Option::as_ref)
        .cloned();
    let mut storage = read_storage(&*host, Some(&fields.nbt), &fields.items, module.as_ref());
    let line = match lock_press(&mut storage) {
        LockPress::NoModule => {
            // Nothing to lock: the block keeps its state, the button says why.
            fields.data = vec![0];
            "insert a storage module first"
        }
        LockPress::Locked => {
            lock_written(fields, &storage);
            "locked"
        }
        LockPress::Unlocked => {
            lock_written(fields, &storage);
            "unlocked"
        }
    };
    action_bar(host, event.context.player, format!("{READOUT}{line}"));
}

/// Saves the lock and hands it to the open menu's padlock (the one data slot).
fn lock_written(fields: &mut ModBlockEntityFields, storage: &Storage) {
    fields
        .nbt
        .insert(KEY_LOCKED.into(), Tag::Byte(i8::from(storage.locked)));
    fields.data = vec![i32::from(storage.locked)];
}

/// A player opened a menu: ours gets the storage's real lock state, because the
/// data slots are not saved and a reopened menu would otherwise show the state
/// of the last press.
pub(crate) fn on_player_container_open(
    host: &mut dyn ServerHost,
    event: &mut PlayerContainerOpenEvent<'_>,
) {
    if event.menu != MENU {
        return;
    }
    let Some(pos) = event.pos else {
        return;
    };
    // The hook runs with the player's state swapped in, so the level in place is
    // the menu's level (a block menu is only ever opened from the block's).
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    // A block saved by 0.2.2 gets its module back as the slot's item before the
    // player sees the menu, so it can be taken out or swapped; a stash a refused
    // removal left in the saved data comes back too.
    adopt_legacy_module(host, entity);
    adopt_carried(host, pos);
    let data = entity.data(&*host);
    let module = module_at(&*host, entity);
    let locked = read_storage(&*host, data.as_ref(), &[], module.as_ref()).locked;
    let _ = entity.set_data_slots(host, vec![i32::from(locked)]);
}

/// The storage menu's slot rules (`native_menu_slot_rules`): a storage slot is
/// upstream's grid `mayPlace` (locked, and empty or the same kind), and the card
/// slot takes a storage module.
///
/// The card slot's answer is "anything, once it holds the module" on purpose: the
/// engine consults it while it plans a click on another slot and a refusal there
/// blocks that click (measured: with the card's rule strict, a click on a locked
/// storage's grid was refused). What it must not do is waste a click meant for a
/// storage slot, so only an *empty* card slot answers "module only" — which is
/// exactly when a non-module has no business being in the menu at all.
pub(crate) struct StorageMenu;

#[mod_api::horizon_part]
impl MenuPart for StorageMenu {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.menu != MENU || event.container != MenuContainer::Main {
            return;
        }
        let Some(pos) = event.context.pos else {
            return;
        };
        let Some(locked) = lock_at(host, pos) else {
            return;
        };
        let incoming = kind_of(host, event.stack);
        if event.slot == MODULE_SLOT {
            let occupied = event
                .context
                .slot(MenuContainer::Main, MODULE_SLOT)
                .is_some();
            event.may_place = card_accepts(occupied, &incoming.label);
            return;
        }
        let stored = event
            .context
            .slot(MenuContainer::Main, event.slot)
            .map(|stack| kind_of(host, stack));
        event.may_place = slot_accepts(
            locked,
            stored.as_ref().map(|kind| kind.key.as_str()),
            &incoming.key,
        );
    }
}

/// Whether the storage at `pos` is locked; `None` when no storage stands there. A
/// storage with no module in its card slot is never locked: the block's byte may
/// outlive the module (deviation 9), and a lock that guards nothing must not let a
/// stack into the menu, where nothing would write it.
fn lock_at(host: &dyn Host, pos: [i32; 3]) -> Option<bool> {
    let entity = entity_at(host, pos)?;
    let data = entity.data(host);
    let module = module_at(host, entity).is_some();
    Some(module && matches!(field(data.as_ref(), KEY_LOCKED), Some(Tag::Byte(1))))
}

// --- the contents on the broken block's own item --------------------------

/// `block_drops`: a broken storage's own item carries its contents, so placing the
/// item puts them back (upstream's `ModularStorageTileEntity` keeps them for the
/// module; this port keeps them for the block).
///
/// The drop's stacks are already built and the block entity is out of the world. The
/// event's own saved data is not the break's: the engine snapshots it *before* the
/// removal, so it holds the container as it stood, with `Items`. What travels is the
/// stash [`stash_carried`] left for this break — its dimension and position, taken in
/// the same tick. An explosion's blocks are gone before the event, and a level-side
/// break (a piston, water, `/setblock destroy`) never runs the player's stash, so
/// those spill as vanilla does.
pub(crate) fn on_block_drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
    if level.state_block(event.state) != Some(BLOCK) {
        return Flow::Continue;
    }
    // The saved data the event holds is the one read *before* the break's removal
    // (the engine snapshots it for `block_drops`), so the contents this break moved
    // aside are not in it: the stash `stash_carried` left beside it is.
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    let Some(saved) = take_carried(event.dimension.key().id(), pos) else {
        return Flow::Continue;
    };
    let Some(patch) = carried_payload(&saved, BE_TYPE) else {
        return Flow::Continue;
    };
    let Some(item) = ITEM_KEY.get().copied() else {
        return Flow::Continue;
    };
    for drop in event.drops.iter_mut() {
        if drop.stack.item() == item {
            let _ = drop.stack.apply_components(&patch);
        }
    }
    Flow::Continue
}

/// The `minecraft:block_entity_data` patch a broken storage's item carries: the
/// block entity's saved data, tagged with its type id (vanilla loads a payload only
/// when the `id` names the block entity it is placed as), with the contents under
/// [`KEY_CARRIED`] and **never** `Items`.
///
/// `Items` must not travel: a mod container's stacks are the engine's own to spill
/// (`PreRemove::Contents`), so a payload that also carried them would put every
/// stack in the world twice. `None` when the break moved nothing aside — a plain
/// block item, which is what a creative break or a level-side break leaves.
#[must_use]
pub(crate) fn carried_payload(saved: &Compound, type_id: &str) -> Option<Compound> {
    let Some(Tag::List(entries)) = field(Some(saved), KEY_CARRIED) else {
        return None;
    };
    if entries.is_empty() {
        return None;
    }
    let mut payload = saved.clone();
    // `grid` (the crafting pattern) stays behind: upstream's break carries the lock
    // and the module (`collectImplicitComponents`) and no pattern, so a broken
    // storage keeps nothing on the item that its Java counterpart would.
    for key in ["Items", "id", "x", "y", "z", "grid"] {
        payload.remove(&key.into());
    }
    payload.insert("id".into(), Tag::String(type_id.into()));
    let mut patch = Compound::new();
    patch.insert(BLOCK_ENTITY_DATA.into(), Tag::Compound(payload));
    Some(patch)
}

/// A break's contents, waiting for the block's own drop: the block entity's saved
/// data as the break read it (with the contents under [`KEY_CARRIED`]), the level and
/// the position it came from, and when. `block_drops` takes it in the same tick; the
/// next push or lookup drops anything older than [`STASH_LIFETIME`], so a break whose
/// drop never runs cannot be attached to a later break at the same position.
struct Stash {
    dimension: &'static str,
    pos: [i32; 3],
    data: Compound,
    at: Instant,
}

/// How long an unconsumed break stash is kept.
const STASH_LIFETIME: Duration = Duration::from_secs(2);

/// The stashes of the breaks whose drops have not been built yet. Transient by
/// design: a break is answered in the same tick, and nothing survives a relaunch.
static STASHES: Mutex<Vec<Stash>> = Mutex::new(Vec::new());

/// The stash list, with a poisoned lock treated as a list (a panic in another mod
/// must not take this port's breaks with it).
fn stashes() -> std::sync::MutexGuard<'static, Vec<Stash>> {
    STASHES.lock().unwrap_or_else(|e| e.into_inner())
}

/// Keeps `data` for the drop of the break that just happened at `pos`.
fn remember(dimension: &'static str, pos: [i32; 3], data: Compound) {
    let mut guard = stashes();
    guard.retain(|stash| stash.at.elapsed() < STASH_LIFETIME);
    guard.push(Stash {
        dimension,
        pos,
        data,
        at: Instant::now(),
    });
}

/// The stash of the break at `pos` in `dimension`, consumed.
fn take_carried(dimension: &str, pos: [i32; 3]) -> Option<Compound> {
    let mut guard = stashes();
    guard.retain(|stash| stash.at.elapsed() < STASH_LIFETIME);
    let index = guard
        .iter()
        .position(|stash| stash.dimension == dimension && stash.pos == pos)?;
    Some(guard.remove(index).data)
}

/// Moves a break's contents aside and empties the container — so the engine's own
/// spill of a mod container finds nothing to scatter — and remembers the saved data
/// for [`on_block_drops`], which puts it on the block's own drop.
///
/// The stacks are written in vanilla's `Items` shape (`ItemStack::to_nbt` plus
/// `Slot`), which is what the engine's own list is. One transaction: a refused write
/// leaves the container as it was. The same compound also stays in the block
/// entity's saved data, so a removal the level refuses (the block stays) loses
/// nothing: [`adopt_carried`] puts the contents back on the next click or read.
fn stash_carried(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let dimension = host.dimension();
    let Some(level) = host.level(dimension) else {
        return;
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let Some(saved) = entity.data(&*host) else {
        return;
    };
    let mut entries = Vec::new();
    let mut filled = Vec::new();
    for slot in 0..CONTAINER_SLOTS {
        let index = u32::try_from(slot).unwrap_or(u32::MAX);
        let Some(stack) = entity.item_slot(&*host, index).ok().flatten() else {
            continue;
        };
        let Some(mut entry) = stack.to_nbt(&*host) else {
            continue;
        };
        let Ok(slot) = i8::try_from(slot) else {
            continue;
        };
        entry.insert("Slot".into(), Tag::Byte(slot));
        entries.push(Tag::Compound(entry));
        filled.push(index);
    }
    if entries.is_empty() {
        return;
    }
    let mut carried = saved;
    carried.insert(KEY_CARRIED.into(), Tag::List(entries));
    let mut stash = Compound::new();
    if let Some(list) = field(Some(&carried), KEY_CARRIED) {
        stash.insert(KEY_CARRIED.into(), list.clone());
    }
    let written = host
        .transaction(|host, tx| -> Result<(), ()> {
            entity.merge_data(host, stash.clone()).map_err(|_| ())?;
            for slot in filled {
                entity.set_item_slot(host, tx, slot, None).map_err(|_| ())?;
            }
            let _ = entity.set_changed(host);
            Ok(())
        })
        .is_ok();
    if written {
        remember(dimension, pos, carried);
    }
}

/// Puts a carried payload's stacks back into the block's slots (the card slot
/// included) and clears the carried key, so the contents travel once.
///
/// `runtime::restored_count`/`carried_slot_in` clamp it: an item doctored through
/// `/give` may name any count in any slot, and the block keeps at most what its
/// container holds. Also runs from the click paths ([`adopt_carried`]) for a stash a
/// break left behind (a removal the level refused), so a stale stash is never lost.
fn restore_carried(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let Some(data) = entity.data(&*host) else {
        return;
    };
    let Some(Tag::List(entries)) = field(Some(&data), KEY_CARRIED) else {
        return;
    };
    if entries.is_empty() {
        return;
    }
    let mut placed = Vec::new();
    for entry in entries {
        let Tag::Compound(entry) = entry else {
            continue;
        };
        let Some(slot) =
            number(field(Some(entry), "Slot")).and_then(|slot| u32::try_from(slot).ok())
        else {
            continue;
        };
        if !carried_slot_in(STORAGE_SLOTS, MODULE_SLOT, slot) {
            continue;
        }
        let Some(mut stack) = ItemStack::from_nbt(&*host, entry) else {
            continue;
        };
        let count = restored_count(stack.count(), max_stack_of(&*host, &stack));
        if count == 0 || stack.set_count(count).is_err() {
            continue;
        }
        placed.push((slot, stack));
    }
    let mut consumed = Compound::new();
    consumed.insert(KEY_CARRIED.into(), Tag::List(Vec::new()));
    let _ = host.transaction(|host, tx| -> Result<(), ()> {
        for (slot, stack) in placed {
            entity
                .set_item_slot(host, tx, slot, Some(stack))
                .map_err(|_| ())?;
        }
        entity.merge_data(host, consumed.clone()).map_err(|_| ())?;
        let _ = entity.set_changed(host);
        Ok(())
    });
}

/// [`restore_carried`] for the paths that read the block without placing it: a
/// stash a refused removal left behind comes back the next time the block is
/// opened, clicked or read, so nothing is stranded in its saved data.
fn adopt_carried(host: &mut dyn ServerHost, pos: [i32; 3]) {
    restore_carried(host, pos);
}

/// A numeric NBT tag as an integer: `Slot` and `count` are written as a byte or an
/// int depending on the writer (`save::encode_items` writes a byte slot).
fn number(tag: Option<&Tag>) -> Option<i64> {
    match tag? {
        Tag::Byte(n) => Some(i64::from(*n)),
        Tag::Short(n) => Some(i64::from(*n)),
        Tag::Int(n) => Some(i64::from(*n)),
        Tag::Long(n) => Some(*n),
        _ => None,
    }
}

// --- reading and writing the block entity ---------------------------------

/// A stack's identity: its item, damage and components (upstream's
/// `ItemStack.isSameItemSameComponents`).
fn kind_of(host: &dyn Host, stack: &ItemStack) -> Kind {
    let item = stack.item().id(host);
    let key = match stack.components() {
        Some(patch) => format!("{item}#{}#{:?}", stack.damage(), patch.as_nbt()),
        None => format!("{item}#{}#", stack.damage()),
    };
    Kind { key, label: item }
}

/// How many of `stack`'s item one slot holds: the item's own stack size, never
/// past [`SLOT_LIMIT`].
fn max_stack_of(host: &dyn Host, stack: &ItemStack) -> u32 {
    host.max_stack_size(stack.item())
        .unwrap_or(SLOT_LIMIT)
        .clamp(1, SLOT_LIMIT)
}

/// The block at `pos` is the modular storage.
fn is_storage(host: &dyn Host, pos: [i32; 3]) -> bool {
    let Some(level) = host.level(host.dimension()) else {
        return false;
    };
    level.block(host, pos) == Some(block_key())
}

/// [`is_storage`] on either side's host: the click is heard on both.
fn storage_clicked(host: &HostSide<'_>, pos: [i32; 3]) -> bool {
    match host {
        HostSide::Server(host) => is_storage(&**host, pos),
        HostSide::Client(host) => is_storage(&**host, pos),
    }
}

/// The mod block entity at `pos`, when one stands there.
fn entity_at(host: &dyn Host, pos: [i32; 3]) -> Option<BlockEntityRef> {
    let level = host.level(host.dimension())?;
    host.block_entity(level, pos)
}

/// The id of the block at `pos`, for the commands' answer.
fn block_id_at(host: &dyn Host, pos: [i32; 3]) -> String {
    host.level(host.dimension())
        .and_then(|level| level.block(host, pos))
        .map_or_else(String::new, |block| block.id(host))
}

/// The container's storage slots, read one by one (a mod block entity's item
/// storage is per slot; a refused read is an empty slot). The card slot is not
/// one of them.
fn read_slots(host: &dyn Host, entity: BlockEntityRef) -> Vec<Option<ItemStack>> {
    (0..STORAGE_SLOTS)
        .map(|slot| {
            let slot = u32::try_from(slot).unwrap_or(u32::MAX);
            entity.item_slot(host, slot).ok().flatten()
        })
        .collect()
}

/// The stack in the card slot, when one is in it: the storage module whose tier
/// the storage's capacity is.
fn module_at(host: &dyn Host, entity: BlockEntityRef) -> Option<ItemStack> {
    let slot = u32::try_from(MODULE_SLOT).ok()?;
    entity.item_slot(host, slot).ok().flatten()
}

/// The tier a block saved before the card slot (0.2.2) records in its compound,
/// where the module used to live. `None` once [`adopt_legacy_module`] has moved
/// it into the slot, or for any value outside the tiers.
fn legacy_tier(data: Option<&Compound>) -> Option<u8> {
    match field(data, KEY_MODULE) {
        Some(Tag::Int(n)) if (0..=3).contains(n) => Some(*n as u8),
        _ => None,
    }
}

/// `tier`'s module item as a stack, when this game's registry has it.
fn module_stack(host: &dyn Host, tier: u8) -> Option<ItemStack> {
    let id = Identifier::parse(&module_id(tier)).ok()?;
    let item = host.item_key(&id)?;
    Some(ItemStack::of(item))
}

/// A 0.2.2 block kept its module in the saved compound; the card slot is where it
/// lives now. Moves it there once (and clears the key), so such a world keeps its
/// storage: after this, a block with an empty card slot is a block with no module.
fn adopt_legacy_module(host: &mut dyn ServerHost, entity: BlockEntityRef) {
    if module_at(&*host, entity).is_some() {
        return;
    }
    let data = entity.data(&*host);
    let Some(tier) = legacy_tier(data.as_ref()) else {
        return;
    };
    let Some(stack) = module_stack(&*host, tier) else {
        return;
    };
    let slot = u32::try_from(MODULE_SLOT).unwrap_or(u32::MAX);
    let mut cleared = Compound::new();
    cleared.insert(KEY_MODULE.into(), Tag::Int(NO_MODULE));
    let _ = host.transaction(|host, tx| -> Result<(), ()> {
        entity
            .set_item_slot(host, tx, slot, Some(stack.clone()))
            .map_err(|_| ())?;
        entity.merge_data(host, cleared.clone()).map_err(|_| ())?;
        Ok(())
    });
}

/// [`adopt_legacy_module`] for a menu button's view of the block entity, which is
/// the field set a `menu_button` call may write.
fn adopt_legacy_fields(host: &dyn Host, fields: &mut ModBlockEntityFields) {
    if fields.items.get(MODULE_SLOT).is_some_and(Option::is_some) {
        return;
    }
    let Some(tier) = legacy_tier(Some(&fields.nbt)) else {
        return;
    };
    let Some(stack) = module_stack(host, tier) else {
        return;
    };
    if fields.items.len() <= MODULE_SLOT {
        fields.items.resize(CONTAINER_SLOTS, None);
    }
    fields.items[MODULE_SLOT] = Some(stack);
    fields.nbt.insert(KEY_MODULE.into(), Tag::Int(NO_MODULE));
}

/// The storage a block entity holds: its module from the card slot (or, before
/// [`adopt_legacy_module`], from the compound), its lock from the saved compound,
/// its contents from the storage slots. The lock only counts with a module in
/// place: a card slot emptied while locked takes the lock with it, because the pin
/// gates placement only and a lock with no module could never be opened again.
fn read_storage(
    host: &dyn Host,
    data: Option<&Compound>,
    slots: &[Option<ItemStack>],
    module: Option<&ItemStack>,
) -> Storage {
    let tier = module
        .and_then(|stack| module_tier(&stack.item().id(host)))
        .or_else(|| legacy_tier(data));
    let mut storage = Storage::from_block(tier, false, vec![None; slots.len()]);
    storage.locked = tier.is_some() && matches!(field(data, KEY_LOCKED), Some(Tag::Byte(1)));
    for (index, slot) in storage.slots.iter_mut().enumerate() {
        let Some(stack) = slots.get(index).and_then(Option::as_ref) else {
            continue;
        };
        if stack.count() == 0 {
            continue;
        }
        *slot = Some(Slot {
            kind: kind_of(host, stack),
            count: stack.count(),
        });
    }
    storage
}

/// One saved field by its Java key. The compound is keyed by Java's lossless
/// UTF-16 strings, which the API does not export by name, so the lookup spells
/// the key the way Java does and compares the stored units (as the quarry port
/// does): this keeps the package on the one SDK path dependency the launcher
/// resolves by itself.
fn field<'a>(data: Option<&'a Compound>, name: &str) -> Option<&'a Tag> {
    let units: Vec<u16> = name.encode_utf16().collect();
    data?
        .iter()
        .find(|(key, _)| key.0 == units)
        .map(|(_, tag)| tag)
}

/// The stack a slot keeps when it holds `kind`: the one it had (components
/// included), or else the stack the player used (`held`).
fn template(
    host: &dyn Host,
    before: &[Option<ItemStack>],
    held: Option<&ItemStack>,
    kind: &Kind,
) -> Option<ItemStack> {
    before
        .iter()
        .flatten()
        .chain(held)
        .find(|stack| kind_of(host, stack).key == kind.key)
        .cloned()
}

/// Whether two slots hold the same stack, so an unchanged slot is not written.
fn same_stack(left: Option<&ItemStack>, right: Option<&ItemStack>) -> bool {
    match (left, right) {
        (None, None) => true,
        (Some(left), Some(right)) => {
            left.count() == right.count()
                && left.item() == right.item()
                && left.damage() == right.damage()
                && left.same_components(right)
        }
        (Some(_), None) | (None, Some(_)) => false,
    }
}

/// Writes `storage` back: the lock into the saved compound and the contents into
/// the storage slots. A slot that holds a kind keeps the stack it had; a slot that
/// just filled takes the stack the player used (`held`). The card slot is never
/// written here — its module is the game's own item, moved by the player's clicks —
/// and a storage with no module writes no storage slot, so the block keeps what it
/// holds until a module is back.
fn write_storage(
    host: &mut dyn ServerHost,
    tx: &Transaction,
    entity: BlockEntityRef,
    storage: &Storage,
    before: &[Option<ItemStack>],
    held: Option<&ItemStack>,
) -> Result<(), ()> {
    let mut data = Compound::new();
    // The module is the card slot's item now; the key only carries a 0.2.2 block's
    // tier into `adopt_legacy_module`, and clearing it keeps a removed module from
    // coming back.
    data.insert(KEY_MODULE.into(), Tag::Int(NO_MODULE));
    data.insert(KEY_LOCKED.into(), Tag::Byte(i8::from(storage.locked)));
    entity.merge_data(host, data).map_err(|_| ())?;
    if storage.tier.is_none() {
        return Ok(());
    }
    let wanted: Vec<Option<ItemStack>> = (0..STORAGE_SLOTS)
        .map(|index| {
            let slot = storage.slots.get(index)?.as_ref()?;
            let mut stack = template(host, before, held, &slot.kind)?;
            stack.set_count(slot.count).ok()?;
            Some(stack)
        })
        .collect();
    for (index, wanted) in wanted.iter().enumerate() {
        if same_stack(before.get(index).and_then(Option::as_ref), wanted.as_ref()) {
            continue;
        }
        let slot = u32::try_from(index).unwrap_or(u32::MAX);
        entity
            .set_item_slot(host, tx, slot, wanted.clone())
            .map_err(|_| ())?;
    }
    // The slots changed: mark the chunk and notify comparators, as upstream's
    // `setChanged` does (the raw item write is silent by design).
    let _ = entity.set_changed(host);
    Ok(())
}

/// Reads the storage at `pos`, applies `change`, writes it back, unless the
/// change refuses (`None`): then nothing is written, so a mutation that did not
/// happen cannot erase a container. A block that is not this mod's modular
/// storage is refused before any mutable handle is taken — a foreign mod
/// container's slots are never read into this storage nor written back.
fn mutate_checked<R>(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    held: Option<&ItemStack>,
    change: impl FnOnce(&mut Storage, &[Option<ItemStack>]) -> Option<R>,
) -> Option<R> {
    if !is_storage(&*host, pos) {
        return None;
    }
    let entity = entity_at(host, pos)?;
    // One representation: a 0.2.2 block's recorded module becomes the card slot's
    // item before the change reads it, and a stash a refused removal left behind
    // goes back into the slots it came from.
    adopt_legacy_module(host, entity);
    adopt_carried(host, pos);
    let before = read_slots(host, entity);
    let data = entity.data(host);
    let module = module_at(&*host, entity);
    let mut storage = read_storage(&*host, data.as_ref(), &before, module.as_ref());
    let result = change(&mut storage, &before)?;
    host.transaction(|host, tx| write_storage(host, tx, entity, &storage, &before, held))
        .ok()?;
    Some(result)
}

/// [`mutate_checked`] for a change that always commits.
fn mutate<R>(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    held: Option<&ItemStack>,
    change: impl FnOnce(&mut Storage, &[Option<ItemStack>]) -> R,
) -> Option<R> {
    mutate_checked(host, pos, held, |storage, before| {
        Some(change(storage, before))
    })
}

/// Whether this command source may read or lock the block at `pos`: an operator
/// (permission ≥ 2), the player who placed a **scanner** — or, for every modular
/// storage, a player in the same level within
/// [`INSPECT_RANGE`](crate::runtime::INSPECT_RANGE) of the block. An **ownerless**
/// scanner (placed by `setblock`/a piston, or before owners were recorded) opens
/// for operators only.
///
/// The scanner half is the finding's first check (`runtime::scanner_open`): its
/// box reaches 20 blocks, further than its driver can walk, so "near the machine"
/// is not an authorization for what the machine reaches.
fn may_touch(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    level: LevelRef,
    pos: [i32; 3],
) -> bool {
    let op = source.permission().level() >= LEVEL_ADMINS;
    let scanner = is_storage_scanner(&block_id_at(&*host, pos));
    let owner = if scanner {
        scanner_entity(&*host, pos).and_then(|entity| saved_owner(entity.data(&*host).as_ref()))
    } else {
        None
    };
    match source {
        CommandSource::Player { player, .. } => {
            let same_level = player.level(&*host) == Some(level);
            let distance = player_distance(&*host, *player, pos);
            if scanner {
                let caller = player.entity().uuid(host);
                scanner_open(op, owner, caller, same_level, distance)
            } else {
                may_inspect(op, same_level, distance)
            }
        }
        _ => op,
    }
}

/// The distance from `player`'s feet to the centre of cell `at`, or
/// `f64::MAX` when the player has no position to read.
fn player_distance(host: &dyn Host, player: PlayerRef, at: [i32; 3]) -> f64 {
    player
        .entity()
        .position(host)
        .map(|feet| {
            let cell = [
                f64::from(at[0]) + 0.5,
                f64::from(at[1]) + 0.5,
                f64::from(at[2]) + 0.5,
            ];
            (0..3)
                .map(|axis| (feet[axis] - cell[axis]).powi(2))
                .sum::<f64>()
                .sqrt()
        })
        .unwrap_or(f64::MAX)
}

/// The saved UUID of the player who placed a scanner: two longs, `[hi, lo]`. A
/// malformed or absent pair is no owner — the scanner is ownerless and only an
/// operator may drive it (`runtime::scanner_open`).
fn saved_owner(data: Option<&Compound>) -> Option<u128> {
    let Some(Tag::LongArray(parts)) = field(data, KEY_OWNER) else {
        return None;
    };
    let [hi, lo] = [parts.first()?, parts.get(1)?];
    Some((u128::from(*hi as u64) << 64) | u128::from(*lo as u64))
}

/// The saved shape of a scanner's owner: the UUID as two longs, so the value rides
/// the block's compound like every other key.
fn owner_tag(owner: u128) -> Tag {
    Tag::LongArray(vec![(owner >> 64) as u64 as i64, owner as u64 as i64])
}

/// Who is driving a walk over the scanned inventories: the caller of a command, or
/// the block's own tick, which has no player to ask.
#[derive(Clone, Copy)]
enum Driver<'a> {
    /// A command, with the source that sent it. (The variant is `Caller`, not
    /// `Command`: the SDK usage scan reads a local variant's name as a *build of
    /// the SDK type of that name* and `fits` then false-fails `Command` — the
    /// campaign's `Block`/`Item` trap, `src/support.rs:1285` on 2026-11-23.)
    Caller(&'a CommandSource),
    /// The scanner's own tick (`block_entity_tick`): no player is acting.
    Automation,
}

/// Whether this driver may read, pull out of or push into the container at `at`:
/// the finding's second check (`runtime::target_open`). A container carrying the
/// vanilla `Lock` is closed to the scanner — it opens only for a matching item in
/// hand, and a machine presents none — a player must pass the engine's own
/// `Player.mayUseItemAt` at the cell, **and** must be authorized for that target:
/// an operator, or standing within [`TARGET_RANGE`] of the cell. The range half
/// is not redundant with `mayUseItemAt`: at pin `11cd443` that check is
/// `mayBuild || can_place_on` with no distance test, so a builder standing
/// anywhere in the level passed it for every cell in the box. The tick has no
/// player, so only a lock refuses it.
fn may_use_target(
    host: &mut dyn ServerHost,
    driver: Driver<'_>,
    level: LevelRef,
    at: [i32; 3],
) -> bool {
    let locked = host
        .block_entity(level, at)
        .and_then(|entity| entity.lock(&*host))
        .is_some();
    let (may_act, authorized) = match driver {
        Driver::Automation => (true, true),
        Driver::Caller(source) => {
            let op = source.permission().level() >= LEVEL_ADMINS;
            let authorized = op
                || matches!(source, CommandSource::Player { player, .. }
                    if player.level(&*host) == Some(level)
                        && player_distance(&*host, *player, at) <= TARGET_RANGE);
            (may_act_at(&*host, source, at), authorized)
        }
    };
    target_open(may_act, locked, authorized)
}

/// The caller's action permission at a cell: `Player.mayUseItemAt` with the stack
/// in the player's hand (the engine's own use rule, which an adventure player only
/// passes with a matching `can_place_on`), `mayBuild` when the hand is empty — the
/// same rule before that refinement — and the operator level for a console.
fn may_act_at(host: &dyn Host, source: &CommandSource, at: [i32; 3]) -> bool {
    match source {
        CommandSource::Player { player, .. } => match held_stack(host, *player) {
            Some(stack) => player.may_use_item_at(host, at, BlockFace::Up, &stack) == Some(true),
            None => player.may_build(host) == Some(true),
        },
        _ => source.permission().level() >= LEVEL_ADMINS,
    }
}

/// The stack in the player's main hand, as a use at a block would read it: the
/// selected hotbar slot's stack, or none for an empty slot.
fn held_stack(host: &dyn Host, player: PlayerRef) -> Option<ItemStack> {
    let slot = u32::try_from(player.selected_slot(host)?).ok()?;
    player
        .inventory_slots(host)?
        .into_iter()
        .find(|(at, _)| *at == slot)
        .map(|(_, stack)| stack)
}

/// A storage as it stands, with the stacks behind it.
struct Read {
    storage: Storage,
    slots: Vec<Option<ItemStack>>,
}

/// The storage at `pos` as it stands, without changing it.
fn read_at(host: &dyn Host, pos: [i32; 3]) -> Option<Read> {
    if !is_storage(host, pos) {
        return None;
    }
    let entity = entity_at(host, pos)?;
    let slots = read_slots(host, entity);
    let data = entity.data(host);
    let module = module_at(host, entity);
    Some(Read {
        storage: read_storage(host, data.as_ref(), &slots, module.as_ref()),
        slots,
    })
}

/// The stack size the readout's capacity is computed with: the first stored
/// kind's, or 64 for an empty storage (what the old `native_give_stack` path
/// used, and what upstream's `getStackLimit` clamps to anyway).
fn read_max_stack(host: &dyn Host, read: &Read) -> u32 {
    read.slots
        .iter()
        .flatten()
        .next()
        .map_or(SLOT_LIMIT, |stack| max_stack_of(host, stack))
}

/// The readout for a storage's state, as the action bar shows it.
fn readout(storage: &Storage, max_stack: u32) -> String {
    if storage.tier.is_none() {
        return format!("{READOUT}no storage module");
    }
    if !storage.locked {
        return format!("{READOUT}unlocked — press the padlock to lock");
    }
    format!("{READOUT}{}", storage.summary(max_stack))
}

/// `/rftoolsstorage compact <pos>`: the modular storage GUI's "z" button
/// (`GuiModularStorage` → `ModularStorageTileEntity.compact()`), locked only.
/// The lift/clear/re-insert is computed by the pure rule over the slots as
/// they stand and written back in one transaction (`write_storage`, which
/// also marks the block entity changed, upstream's `setChanged()`); an
/// unlocked or module-less storage refuses before anything is written.
fn compact_readout(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let block = block_id_at(&*host, pos);
    if !is_modular_storage(&block) {
        return format!("{block}: not a modular storage");
    }
    let Some(entity) = entity_at(&*host, pos) else {
        return format!("{block}: not a modular storage");
    };
    adopt_legacy_module(host, entity);
    adopt_carried(host, pos);
    let before = read_slots(&*host, entity);
    let data = entity.data(&*host);
    let module = module_at(&*host, entity);
    let mut storage = read_storage(&*host, data.as_ref(), &before, module.as_ref());
    let limits: Vec<u32> = before
        .iter()
        .map(|slot| slot.as_ref().map_or(0, |stack| max_stack_of(&*host, stack)))
        .collect();
    let press = storage.compact(&limits);
    if press != CompactPress::Compacted {
        return format!("{block}: {}", compact_line(press));
    }
    let written = host
        .transaction(|host, tx| write_storage(host, tx, entity, &storage, &before, None))
        .is_ok();
    if written {
        format!("{block}: {}", compact_line(press))
    } else {
        format!("{block}: the compact could not be completed; nothing changed")
    }
}

/// Answers in the acting player's action bar.
fn action_bar(host: &mut dyn ServerHost, uuid: u128, line: String) {
    let Some(player) = host.player(uuid) else {
        return;
    };
    let _ = player.action_bar(host, Text::literal(line));
}

/// Takes `taken` items off the acting player's held stack.
fn take_from_hand(host: &mut dyn ServerHost, uuid: u128, held: &ItemStack, taken: u32) {
    let Some(player) = host.player(uuid) else {
        return;
    };
    let Some(slot) = player.selected_slot(host) else {
        return;
    };
    let remainder = if held.count() > taken {
        let mut rest = held.clone();
        let _ = rest.set_count(held.count() - taken);
        Some(rest)
    } else {
        None
    };
    let _ = player.set_inventory_slot(host, u32::try_from(slot).unwrap_or(u32::MAX), remainder);
}

// --- the player's right click ---------------------------------------------

/// The dump module's `useOn`: link the held module to the clicked scanner,
/// or clear its link on any other block — upstream's two client messages,
/// with the block id where upstream prints the readable block name. Only the
/// server writes (into the held stack's `custom_data`, the tablet link's
/// shape, preserving the ghost list and tag switch); both sides consume the
/// click so the block's own use never runs behind it.
fn dump_link_click(
    host: HostSide<'_>,
    event: &mut RightClickBlockEvent<'_>,
    click: &mod_api::BlockClick<'_>,
) -> Flow {
    *event.cancellation_result = InteractionResult::Success;
    if let HostSide::Server(server) = host {
        let linked = is_scanner(&*server, click.pos).then_some(click.pos);
        let line = match (linked, click.stack) {
            (_, None) => None,
            (linked, Some(stack)) => {
                let (_, shows, matching) = dump_state(stack);
                let mut written = stack.clone();
                let patch = dump_patch(linked, &shows, matching);
                let done = server.player(click.player).is_some_and(|player| {
                    player.selected_slot(&*server).is_some_and(|slot| {
                        written.apply_components(&patch).is_ok()
                            && player
                                .set_inventory_slot(
                                    &mut *server,
                                    u32::try_from(slot).unwrap_or(u32::MAX),
                                    Some(written),
                                )
                                .is_ok()
                    })
                });
                done.then(|| match linked {
                    Some(at) => format!(
                        "Storage module is set to block '{}'",
                        block_id_at(&*server, at)
                    ),
                    None => "Storage module is cleared".to_owned(),
                })
            }
        };
        if let Some(line) = line {
            action_bar(server, click.player, line);
        }
    }
    Flow::Cancel
}

/// Right click: a **plain** click is the block's own use, which opens the
/// storage's menu on the server — upstream's GUI on any face. While **sneaking**
/// the click is the quick gesture instead: a storage module in hand installs, a
/// held stack inserts, and an empty hand seals an unlocked block or takes a stack
/// out of a locked one.
///
/// The hook is heard on the clicking client **and** on the server (once per
/// hand). Either path consumes the click on both sides — `Success` ends it as
/// used, so neither the block's own use nor the held item's runs after it (the
/// default `Pass` would let a block in hand be placed behind the insert) — but
/// only the server touches the world: it opens the menu, or runs the gesture.
pub(crate) fn on_right_click_block(
    host: HostSide<'_>,
    event: &mut RightClickBlockEvent<'_>,
) -> Flow {
    let click = event.click;
    // `DumpModuleItem.useOn`: the dump module in hand links to the clicked
    // storage scanner (`ModuleTools.setPositionInModule`) and unlinks from
    // anything else (`clearPositionInModule`) — before the storage's own
    // click, so a modular storage click with the module in hand clears the
    // link, as upstream's `instanceof IStorageScanner` else-branch does.
    let dump_held = match (&host, click.stack) {
        (HostSide::Server(server), Some(stack)) => is_dump_module(&stack.item().id(&**server)),
        (HostSide::Client(client), Some(stack)) => is_dump_module(&stack.item().id(&**client)),
        _ => false,
    };
    if dump_held && click.hand == Hand::Main {
        return dump_link_click(host, event, click);
    }
    if !storage_clicked(&host, click.pos) {
        return Flow::Continue;
    }
    // The hook fires once per hand and the off hand follows the main hand in
    // the same click: this block's gestures are the main hand's, so the second
    // call does nothing (and is not cancelled, so the off hand's own use is
    // untouched).
    if click.hand != Hand::Main {
        return Flow::Continue;
    }
    if !sneaking(&host, click.player) {
        return open_storage(host, event, click);
    }
    if let HostSide::Server(host) = host {
        match click.stack {
            None => empty_hand(host, click.pos, click.player),
            Some(stack) if module_tier(&stack.item().id(host)).is_some() => {
                install(host, click.pos, click.player, stack);
            }
            Some(stack) => insert(host, click.pos, click.player, stack),
        }
    }
    *event.cancellation_result = InteractionResult::Success;
    Flow::Cancel
}

/// A plain click opens the storage's menu (`Player.openMenu` against its block
/// entity): the block's template has no use of its own, so the mod asks for the
/// menu itself, as a block's `getMenuProvider` would. Both sides consume the
/// click so the held item's use is not predicted behind it; only the server
/// opens anything, and a refused open leaves the click to the game.
fn open_storage(
    host: HostSide<'_>,
    event: &mut RightClickBlockEvent<'_>,
    click: &mod_api::BlockClick<'_>,
) -> Flow {
    let HostSide::Server(server) = host else {
        *event.cancellation_result = InteractionResult::Success;
        return Flow::Cancel;
    };
    let Some(player) = server.player(click.player) else {
        return Flow::Continue;
    };
    let Some(entity) = entity_at(&*server, click.pos) else {
        return Flow::Continue;
    };
    let opened = player.open_menu(server, entity).unwrap_or(false);
    if !opened {
        return Flow::Continue;
    }
    *event.cancellation_result = InteractionResult::Success;
    Flow::Cancel
}

/// Whether the clicking player holds sneak (`Player.isSecondaryUseActive`), on
/// either side's host.
fn sneaking(host: &HostSide<'_>, uuid: u128) -> bool {
    match host {
        HostSide::Server(server) => player_sneaks(&**server, uuid),
        HostSide::Client(client) => player_sneaks(*client, uuid),
    }
}

/// `Player.isSecondaryUseActive()` for the player `uuid`, read on `host`.
fn player_sneaks(host: &dyn Host, uuid: u128) -> bool {
    host.player(uuid)
        .and_then(|player| player.is_secondary_use_active(host))
        .unwrap_or(false)
}

/// An empty hand is the padlock's quick path while sneaking: it seals a
/// module-bearing unlocked storage (the state the menu's button sets), and from
/// a locked one it takes a stack out.
fn empty_hand(host: &mut dyn ServerHost, pos: [i32; 3], uuid: u128) {
    let unlocked =
        read_at(host, pos).is_some_and(|read| read.storage.tier.is_some() && !read.storage.locked);
    if unlocked {
        let toggled = mutate(host, pos, None, |storage, _| storage.toggle_lock()).unwrap_or(false);
        let line = match (toggled, read_at(host, pos)) {
            (true, Some(read)) => format!("{READOUT}{}", read.storage.state_word()),
            (false, _) => format!("{READOUT}insert a storage module first"),
            (true, None) => format!("{READOUT}not a modular storage"),
        };
        action_bar(host, uuid, line);
        return;
    }
    withdraw(host, pos, uuid);
}

/// A storage module in hand goes into the block's **card slot** — upstream's
/// `SLOT_STORAGE_MODULE` — only while unlocked and empty (its `mayPlace`). The
/// item stays there as the storage's module, so the menu can take it back out.
fn install(host: &mut dyn ServerHost, pos: [i32; 3], uuid: u128, held: &ItemStack) {
    let state = read_at(host, pos).map(|read| read.storage);
    let placed = match state {
        None => false,
        Some(storage) if storage.locked => false,
        Some(storage) if storage.tier.is_some() => false,
        Some(_) => put_card(host, pos, held),
    };
    let line = if placed {
        take_from_hand(host, uuid, held, 1);
        match read_at(host, pos) {
            Some(read) => format!(
                "{READOUT}module installed, {} slots",
                read.storage.slot_count()
            ),
            None => format!("{READOUT}module installed"),
        }
    } else {
        match read_at(host, pos) {
            Some(read) if read.storage.locked => format!("{READOUT}locked — unlock it first"),
            Some(_) => format!("{READOUT}a module is already in"),
            None => format!("{READOUT}not a modular storage"),
        }
    };
    action_bar(host, uuid, line);
}

/// Puts one of `held` into the card slot (the card holds a whole module: the
/// items are `stacksTo(1)`), and clears a 0.2.2 block's recorded tier so the two
/// cannot disagree.
fn put_card(host: &mut dyn ServerHost, pos: [i32; 3], held: &ItemStack) -> bool {
    let Some(entity) = entity_at(host, pos) else {
        return false;
    };
    let mut one = held.clone();
    if one.set_count(1).is_err() {
        return false;
    }
    let slot = u32::try_from(MODULE_SLOT).unwrap_or(u32::MAX);
    let mut data = Compound::new();
    data.insert(KEY_MODULE.into(), Tag::Int(NO_MODULE));
    host.transaction(|host, tx| -> Result<(), ()> {
        entity
            .set_item_slot(host, tx, slot, Some(one.clone()))
            .map_err(|_| ())?;
        entity.merge_data(host, data.clone()).map_err(|_| ())?;
        let _ = entity.set_changed(host);
        Ok(())
    })
    .is_ok()
}

/// The held stack goes in, as much as fits.
fn insert(host: &mut dyn ServerHost, pos: [i32; 3], uuid: u128, held: &ItemStack) {
    let kind = kind_of(host, held);
    let max_stack = max_stack_of(host, held);
    let inserted = mutate(host, pos, Some(held), |storage, _| {
        storage.insert(&kind, held.count(), max_stack)
    })
    .unwrap_or(0);
    if inserted > 0 {
        take_from_hand(host, uuid, held, inserted);
    }
    let line = match read_at(host, pos) {
        None => format!("{READOUT}not a modular storage"),
        Some(read) if read.storage.tier.is_none() => format!("{READOUT}no storage module"),
        Some(read) if !read.storage.locked => {
            format!("{READOUT}unlocked — press the padlock to lock")
        }
        Some(read) if inserted == 0 && read.storage.is_full_for(&kind, max_stack) => {
            format!(
                "{READOUT}full, nothing fits ({})",
                read.storage.summary(max_stack)
            )
        }
        Some(read) if inserted == 0 => {
            format!(
                "{READOUT}no room for it ({})",
                read.storage.summary(max_stack)
            )
        }
        Some(read) => readout(&read.storage, max_stack),
    };
    action_bar(host, uuid, line);
}

/// An empty-hand click takes a stack of the first stored kind, into the
/// player's inventory; a refused give leaves it in the block.
fn withdraw(host: &mut dyn ServerHost, pos: [i32; 3], uuid: u128) {
    let max_stack = read_at(host, pos).map_or(SLOT_LIMIT, |read| read_max_stack(host, &read));
    let taken = mutate(host, pos, None, |storage, before| {
        let taken = storage.extract_first(max_stack)?;
        let mut stack = before.get(taken.slot).and_then(Option::clone)?;
        stack.set_count(taken.count).ok()?;
        Some(stack)
    })
    .flatten();
    let Some(stack) = taken else {
        let line = match read_at(host, pos) {
            None => format!("{READOUT}not a modular storage"),
            Some(read) if read.storage.tier.is_none() => format!("{READOUT}no storage module"),
            Some(read) if !read.storage.locked => {
                format!("{READOUT}unlocked — press the padlock to lock")
            }
            Some(_) => format!("{READOUT}empty"),
        };
        action_bar(host, uuid, line);
        return;
    };
    let item = stack.item().id(host);
    let given = stack.count();
    let player = host.player(uuid);
    let given_ok = match player {
        Some(player) => player.give_stack(host, stack.clone()).is_ok(),
        None => false,
    };
    if !given_ok {
        // Nothing reached the player: put the stack back where it came from.
        let kind = kind_of(host, &stack);
        mutate(host, pos, Some(&stack), |storage, _| {
            storage.insert(&kind, given, max_stack);
        });
    }
    let line = match read_at(host, pos) {
        Some(read) => format!(
            "{READOUT}took {} {} ({})",
            if given_ok { given } else { 0 },
            item,
            read.storage.summary(max_stack)
        ),
        None => format!("{READOUT}took {item}"),
    };
    action_bar(host, uuid, line);
}

// --- the storage scanner ---------------------------------------------------

/// Whether the storage scanner stands at `pos`.
fn is_scanner(host: &dyn Host, pos: [i32; 3]) -> bool {
    host.level(host.dimension())
        .and_then(|level| level.block(host, pos))
        == Some(scanner_key())
}

/// The scanner's block entity at `pos`, when the scanner stands there.
fn scanner_entity(host: &dyn Host, pos: [i32; 3]) -> Option<BlockEntityRef> {
    if !is_scanner(host, pos) {
        return None;
    }
    entity_at(host, pos)
}

/// A saved non-negative count (`energy`), 0 when the key is missing or is not one.
fn saved_count(data: Option<&Compound>, key: &str) -> u32 {
    number(field(data, key))
        .filter(|value| *value > 0)
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or(0)
}

/// The scanner's saved radius: `StorageScannerData.radius`, 1 when the block has
/// never been given one, always inside the GUI slider's range.
fn saved_radius(data: Option<&Compound>) -> i32 {
    scanner_radius(number(field(data, KEY_RADIUS)).and_then(|value| i32::try_from(value).ok()))
}

/// The scanner's saved list order: `SortingMode` under the `sortMode` key, and
/// `NAME` when the block has never been given one (`StorageScannerData.DEFAULT.
/// sortingMode`), which is the order every slice before this one printed.
fn saved_sort(data: Option<&Compound>) -> SortingMode {
    match field(data, KEY_SORT) {
        Some(Tag::String(name)) => SortingMode::from_saved(Some(name.to_string_lossy().as_ref())),
        _ => SortingMode::from_saved(None),
    }
}

/// The merged list in the saved order. Every mode but `Tag` is the pure
/// runtime's ([`sort_found`]); `Tag` needs the game's tag answers, so the
/// glue sizes each kind's tags here and hands the pick to
/// [`sort_found_by_tag`]: `Tags::item_tags` enumerates an item's tags (the
/// pin sorts them by name; `None` — tags unavailable — counts as no tags, so
/// the kind sorts by its own id, upstream's untagged branch), `Tags::items`
/// counts a tag's members (a tag whose name or members answer `None` is
/// skipped for sizing), and `Tags::name` spells the largest one's key. Sizes
/// are cached per call: a scan's kinds share the big tags.
fn sorted_found(host: &mut dyn ServerHost, mode: SortingMode, found: &[Found]) -> Vec<Found> {
    if mode != SortingMode::Tag {
        return sort_found(mode, found);
    }
    let mut sized: HashMap<TagKey, Option<(String, usize)>> = HashMap::new();
    let mut largest: HashMap<String, String> = HashMap::new();
    for entry in found {
        let mut pairs: Vec<(String, usize)> = Vec::new();
        let key = Identifier::parse(entry.item.as_str())
            .ok()
            .and_then(|id| host.item_key(&id));
        if let Some(tags) = key.and_then(|key| host.tags().item_tags(key)) {
            for tag in tags {
                let pair = sized.entry(tag).or_insert_with(|| {
                    let name = host.tags().name(tag).map(|id| id.to_string());
                    let size = host.tags().items(tag).map(|members| members.len());
                    match (name, size) {
                        (Some(name), Some(size)) => Some((name, size)),
                        _ => None,
                    }
                });
                if let Some(pair) = pair {
                    pairs.push(pair.clone());
                }
            }
        }
        let refs: Vec<(&str, usize)> = pairs
            .iter()
            .map(|(name, size)| (name.as_str(), *size))
            .collect();
        largest.insert(
            entry.item.clone(),
            largest_tag(&entry.item, &refs).to_owned(),
        );
    }
    sort_found_by_tag(found, |item| {
        largest
            .get(item)
            .cloned()
            .unwrap_or_else(|| item.to_owned())
    })
}

/// The scanner's saved routable set: upstream's `routable` list, one compound a
/// cell whose `c` is the int array `[x, y, z]` (`BlockPosTools.write`). A block
/// that has never starred anything has no list, which is the **empty** set — a
/// fresh scanner routes nothing. An entry with no `c`, a short array or a
/// repeated cell is skipped, as `BlockPosTools.read` drops an unreadable one and
/// upstream's set holds a position once.
fn saved_cell_list(data: Option<&Compound>, key: &str) -> Option<Vec<[i32; 3]>> {
    let Some(Tag::List(entries)) = field(data, key) else {
        return None;
    };
    let mut cells: Vec<[i32; 3]> = Vec::with_capacity(entries.len());
    for entry in entries {
        let Some(Tag::IntArray(xyz)) = entry.get("c") else {
            continue;
        };
        let [x, y, z] = match xyz.as_slice() {
            [x, y, z, ..] => [*x, *y, *z],
            _ => continue,
        };
        let cell = [x, y, z];
        if !cells.contains(&cell) {
            cells.push(cell);
        }
    }
    Some(cells)
}

/// The saved shape of a cell list (`routable`, `inventories`): one
/// `{c: [I; x, y, z]}` compound a cell, the shape [`saved_cell_list`] reads.
fn cell_list_tag(cells: &[[i32; 3]]) -> Tag {
    let entries = cells
        .iter()
        .map(|cell| Tag::compound([("c", Tag::IntArray(cell.to_vec()))]))
        .collect();
    Tag::List(entries)
}

fn saved_routable(data: Option<&Compound>) -> Vec<[i32; 3]> {
    saved_cell_list(data, KEY_ROUTABLE).unwrap_or_default()
}

/// The saved shape of a routable set: the same `routable` list
/// [`saved_routable`] reads, so a block keeps its stars across a relaunch and a
/// foreign save reads back unchanged (upstream's `saveAdditional`).
fn routable_tag(set: &[[i32; 3]]) -> Tag {
    cell_list_tag(set)
}

/// The scanner's saved inventory list ([`KEY_INVENTORIES`]), in the order the
/// walks follow it. `None` until a refresh has materialised one — a scanner
/// saved before slice 23, or never scanned, has no list, and its walks use
/// the box order as they did before. A present-but-empty list is `Some` of
/// nothing: every row was removed, and the tick walks nowhere until a refresh
/// re-finds the cells (upstream's removed rows stay out until the next scan).
fn saved_inventories(data: Option<&Compound>) -> Option<Vec<[i32; 3]>> {
    saved_cell_list(data, KEY_INVENTORIES)
}

/// The scanner's saved export choice (`StorageScannerData.exportC` under the
/// `exportc` key). A block that was never given the flag — or one a foreign save
/// gave a non-number — reads as the default, `First` (`StorageScannerData.DEFAULT`).
fn saved_export(data: Option<&Compound>) -> ExportMode {
    ExportMode::from_saved(number(field(data, KEY_EXPORT)).map(|flag| flag != 0))
}

/// The inventory the GUI's list selected, from the `selected` key: one
/// `{c: [I; x, y, z]}` compound, the cell shape `BlockPosTools.write` uses. A
/// block that never had a row selected (and a malformed entry) has none.
fn saved_selection(data: Option<&Compound>) -> Option<[i32; 3]> {
    let Some(Tag::Compound(entry)) = field(data, KEY_SELECTED) else {
        return None;
    };
    let Some(Tag::IntArray(xyz)) = field(Some(entry), "c") else {
        return None;
    };
    let [x, y, z, ..] = xyz.as_slice() else {
        return None;
    };
    Some([*x, *y, *z])
}

/// The saved shape of the selection: the same `{c: [I; x, y, z]}` compound a
/// `routable` entry is, so the block carries the cell through a relaunch.
fn selection_tag(at: [i32; 3]) -> Tag {
    Tag::compound([("c", Tag::IntArray(at.to_vec()))])
}

/// The inventories `findInventories` would record in the box today, in box
/// order: in the cube, not the scanner's own cell, not another storage
/// scanner, with an item capability (upstream's row test, `contents_row`).
/// This is the *structural* list only — no caller authorization and no lock
/// test: those filter each walk (`may_use_target`, slices 16/19), they do not
/// un-list a cell, exactly as upstream's saved list keeps a cell its fake
/// player may not act at until that walk's own test skips it.
fn structural_inventories(
    host: &mut dyn ServerHost,
    level: LevelRef,
    own: [i32; 3],
    radius: i32,
) -> Vec<[i32; 3]> {
    scan_positions(own, radius)
        .into_iter()
        .filter(|at| {
            *at != own
                && !scanner_stands(&*host, level, *at)
                && level.capability(&mut *host, &ITEMS, *at, None).is_some()
        })
        .collect()
}

/// The order a refresh leaves, computed but not saved: the saved list's
/// still-structural cells in their saved order, then the structural finds the
/// saved list does not name in box order ([`merge_saved_order`], upstream's
/// `findInventories` preservation rule).
fn merged_order(
    host: &mut dyn ServerHost,
    level: LevelRef,
    own: [i32; 3],
    radius: i32,
    data: Option<&Compound>,
) -> Vec<[i32; 3]> {
    let current = structural_inventories(host, level, own, radius);
    match saved_inventories(data) {
        Some(saved) => merge_saved_order(&saved, &current),
        None => current,
    }
}

/// The candidates a walk that does not refresh uses, unsaved: the saved list
/// as-is (filtered to the box — a radius shrunk since the refresh must not
/// route outside it), or, when no list was ever materialised, the structural
/// box order. This is upstream's `getAllInventories` (the `doscan = false`
/// answer): the tick, the contents view and the routing walks stream it
/// without refreshing, so a row `order … remove` took out stays out until a
/// list command refreshes.
fn walk_candidates(
    host: &mut dyn ServerHost,
    level: LevelRef,
    own: [i32; 3],
    radius: i32,
    data: Option<&Compound>,
) -> Vec<[i32; 3]> {
    match saved_inventories(data) {
        Some(saved) => saved
            .into_iter()
            .filter(|at| in_scan_box(own, radius, *at))
            .collect(),
        None => structural_inventories(host, level, own, radius),
    }
}

/// A refresh that saves: [`merged_order`]'s list, written under
/// [`KEY_INVENTORIES`] when it differs from what the block holds (a first
/// materialisation writes it too). This is the port's `doscan` — the
/// list-surface commands refresh (the scan readout, a star on, a selection,
/// an order move), upstream's `PacketGetInventoryInfo(doscan = true)`; the
/// routing walks, the contents view and the tick never refresh, as upstream's
/// `tickServer` never calls `findInventories`.
fn refreshed_order(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: &BlockEntityRef,
    own: [i32; 3],
    radius: i32,
    data: Option<&Compound>,
) -> Vec<[i32; 3]> {
    let order = merged_order(host, level, own, radius, data);
    if saved_inventories(data).as_ref() != Some(&order) {
        persist_order(host, entity, &order);
    }
    order
}

/// Writes the saved inventory list under [`KEY_INVENTORIES`].
fn persist_order(host: &mut dyn ServerHost, entity: &BlockEntityRef, order: &[[i32; 3]]) {
    let mut written = Compound::new();
    written.insert(KEY_INVENTORIES.into(), cell_list_tag(order));
    let _ = entity.merge_data(host, written);
}

/// `/rftoolsstorage scan <pos> [query]`: what the inventories in the scanner's box
/// hold, filtered by the GUI list's search box when the command names one.
///
/// Upstream's GUI lists them for free and charges `rfPerRequest` when the player
/// pulls an item out; this port has no list widget (a gap, `notes.md`), so the
/// readout is the whole player surface and it costs the request's price. With
/// less than that in the buffer the scan is refused with `no power` and nothing
/// is read or spent. The search costs the same: upstream's filter narrows the
/// list the request is made from, and this readout is that list (slice 5's
/// deviation 1), so a filtered scan is charged like an unfiltered one.
fn scan_readout(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    pos: [i32; 3],
    query: &str,
) -> String {
    let block = block_id_at(&*host, pos);
    if !is_storage_scanner(&block) {
        return format!("{block}: not a storage scanner");
    }
    let Some(entity) = entity_at(&*host, pos) else {
        return format!("{block}: not a storage scanner");
    };
    let data = entity.data(&*host);
    let stored = saved_count(data.as_ref(), KEY_ENERGY);
    let Some(after) = spend_power(stored, scanner_settings().rf_per_request) else {
        return format!("{block}: {}", no_power_line(stored));
    };
    let radius = saved_radius(data.as_ref());
    // The scan is this port's `doscan`: refresh the saved inventory list
    // before walking it, so still-valid rows keep their saved order and new
    // finds append (slice 23). The tick never refreshes.
    let order = match host.level(host.dimension()) {
        Some(level) => refreshed_order(host, level, &entity, pos, radius, data.as_ref()),
        None => Vec::new(),
    };
    let found = scan_found(host, Driver::Caller(source), pos, &order, query);
    let found = sorted_found(host, saved_sort(data.as_ref()), &found);
    if let Ok(after) = i32::try_from(after) {
        let mut spent = Compound::new();
        spent.insert(KEY_ENERGY.into(), Tag::Int(after));
        let _ = entity.merge_data(host, spent);
    }
    format!("{block}: {}", scan_line(after, &found))
}

/// Every non-empty slot of one cell's inventory, one `(item, count)` an entry in
/// slot order: the cell's item capability (the game's own answer for a chest, a
/// barrel or a mod container), asked with no side. A cell with no inventory — air,
/// another storage scanner, an unloaded chunk — answers nothing.
fn cell_entries(host: &mut dyn ServerHost, level: LevelRef, at: [i32; 3]) -> Vec<(String, u32)> {
    let Some(handler) = level.capability(&mut *host, &ITEMS, at, None) else {
        return Vec::new();
    };
    let size = handler.size(host);
    let mut entries = Vec::new();
    for index in 0..size {
        let Some(resource) = handler.resource(host, index) else {
            continue;
        };
        let count = handler.amount(host, index);
        if count > 0 {
            entries.push((resource.item().id(&*host), count));
        }
    }
    entries
}

/// The kinds every inventory in the scanner's box holds, one entry a kind in the
/// order the walk first met them (the caller applies the saved list order): a
/// neighbour's item capability (the game's own answer for a chest, a barrel or a
/// mod container), read slot by slot and summed. The scanner's own cell and any
/// other storage scanner are skipped, as upstream skips its own tile entity; a
/// position with no inventory, in an unloaded chunk or in a level that is not in
/// place answers nothing. `query` is the GUI search box, `scan`'s optional term:
/// a kind the search rejects is left out of the list, exactly as `getMatcher`
/// narrows the widget's cache (`matches_search`).
fn scan_found(
    host: &mut dyn ServerHost,
    driver: Driver<'_>,
    pos: [i32; 3],
    order: &[[i32; 3]],
    query: &str,
) -> Vec<Found> {
    let Some(level) = host.level(host.dimension()) else {
        return Vec::new();
    };
    let mut entries: Vec<(String, u32)> = Vec::new();
    for &at in order {
        if at == pos || level.block(&*host, at) == Some(scanner_key()) {
            continue;
        }
        // The finding: a cell is listed only when the caller may use it, and only
        // after the capability says there is something there (so an empty cell
        // costs no permission query).
        if level.capability(&mut *host, &ITEMS, at, None).is_none()
            || !may_use_target(host, driver, level, at)
        {
            continue;
        }
        for (id, count) in cell_entries(host, level, at) {
            if !query.is_empty() && !matches_search(query, search_namespace(&id), &search_name(&id))
            {
                continue;
            }
            entries.push((id, count));
        }
    }
    merge_counts(&entries)
}

/// `/rftoolsstorage contents <pos> <target|all>`: the list's **row contents view**
/// (`StorageScannerTileEntity.getInventoryForBlock`), reached through a command.
///
/// A single cell lists that inventory's own contents (`addItemsFromInventory`), no
/// matter whether it is starred — the list shows every inventory in the box. The
/// `all` row is the list's first line ("All routable"), upstream's `(-1, -1, -1)`
/// sentinel, and lists **only the starred** inventories: the same set the routing
/// walks filter by, read here as `countItems(..., starred = true)` is.
///
/// The rows are the cells the scan found ([`contents_row`]): a cell outside the
/// box, the scanner itself, another storage scanner or a cell with no inventory is
/// refused, because the GUI can only select a line its list shows.
///
/// A row listing is **not a request**, so nothing is charged: upstream's
/// `getInventoryForBlock` never calls `consumeEnergy`, and the GUI lists for free.
/// The saved sort choice orders the listing as it orders `scan`'s.
fn contents_readout(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    pos: [i32; 3],
    target: Option<[i32; 3]>,
) -> String {
    let block = block_id_at(&*host, pos);
    if !is_storage_scanner(&block) {
        return format!("{block}: not a storage scanner");
    }
    let Some(entity) = scanner_entity(&*host, pos) else {
        return format!("{block}: not a storage scanner");
    };
    let data = entity.data(&*host);
    let radius = saved_radius(data.as_ref());
    let sort = saved_sort(data.as_ref());
    let Some(level) = host.level(host.dimension()) else {
        return match target {
            Some(at) => format!("{block}: {}", contents_refused_line(at)),
            None => format!("{block}: {}", contents_line(None, &[])),
        };
    };
    let entries = match target {
        Some(at) => {
            let scanner_there = level.block(&*host, at) == Some(scanner_key());
            let has_inventory =
                !scanner_there && level.capability(&mut *host, &ITEMS, at, None).is_some();
            // A row the caller may not use is not a row: the same generic refusal
            // a cell outside the box gets, so the answer does not disclose what is
            // behind the refusal (the finding's information half).
            if !contents_row(pos, radius, at, scanner_there, has_inventory)
                || !may_use_target(host, Driver::Caller(source), level, at)
            {
                return format!("{block}: {}", contents_refused_line(at));
            }
            cell_entries(host, level, at)
        }
        None => {
            let routable = saved_routable(data.as_ref());
            // The all row walks the saved list in its order, as upstream's
            // `getInventoryForBlock` loops `inventories` (slice 23); a listing
            // refreshes nothing.
            let candidates = walk_candidates(&mut *host, level, pos, radius, data.as_ref());
            let mut entries = Vec::new();
            for at in scan_targets(
                &mut *host,
                level,
                pos,
                &routable,
                &candidates,
                Driver::Caller(source),
            ) {
                entries.extend(cell_entries(host, level, at));
            }
            entries
        }
    };
    let found = sorted_found(host, sort, &merge_counts(&entries));
    format!("{block}: {}", contents_line(target, &found))
}

/// `/rftoolsstorage request <pos> <item> [<count>]`: the GUI's request path
/// (`StorageScannerTileEntity.requestStack`) reached through a command.
///
/// The reference's order is kept: the price first (an explicit count is a tenth
/// of `rfPerRequest`, a whole stack the full price), the buffer check before the
/// walk, the **out slot's guard** before anything is pulled, then the scanned
/// inventories, and the charge only when something came out. With the
/// reference's `requestStraightToInventory` default (true) a player's request
/// goes straight into their inventory (`give_stack`, as `/give`), and the out
/// slot is written only when there is no player to give it to or the give is
/// refused — the reference's own fallback.
///
/// `selected` is the GUI list's selected row (`requestStack`'s `invPos`): the
/// sentinel (`None`) walks the starred inventories, a cell walks that one
/// inventory alone with no star test — upstream's two branches. The command
/// passes `None`; the tablet menu passes its window's selection (slice 29).
fn request_readout(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    pos: [i32; 3],
    requested: &ItemStack,
    explicit: Option<u32>,
    selected: Option<[i32; 3]>,
) -> String {
    let block = block_id_at(&*host, pos);
    if !is_storage_scanner(&block) {
        return format!("{block}: not a storage scanner");
    }
    let Some(entity) = scanner_entity(&*host, pos) else {
        return format!("{block}: not a storage scanner");
    };
    let data = entity.data(&*host);
    let stored = saved_count(data.as_ref(), KEY_ENERGY);
    let radius = saved_radius(data.as_ref());
    let routable = saved_routable(data.as_ref());
    let max_stack = max_stack_of(&*host, requested);
    let item = requested.item().id(&*host);
    let Some(wanted) = request_amount(explicit, max_stack) else {
        return format!("{block}: a request of 0 pulls nothing ({stored}/{SCANNER_MAX_ENERGY} FE)");
    };
    let price = request_price(explicit.is_some(), scanner_settings().rf_per_request);
    if stored < price {
        return format!(
            "{block}: {}",
            request_no_power_line(stored, price, wanted, &item)
        );
    }
    let resource = ItemResource::of(requested);
    let out_slot = u32::try_from(SCANNER_OUT_SLOT).unwrap_or(u32::MAX);
    let out_stack = entity.item_slot(&*host, out_slot).ok().flatten();
    let out_count = out_stack.as_ref().map_or(0, ItemStack::count);
    let same_kind = out_stack
        .as_ref()
        .is_some_and(|held| resource.matches(held));
    let Some(room) = out_slot_room(
        out_stack.as_ref().map(|_| (same_kind, out_count)),
        max_stack,
    ) else {
        let held = out_stack
            .as_ref()
            .map_or_else(String::new, |held| held.item().id(&*host));
        return format!("{block}: {}", request_out_slot_line(stored, &held));
    };
    let wanted = wanted.min(room);
    // The walk follows the saved inventory list in its order (slice 23),
    // without refreshing it — a request is a list consumer, as upstream's
    // `requestStack` streams `inventories` as the last scan left it. A
    // selected cell scopes the walk to that inventory alone (its own
    // routable set, so the star filter passes it and `may_use_target`
    // still gates it); the sentinel is the starred walk.
    let (candidates, routable) = match selected {
        Some(cell) => (vec![cell], vec![cell]),
        None => (
            host.level(host.dimension()).map_or_else(Vec::new, |level| {
                walk_candidates(&mut *host, level, pos, radius, data.as_ref())
            }),
            routable,
        ),
    };
    // The walk and its delivery commit together (the finding's second half): a
    // refused give or a refused out-slot write leaves every inventory as it was,
    // and the price is charged only for what reached its destination.
    let delivered = deliver_request(
        host,
        source,
        RequestWalk {
            own: pos,
            routable: &routable,
            candidates: &candidates,
            resource: &resource,
            amount: wanted,
            out_slot,
            out_count,
            straight: scanner_settings().request_straight_to_inventory,
        },
        &entity,
    );
    let (pulled, delivery) = match delivered {
        Some(pulled) => (pulled, Delivery::Delivered),
        None => (0, Delivery::Refused),
    };
    let RequestCharge::Paid(after) = request_charge(stored, price, pulled, delivery) else {
        // The buffer was checked above; a walk that pulled nothing (or whose
        // delivery was refused and rolled back) is the only other refusal, and it
        // spends nothing.
        return format!("{block}: {}", request_nothing_line(stored, &item));
    };
    let mut spent = Compound::new();
    spent.insert(
        KEY_ENERGY.into(),
        Tag::Int(i32::try_from(after).unwrap_or(i32::MAX)),
    );
    let _ = entity.merge_data(&mut *host, spent);
    format!("{block}: {}", request_line(pulled, &item, after))
}

/// A screen request as the walk needs it: the cell the walk starts from, its
/// radius and stars, the resource to pull and how much, and the out slot a
/// console's request (or a refused give) falls back to.
struct RequestWalk<'a> {
    own: [i32; 3],
    routable: &'a [[i32; 3]],
    /// The saved inventory list's cells, in the order the walk takes them.
    candidates: &'a [[i32; 3]],
    resource: &'a ItemResource,
    amount: u32,
    out_slot: u32,
    out_count: u32,
    /// `requestStraightToInventory`: deliver to the player (true, upstream's
    /// default) or always into the out slot (false).
    straight: bool,
}

/// Pulls up to [`RequestWalk::amount`] of the resource out of the scanned inventories
/// and **delivers it in the same transaction**: to the player
/// (`requestStraightToInventory`'s default, a give), or — for a console, or when
/// the give is refused — into the out slot (the reference's own fallback). `None`
/// when nothing was pulled or the delivery was refused; in both cases every write
/// is rolled back, so the inventories keep their stacks and the buffer is never
/// charged.
fn deliver_request(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    delivery: RequestWalk<'_>,
    entity: &BlockEntityRef,
) -> Option<u32> {
    let RequestWalk {
        own,
        routable,
        candidates,
        resource,
        amount,
        out_slot,
        out_count,
        straight,
    } = delivery;
    if amount == 0 {
        return None;
    }
    let level = host.level(host.dimension())?;
    let targets = scan_targets(
        &mut *host,
        level,
        own,
        routable,
        candidates,
        Driver::Caller(source),
    );
    host.transaction(|host, tx| -> Result<u32, ()> {
        let mut pulled = 0_u32;
        for at in &targets {
            if pulled >= amount {
                break;
            }
            let Some(handler) = level.capability(host, &ITEMS, *at, None) else {
                continue;
            };
            pulled =
                pulled.saturating_add(handler.extract_any(host, tx, resource, amount - pulled));
        }
        if pulled == 0 {
            return Ok(0);
        }
        // A stack the game cannot build rolls the walk back rather than dropping
        // what the inventories gave up. The player is given exactly what was
        // pulled (`delivery_counts`); only the out-slot fallback carries the
        // slot's own stack on top of it.
        let (to_player, to_out) = delivery_counts(pulled, out_count);
        // `requestStraightToInventory = false` sends everything to the out
        // slot, as upstream's alternative does; a console has no player
        // either way.
        let given = match source {
            CommandSource::Player { player, .. } if straight => {
                let stack = resource.to_stack(to_player).ok_or(())?;
                player.give_stack(host, stack).is_ok()
            }
            _ => false,
        };
        if given {
            return Ok(pulled);
        }
        let stack = resource.to_stack(to_out).ok_or(())?;
        entity
            .set_item_slot(host, tx, out_slot, Some(stack))
            .map_err(|_| ())?;
        Ok(pulled)
    })
    .ok()
    .filter(|pulled| *pulled > 0)
}

/// The positions a routing walk may use, in the order `candidates` names
/// them: the scanner's saved inventory list after its refresh (slice 23 —
/// upstream's walks stream the saved `inventories` list, never the box), its
/// own cell and another storage scanner skipped (`injectable_at`, upstream's
/// `findInventories`), only the cells the player has **starred**
/// (`isRoutable`) — upstream's `injectStackInternal`/`requestItem` filter —
/// and only those the driver may use (`may_use_target`: an inventory, not
/// locked, and a cell a player caller may act at). The scan list itself does
/// not use this: it lists every inventory in the box, as upstream's
/// `getInventoryForBlock` does with `starred = false`. A player walk passes
/// the refreshed order; the tick passes the saved list as-is (or the box when
/// no list was ever materialised), filtered to the box by its caller.
fn scan_targets(
    host: &mut dyn ServerHost,
    level: LevelRef,
    own: [i32; 3],
    routable: &[[i32; 3]],
    candidates: &[[i32; 3]],
    driver: Driver<'_>,
) -> Vec<[i32; 3]> {
    // The saved stars as a set, built once per walk: the box holds up to
    // 68,921 cells, and a linear search of the star list per cell was the
    // routing-cost finding (a blocked scanner re-walked the box every tick).
    let starred: HashSet<[i32; 3]> = routable.iter().copied().collect();
    let mut targets = Vec::new();
    for &at in candidates {
        if !routing_target(
            own,
            at,
            scanner_stands(&*host, level, at),
            starred.contains(&at),
        ) {
            continue;
        }
        // Ask the capability first: an empty cell costs no permission query.
        if level.capability(&mut *host, &ITEMS, at, None).is_none()
            || !may_use_target(host, driver, level, at)
        {
            continue;
        }
        targets.push(at);
    }
    targets
}

/// `/rftoolsstorage give <pos> <item> [single]`: the storage control screen module's
/// click on a listed stack (`StorageControlScreenModule` →
/// `StorageScannerTileEntity.giveToPlayerFromScreen`) reached through a command.
///
/// The reference's order is kept: the **full** price (`rfPerRequest`, even for a
/// single item) before anything is touched, the scan walk's pull, and the charge only
/// when something came out. There is **no out slot** on this path at all — no guard
/// and no fallback: the pulled stack goes straight into the player's inventory (as
/// `/give`: what does not fit is thrown from their eyes), so a source with no player
/// is refused before a single item leaves an inventory.
fn give_readout(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    pos: [i32; 3],
    requested: &ItemStack,
    mode: GiveAmount,
) -> String {
    let block = block_id_at(&*host, pos);
    if !is_storage_scanner(&block) {
        return format!("{block}: not a storage scanner");
    }
    let Some(entity) = scanner_entity(&*host, pos) else {
        return format!("{block}: not a storage scanner");
    };
    let CommandSource::Player { player, .. } = source else {
        return format!(
            "{block}: a give hands the stack to the player; there is no console source"
        );
    };
    let data = entity.data(&*host);
    let stored = saved_count(data.as_ref(), KEY_ENERGY);
    let radius = saved_radius(data.as_ref());
    let routable = saved_routable(data.as_ref());
    let max_stack = max_stack_of(&*host, requested);
    let item = requested.item().id(&*host);
    let wanted = give_amount(mode, max_stack);
    let price = give_price(scanner_settings().rf_per_request);
    if stored < price {
        return format!(
            "{block}: {}",
            request_no_power_line(stored, price, wanted, &item)
        );
    }
    let resource = ItemResource::of(requested);
    // The give walks the saved inventory list in its order, unrefreshed
    // (slice 23), as upstream's `giveToPlayerFromScreen` streams it.
    let candidates = host.level(host.dimension()).map_or_else(Vec::new, |level| {
        walk_candidates(&mut *host, level, pos, radius, data.as_ref())
    });
    let Some(pulled) = pull_to_player(
        host,
        GiveWalk {
            driver: Driver::Caller(source),
            own: pos,
            routable: &routable,
            candidates: &candidates,
            resource: &resource,
            amount: wanted,
            player: *player,
        },
    ) else {
        return format!("{block}: {}", give_nothing_line(stored, &item));
    };
    let RequestCharge::Paid(after) = request_charge(stored, price, pulled, Delivery::Delivered)
    else {
        return format!("{block}: {}", give_nothing_line(stored, &item));
    };
    let mut spent = Compound::new();
    spent.insert(
        KEY_ENERGY.into(),
        Tag::Int(i32::try_from(after).unwrap_or(i32::MAX)),
    );
    let _ = entity.merge_data(&mut *host, spent);
    format!("{block}: {}", gave_line(pulled, &item, after))
}

/// Pulls up to `amount` of `resource` out of the scanned inventories straight into
/// `player`, in **one** transaction: a give the player refuses aborts the whole walk,
/// so no inventory loses a stack that never reached them. `None` when the level is
/// gone, or when the walk pulled nothing.
/// A give's walk: where it starts, whose stars it uses, what to pull and who
/// receives it. (Grouped so the walk keeps a readable signature.)
struct GiveWalk<'a> {
    driver: Driver<'a>,
    own: [i32; 3],
    routable: &'a [[i32; 3]],
    /// The saved inventory list's cells, in the order the walk takes them.
    candidates: &'a [[i32; 3]],
    resource: &'a ItemResource,
    amount: u32,
    player: PlayerRef,
}

fn pull_to_player(host: &mut dyn ServerHost, walk: GiveWalk<'_>) -> Option<u32> {
    let GiveWalk {
        driver,
        own,
        routable,
        candidates,
        resource,
        amount,
        player,
    } = walk;
    if amount == 0 {
        return None;
    }
    let level = host.level(host.dimension())?;
    let targets = scan_targets(&mut *host, level, own, routable, candidates, driver);
    host.transaction(|host, tx| -> Result<u32, ()> {
        let mut pulled = 0_u32;
        for at in &targets {
            if pulled >= amount {
                break;
            }
            let Some(handler) = level.capability(host, &ITEMS, *at, None) else {
                continue;
            };
            pulled =
                pulled.saturating_add(handler.extract_any(host, tx, resource, amount - pulled));
        }
        if pulled == 0 {
            return Ok(0);
        }
        // A give only pulls what it can hand over: a stack the game cannot build
        // refunds the walk rather than dropping what the inventories gave up.
        let stack = resource.to_stack(pulled).ok_or(())?;
        player.give_stack(host, stack).map_err(|_| ())?;
        Ok(pulled)
    })
    .ok()
}

/// What a screen insert moved: how many items, and whether that emptied the stack
/// the player handed over (the only moment it is charged).
struct Inserted {
    moved: u32,
    emptied: bool,
}

/// A screen insert resolved by the readout: the scan's box, the item the player
/// hands over and how many of it to move.
struct Insertion<'a> {
    own: [i32; 3],
    routable: &'a [[i32; 3]],
    /// The saved inventory list's cells, in the order the walk takes them.
    candidates: &'a [[i32; 3]],
    resource: &'a ItemResource,
    amount: u32,
}

/// `/rftoolsstorage insert <pos> <item> [count]`: the storage control screen
/// module's insert button (`StorageScannerTileEntity.injectStackFromScreen`)
/// reached through a command. The player hands a stack over, the walk pushes it
/// into the scanned inventories, and the remainder stays in that inventory slot.
///
/// The reference's order is kept: `rfPerInsert` in the buffer first, then
/// `checkForRoutableInventories`, then the walk — and the price is charged **only
/// when the handed stack emptied** (`if (stack.isEmpty()) consumeEnergy(…);`), so a
/// partial insert is free. There is no out slot: this path is the player's
/// inventory, not the scanner's container.
fn insert_readout(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    pos: [i32; 3],
    requested: &ItemStack,
    explicit: Option<u32>,
) -> String {
    let block = block_id_at(&*host, pos);
    if !is_storage_scanner(&block) {
        return format!("{block}: not a storage scanner");
    }
    let Some(entity) = scanner_entity(&*host, pos) else {
        return format!("{block}: not a storage scanner");
    };
    let CommandSource::Player { player, .. } = source else {
        return format!(
            "{block}: an insert hands the player's stack over; there is no console source"
        );
    };
    let data = entity.data(&*host);
    let stored = saved_count(data.as_ref(), KEY_ENERGY);
    let radius = saved_radius(data.as_ref());
    let routable = saved_routable(data.as_ref());
    let resource = ItemResource::of(requested);
    let item = requested.item().id(&*host);
    let Some((slot, stack)) = player_stack(&*host, *player, &resource) else {
        return format!("{block}: {}", insert_nothing_line(stored, &item));
    };
    let Some(wanted) = insert_amount(explicit, stack.count()) else {
        return format!("{block}: a count of 0 inserts nothing ({stored}/{SCANNER_MAX_ENERGY} FE)");
    };
    let price = insert_price(scanner_settings().rf_per_insert);
    if stored < price {
        return format!(
            "{block}: {}",
            request_no_power_line(stored, price, wanted, &item)
        );
    }
    // The insert walks the saved inventory list in its order, unrefreshed
    // (slice 23), as upstream's `injectStackFromScreen` does.
    let candidates = host.level(host.dimension()).map_or_else(Vec::new, |level| {
        walk_candidates(&mut *host, level, pos, radius, data.as_ref())
    });
    if !has_routable(host, Driver::Caller(source), pos, &routable, &candidates) {
        return format!("{block}: {}", no_routable_line(stored));
    }
    let Some(inserted) = insert_to_inventories(
        host,
        Driver::Caller(source),
        *player,
        slot,
        &stack,
        &Insertion {
            own: pos,
            routable: &routable,
            candidates: &candidates,
            resource: &resource,
            amount: wanted,
        },
    ) else {
        return format!("{block}: {}", insert_nothing_line(stored, &item));
    };
    match insert_charge(stored, price, inserted.emptied) {
        InsertCharge::NoPower => format!(
            "{block}: {}",
            request_no_power_line(stored, price, wanted, &item)
        ),
        InsertCharge::Free(after) => format!(
            "{block}: {}",
            insert_partial_line(inserted.moved, wanted, &item, after)
        ),
        InsertCharge::Paid(after) => {
            let mut spent = Compound::new();
            spent.insert(
                KEY_ENERGY.into(),
                Tag::Int(i32::try_from(after).unwrap_or(i32::MAX)),
            );
            let _ = entity.merge_data(&mut *host, spent);
            format!("{block}: {}", insert_line(inserted.moved, &item, after))
        }
    }
}

/// The player's stack of `resource` an insert takes: the selected hotbar slot when
/// it holds one (the GUI's click is on the stack in hand), else the lowest matching
/// slot. Item and components match, as the request and give paths do.
fn player_stack(
    host: &dyn Host,
    player: PlayerRef,
    resource: &ItemResource,
) -> Option<(u32, ItemStack)> {
    let stacks = player.inventory_slots(host)?;
    let holds = |stack: &ItemStack| stack.count() > 0 && resource.matches(stack);
    if let Some(slot) = player
        .selected_slot(host)
        .and_then(|at| u32::try_from(at).ok())
        && let Some((_, stack)) = stacks
            .iter()
            .find(|(at, stack)| *at == slot && holds(stack))
    {
        return Some((slot, stack.clone()));
    }
    stacks.into_iter().find(|(_, stack)| holds(stack))
}

/// Upstream's `checkForRoutableInventories`: at least one scanned cell is
/// **starred** and has an inventory. `scan_targets` already skips the scanner's
/// own cell, another storage scanner and every unstarred cell, so a star on an
/// inventory that has since gone does not count.
fn has_routable(
    host: &mut dyn ServerHost,
    driver: Driver<'_>,
    own: [i32; 3],
    routable: &[[i32; 3]],
    candidates: &[[i32; 3]],
) -> bool {
    let Some(level) = host.level(host.dimension()) else {
        return false;
    };
    !scan_targets(host, level, own, routable, candidates, driver).is_empty()
}

/// Hands `amount` of `resource` from the player's slot `slot` to the scanned
/// inventories in scan order, in **one** transaction: the walk's writes and the
/// remainder written back into the player's slot commit together, so a refused
/// write leaves every inventory and the player's stack as they were. `None` when
/// the level is gone or the amount is nothing.
fn insert_to_inventories(
    host: &mut dyn ServerHost,
    driver: Driver<'_>,
    player: PlayerRef,
    slot: u32,
    stack: &ItemStack,
    insertion: &Insertion<'_>,
) -> Option<Inserted> {
    let Insertion {
        own,
        routable,
        candidates,
        resource,
        amount,
    } = *insertion;
    if amount == 0 {
        return None;
    }
    let level = host.level(host.dimension())?;
    let targets = scan_targets(&mut *host, level, own, routable, candidates, driver);
    host.transaction(|host, tx| -> Result<Inserted, ()> {
        let mut moved = 0_u32;
        for at in &targets {
            if moved >= amount {
                break;
            }
            let Some(handler) = level.capability(host, &ITEMS, *at, None) else {
                continue;
            };
            moved = moved.saturating_add(handler.insert_any(host, tx, resource, amount - moved));
        }
        if moved == 0 {
            // Nothing accepted it: the player keeps the whole stack.
            return Ok(Inserted {
                moved: 0,
                emptied: false,
            });
        }
        let left = stack.count().saturating_sub(moved);
        let remainder = if left == 0 {
            None
        } else {
            let mut rest = stack.clone();
            rest.set_count(left).map_err(|_| ())?;
            Some(rest)
        };
        player
            .set_inventory_slot(host, slot, remainder)
            .map_err(|_| ())?;
        Ok(Inserted {
            moved,
            emptied: moved == amount,
        })
    })
    .ok()
}

/// `/rftoolsstorage radius <pos> <radius>`: the GUI's radius slider, which this
/// slice has no screen for. Saves the clamped value in the scanner's compound and
/// answers with it.
fn set_radius(host: &mut dyn ServerHost, pos: [i32; 3], wanted: i32) -> Option<i32> {
    let entity = scanner_entity(&*host, pos)?;
    let radius = clamp_radius(wanted);
    let mut data = Compound::new();
    data.insert(KEY_RADIUS.into(), Tag::Int(radius));
    entity.merge_data(host, data).ok()?;
    Some(radius)
}

/// `/rftoolsstorage sort <pos> <mode>`: the GUI list's sort choice
/// (`GuiStorageScanner`'s `sortChoice`, whose labels are `SortingMode
/// .description`). Saves the mode in the scanner's compound under upstream's
/// `sortMode` key (the serialized enum name), so the order survives a relaunch,
/// and answers with it. `Tag` sorts by each kind's largest tag through the
/// tags service (`Tags::item_tags`/`items`/`name`, [`sorted_found`]).
fn sort_readout(host: &mut dyn ServerHost, pos: [i32; 3], wanted: &str) -> String {
    let block = block_id_at(&*host, pos);
    if !is_storage_scanner(&block) {
        return format!("{block}: not a storage scanner");
    }
    let Some(mode) = SortingMode::from_description(wanted) else {
        return format!("{block}: unknown sort mode '{wanted}' (Amount+, Amount-, Mod, Tag, Name)");
    };
    let Some(entity) = scanner_entity(&*host, pos) else {
        return format!("{block}: not a storage scanner");
    };
    let mut data = Compound::new();
    data.insert(KEY_SORT.into(), Tag::String(mode.serialized_name().into()));
    let _ = entity.merge_data(host, data);
    format!("{block}: sort {}", mode.description())
}

/// `/rftoolsstorage routable <pos> <target> <on|off>`: the GUI's per-inventory
/// star (`GuiStorageScanner.addStorageLine`'s "Routable: Yes/No", under the list's
/// "All routable inventories" label) reached through a command, since the port has
/// no list widget. The set is upstream's `routable` list, saved in the scanner's
/// compound; it starts **empty**, so a fresh scanner routes nothing until an
/// inventory is starred. The target must be a cell the GUI's list could show — in
/// the scan box, with an item capability, never the scanner's own cell.
fn routable_readout(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    pos: [i32; 3],
    target: [i32; 3],
    on: bool,
) -> String {
    let block = block_id_at(&*host, pos);
    if !is_storage_scanner(&block) {
        return format!("{block}: not a storage scanner");
    }
    let Some(entity) = scanner_entity(&*host, pos) else {
        return format!("{block}: not a storage scanner");
    };
    let data = entity.data(&*host);
    let radius = saved_radius(data.as_ref());
    let [tx, ty, tz] = target;
    let routable = saved_routable(data.as_ref());
    // Removing a star never needs the target: a star whose inventory was
    // locked, removed or left the box must still be removable, or the saved
    // list keeps routing at a cell nobody can un-star (the routing-cost
    // finding). The scanner half of the authorization (`may_touch` at the
    // dispatcher) already ran; the target check belongs to putting a star on.
    if !on && is_routable(&routable, target) {
        let next = star(&routable, target, false);
        let mut written = Compound::new();
        written.insert(KEY_ROUTABLE.into(), routable_tag(&next));
        let _ = entity.merge_data(host, written);
        return format!("{block}: {}", routable_line(target, false));
    }
    if target == pos || !scan_positions(pos, radius).contains(&target) {
        return format!("{block}: {tx} {ty} {tz} is not an inventory in the scan box");
    }
    let Some(level) = host.level(host.dimension()) else {
        return format!("{block}: {tx} {ty} {tz} is not an inventory in the scan box");
    };
    if level.capability(&mut *host, &ITEMS, target, None).is_none()
        || !may_use_target(host, Driver::Caller(source), level, target)
    {
        return format!("{block}: {tx} {ty} {tz} is not an inventory in the scan box");
    }
    let next = star(&routable, target, on);
    // Starring is a list-surface command: it refreshes the saved inventory
    // list first (slice 23), so the cell just starred is on the list the
    // walks follow, in saved order with new finds appended.
    let order = merged_order(host, level, pos, radius, data.as_ref());
    let mut written = Compound::new();
    written.insert(KEY_ROUTABLE.into(), routable_tag(&next));
    written.insert(KEY_INVENTORIES.into(), cell_list_tag(&order));
    let _ = entity.merge_data(host, written);
    format!("{block}: {}", routable_line(target, on))
}

/// `/rftoolsstorage export <pos> <current|first>`: the GUI's export choice
/// (`GuiStorageScanner.exportToStarred`, `StorageScannerData.exportC`) reached
/// through a command, since the port has no list widget. `current` is upstream's
/// `exportC = true` — the tick's GUI-slot stack goes to the inventory the list's
/// selected row names ([`select_readout`]) and nowhere else; `first` is the
/// default, the starred walk. Saved under upstream's `exportc` key.
fn export_readout(host: &mut dyn ServerHost, pos: [i32; 3], wanted: &str) -> String {
    let block = block_id_at(&*host, pos);
    if !is_storage_scanner(&block) {
        return format!("{block}: not a storage scanner");
    }
    let Some(mode) = ExportMode::from_word(wanted) else {
        return format!("{block}: unknown export mode '{wanted}' (current, first)");
    };
    let Some(entity) = scanner_entity(&*host, pos) else {
        return format!("{block}: not a storage scanner");
    };
    let mut data = Compound::new();
    data.insert(KEY_EXPORT.into(), Tag::Byte(i8::from(mode.saved())));
    let _ = entity.merge_data(host, data);
    format!("{block}: {}", export_line(mode))
}

/// `/rftoolsstorage select <pos> <target>`: the GUI list's selected row
/// (`StorageScannerTileEntity.getInventoryForBlock`'s `lastSelectedInventory`),
/// which the `current` export choice pushes the tick's stack into. The target
/// must be a cell the GUI's list could show — in the scan box, with an item
/// capability, never the scanner's own cell or another scanner. Upstream keeps
/// the selection in a transient field; this port saves it with the block, so a
/// relaunch does not silently change where items go (notes.md, deviation 11).
fn select_readout(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    pos: [i32; 3],
    target: [i32; 3],
) -> String {
    let block = block_id_at(&*host, pos);
    if !is_storage_scanner(&block) {
        return format!("{block}: not a storage scanner");
    }
    let Some(entity) = scanner_entity(&*host, pos) else {
        return format!("{block}: not a storage scanner");
    };
    let data = entity.data(&*host);
    let radius = saved_radius(data.as_ref());
    let [tx, ty, tz] = target;
    if target == pos || !scan_positions(pos, radius).contains(&target) {
        return format!("{block}: {tx} {ty} {tz} is not an inventory in the scan box");
    }
    let Some(level) = host.level(host.dimension()) else {
        return format!("{block}: {tx} {ty} {tz} is not an inventory in the scan box");
    };
    if level.capability(&mut *host, &ITEMS, target, None).is_none()
        || level.block(&*host, target) == Some(scanner_key())
        || !may_use_target(host, Driver::Caller(source), level, target)
    {
        return format!("{block}: {tx} {ty} {tz} is not an inventory in the scan box");
    }
    // Selecting a row is a list-surface command: it refreshes the saved
    // inventory list with the same write (slice 23), as the GUI's list was
    // refreshed by its last scan before a row could be selected.
    let order = merged_order(host, level, pos, radius, data.as_ref());
    let mut written = Compound::new();
    written.insert(KEY_SELECTED.into(), selection_tag(target));
    written.insert(KEY_INVENTORIES.into(), cell_list_tag(&order));
    let _ = entity.merge_data(host, written);
    format!("{block}: {}", selection_line(target))
}

/// `/rftoolsstorage order <pos> <target> <up|top|down|bottom|remove>`: the
/// GUI list's ordering buttons (`GuiStorageScanner`'s U/T/D/B/R,
/// `StorageScannerTileEntity.moveUp/moveTop/moveDown/moveBottom/
/// removeInventory`) reached through a command, since the port has no list
/// widget to select a row in — the target cell stands in for the GUI's
/// selected-row index (`selected - 1`). The move acts on the saved
/// `inventories` list: a refresh first (still-valid rows keep their order,
/// new finds append), then [`apply_order_move`]'s clamp-or-move, then the
/// list is saved back — so the order survives a relaunch and every walk
/// follows it. A target the scan would not list is refused with the row
/// refusal; a move at either end is a silent no-op, as upstream's buttons
/// are disabled there.
///
/// No target authorization beyond the dispatcher's scanner gate: reordering
/// rows touches no inventory's items, and `remove` must stay possible on a
/// cell since locked or gone — the reason slice 19 un-starred without a
/// target check. The XNet sub-guard of `removeInventory` is vacuous here
/// (no XNet feeds this scanner, slice 12 deviation 3).
fn order_readout(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    target: [i32; 3],
    wanted: &str,
) -> String {
    let block = block_id_at(&*host, pos);
    if !is_storage_scanner(&block) {
        return format!("{block}: not a storage scanner");
    }
    let Some(mv) = OrderMove::from_word(wanted) else {
        return format!("{block}: unknown order move '{wanted}' (up, top, down, bottom, remove)");
    };
    let Some(entity) = scanner_entity(&*host, pos) else {
        return format!("{block}: not a storage scanner");
    };
    let data = entity.data(&*host);
    let radius = saved_radius(data.as_ref());
    let Some(level) = host.level(host.dimension()) else {
        return format!("{block}: {}", contents_refused_line(target));
    };
    let mut order = merged_order(host, level, pos, radius, data.as_ref());
    let Some(index) = order.iter().position(|at| *at == target) else {
        return format!("{block}: {}", contents_refused_line(target));
    };
    let index = i32::try_from(index).unwrap_or(i32::MAX);
    // A clamped move changes nothing upstream (no `setChanged`); the refresh
    // above still saves, so a first order command materialises the list.
    let _moved = apply_order_move(&mut order, index, mv);
    persist_order(host, &entity, &order);
    format!("{block}: {}", order_line(target, mv))
}

// --- the crafting grid's pattern and craft-from-storage (slice 15) --------

/// The crafting grid's pattern: upstream's `grid` key on the block entity, nine
/// stacks — its ghost inputs, cell 1 the top left. The ghost output
/// (`CraftingGridInventory.SLOT_GHOSTOUTPUT`) is **not** saved: it is what the
/// engine makes of the cells, computed on every read, as `GuiCraftingGrid
/// .testRecipe` computes it on the client.
const KEY_PATTERN: &str = "grid";

/// The six saved recipes: upstream's `CraftingGrid` writes a `recipes` list of
/// six `RFCraftingRecipe` compounds beside the `grid` list (`writeToNBT`). A
/// never-stored slot is a blank compound, which `readFromNBT` leaves empty.
const KEY_SAVED_RECIPES: &str = "recipes";

/// The pattern as the block holds it: cell 1 first, `None` an empty cell. An item
/// this game does not know reads as empty (`ItemStack.fromNbt`'s own answer).
fn saved_pattern(host: &dyn Host, data: Option<&Compound>) -> Vec<Option<ItemStack>> {
    let mut cells = vec![None; PATTERN_CELLS];
    let Some(Tag::List(entries)) = field(data, KEY_PATTERN) else {
        return cells;
    };
    for (index, entry) in entries.iter().take(PATTERN_CELLS).enumerate() {
        if let Tag::Compound(entry) = entry {
            cells[index] = ItemStack::from_nbt(host, entry);
        }
    }
    cells
}

/// The saved list of the pattern's cells: one item compound a filled cell, an
/// empty compound an empty one (upstream's `ItemStack.saveOptional`).
fn pattern_tag(host: &dyn Host, cells: &[Option<ItemStack>]) -> Tag {
    let entries = cells
        .iter()
        .map(
            |cell| match cell.as_ref().and_then(|stack| stack.to_nbt(host)) {
                Some(entry) => Tag::Compound(entry),
                None => Tag::Compound(Compound::new()),
            },
        )
        .collect();
    Tag::List(entries)
}

/// The engine's answer for a pattern: `LevelRef::recipe_for` over a 3 x 3 crafting
/// input, each filled cell one item (a cell names a kind; the count is the set).
fn match_pattern(
    host: &dyn Host,
    level: LevelRef,
    cells: &[Option<ItemStack>],
) -> Option<RecipeMatch> {
    let slots: Vec<Option<ItemStack>> = cells
        .iter()
        .map(|cell| {
            cell.as_ref().and_then(|stack| {
                let mut one = stack.clone();
                one.set_count(1).ok()?;
                Some(one)
            })
        })
        .collect();
    let input = RecipeInput::Crafting {
        width: 3,
        height: 3,
        slots,
    };
    let kind = Identifier::parse("minecraft:crafting").ok()?;
    level.recipe_for(host, &kind, &input).ok().flatten()
}

/// What the pattern makes, as the identity a readout shows and the count one set
/// yields. `None` when no recipe matches (the jar's empty `getCachedRecipe`).
fn pattern_result(host: &dyn Host, cells: &[Option<ItemStack>]) -> Option<(Kind, u32)> {
    let level = host.level(host.dimension())?;
    let matched = match_pattern(host, level, cells)?;
    Some((kind_of(host, &matched.output), matched.output.count()))
}

/// `/rftoolsstorage grid <pos>`: the pattern cells that hold something, then what
/// the engine makes of them — upstream's ghost panel, computed instead of drawn.
fn pattern_readout(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let block = block_id_at(&*host, pos);
    if !is_modular_storage(&block) {
        return format!("{block}: not a modular storage");
    }
    let Some(entity) = entity_at(&*host, pos) else {
        return format!("{block}: not a modular storage");
    };
    let data = entity.data(&*host);
    let cells = saved_pattern(&*host, data.as_ref());
    format!("{block}: {}", pattern_line_of(&*host, &cells))
}

/// The readback of a pattern from its cells: the cells that hold something, then
/// the result the engine makes of them (upstream's ghost output).
fn pattern_line_of(host: &dyn Host, cells: &[Option<ItemStack>]) -> String {
    let kinds: Vec<Option<Kind>> = cells
        .iter()
        .map(|cell| cell.as_ref().map(|stack| kind_of(host, stack)))
        .collect();
    match pattern_result(host, cells) {
        Some((kind, count)) => pattern_line(&kinds, Some((&kind, count))),
        None => pattern_line(&kinds, None),
    }
}

/// Writes a pattern change: upstream's ghost cells only answer while the storage is
/// **locked** (`GhostSlot.mayPlace`/`mayPickup` refuse otherwise), so an unlocked
/// storage refuses and nothing is written. Answers the readback.
fn pattern_edit(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    change: impl FnOnce(&mut [Option<ItemStack>]),
) -> String {
    let block = block_id_at(&*host, pos);
    if !is_modular_storage(&block) {
        return format!("{block}: not a modular storage");
    }
    let Some(entity) = entity_at(&*host, pos) else {
        return format!("{block}: not a modular storage");
    };
    // A 0.2.2 block's module moves into the card slot first, so the lock it reads
    // is the one the menu shows.
    adopt_legacy_module(host, entity);
    let data = entity.data(&*host);
    let module = module_at(&*host, entity);
    if !read_storage(&*host, data.as_ref(), &[], module.as_ref()).locked {
        return format!("{block}: {}", pattern_locked_line());
    }
    let mut cells = saved_pattern(&*host, data.as_ref());
    change(&mut cells);
    let mut patch = Compound::new();
    patch.insert(KEY_PATTERN.into(), pattern_tag(&*host, &cells));
    let _ = entity.merge_data(host, patch);
    format!("{block}: {}", pattern_line_of(&*host, &cells))
}

// --- the six saved recipes (slice 17) --------------------------------------

/// The six saved recipes as the pure rules see them: each slot's nine cells and
/// result kind, plus the two bytes upstream saves for its tablet automation.
/// A blank compound — a slot never stored — stays `None`, so `load` refuses it
/// rather than quietly clearing the live pattern.
fn saved_recipes(host: &dyn Host, data: Option<&Compound>) -> Vec<Option<SavedRecipe>> {
    let mut slots = vec![None; SAVED_RECIPES];
    let Some(Tag::List(entries)) = field(data, KEY_SAVED_RECIPES) else {
        return slots;
    };
    for (at, entry) in entries.iter().take(SAVED_RECIPES).enumerate() {
        let Tag::Compound(recipe) = entry else {
            continue;
        };
        let Some(Tag::List(items)) = field(Some(recipe), "Items") else {
            continue;
        };
        let cells: Vec<Option<Kind>> = items
            .iter()
            .take(PATTERN_CELLS)
            .map(|entry| match entry {
                Tag::Compound(stack) => {
                    ItemStack::from_nbt(host, stack).map(|stack| kind_of(host, &stack))
                }
                _ => None,
            })
            .collect();
        let result = field(Some(recipe), "Result")
            .and_then(|tag| match tag {
                Tag::Compound(stack) => ItemStack::from_nbt(host, stack),
                _ => None,
            })
            .map(|stack| (kind_of(host, &stack), stack.count()));
        slots[at] = Some(SavedRecipe {
            cells,
            result,
            keep_one: matches!(field(Some(recipe), "Keep"), Some(Tag::Byte(1))),
            craft_mode: match field(Some(recipe), "Int") {
                Some(Tag::Byte(mode)) => *mode as u8,
                _ => 0,
            },
        });
    }
    slots
}

/// A saved recipe's nine cells as the game's own stacks. A [`Kind`] records an
/// identity, not a stack's components, so `load` writes these back into the
/// pattern instead of rebuilding them from the read-only rules.
fn saved_cells(
    host: &dyn Host,
    data: Option<&Compound>,
    at: usize,
) -> Option<Vec<Option<ItemStack>>> {
    let Tag::List(entries) = field(data, KEY_SAVED_RECIPES)? else {
        return None;
    };
    let Tag::Compound(recipe) = entries.get(at)? else {
        return None;
    };
    let Tag::List(items) = field(Some(recipe), "Items")? else {
        return None;
    };
    Some(
        items
            .iter()
            .take(PATTERN_CELLS)
            .map(|entry| match entry {
                Tag::Compound(stack) => ItemStack::from_nbt(host, stack),
                _ => None,
            })
            .collect(),
    )
}

/// The six-entry saved list, keeping the compounds of untouched slots and
/// replacing exactly the one that was stored — upstream's `recipes` list is
/// dense (`new RFCraftingRecipe[6]`), with a blank compound for an empty slot.
fn saved_recipes_tag(data: Option<&Compound>, at: usize, recipe: Compound) -> Tag {
    let existing = match field(data, KEY_SAVED_RECIPES) {
        Some(Tag::List(entries)) => entries.clone(),
        _ => Vec::new(),
    };
    let entries: Vec<Tag> = (0..SAVED_RECIPES)
        .map(|index| {
            if index == at {
                Tag::Compound(recipe.clone())
            } else {
                existing
                    .get(index)
                    .cloned()
                    .unwrap_or(Tag::Compound(Compound::new()))
            }
        })
        .collect();
    Tag::List(entries)
}

/// The engine's derived result as a stack, for the saved recipe's `Result` key
/// (upstream's ghost output writes what `testRecipe` computed from the cells).
fn pattern_result_stack(host: &dyn Host, cells: &[Option<ItemStack>]) -> Option<ItemStack> {
    let level = host.level(host.dimension())?;
    match_pattern(host, level, cells).map(|matched| matched.output)
}

/// `/rftoolsstorage recipes <pos>`: the GUI side panel's six result lines.
fn recipes_readout(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let block = block_id_at(&*host, pos);
    if !is_modular_storage(&block) {
        return format!("{block}: not a modular storage");
    }
    let Some(entity) = entity_at(&*host, pos) else {
        return format!("{block}: not a modular storage");
    };
    let data = entity.data(&*host);
    format!(
        "{block}: {}",
        saved_recipes_line(&saved_recipes(&*host, data.as_ref()))
    )
}

/// `/rftoolsstorage save <pos> <slot 1..6>`: `CraftingGrid.storeRecipe`. The
/// nine live ghost cells and their derived output are written over that slot;
/// as with every ghost-cell edit, an unlocked storage refuses.
fn save_recipe_readout(host: &mut dyn ServerHost, pos: [i32; 3], user_slot: usize) -> String {
    let block = block_id_at(&*host, pos);
    if !is_modular_storage(&block) {
        return format!("{block}: not a modular storage");
    }
    let Some(entity) = entity_at(&*host, pos) else {
        return format!("{block}: not a modular storage");
    };
    adopt_legacy_module(host, entity);
    let data = entity.data(&*host);
    let module = module_at(&*host, entity);
    if !read_storage(&*host, data.as_ref(), &[], module.as_ref()).locked {
        return format!("{block}: {}", pattern_locked_line());
    }
    let cells = saved_pattern(&*host, data.as_ref());
    if cells.iter().all(Option::is_none) {
        return format!("{block}: {}", empty_pattern_line());
    }
    let at = user_slot - 1;
    let mut slots = saved_recipes(&*host, data.as_ref());
    let result_stack = pattern_result_stack(&*host, &cells);
    let kinds: Vec<Option<Kind>> = cells
        .iter()
        .map(|cell| cell.as_ref().map(|stack| kind_of(&*host, stack)))
        .collect();
    let result = result_stack
        .as_ref()
        .map(|stack| (kind_of(&*host, stack), stack.count()));
    let answer = stored_recipe_line(
        user_slot,
        &kinds,
        result.as_ref().map(|(kind, count)| (kind, *count)),
    );
    if !store_recipe(&mut slots, at, &kinds, result) {
        return format!("{block}: the recipe list has slots 1 to {SAVED_RECIPES}");
    }
    let mut recipe = Compound::new();
    recipe.insert("Items".into(), pattern_tag(&*host, &cells));
    recipe.insert(
        "Result".into(),
        match result_stack.as_ref().and_then(|stack| stack.to_nbt(&*host)) {
            Some(entry) => Tag::Compound(entry),
            None => Tag::Compound(Compound::new()),
        },
    );
    recipe.insert("Keep".into(), Tag::Byte(0));
    recipe.insert("Int".into(), Tag::Byte(0));
    let mut patch = Compound::new();
    patch.insert(
        KEY_SAVED_RECIPES.into(),
        saved_recipes_tag(data.as_ref(), at, recipe),
    );
    let _ = entity.merge_data(host, patch);
    format!("{block}: {answer}")
}

/// `/rftoolsstorage load <pos> <slot 1..6>`: `CraftingGrid.selectRecipe`. The
/// saved nine cells and result are copied back into the live pattern; a slot
/// that holds no recipe is refused and leaves the pattern as it was.
fn load_recipe_readout(host: &mut dyn ServerHost, pos: [i32; 3], user_slot: usize) -> String {
    let block = block_id_at(&*host, pos);
    if !is_modular_storage(&block) {
        return format!("{block}: not a modular storage");
    }
    let Some(entity) = entity_at(&*host, pos) else {
        return format!("{block}: not a modular storage");
    };
    adopt_legacy_module(host, entity);
    let data = entity.data(&*host);
    let module = module_at(&*host, entity);
    if !read_storage(&*host, data.as_ref(), &[], module.as_ref()).locked {
        return format!("{block}: {}", pattern_locked_line());
    }
    let at = user_slot - 1;
    let rules = saved_recipes(&*host, data.as_ref());
    let Some(cells) = select_recipe(&rules, at) else {
        return format!("{block}: {}", no_saved_recipe_line(user_slot));
    };
    let Some(stored) = saved_cells(&*host, data.as_ref(), at) else {
        return format!("{block}: {}", no_saved_recipe_line(user_slot));
    };
    let result = pattern_result(&*host, &stored);
    let answer = loaded_recipe_line(
        user_slot,
        &cells,
        result.as_ref().map(|(kind, count)| (kind, *count)),
    );
    let mut patch = Compound::new();
    patch.insert(KEY_PATTERN.into(), pattern_tag(&*host, &stored));
    let _ = entity.merge_data(host, patch);
    format!("{block}: {answer}")
}

/// The player's inventory as a craft's **first** source: upstream's
/// `new InvWrapper(player.getInventory())`. The four armour slots (36..39) and the
/// body/saddle slots are left out: its wrapper would take a player's boots off to
/// craft, which is not a behaviour to carry (notes.md, deviation 14).
fn player_source(host: &dyn Host, player: PlayerRef) -> Vec<Held> {
    let Some(slots) = player.inventory_slots(host) else {
        return Vec::new();
    };
    slots
        .into_iter()
        .filter(|(slot, _)| *slot <= 35 || *slot == 40)
        .filter(|(_, stack)| stack.count() > 0)
        .map(|(slot, stack)| Held {
            slot: usize::try_from(slot).unwrap_or(usize::MAX),
            kind: kind_of(host, &stack),
            count: stack.count(),
        })
        .collect()
}

/// The storage's hundred slots as a craft's **second** source — only ever asked of
/// a locked storage, as upstream's `GlobalStorageItemWrapper.extractItem` returns
/// nothing while unlocked.
fn storage_source(host: &dyn Host, entity: BlockEntityRef) -> Vec<Held> {
    read_slots(host, entity)
        .into_iter()
        .enumerate()
        .filter_map(|(slot, stack)| {
            let stack = stack?;
            (stack.count() > 0).then(|| Held {
                slot,
                kind: kind_of(host, &stack),
                count: stack.count(),
            })
        })
        .collect()
}

/// `/rftoolsstorage craft <pos> <1|4|8|stack>`: the GUI side panel's craft buttons
/// (`StorageCraftingTools.craftItems`). The batch is pulled out of the player's
/// inventory and then out of the storage's hundred slots (a **locked** storage
/// only), and the result — plus the recipe's remainders, one a set — goes straight
/// to the player, as `player.getInventory().add` does. A cell the sources cannot
/// fill fails the whole batch and nothing is taken, as upstream undoes its walk.
fn craft_readout(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    pos: [i32; 3],
    batch: Batch,
) -> String {
    let block = block_id_at(&*host, pos);
    if !is_modular_storage(&block) {
        return format!("{block}: not a modular storage");
    }
    let CommandSource::Player { player, .. } = source else {
        return format!(
            "{block}: a craft hands its result to the player; there is no console source"
        );
    };
    let player = *player;
    let Some(entity) = entity_at(&*host, pos) else {
        return format!("{block}: not a modular storage");
    };
    adopt_legacy_module(host, entity);
    adopt_carried(host, pos);
    let data = entity.data(&*host);
    let cells = saved_pattern(&*host, data.as_ref());
    if cells.iter().all(Option::is_none) {
        return format!("{block}: {}", empty_pattern_line());
    }
    let Some(level) = host.level(host.dimension()) else {
        return format!("{block}: {}", no_recipe_line());
    };
    let Some(matched) = match_pattern(&*host, level, &cells) else {
        return format!("{block}: {}", no_recipe_line());
    };
    let result = kind_of(&*host, &matched.output);
    let max_stack = max_stack_of(&*host, &matched.output);
    let sets = craft_sets(batch.wanted(), matched.output.count(), max_stack);
    if sets == 0 {
        return format!("{block}: {}", no_recipe_line());
    }
    let total = sets.saturating_mul(matched.output.count());
    let mut given = matched.output.clone();
    if given.set_count(total).is_err() {
        return format!("{block}: {}", no_recipe_line());
    }
    let kinds: Vec<Option<Kind>> = cells
        .iter()
        .map(|cell| cell.as_ref().map(|stack| kind_of(&*host, stack)))
        .collect();
    let needs = pattern_needs(&kinds, sets);
    let mut sources: Vec<Vec<Held>> = vec![player_source(&*host, player)];
    let module = module_at(&*host, entity);
    if read_storage(&*host, data.as_ref(), &[], module.as_ref()).locked {
        sources.push(storage_source(&*host, entity));
    }
    let draws = match craft_plan(&needs, &sources) {
        CraftPlan::Ready(draws) => draws,
        CraftPlan::Missing(shorts) => return format!("{block}: {}", missing_line(&shorts)),
    };
    let held = player.inventory_slots(&*host).unwrap_or_default();
    let stored = read_slots(&*host, entity);
    let remainders: Vec<ItemStack> = matched.remainders.iter().flatten().cloned().collect();
    let crafted = host
        .transaction(|host, tx| -> Result<(), ()> {
            for draw in &draws {
                if draw.source == 0 {
                    let slot = u32::try_from(draw.slot).map_err(|_| ())?;
                    let Some((_, stack)) = held.iter().find(|(at, _)| *at == slot) else {
                        return Err(());
                    };
                    player
                        .set_inventory_slot(host, slot, rest_of(stack, draw.count))
                        .map_err(|_| ())?;
                } else {
                    let Some(stack) = stored.get(draw.slot).and_then(Option::as_ref) else {
                        return Err(());
                    };
                    let slot = u32::try_from(draw.slot).map_err(|_| ())?;
                    entity
                        .set_item_slot(host, tx, slot, rest_of(stack, draw.count))
                        .map_err(|_| ())?;
                }
            }
            player.give_stack(host, given.clone()).map_err(|_| ())?;
            for _ in 0..sets {
                for remainder in &remainders {
                    player.give_stack(host, remainder.clone()).map_err(|_| ())?;
                }
            }
            Ok(())
        })
        .is_ok();
    if !crafted {
        return format!("{block}: {}", craft_failed_line());
    }
    let _ = entity.set_changed(host);
    format!("{block}: {}", crafted_line(total, &result))
}

/// What a slot keeps after `take` of its `stack`: the remainder, or an empty slot.
fn rest_of(stack: &ItemStack, take: u32) -> Option<ItemStack> {
    let left = stack.count().saturating_sub(take);
    if left == 0 {
        return None;
    }
    let mut rest = stack.clone();
    rest.set_count(left).ok()?;
    Some(rest)
}

/// The level that is ticking: a block entity's tick runs with its own level in
/// place, which is not necessarily the dimension a command would act in.
fn ticking_level(host: &dyn ServerHost) -> Option<LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|level| level.in_place(host))
}

/// Whether another storage scanner stands at `at` in `level`: the inject walk skips
/// it, as upstream's `findInventories` keeps no `StorageScannerTileEntity`.
fn scanner_stands(host: &dyn Host, level: LevelRef, at: [i32; 3]) -> bool {
    level.block(host, at) == Some(scanner_key())
}

/// One scanner tick (`StorageScannerTileEntity.tickServer`): [`inject_plan`] decides
/// which of the two input slots this tick drains, each attempt walks the scan in
/// scan order and pushes the stack into the inventories that take it, and every
/// attempt costs `rfPerInsert` — charged even when nothing accepted it, as upstream
/// charges. True when the tick touched the buffer or a slot.
fn tick_scanner(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let data = match &*saved {
        Tag::Compound(nbt) => Some(nbt),
        _ => None,
    };
    let stored = saved_count(data, KEY_ENERGY);
    let radius = saved_radius(data);
    let routable = saved_routable(data);
    let export = saved_export(data);
    let selected = saved_selection(data);
    let in_filled = items.get(SCANNER_IN_SLOT).is_some_and(Option::is_some);
    let auto_filled = items.get(SCANNER_AUTO_SLOT).is_some_and(Option::is_some);
    let settings = scanner_settings();
    let plan = inject_plan(stored, in_filled, auto_filled, settings.rf_per_insert);
    if plan.is_empty() {
        return false;
    }
    let Some(level) = ticking_level(&*host) else {
        return false;
    };
    // The tick walks the saved inventory list in its order and never
    // refreshes it (slice 23): upstream's `tickServer` streams `inventories`
    // as the last scan left it, removed rows included in their absence.
    let candidates = walk_candidates(host, level, pos, radius, data);
    let mut left = stored;
    for step in plan {
        let Some(cell) = items.get_mut(step.index()) else {
            continue;
        };
        let Some(stack) = cell.take() else {
            continue;
        };
        if stack.count() == 0 {
            continue;
        }
        // Upstream passes the export choice for the GUI slot only
        // (`injectStackInternal(stack, getData(…).exportC(), …)`); the
        // automation slot always walks.
        let route = match step {
            InjectSlot::In => export_route(export, selected),
            InjectSlot::Auto => ExportRoute::Walk,
        };
        *cell = inject_stack(host, level, pos, &routable, &candidates, route, stack);
        left = left.saturating_sub(settings.rf_per_insert);
    }
    if let Tag::Compound(nbt) = saved
        && let Ok(left) = i32::try_from(left)
    {
        nbt.insert(KEY_ENERGY.into(), Tag::Int(left));
    }
    true
}

/// Pushes one stack into the scanned inventories, in scan order, and answers what
/// stayed: the cell keeps the remainder, `None` when the whole stack went in.
/// Upstream's `injectStackInternal` walk — the own cell and another scanner are
/// skipped, each inventory takes what it will and the next one gets the rest — with
/// every neighbour's write in one transaction, so a refused write leaves each
/// inventory as it was and the stack whole.
///
/// `route` is the export choice's answer ([`ExportRoute`]): `Walk` is the starred
/// walk, `Only(at)` upstream's selected-container attempt, which tries that one
/// inventory and nothing else — a full or absent selected container leaves the
/// stack in the slot instead of falling through to the walk.
fn inject_stack(
    host: &mut dyn ServerHost,
    level: LevelRef,
    own: [i32; 3],
    routable: &[[i32; 3]],
    candidates: &[[i32; 3]],
    route: ExportRoute,
    stack: ItemStack,
) -> Option<ItemStack> {
    let resource = ItemResource::of(&stack);
    let total = stack.count();
    // The tick has no player: only a target's vanilla lock can refuse its walk
    // (`Driver::Automation`), and the selected-container route asks the same.
    let targets = match route {
        ExportRoute::Walk => scan_targets(
            &mut *host,
            level,
            own,
            routable,
            candidates,
            Driver::Automation,
        ),
        ExportRoute::Only(at) => {
            if injectable_at(own, at, scanner_stands(&*host, level, at))
                && level.capability(&mut *host, &ITEMS, at, None).is_some()
                && may_use_target(host, Driver::Automation, level, at)
            {
                vec![at]
            } else {
                Vec::new()
            }
        }
    };
    let outcome = host.transaction(|host, tx| -> Result<Option<ItemStack>, ()> {
        let mut moved = 0_u32;
        for at in &targets {
            if moved >= total {
                break;
            }
            let Some(handler) = level.capability(host, &ITEMS, *at, None) else {
                continue;
            };
            moved = moved.saturating_add(handler.insert_any(host, tx, &resource, total - moved));
        }
        if moved == 0 {
            // Nothing accepted it: the slot keeps the stack it holds.
            return Ok(Some(stack.clone()));
        }
        if moved >= total {
            return Ok(None);
        }
        // A partial remainder must be buildable, or the whole move is undone rather
        // than silently dropping what the inventories did take.
        resource.to_stack(total - moved).map(Some).ok_or(())
    });
    match outcome {
        Ok(rest) => rest,
        Err(()) => Some(stack),
    }
}

// --- the readout commands --------------------------------------------------

/// The `item` argument of a `/rftoolsstorage` usage, from the dispatcher's parsed
/// value.
///
/// It is a macro because `uses.json` is a source-text scan: a bare
/// `CommandArgumentValue::Item(..)` pattern is recorded as a build of the SDK's
/// *content declaration* type `Item` — a type this port never touches — and
/// `fits` then refuses every build whose `Item` differs. The scan does not
/// expand macros, so this match keeps the compatibility table true (the
/// precedent is `ports/toolbelt`, and `ports/artifacts` renamed a local `Config`
/// for the same collision).
macro_rules! item_argument {
    ($value:expr) => {
        match $value {
            Some(mod_api::CommandArgumentValue::Item(stack)) => Some(stack),
            _ => None,
        }
    };
}

/// `/rftoolsstorage info`, `lock`, `scan`, `radius`, `request`, `give` and
/// `insert` (`register_commands`).
pub(crate) fn on_register_commands(event: &mut RegisterCommandsEvent<'_>) {
    event
        .commands
        .push(Command::new("rftoolsstorage info <pos:block_pos>"));
    event
        .commands
        .push(Command::new("rftoolsstorage lock <pos:block_pos>"));
    event
        .commands
        .push(Command::new("rftoolsstorage compact <pos:block_pos>"));
    event.commands.push(Command::new(
        "rftoolsstorage scan <pos:block_pos> [query:text]",
    ));
    event.commands.push(Command::new(
        "rftoolsstorage contents <pos:block_pos> <target:block_pos>",
    ));
    event
        .commands
        .push(Command::new("rftoolsstorage contents <pos:block_pos> all"));
    event.commands.push(Command::new(
        "rftoolsstorage radius <pos:block_pos> <radius:integer>",
    ));
    event.commands.push(Command::new(
        "rftoolsstorage sort <pos:block_pos> <mode:word>",
    ));
    event.commands.push(Command::new(
        "rftoolsstorage routable <pos:block_pos> <target:block_pos> <state:word>",
    ));
    event.commands.push(Command::new(
        "rftoolsstorage export <pos:block_pos> <mode:word>",
    ));
    event.commands.push(Command::new(
        "rftoolsstorage select <pos:block_pos> <target:block_pos>",
    ));
    event.commands.push(Command::new(
        "rftoolsstorage order <pos:block_pos> <target:block_pos> <mode:word>",
    ));
    event.commands.push(Command::new(
        "rftoolsstorage request <pos:block_pos> <item:item> [count:integer]",
    ));
    event.commands.push(Command::new(
        "rftoolsstorage give <pos:block_pos> <item:item> [single:word]",
    ));
    event.commands.push(Command::new(
        "rftoolsstorage insert <pos:block_pos> <item:item> [count:integer]",
    ));
    event
        .commands
        .push(Command::new("rftoolsstorage grid <pos:block_pos>"));
    event
        .commands
        .push(Command::new("rftoolsstorage grid <pos:block_pos> clear"));
    event.commands.push(Command::new(
        "rftoolsstorage grid <pos:block_pos> <cell:integer> <item:item>",
    ));
    event.commands.push(Command::new(
        "rftoolsstorage craft <pos:block_pos> <amount:word>",
    ));
    event
        .commands
        .push(Command::new("rftoolsstorage recipes <pos:block_pos>"));
    event.commands.push(Command::new(
        "rftoolsstorage save <pos:block_pos> <slot:integer>",
    ));
    event.commands.push(Command::new(
        "rftoolsstorage load <pos:block_pos> <slot:integer>",
    ));
    event
        .commands
        .push(Command::new("rftoolsstorage tablet <pos:block_pos>"));
    // The tablet hotbar cycle (`IItemCycler.cycle`): no block position — it
    // walks the held tablet's own link list, upstream's held-item command.
    event.commands.push(Command::new("rftoolsstorage cycle"));
    event
        .commands
        .push(Command::new("rftoolsstorage cycle prev"));
    // The dump module (slice 26): the held-item trigger is its screen
    // button, the cell form its ghost stacks, the tag form its matching-tag
    // toggle — all over the held module's own state, like the cycle.
    event.commands.push(Command::new("rftoolsstorage dump"));
    event.commands.push(Command::new(
        "rftoolsstorage dump <cell:integer> <item:item>",
    ));
    event
        .commands
        .push(Command::new("rftoolsstorage dump tag <state:word>"));
}

/// The `/rftoolsstorage` commands' bodies (`run_mod_command`).
pub(crate) fn on_run_mod_command(
    host: &mut dyn ServerHost,
    event: &mut RunModCommandEvent<'_>,
) -> Flow {
    let Some(root) = event.command.literals.first() else {
        return Flow::Continue;
    };
    if root != "rftoolsstorage" {
        return Flow::Continue;
    }
    let Some(sub) = event.command.literals.get(1).cloned() else {
        return Flow::Continue;
    };
    // The cycle walks the held tablet's link list, so it takes no block
    // position and no `may_touch` gate: it is handled before the `<pos>`
    // requirement every other subcommand shares.
    if sub == "cycle" {
        let next = !event.command.literals.iter().any(|word| word == "prev");
        let line = tablet_cycle_readout(host, event.source, next);
        feedback(host, &line);
        return Flow::Cancel;
    }
    // The dump module likewise lives on the held item: its trigger, ghost
    // cells and tag switch take no block position (handled before the
    // fetch below, whose scanner gate the trigger then runs itself).
    if sub == "dump" {
        let line = if let Some(CommandArgumentValue::Integer(cell)) = event.command.argument("cell")
        {
            let Some(item) = item_argument!(event.command.argument("item")) else {
                feedback(
                    host,
                    &format!(
                        "usage: /rftoolsstorage dump <cell 1..{DUMP_CELLS}> <item> \
                         | dump tag <on|off> | dump"
                    ),
                );
                return Flow::Cancel;
            };
            let cell = usize::try_from(*cell).unwrap_or(usize::MAX);
            dump_cell_readout(host, event.source, cell, item)
        } else if event.command.literals.iter().any(|word| word == "tag") {
            match event.command.argument("state") {
                Some(CommandArgumentValue::String(state)) if state == "on" => {
                    dump_tag_readout(host, event.source, true)
                }
                Some(CommandArgumentValue::String(state)) if state == "off" => {
                    dump_tag_readout(host, event.source, false)
                }
                _ => "usage: /rftoolsstorage dump tag <on|off>".to_owned(),
            }
        } else {
            dump_trigger_readout(host, event.source)
        };
        feedback(host, &line);
        return Flow::Cancel;
    }
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        feedback(
            host,
            "usage: /rftoolsstorage info|lock|compact|scan|contents|radius|sort|routable|export|select|order|request|give|insert|grid|craft|recipes|save|load|tablet <x> <y> <z> …",
        );
        return Flow::Cancel;
    };
    let pos = *pos;
    let Some(level) = host.level(host.dimension()) else {
        return Flow::Continue;
    };
    // The readout and the lock are player commands, not administrative ones:
    // gate them like a reach, so another player's storage is not read or
    // changed from across the world.
    if !may_touch(host, event.source, level, pos) {
        feedback(
            host,
            &format!(
                "You must be an operator or within {:.0} blocks of the storage.",
                crate::runtime::INSPECT_RANGE
            ),
        );
        return Flow::Cancel;
    }
    let block = block_id_at(host, pos);
    let line = match sub.as_str() {
        "lock" => {
            // A storage with no module refuses the toggle; then nothing is
            // written (the old path wrote the empty decode back and wiped a
            // foreign container's slots).
            let toggled = mutate_checked(host, pos, None, |storage, _| {
                storage.toggle_lock().then_some(())
            })
            .is_some();
            match (toggled, read_at(host, pos)) {
                (false, Some(read)) if read.storage.tier.is_none() => {
                    format!("{block}: no module to lock")
                }
                (false, _) => format!("{block}: not a modular storage"),
                (true, Some(read)) => {
                    // An open menu's padlock reads the data slot: keep it true.
                    if let Some(entity) = entity_at(host, pos) {
                        let _ = entity.set_data_slots(host, vec![i32::from(read.storage.locked)]);
                    }
                    format!("{block}: {}", read.storage.state_word())
                }
                (true, None) => format!("{block}: not a modular storage"),
            }
        }
        "compact" => compact_readout(host, pos),
        "info" => {
            // A 0.2.2 block's module moves into the card slot on the first read,
            // so the readout and the menu agree from then on; a carried stash a
            // refused removal left behind comes back the same way.
            if let Some(entity) = entity_at(&*host, pos) {
                adopt_legacy_module(host, entity);
            }
            adopt_carried(host, pos);
            match read_at(&*host, pos) {
                Some(read) => {
                    let max_stack = read_max_stack(&*host, &read);
                    format!(
                        "{block}: {} {}",
                        read.storage.summary(max_stack),
                        read.storage.state_word()
                    )
                }
                None => format!("{block}: not a modular storage"),
            }
        }
        "scan" => {
            let query = match event.command.argument("query") {
                Some(CommandArgumentValue::String(text)) => text.as_str(),
                _ => "",
            };
            scan_readout(host, event.source, pos, query)
        }
        "contents" => {
            // The list's rows: a cell, or `all` — the list's first "All routable"
            // line, whose usage carries no `target` argument, so the absence of the
            // argument is the row. Both are free: a listing is not a request.
            match event.command.argument("target") {
                Some(CommandArgumentValue::BlockPos(target)) => {
                    contents_readout(host, event.source, pos, Some(*target))
                }
                Some(_) => {
                    feedback(
                        host,
                        "usage: /rftoolsstorage contents <x> <y> <z> <target x> <target y> <target z> | all",
                    );
                    return Flow::Cancel;
                }
                None => contents_readout(host, event.source, pos, None),
            }
        }
        "request" => {
            let Some(requested) = item_argument!(event.command.argument("item")) else {
                feedback(
                    host,
                    "usage: /rftoolsstorage request <x> <y> <z> <item> [<count>]",
                );
                return Flow::Cancel;
            };
            let explicit = match event.command.argument("count") {
                None => None,
                Some(CommandArgumentValue::Integer(count)) => match u32::try_from(*count) {
                    Ok(count) => Some(count),
                    Err(_) => {
                        feedback(host, "the count must be a whole number of 0 or more");
                        return Flow::Cancel;
                    }
                },
                Some(_) => None,
            };
            request_readout(host, event.source, pos, requested, explicit, None)
        }
        "give" => {
            let Some(requested) = item_argument!(event.command.argument("item")) else {
                feedback(
                    host,
                    "usage: /rftoolsstorage give <x> <y> <z> <item> [single]",
                );
                return Flow::Cancel;
            };
            let mode = match event.command.argument("single") {
                None => GiveAmount::Stack,
                Some(CommandArgumentValue::String(flag)) if flag == "single" => GiveAmount::Single,
                Some(_) => {
                    feedback(
                        host,
                        "usage: /rftoolsstorage give <x> <y> <z> <item> [single]",
                    );
                    return Flow::Cancel;
                }
            };
            give_readout(host, event.source, pos, requested, mode)
        }
        "insert" => {
            let Some(requested) = item_argument!(event.command.argument("item")) else {
                feedback(
                    host,
                    "usage: /rftoolsstorage insert <x> <y> <z> <item> [<count>]",
                );
                return Flow::Cancel;
            };
            let explicit = match event.command.argument("count") {
                None => None,
                Some(CommandArgumentValue::Integer(count)) => match u32::try_from(*count) {
                    Ok(count) => Some(count),
                    Err(_) => {
                        feedback(host, "the count must be a whole number of 0 or more");
                        return Flow::Cancel;
                    }
                },
                Some(_) => None,
            };
            insert_readout(host, event.source, pos, requested, explicit)
        }
        "grid" => {
            // The GUI's ghost crafting cells, as a saved pattern: `/grid <pos>`
            // reads it back, `/grid <pos> clear` empties all nine, and
            // `/grid <pos> <cell> <item>` puts one item in a cell (or takes it out
            // with `minecraft:air`).
            match event.command.argument("cell") {
                Some(CommandArgumentValue::Integer(cell)) => {
                    let Some(item) = item_argument!(event.command.argument("item")) else {
                        feedback(
                            host,
                            "usage: /rftoolsstorage grid <x> <y> <z> <cell 1..9> <item>",
                        );
                        return Flow::Cancel;
                    };
                    let filled = item.item().id(&*host) != "minecraft:air" && item.count() > 0;
                    let cell = usize::try_from(*cell)
                        .ok()
                        .filter(|cell| (1..=PATTERN_CELLS).contains(cell));
                    let Some(cell) = cell else {
                        feedback(
                            host,
                            &format!(
                                "the pattern has cells 1 to {PATTERN_CELLS} (cell 1 is the top left)"
                            ),
                        );
                        return Flow::Cancel;
                    };
                    let mut one = item.clone();
                    let _ = one.set_count(1);
                    pattern_edit(host, pos, |cells| {
                        cells[cell - 1] = filled.then_some(one);
                    })
                }
                Some(_) => {
                    feedback(host, "usage: /rftoolsstorage grid <x> <y> <z> [clear]");
                    return Flow::Cancel;
                }
                None if event.command.literals.iter().any(|word| word == "clear") => {
                    pattern_edit(host, pos, |cells| {
                        for cell in cells.iter_mut() {
                            *cell = None;
                        }
                    })
                }
                None => pattern_readout(host, pos),
            }
        }
        "craft" => {
            let Some(CommandArgumentValue::String(word)) = event.command.argument("amount") else {
                feedback(
                    host,
                    "usage: /rftoolsstorage craft <x> <y> <z> <1|4|8|stack>",
                );
                return Flow::Cancel;
            };
            let Some(batch) = Batch::from_word(word) else {
                feedback(
                    host,
                    "usage: /rftoolsstorage craft <x> <y> <z> <1|4|8|stack>",
                );
                return Flow::Cancel;
            };
            craft_readout(host, event.source, pos, batch)
        }
        "recipes" => recipes_readout(host, pos),
        "save" | "load" => {
            // The GUI's side-panel list is one-based (`recipeList` rows 1..6);
            // a double-click with no selection (-1) does nothing upstream.
            let Some(CommandArgumentValue::Integer(user_slot)) = event.command.argument("slot")
            else {
                feedback(
                    host,
                    &format!("usage: /rftoolsstorage {sub} <x> <y> <z> <slot 1..{SAVED_RECIPES}>"),
                );
                return Flow::Cancel;
            };
            let Some(user_slot) = usize::try_from(*user_slot)
                .ok()
                .filter(|slot| *slot >= 1 && *slot <= SAVED_RECIPES)
            else {
                feedback(
                    host,
                    &format!("the recipe list has slots 1 to {SAVED_RECIPES}"),
                );
                return Flow::Cancel;
            };
            if sub == "save" {
                save_recipe_readout(host, pos, user_slot)
            } else {
                load_recipe_readout(host, pos, user_slot)
            }
        }
        "tablet" => tablet_link_readout(host, event.source, pos),
        "radius" => {
            let Some(CommandArgumentValue::Integer(wanted)) = event.command.argument("radius")
            else {
                feedback(host, "usage: /rftoolsstorage radius <x> <y> <z> <radius>");
                return Flow::Cancel;
            };
            match set_radius(host, pos, *wanted) {
                Some(radius) => format!("{block}: radius {radius}"),
                None => format!("{block}: not a storage scanner"),
            }
        }
        "sort" => {
            let Some(CommandArgumentValue::String(mode)) = event.command.argument("mode") else {
                feedback(
                    host,
                    "usage: /rftoolsstorage sort <x> <y> <z> <Amount+|Amount-|Mod|Tag|Name>",
                );
                return Flow::Cancel;
            };
            sort_readout(host, pos, mode)
        }
        "routable" => {
            let Some(CommandArgumentValue::BlockPos(target)) = event.command.argument("target")
            else {
                feedback(
                    host,
                    "usage: /rftoolsstorage routable <x> <y> <z> <target x> <target y> <target z> <on|off>",
                );
                return Flow::Cancel;
            };
            let on = match event.command.argument("state") {
                Some(CommandArgumentValue::String(state)) if state == "on" => true,
                Some(CommandArgumentValue::String(state)) if state == "off" => false,
                _ => {
                    feedback(
                        host,
                        "usage: /rftoolsstorage routable <x> <y> <z> <target x> <target y> <target z> <on|off>",
                    );
                    return Flow::Cancel;
                }
            };
            routable_readout(host, event.source, pos, *target, on)
        }
        "export" => {
            let Some(CommandArgumentValue::String(mode)) = event.command.argument("mode") else {
                feedback(
                    host,
                    "usage: /rftoolsstorage export <x> <y> <z> <current|first>",
                );
                return Flow::Cancel;
            };
            export_readout(host, pos, mode)
        }
        "select" => {
            let Some(CommandArgumentValue::BlockPos(target)) = event.command.argument("target")
            else {
                feedback(
                    host,
                    "usage: /rftoolsstorage select <x> <y> <z> <target x> <target y> <target z>",
                );
                return Flow::Cancel;
            };
            select_readout(host, event.source, pos, *target)
        }
        "order" => {
            let Some(CommandArgumentValue::BlockPos(target)) = event.command.argument("target")
            else {
                feedback(
                    host,
                    "usage: /rftoolsstorage order <x> <y> <z> <target x> <target y> <target z> <up|top|down|bottom|remove>",
                );
                return Flow::Cancel;
            };
            let Some(CommandArgumentValue::String(mode)) = event.command.argument("mode") else {
                feedback(
                    host,
                    "usage: /rftoolsstorage order <x> <y> <z> <target x> <target y> <target z> <up|top|down|bottom|remove>",
                );
                return Flow::Cancel;
            };
            order_readout(host, pos, *target, mode)
        }
        _ => return Flow::Continue,
    };
    feedback(host, &line);
    Flow::Cancel
}

/// The command's answer, in the player's chat.
fn feedback(host: &mut dyn ServerHost, line: &str) {
    let _ = host.commands().feedback(Text::literal(line));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One carried slot in the shape `stash_carried` writes: vanilla's item escape
    /// plus the slot, which is what `save::encode_items` writes for `Items`.
    fn carried_entry(slot: i8, item: &str, count: i8) -> Tag {
        Tag::compound([
            ("Slot", Tag::Byte(slot)),
            ("id", Tag::String(item.into())),
            ("count", Tag::Byte(count)),
        ])
    }

    #[test]
    fn the_payload_carries_the_contents_and_never_items() {
        // The break moved 64 stone (slot 0) and the module (slot 100) aside; a
        // stray `Items` list is stripped: the engine spills a container's own
        // stacks, so a payload that carried them too would put them in the world
        // twice.
        let saved = Compound::from_iter([
            ("locked".into(), Tag::Byte(1)),
            (
                KEY_CARRIED.into(),
                Tag::List(vec![
                    carried_entry(0, "minecraft:stone", 64),
                    carried_entry(100, "rftoolsstorage:storage_module0", 1),
                ]),
            ),
            (
                "Items".into(),
                Tag::List(vec![carried_entry(0, "minecraft:stone", 64)]),
            ),
            (
                "id".into(),
                Tag::String("rftoolsstorage:storage_block_entity".into()),
            ),
        ]);
        let patch = carried_payload(&saved, BE_TYPE).expect("a carried break travels");
        let Some(Tag::Compound(payload)) = field(Some(&patch), BLOCK_ENTITY_DATA) else {
            panic!("the patch holds no {BLOCK_ENTITY_DATA}");
        };
        assert!(
            field(Some(payload), "Items").is_none(),
            "the payload carries the container's stacks, which the engine spills itself"
        );
        assert!(
            matches!(
                field(Some(payload), "id"),
                Some(Tag::String(id)) if id.to_string_lossy() == BE_TYPE
            ),
            "the payload is not tagged with the block entity type"
        );
        assert!(
            matches!(field(Some(payload), "locked"), Some(Tag::Byte(1))),
            "the lock did not travel with the contents"
        );
        let Some(Tag::List(entries)) = field(Some(payload), KEY_CARRIED) else {
            panic!("the payload lost the carried contents");
        };
        assert_eq!(entries.len(), 2, "the contents and the card slot's module");
    }

    #[test]
    fn a_broken_storages_item_does_not_carry_the_crafting_pattern() {
        // Upstream's break carries the lock and the cards (`collectImplicitComponents`),
        // never the crafting grid: the pattern is the block entity's, not the item's.
        let saved = Compound::from_iter([
            ("locked".into(), Tag::Byte(1)),
            (
                KEY_PATTERN.into(),
                Tag::List(vec![Tag::Compound(Compound::new())]),
            ),
            (
                KEY_CARRIED.into(),
                Tag::List(vec![carried_entry(0, "minecraft:stone", 64)]),
            ),
        ]);
        let patch = carried_payload(&saved, BE_TYPE).expect("a carried break travels");
        let Some(Tag::Compound(payload)) = field(Some(&patch), BLOCK_ENTITY_DATA) else {
            panic!("the patch holds no {BLOCK_ENTITY_DATA}");
        };
        assert!(
            field(Some(payload), KEY_PATTERN).is_none(),
            "the crafting pattern does not ride the block's item"
        );
        assert!(
            matches!(field(Some(payload), "locked"), Some(Tag::Byte(1))),
            "the lock still travels"
        );
        assert!(
            field(Some(payload), KEY_CARRIED).is_some(),
            "the contents still travel"
        );
    }

    #[test]
    fn a_break_that_moved_nothing_aside_carries_nothing() {
        // A creative break, a refused tool, a piston, water, an explosion: no stash,
        // so the item is plain and the contents take the vanilla spill.
        let plain = Compound::from_iter([("locked".into(), Tag::Byte(0))]);
        assert!(carried_payload(&plain, BE_TYPE).is_none());
        let emptied = Compound::from_iter([(KEY_CARRIED.into(), Tag::List(Vec::new()))]);
        assert!(carried_payload(&emptied, BE_TYPE).is_none());
    }

    #[test]
    fn the_tablet_links_patch_writes_the_list_the_reader_reads_back() {
        // The list patch: `scanner` mirrors the active cell, `scanners` is
        // the flat ordered list and `scanner_current` its index, exactly the
        // chain `tablet_state` reads back through the runtime rules.
        let cells = [[13, 102, -9], [20, 102, 30]];
        let patch = tablet_links_patch(&cells, 1);
        let Some(Tag::Compound(custom)) = field(Some(&patch), KEY_CUSTOM_DATA) else {
            panic!("the patch carries no {KEY_CUSTOM_DATA}");
        };
        let Some(Tag::Compound(rfs)) = field(Some(custom), "rftoolsstorage") else {
            panic!("the custom data carries no rftoolsstorage compound");
        };
        let Some(Tag::IntArray(flat)) = field(Some(rfs), "scanners") else {
            panic!("the links carry no scanners int array");
        };
        assert_eq!(
            crate::runtime::tablet_link_list(flat),
            cells.to_vec(),
            "the written list reads back in link order"
        );
        let Some(Tag::Int(current)) = field(Some(rfs), "scanner_current") else {
            panic!("the links carry no scanner_current int");
        };
        let Some(Tag::IntArray(active)) = field(Some(rfs), "scanner") else {
            panic!("the links carry no scanner int array");
        };
        assert_eq!(
            crate::runtime::tablet_active_link(
                &crate::runtime::tablet_link_list(flat),
                usize::try_from(*current).unwrap_or(usize::MAX),
                crate::runtime::tablet_linked_pos(active),
            ),
            Some([20, 102, 30]),
            "the written mirror and index read back as the second linked cell"
        );
    }

    #[test]
    fn the_dump_patch_writes_the_state_the_reader_reads_back() {
        // The dump patch: `dump_scanner` the linked cell, `dump_shows` the
        // 28 ghost item ids (empty string a cleared cell) and
        // `dump_matching_tag` the switch — `dump_state`'s exact inverse.
        let mut shows: Vec<Option<String>> = vec![None; DUMP_CELLS];
        shows[0] = Some("minecraft:stone".to_owned());
        shows[27] = Some("minecraft:dirt".to_owned());
        let patch = dump_patch(Some([13, 102, -9]), &shows, true);
        let Some(Tag::Compound(custom)) = field(Some(&patch), KEY_CUSTOM_DATA) else {
            panic!("the patch carries no {KEY_CUSTOM_DATA}");
        };
        let Some(Tag::Compound(rfs)) = field(Some(custom), "rftoolsstorage") else {
            panic!("the custom data carries no rftoolsstorage compound");
        };
        let Some(Tag::IntArray(linked)) = field(Some(rfs), "dump_scanner") else {
            panic!("the dump state carries no scanner int array");
        };
        assert_eq!(
            tablet_linked_pos(linked),
            Some([13, 102, -9]),
            "the written link reads back"
        );
        let Some(Tag::List(entries)) = field(Some(rfs), "dump_shows") else {
            panic!("the dump state carries no shows list");
        };
        assert_eq!(entries.len(), DUMP_CELLS, "all 28 ghost cells are saved");
        let shown = |index: usize| match entries.get(index) {
            Some(Tag::String(id)) => id.to_string_lossy().to_owned(),
            _ => panic!("ghost cell {index} is not a string"),
        };
        assert_eq!(shown(0), "minecraft:stone");
        assert_eq!(shown(1), "", "a cleared cell saves as an empty string");
        assert_eq!(shown(27), "minecraft:dirt");
        assert_eq!(
            field(Some(rfs), "dump_matching_tag"),
            Some(&Tag::Byte(1)),
            "the tag switch saves as a byte"
        );
        // An unlinked module (upstream's INVALID) writes no scanner key, so
        // the reader sees no link — but its ghosts and switch survive.
        let patch = dump_patch(None, &shows, false);
        let Some(Tag::Compound(custom)) = field(Some(&patch), KEY_CUSTOM_DATA) else {
            panic!("the patch carries no {KEY_CUSTOM_DATA}");
        };
        let Some(Tag::Compound(rfs)) = field(Some(custom), "rftoolsstorage") else {
            panic!("the custom data carries no rftoolsstorage compound");
        };
        assert_eq!(field(Some(rfs), "dump_scanner"), None);
        assert_eq!(field(Some(rfs), "dump_matching_tag"), Some(&Tag::Byte(0)));
    }

    #[test]
    fn the_scanners_owner_round_trips_as_two_longs() {
        // The placer's UUID is saved as `[hi, lo]` so the block keeps it across a
        // relaunch; a malformed or partial pair is no owner at all (the scanner is
        // then ownerless — operators only), never a wrong one.
        let uuid: u128 = 0x0123_4567_89ab_cdef_1122_3344_5566_7788;
        let saved = Compound::from_iter([(KEY_OWNER.into(), owner_tag(uuid))]);
        assert_eq!(
            owner_tag(uuid),
            Tag::LongArray(vec![0x0123_4567_89ab_cdef, 0x1122_3344_5566_7788]),
            "the written shape is the UUID as two longs"
        );
        assert_eq!(
            saved_owner(Some(&saved)),
            Some(uuid),
            "the owner reads back"
        );
        assert_eq!(saved_owner(None), None, "no compound, no owner");
        assert_eq!(
            saved_owner(Some(&Compound::new())),
            None,
            "a compound without the key is an unowned scanner"
        );
        let one_long = Compound::from_iter([(KEY_OWNER.into(), Tag::LongArray(vec![7]))]);
        assert_eq!(
            saved_owner(Some(&one_long)),
            None,
            "half a UUID is no owner"
        );
        let wrong_kind = Compound::from_iter([(KEY_OWNER.into(), Tag::Int(7))]);
        assert_eq!(saved_owner(Some(&wrong_kind)), None, "not a long array");
    }

    #[test]
    fn the_scanners_container_is_the_jars_three_slots() {
        // `StorageScannerContainer`: SLOT_IN 0, SLOT_OUT 1, SLOT_IN_AUTO 2;
        // `insertable(slot(SLOT_IN_AUTO))` and McJtyLib's extractable default true.
        let container = scanner_container();
        assert_eq!(container.slots, SCANNER_SLOTS);
        assert_eq!(container.slots, 3);
        assert_eq!(
            container.inputs,
            vec![SCANNER_AUTO_SLOT],
            "automation inserts into the auto slot only"
        );
        assert_eq!(
            container.outputs,
            vec![SCANNER_IN_SLOT, SCANNER_OUT_SLOT, SCANNER_AUTO_SLOT],
            "every slot may be pulled from"
        );
        let all = vec![SCANNER_IN_SLOT, SCANNER_OUT_SLOT, SCANNER_AUTO_SLOT];
        assert_eq!(
            container.faces,
            std::array::from_fn(|_| all.clone()),
            "every face reaches the three slots"
        );
        assert!(
            container.menu.is_none(),
            "the GUI's list is a later slice; the slots' consumer is the tick"
        );
    }

    #[test]
    fn the_routable_set_is_upstreams_list_of_int_array_compounds() {
        // `saveAdditional`: `tag.put("routable", list)` with `BlockPosTools.write(c)`
        // → one compound a cell whose `c` is `[I; x, y, z]`. `loadAdditional` reads
        // the same list; `BlockPosTools.read` returns null for an empty array, so a
        // malformed entry is dropped.
        let saved = Compound::from_iter([(
            KEY_ROUTABLE.into(),
            routable_tag(&[[8, 102, 3], [9, 102, 3]]),
        )]);
        assert_eq!(
            saved_routable(Some(&saved)),
            vec![[8, 102, 3], [9, 102, 3]],
            "the saved list is the set, in its saved order"
        );
        assert_eq!(
            routable_tag(&[[8, 102, 3]]),
            Tag::List(vec![Tag::compound([("c", Tag::IntArray(vec![8, 102, 3]))])]),
            "the written shape is upstream's `c` int-array compound"
        );
        assert!(
            saved_routable(None).is_empty(),
            "a fresh scanner has no list, and the set is empty"
        );
        assert!(
            saved_routable(Some(&Compound::new())).is_empty(),
            "a compound without the key is still the empty set"
        );
        let broken = Compound::from_iter([(
            KEY_ROUTABLE.into(),
            Tag::List(vec![
                Tag::compound([("c", Tag::IntArray(Vec::new()))]),
                Tag::compound([("c", Tag::IntArray(vec![1, 2, 3]))]),
                Tag::compound([("d", Tag::IntArray(vec![4, 5, 6]))]),
                Tag::compound([("c", Tag::IntArray(vec![1, 2, 3]))]),
            ]),
        )]);
        assert_eq!(
            saved_routable(Some(&broken)),
            vec![[1, 2, 3]],
            "an empty array, a missing `c` and a repeated cell are dropped"
        );
    }

    #[test]
    fn the_inventories_list_round_trips_in_upstreams_shape() {
        // `saveAdditional`: `tag.put("inventories", list)` in list order, and
        // `loadAdditional` reads it back in that order — the walk order the
        // ordering buttons reorder (slice 23). Unlike the routable set, an
        // absent key is `None` (no list materialised yet), and a present empty
        // list is `Some` of nothing.
        let saved = Compound::from_iter([(
            KEY_INVENTORIES.into(),
            cell_list_tag(&[[12, 102, 3], [8, 102, 3]]),
        )]);
        assert_eq!(
            saved_inventories(Some(&saved)),
            Some(vec![[12, 102, 3], [8, 102, 3]]),
            "the saved list reads back in its saved order"
        );
        assert_eq!(
            cell_list_tag(&[[12, 102, 3]]),
            Tag::List(vec![Tag::compound([(
                "c",
                Tag::IntArray(vec![12, 102, 3])
            )])]),
            "the written shape is upstream's `c` int-array compound"
        );
        assert_eq!(
            saved_inventories(None),
            None,
            "no compound, no list: the tick walks the box order"
        );
        assert_eq!(
            saved_inventories(Some(&Compound::new())),
            None,
            "a compound without the key has no list either"
        );
        let empty = Compound::from_iter([(KEY_INVENTORIES.into(), cell_list_tag(&[]))]);
        assert_eq!(
            saved_inventories(Some(&empty)),
            Some(Vec::new()),
            "a present list with every row removed is some, and empty"
        );
        let broken = Compound::from_iter([(
            KEY_INVENTORIES.into(),
            Tag::List(vec![
                Tag::compound([("c", Tag::IntArray(Vec::new()))]),
                Tag::compound([("c", Tag::IntArray(vec![1, 2, 3]))]),
                Tag::compound([("d", Tag::IntArray(vec![4, 5, 6]))]),
                Tag::compound([("c", Tag::IntArray(vec![1, 2, 3]))]),
            ]),
        )]);
        assert_eq!(
            saved_inventories(Some(&broken)),
            Some(vec![[1, 2, 3]]),
            "an empty array, a missing `c` and a repeated cell are dropped"
        );
    }

    #[test]
    fn the_export_choice_and_the_selection_round_trip_through_the_saved_compound() {
        // `StorageScannerData.exportC` is the `exportc` flag; the selection is this
        // port's own `selected` cell (upstream keeps it in a transient field, see
        // notes.md), written in the same `{c: [I; x, y, z]}` shape a star entry is.
        let mut saved = Compound::new();
        saved.insert(KEY_EXPORT.into(), Tag::Byte(1));
        saved.insert(KEY_SELECTED.into(), selection_tag([12, 102, 3]));
        assert_eq!(saved_export(Some(&saved)), ExportMode::Current);
        assert_eq!(saved_selection(Some(&saved)), Some([12, 102, 3]));
        assert_eq!(
            selection_tag([12, 102, 3]),
            Tag::compound([("c", Tag::IntArray(vec![12, 102, 3]))]),
            "the selection is the same int-array compound a star entry is"
        );

        let mut first = Compound::new();
        first.insert(KEY_EXPORT.into(), Tag::Byte(0));
        assert_eq!(saved_export(Some(&first)), ExportMode::First);
        assert_eq!(
            saved_export(None),
            ExportMode::First,
            "a scanner that was never given the flag is the default"
        );
        assert_eq!(
            saved_export(Some(&Compound::new())),
            ExportMode::First,
            "a compound without the key is the default"
        );
        assert_eq!(saved_selection(None), None);
        assert_eq!(saved_selection(Some(&Compound::new())), None);

        let broken = Compound::from_iter([(
            KEY_SELECTED.into(),
            Tag::compound([("c", Tag::IntArray(vec![1, 2]))]),
        )]);
        assert_eq!(
            saved_selection(Some(&broken)),
            None,
            "an unreadable cell is dropped, as BlockPosTools.read drops it"
        );
        let not_a_cell = Compound::from_iter([(KEY_SELECTED.into(), Tag::IntArray(vec![1, 2, 3]))]);
        assert_eq!(
            saved_selection(Some(&not_a_cell)),
            None,
            "the selection is a compound, not a bare array"
        );
    }

    #[test]
    fn the_readout_says_what_the_player_must_do_first() {
        let mut storage = Storage::with_tier(0);
        assert_eq!(
            readout(&storage, 64),
            "Modular Storage: unlocked — press the padlock to lock"
        );
        assert!(storage.toggle_lock());
        assert_eq!(readout(&storage, 64), "Modular Storage: 0/6400 empty");
        storage.insert(
            &Kind {
                key: "minecraft:stone".to_owned(),
                label: "minecraft:stone".to_owned(),
            },
            64,
            64,
        );
        assert_eq!(
            readout(&storage, 64),
            "Modular Storage: 64/6400 minecraft:stone"
        );
        assert_eq!(
            readout(&Storage::empty(), 64),
            "Modular Storage: no storage module"
        );
    }
}
