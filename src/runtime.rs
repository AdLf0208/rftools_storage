// RFTools Storage for Horizon — the modular storage engine (pure).
//
// Ported from RFToolsStorage 1.21-6.0.5 (`McJtyMods/RFToolsStorage`, MIT),
// Minecraft Java 1.21.1 NeoForge. The upstream source was read for behaviour
// only; this is a clean-room Rust rewrite.
//
// Slice 1: `rftoolsstorage:modular_storage` with a tier-1 storage module.
// Upstream's capacity is `StorageModuleItem.MAXSIZE` slots (100 for
// `storage_module0`), each holding one item kind up to
// `GlobalStorageItemWrapper.getSlotLimit()` = 64 (and never more than the
// item's own stack size). The block stores nothing until a module is in its
// slot *and* it is locked: `insertItem`/`extractItem` both start with
// `if (!isLocked())` and the module slot's `mayPlace` is `if (isLocked())`.
//
// The block entity's container slots are the storage (the pin saves a mod
// block entity's `Items` with its chunk), so the glue keeps the `ItemStack`s
// and this module keeps the rules: how many fit, in which slot, in which
// order, and what the readout says.

/// The block this slice implements.
pub const MODULAR_STORAGE: &str = "rftoolsstorage:modular_storage";

/// `StorageModuleItem.MAXSIZE`: the slots each tier's module gives
/// (`{100, 200, 300, 500, 0, 0, -1}`; the unused and remote entries are not
/// carried).
pub const TIER_SLOTS: [u32; 4] = [100, 200, 300, 500];

/// `GlobalStorageItemWrapper.getSlotLimit()`: the most one slot holds, before
/// the item's own stack size caps it (`getStackLimit`).
pub const SLOT_LIMIT: u32 = 64;

/// Whether `block` is the block this slice implements.
#[must_use]
pub fn is_modular_storage(block: &str) -> bool {
    block == MODULAR_STORAGE
}

/// The tier a storage module item installs, from its id
/// (`rftoolsstorage:storage_module0` is tier 1 → index 0).
#[must_use]
pub fn module_tier(item: &str) -> Option<u8> {
    match item.strip_prefix("rftoolsstorage:storage_module")? {
        "0" => Some(0),
        "1" => Some(1),
        "2" => Some(2),
        "3" => Some(3),
        _ => None,
    }
}

/// The id of a tier's storage module item (`StorageModuleItem`'s registry
/// names). A block that recorded its tier before the card slot held the item
/// (`notes.md`, slice 3) gets this item written into the slot.
#[must_use]
pub fn module_id(tier: u8) -> String {
    format!("rftoolsstorage:storage_module{tier}")
}

/// Whether a menu **storage slot** holding `stored` takes a stack of `incoming`:
/// upstream's `Slot.mayPlace` on a storage slot, which is
/// `if (!isLocked()) return false;` and then
/// `getItemHandler().isItemValid(slot, stack)` — a slot is empty or already
/// holds that kind (`ItemStack.isSameItemSameComponents`).
#[must_use]
pub fn slot_accepts(locked: bool, stored: Option<&str>, incoming: &str) -> bool {
    locked && stored.is_none_or(|held| held == incoming)
}

/// Whether the menu's **card slot** takes `item`: upstream's `mayPlace` on
/// `ModularStorageContainer.SLOT_STORAGE_MODULE` — a storage module while the
/// block is unlocked, which `!= occupied` covers because a locked storage keeps
/// its module — and, once it holds one, anything: the engine consults the card
/// slot's answer while it plans a click on **another** slot, and a refusal there
/// blocks that click (`notes.md`, "the card slot's answer must not block another
/// slot"). The modules are `stacksTo(1)`, so the engine's cap keeps a second one
/// out.
#[must_use]
pub fn card_accepts(occupied: bool, item: &str) -> bool {
    occupied || module_tier(item).is_some()
}

/// How many items a store of `slots` slots holds when each holds a stack of
/// `max_stack` (`min(64, the item's stack size)`, upstream's `getStackLimit`).
#[must_use]
pub fn capacity(slots: usize, max_stack: u32) -> u32 {
    let per_slot = max_stack.clamp(1, SLOT_LIMIT);
    u32::try_from(slots)
        .unwrap_or(u32::MAX)
        .saturating_mul(per_slot)
}

/// An item kind: `key` is its identity (item id, damage and components, as the
/// glue builds it — upstream's `ItemStack.isSameItemSameComponents`), `label`
/// the item id a readout shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kind {
    pub key: String,
    pub label: String,
}

/// One slot's contents: which kind, and how many.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    pub kind: Kind,
    pub count: u32,
}

/// A stack taken out of the store, by slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taken {
    pub slot: usize,
    pub kind: Kind,
    pub count: u32,
}

/// The modular storage's rules and contents. `slots` is empty while no module
/// is installed (capacity 0).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Storage {
    pub slots: Vec<Option<Slot>>,
    pub tier: Option<u8>,
    pub locked: bool,
}

impl Storage {
    /// A storage with no module: it holds nothing.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// A storage with `tier`'s module installed and no contents.
    #[must_use]
    pub fn with_tier(tier: u8) -> Self {
        Self {
            slots: vec![None; slots_of(tier)],
            tier: Some(tier),
            locked: false,
        }
    }

    /// A storage as its block holds it: `tier`'s module in the card slot or `None`,
    /// the lock, and the block's own `slots` (contents, module or not).
    #[must_use]
    pub fn from_block(tier: Option<u8>, locked: bool, slots: Vec<Option<Slot>>) -> Self {
        Self {
            slots,
            tier,
            locked,
        }
    }

    /// Installs a module: only while unlocked, and a module already in place is
    /// not replaced. Resizes to the new tier, keeping what fits
    /// (`StorageEntry.resize`: a smaller module may lose the tail).
    pub fn install(&mut self, tier: u8) -> bool {
        if self.locked || self.tier.is_some() {
            return false;
        }
        self.slots.resize(slots_of(tier), None);
        self.tier = Some(tier);
        true
    }

    /// The module came out of the card slot: the block keeps its contents
    /// (upstream's world-level entry, `notes.md` deviation 1), so the storage
    /// shows and accepts nothing until a module is back, and then finds them. The
    /// view drops the lock with it — a storage with no module has nothing to guard,
    /// and the pin's menu rules only gate placement (no `may_pickup`), so a lock
    /// the view kept would leave no way to put the module back. The block's own
    /// byte stays where it is and the lock returns with the module.
    pub fn detach_module(&mut self) -> Option<u8> {
        let tier = self.tier.take()?;
        self.locked = false;
        Some(tier)
    }

    /// Flips the lock. Needs a module; false when there is none.
    pub fn toggle_lock(&mut self) -> bool {
        if self.tier.is_none() {
            return false;
        }
        self.locked = !self.locked;
        true
    }

    /// Whether the store takes and gives items: a module is in and the block is
    /// locked.
    #[must_use]
    pub fn accepts(&self) -> bool {
        self.locked && self.tier.is_some()
    }

    /// The slot count the module gives: none without a module, whatever the
    /// block's slots still hold.
    #[must_use]
    pub fn slot_count(&self) -> usize {
        if self.tier.is_some() {
            self.slots.len()
        } else {
            0
        }
    }

    /// How many items are stored, all kinds together: none without a module (the
    /// block keeps them, the storage does not show them).
    #[must_use]
    pub fn total(&self) -> u32 {
        if self.tier.is_none() {
            return 0;
        }
        self.slots
            .iter()
            .flatten()
            .fold(0, |sum, slot| sum.saturating_add(slot.count))
    }

    /// How many slots hold something (upstream's `getNumStacks`, the module
    /// tooltip's "Contents: n/m"); none without a module.
    #[must_use]
    pub fn stacks_used(&self) -> u32 {
        if self.tier.is_none() {
            return 0;
        }
        u32::try_from(self.slots.iter().flatten().count()).unwrap_or(u32::MAX)
    }

    /// The first stored kind, in slot order; none without a module.
    #[must_use]
    pub fn first_kind(&self) -> Option<&Kind> {
        // No module, no visible contents.
        self.tier?;
        self.slots.iter().flatten().next().map(|slot| &slot.kind)
    }

    /// How many items the store holds when full, for an item of `max_stack`; 0
    /// without a module.
    #[must_use]
    pub fn capacity(&self, max_stack: u32) -> u32 {
        if self.tier.is_none() {
            return 0;
        }
        capacity(self.slots.len(), max_stack)
    }

    /// Inserts up to `count` of `kind`, one slot at a time in slot order (what
    /// `ItemHandlerHelper.insertItem` walks): a slot holding another kind is
    /// skipped, a slot holding this kind is topped up, an empty one filled.
    /// Returns how many were taken; the rest stays with the caller.
    pub fn insert(&mut self, kind: &Kind, count: u32, max_stack: u32) -> u32 {
        if !self.accepts() || count == 0 {
            return 0;
        }
        let per_slot = max_stack.clamp(1, SLOT_LIMIT);
        let mut left = count;
        for slot in &mut self.slots {
            if left == 0 {
                break;
            }
            match slot {
                Some(held) if held.kind.key == kind.key => {
                    let room = per_slot.saturating_sub(held.count);
                    let take = room.min(left);
                    held.count += take;
                    left -= take;
                }
                Some(_) => {}
                None => {
                    let take = per_slot.min(left);
                    *slot = Some(Slot {
                        kind: kind.clone(),
                        count: take,
                    });
                    left -= take;
                }
            }
        }
        count - left
    }

    /// `ModularStorageTileEntity.compact()`: locked only; lift every non-empty
    /// stack out in slot order, clear the slots, then re-insert each lifted
    /// stack in lift order (`ItemHandlerHelper.insertItem`'s first-fit walk,
    /// discarding any remainder). `limits[i]` is slot `i`'s stack cap (its
    /// item's own size); a missing entry reads as [`SLOT_LIMIT`].
    pub fn compact(&mut self, limits: &[u32]) -> CompactPress {
        if self.tier.is_none() {
            return CompactPress::NoModule;
        }
        if !self.locked {
            return CompactPress::Unlocked;
        }
        // Lift every non-empty stack out in slot order, clearing its slot as
        // it goes (upstream's first loop), then re-insert each in lift order.
        let mut lifted: Vec<(Kind, u32, u32)> = Vec::new();
        for (index, slot) in self.slots.iter_mut().enumerate() {
            if let Some(held) = slot.take()
                && held.count > 0
            {
                let limit = limits.get(index).copied().unwrap_or(SLOT_LIMIT);
                lifted.push((held.kind, held.count, limit));
            }
        }
        for (kind, count, limit) in lifted {
            // The remainder is discarded, as compact() discards
            // insertItem's return; stacks that came out of capped slots
            // always fit back, so it stays empty in practice.
            let _ = self.insert(&kind, count, limit);
        }
        CompactPress::Compacted
    }

    /// Takes up to `max_stack` (never more than 64) out of the first stored
    /// slot, in slot order.
    pub fn extract_first(&mut self, max_stack: u32) -> Option<Taken> {
        if !self.accepts() {
            return None;
        }
        let per_slot = max_stack.clamp(1, SLOT_LIMIT);
        let index = self.slots.iter().position(Option::is_some)?;
        let slot = self.slots[index].take()?;
        let take = slot.count.min(per_slot);
        if slot.count > take {
            self.slots[index] = Some(Slot {
                count: slot.count - take,
                ..slot.clone()
            });
        }
        Some(Taken {
            slot: index,
            kind: slot.kind,
            count: take,
        })
    }

    /// Whether the store refuses every further item of `kind` (full for it):
    /// every slot is full, or holds another kind. Without a module it refuses
    /// everything.
    #[must_use]
    pub fn is_full_for(&self, kind: &Kind, max_stack: u32) -> bool {
        if self.tier.is_none() || self.slots.is_empty() {
            return true;
        }
        let per_slot = max_stack.clamp(1, SLOT_LIMIT);
        !self.slots.iter().any(|slot| match slot {
            None => true,
            Some(held) => held.kind.key == kind.key && held.count < per_slot,
        })
    }

    /// The state word the readout and `/rftoolsstorage info` print.
    #[must_use]
    pub fn state_word(&self) -> &'static str {
        if self.tier.is_none() {
            "no module"
        } else if self.locked {
            "locked"
        } else {
            "unlocked"
        }
    }

    /// `"<stored>/<capacity> <item>"`, or `"0/<capacity> empty"`; a storage with
    /// no module reads `"0/0 empty"` whatever its block holds.
    #[must_use]
    pub fn summary(&self, max_stack: u32) -> String {
        if self.tier.is_none() {
            return "0/0 empty".to_owned();
        }
        let capacity = self.capacity(max_stack);
        match self.first_kind() {
            Some(kind) => format!("{}/{} {}", self.total(), capacity, kind.label),
            None => format!("0/{capacity} empty"),
        }
    }
}

/// `TIER_SLOTS[tier]` as a slot count; 0 for a tier that is not carried.
fn slots_of(tier: u8) -> usize {
    TIER_SLOTS
        .get(usize::from(tier))
        .map_or(0, |n| usize::try_from(*n).unwrap_or(0))
}

/// What a compact press answers (`ModularStorageTileEntity.compact()`):
/// upstream silently returns while unlocked; the command surface names the
/// refusal instead, and a module-less storage has nothing to compact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompactPress {
    /// The stacks were lifted, cleared and re-inserted.
    Compacted,
    /// A module is in but the block is not locked: nothing changed.
    Unlocked,
    /// No storage module: the slots are hidden and nothing changed.
    NoModule,
}

/// The padlock button's line, and compact's: compacted, or the refusal's reason.
#[must_use]
pub fn compact_line(press: CompactPress) -> &'static str {
    match press {
        CompactPress::Compacted => "compacted",
        CompactPress::Unlocked => "lock the storage to compact",
        CompactPress::NoModule => "no module to compact",
    }
}

/// What the padlock button answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockPress {
    /// No storage module: there is nothing to lock (upstream's `isLocked()` only
    /// means something with a module in the card slot).
    NoModule,
    /// It now stores nothing until it is unlocked again.
    Locked,
    /// It now stores and gives items.
    Unlocked,
}

/// The padlock's whole rule: flip the lock of a storage that has a module, and
/// say what happened.
pub fn lock_press(storage: &mut Storage) -> LockPress {
    if !storage.toggle_lock() {
        return LockPress::NoModule;
    }
    if storage.locked {
        LockPress::Locked
    } else {
        LockPress::Unlocked
    }
}

/// Whether a carried entry names a slot the block has: one of its `storage`
/// slots, or the card slot at `card`. Anything else (a slot past the container,
/// a doctored one) is dropped when the contents come back.
#[must_use]
pub fn carried_slot_in(storage: usize, card: usize, slot: u32) -> bool {
    let slot = usize::try_from(slot).unwrap_or(usize::MAX);
    slot < storage || slot == card
}

/// How many of a carried slot's items a placed block keeps: at most the item's
/// own stack size, never past [`SLOT_LIMIT`]. A `/give`n item may name any count
/// in any slot, and a block must never hold more than its container can.
#[must_use]
pub fn restored_count(count: u32, max_stack: u32) -> u32 {
    count.min(max_stack.clamp(1, SLOT_LIMIT))
}

/// How far a player without operator permission may be from a storage to read
/// or lock it.
pub const INSPECT_RANGE: f64 = 8.0;

/// `Commands.LEVEL_ADMINS`: the permission level that bypasses the reach check.
pub const LEVEL_ADMINS: u8 = 2;

/// Whether a caller may read or lock a storage: an operator, or a player in the
/// same level within [`INSPECT_RANGE`] of the block.
pub fn may_inspect(op: bool, same_level: bool, distance: f64) -> bool {
    op || (same_level && distance <= INSPECT_RANGE)
}

/// Whether a caller may drive the **scanner** at a position: an operator, or the
/// player who **placed** it, in its level. A scanner whose owner is not recorded —
/// placed by `setblock`, a piston or a dispenser, or placed before 0.2.16 recorded
/// owners — is **denied to every non-operator**: with no recorded authority, the
/// reach rule alone would let whoever walks up to an unowned machine drive its
/// 20-block box (the review's ownerless-scanner finding), so none may.
///
/// Upstream has no owner field: it leaves "may this player use this machine" to
/// claim mods (`scannerNoRestrictions`, slice 5's `blocked(no permission query)`).
/// With no claim query at the pin, the placer's identity is the only recorded
/// authority a block can carry, and a scanner reaches up to 20 blocks in every
/// direction — further than its driver can walk, which is the finding's route.
#[must_use]
pub fn scanner_open(
    op: bool,
    owner: Option<u128>,
    caller: Option<u128>,
    same_level: bool,
    _distance: f64,
) -> bool {
    match owner {
        Some(owner) => op || (same_level && caller == Some(owner)),
        None => op,
    }
}

/// How close a non-operator caller must stand to a scanned cell for the walks
/// to use it: the same reach the port already asks for a block readout
/// ([`INSPECT_RANGE`]). `Player.mayUseItemAt` alone is not a target
/// authorization — measured at pin `11cd443` it answers `mayBuild ||
/// can_place_on`, with no distance and no container test — so without this
/// range any builder could drain any unlocked chest in the scanner's box from
/// across the level. Operators are exempt (the review's interim rule until the
/// SDK grows a real permission query).
pub const TARGET_RANGE: f64 = INSPECT_RANGE;

/// Whether the walks may use the container at a scanned cell: the caller must be
/// allowed to **act** there (`Player.mayUseItemAt`, the engine's own use rule),
/// must be **authorized for that target** ([`TARGET_RANGE`] or operator level —
/// see [`target_open`]'s range note), and the container must carry no vanilla
/// **lock** (`LockCode`: a container that only opens for a matching item in
/// hand, `BaseContainerBlockEntity.canOpen`). The scanner can present no key,
/// so a locked container is closed to it — the one per-container authorization
/// vanilla has (a chest has no owner to compare).
///
/// `may_act` is the caller's answer for that cell and `authorized` its range
/// answer; the block's own tick has no player and passes `true` for both, so
/// only a lock can refuse it.
#[must_use]
pub fn target_open(may_act: bool, locked: bool, authorized: bool) -> bool {
    may_act && authorized && !locked
}

// --- the storage scanner (slice 5) ----------------------------------------

/// The block the scanner slice implements: `rftoolsstorage:storage_scanner`.
pub const STORAGE_SCANNER: &str = "rftoolsstorage:storage_scanner";

/// Whether `block` is the storage scanner.
#[must_use]
pub fn is_storage_scanner(block: &str) -> bool {
    block == STORAGE_SCANNER
}

/// `StorageScannerConfiguration.MAXENERGY`: how much FE a scanner holds.
pub const SCANNER_MAX_ENERGY: u32 = 50_000;

/// `StorageScannerConfiguration.RECEIVEPERTICK`: the most one fill moves.
pub const SCANNER_RECEIVE_PER_TICK: u32 = 500;

/// `StorageScannerConfiguration.rfPerRequest`: what one readout of what the
/// scanned inventories hold costs (upstream charges it per item request; the
/// port's readout is the request's price, `notes.md`).
pub const SCANNER_RF_PER_REQUEST: u32 = 100;

/// `StorageScannerConfiguration.rfPerInsert`: upstream's price for pushing one
/// stack into a scanned inventory (carried for the automation slice).
pub const SCANNER_RF_PER_INSERT: u32 = 20;

/// The scanner's server options this port acts on: the keys of upstream's
/// `[storagescanner]` section that have a carried consumer, kept as the pin's
/// `ConfigKind::Server` file `rftoolsstorage-server.toml` (see `support`).
/// The rest of upstream's section is `blocked(<symbol>)` per key in `notes.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScannerConfig {
    /// `rfPerRequest`: what one readout, give or whole-stack request costs;
    /// an explicit request count costs a tenth of it.
    pub rf_per_request: u32,
    /// `rfPerInsert`: what one inject attempt or screen insert costs.
    pub rf_per_insert: u32,
    /// `requestStraightToInventory`: a request goes straight into the
    /// player's inventory (upstream's default) instead of the out slot.
    pub request_straight_to_inventory: bool,
}

impl ScannerConfig {
    /// Upstream's defaults, the ones the constants above name.
    pub const DEFAULT: Self = Self {
        rf_per_request: SCANNER_RF_PER_REQUEST,
        rf_per_insert: SCANNER_RF_PER_INSERT,
        request_straight_to_inventory: true,
    };
}

impl Default for ScannerConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The default text registered for `rftoolsstorage-server.toml`: upstream's
/// section and the three carried keys at their defaults. Only this port's
/// acting subset is written; a key the file omits keeps its default.
#[must_use]
pub fn scanner_config_text(config: ScannerConfig) -> String {
    format!(
        "# RFTools Storage server settings, carried from upstream's [storagescanner] section.\n\
         # Only the keys this port acts on are here; notes.md records the rest as blocked.\n\
         [storagescanner]\n\
         rfPerRequest = {}\n\
         rfPerInsert = {}\n\
         requestStraightToInventory = {}\n",
        config.rf_per_request, config.rf_per_insert, config.request_straight_to_inventory
    )
}

/// Parses a config file's text: `key = value` lines under `[storagescanner]`,
/// `#` comments, upstream's ranges (an int is clamped to `0..=i32::MAX`).
/// Unknown keys, other sections and malformed values keep the defaults, as a
/// hand-edited file should degrade.
#[must_use]
pub fn parse_scanner_config(text: &str) -> ScannerConfig {
    let mut config = ScannerConfig::DEFAULT;
    let mut section = "";
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if let Some(name) = line
            .strip_prefix('[')
            .and_then(|line| line.strip_suffix(']'))
        {
            section = name.trim();
            continue;
        }
        if section != "storagescanner" {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match key.trim() {
            "rfPerRequest" => {
                if let Some(parsed) = config_int(value) {
                    config.rf_per_request = parsed;
                }
            }
            "rfPerInsert" => {
                if let Some(parsed) = config_int(value) {
                    config.rf_per_insert = parsed;
                }
            }
            "requestStraightToInventory" => {
                if let Some(parsed) = config_bool(value) {
                    config.request_straight_to_inventory = parsed;
                }
            }
            _ => {}
        }
    }
    config
}

/// A config int inside upstream's `defineInRange(0, i32::MAX)`.
fn config_int(value: &str) -> Option<u32> {
    let parsed: i64 = value.trim().parse().ok()?;
    Some(u32::try_from(parsed.clamp(0, i64::from(i32::MAX))).unwrap_or(0))
}

/// A config boolean, exactly `true` or `false`.
fn config_bool(value: &str) -> Option<bool> {
    match value.trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// `StorageScannerData.DEFAULT.radius`: one, a 3 x 3 x 3 box around the block.
pub const SCANNER_DEFAULT_RADIUS: i32 = 1;

/// `GuiStorageScanner`'s radius slider: `.realMinimum(RFToolsStorage.setup.xnet ?
/// 0 : 1)`, `.realMaximum(20)` — 1 is the minimum without XNet.
pub const SCANNER_MIN_RADIUS: i32 = 1;

/// The GUI slider's upper end, and the radius a saved value is clamped to.
pub const SCANNER_MAX_RADIUS: i32 = 20;

/// A radius saved in the block's compound, clamped to the GUI's slider; a block
/// with no saved radius scans at [`SCANNER_DEFAULT_RADIUS`], as upstream's
/// attachment's default does.
#[must_use]
pub fn scanner_radius(saved: Option<i32>) -> i32 {
    saved.map_or(SCANNER_DEFAULT_RADIUS, clamp_radius)
}

/// `radius` inside the GUI's slider range.
#[must_use]
pub fn clamp_radius(radius: i32) -> i32 {
    radius.clamp(SCANNER_MIN_RADIUS, SCANNER_MAX_RADIUS)
}

/// Every block position in the scanner's box: `centre - radius ..= centre +
/// radius` on each axis, upstream's `inRange` (`findInventories`' three nested
/// loops). It is a cube, not a sphere.
#[must_use]
pub fn scan_positions(centre: [i32; 3], radius: i32) -> Vec<[i32; 3]> {
    let radius = radius.max(0);
    let side = usize::try_from(radius.saturating_mul(2).saturating_add(1)).unwrap_or(0);
    let mut positions = Vec::with_capacity(side.saturating_pow(3));
    for x in centre[0].saturating_sub(radius)..=centre[0].saturating_add(radius) {
        for y in centre[1].saturating_sub(radius)..=centre[1].saturating_add(radius) {
            for z in centre[2].saturating_sub(radius)..=centre[2].saturating_add(radius) {
                positions.push([x, y, z]);
            }
        }
    }
    positions
}

/// What a scan costs off `stored` at `price`: the buffer after it, or none
/// when it cannot pay.
#[must_use]
pub fn spend_power(stored: u32, price: u32) -> Option<u32> {
    stored.checked_sub(price)
}

/// One kind the scan found, with the count of it in every inventory together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The item id (`minecraft:stone`).
    pub item: String,
    /// How many of it the scanned inventories hold.
    pub count: u32,
}

/// Merges the kinds an inventory walk found into one entry a kind, in the order
/// the walk first met them — the base the stable amount sort keeps for equal
/// counts (`GuiStorageScanner.updateContentsList`).
#[must_use]
pub fn merge_counts(entries: &[(String, u32)]) -> Vec<Found> {
    let mut found: Vec<Found> = Vec::new();
    for (item, count) in entries {
        if *count == 0 {
            continue;
        }
        if let Some(entry) = found.iter_mut().find(|entry| entry.item == *item) {
            entry.count = entry.count.saturating_add(*count);
        } else {
            found.push(Found {
                item: item.clone(),
                count: *count,
            });
        }
    }
    found
}

/// The kinds a scan or a list row shows, in the readout's voice: one
/// `item count` an entry, comma separated, or `empty` when nothing matched.
#[must_use]
pub fn found_list(found: &[Found]) -> String {
    if found.is_empty() {
        "empty".to_owned()
    } else {
        found
            .iter()
            .map(|entry| format!("{} {}", entry.item, entry.count))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// The scan's answer after a paid scan: what the inventories hold, then the
/// buffer left.
#[must_use]
pub fn scan_line(after: u32, found: &[Found]) -> String {
    let items = found_list(found);
    format!("{items} ({after}/{SCANNER_MAX_ENERGY} FE)")
}

/// The scan's answer when the buffer cannot pay for it.
#[must_use]
pub fn no_power_line(stored: u32) -> String {
    format!("no power ({stored}/{SCANNER_MAX_ENERGY} FE)")
}

// --- the scan's search filter (slice 10) ------------------------------------

/// Whether one kind passes the GUI list's search (`StorageScannerTileEntity
/// .getMatcher` / `makeSearchPredicate`): the search is split on whitespace and
/// **every** word must match (upstream ANDs the predicates); a word that starts
/// with `@` is the rest of it matched against the item's namespace by prefix
/// (upstream's `startsWith`), any other word is a case-insensitive contains on
/// the item's name. An empty search matches every kind (`getMatcher`'s
/// `s -> true`).
#[must_use]
pub fn matches_search(search: &str, namespace: &str, name: &str) -> bool {
    let namespace = namespace.to_lowercase();
    let name = name.to_lowercase();
    search.split_whitespace().all(|word| {
        let word = word.to_lowercase();
        match word.strip_prefix('@') {
            Some(modid) => namespace.starts_with(modid),
            None => name.contains(&word),
        }
    })
}

/// The namespace a search's `@modid` word is tested against: the part of an item
/// id before its `:`, `minecraft` for an id with no namespace.
#[must_use]
pub fn search_namespace(id: &str) -> &str {
    id.split_once(':')
        .map_or("minecraft", |(namespace, _)| namespace)
}

/// The name a plain search word is tested against: the item id's path with its
/// underscores as spaces (`minecraft:oak_log` -> `oak log`). Upstream tests
/// `ItemStack.getHoverName()`, which the SDK answers only on the client, so the
/// id path is the server-side reading of the name (`notes.md`, slice 10's
/// deviation 1).
#[must_use]
pub fn search_name(id: &str) -> String {
    id.split_once(':')
        .map_or(id, |(_, path)| path)
        .replace('_', " ")
}

// --- the scan list's sort choice (slice 11) --------------------------------

/// Upstream's `SortingMode`: the scanner GUI list's five orders. `Name` is the
/// default (`StorageScannerData.DEFAULT.sortingMode`), which is the order every
/// slice before this one printed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortingMode {
    /// `AMOUNT_ASCENDING` — the GUI's "Amount+".
    AmountAscending,
    /// `AMOUNT_DESCENDING` — the GUI's "Amount-".
    AmountDescending,
    /// `MOD` — the GUI's "Mod".
    Mod,
    /// `TAG` — the GUI's "Tag", by each kind's largest tag
    /// ([`sort_found_by_tag`]; the glue answers the tags part).
    Tag,
    /// `NAME` — the GUI's "Name", the default.
    Name,
}

impl SortingMode {
    /// The GUI choice's label (`SortingMode.description`), which `sort` takes.
    #[must_use]
    pub fn description(self) -> &'static str {
        match self {
            Self::AmountAscending => "Amount+",
            Self::AmountDescending => "Amount-",
            Self::Mod => "Mod",
            Self::Tag => "Tag",
            Self::Name => "Name",
        }
    }

    /// `StringRepresentable.getSerializedName()`: the value the saved compound
    /// holds under `sortMode`, the key upstream's `Value.createEnum` uses.
    #[must_use]
    pub fn serialized_name(self) -> &'static str {
        match self {
            Self::AmountAscending => "AMOUNT_ASCENDING",
            Self::AmountDescending => "AMOUNT_DESCENDING",
            Self::Mod => "MOD",
            Self::Tag => "TAG",
            Self::Name => "NAME",
        }
    }

    /// `SortingMode.byDescription`: the GUI's label back to the mode, matched
    /// exactly as the choice is written (`s.equals(mode.description)`).
    #[must_use]
    pub fn from_description(text: &str) -> Option<Self> {
        [
            Self::AmountAscending,
            Self::AmountDescending,
            Self::Mod,
            Self::Tag,
            Self::Name,
        ]
        .into_iter()
        .find(|mode| mode.description() == text)
    }

    /// A saved serialized name back to the mode. A missing or unknown value is
    /// the default (`StorageScannerData.DEFAULT.sortingMode` is `NAME`).
    #[must_use]
    pub fn from_saved(saved: Option<&str>) -> Self {
        saved.and_then(Self::from_serialized).unwrap_or(Self::Name)
    }

    /// A serialized name back to the mode, all five GUI choices.
    fn from_serialized(name: &str) -> Option<Self> {
        [
            Self::AmountAscending,
            Self::AmountDescending,
            Self::Mod,
            Self::Tag,
            Self::Name,
        ]
        .into_iter()
        .find(|mode| mode.serialized_name() == name)
    }
}

/// Applies the GUI list's order to the merged counts (`GuiStorageScanner
/// .updateContentsList`). `Name` is the item id's order — the server-side
/// reading of the display name (slice 10's deviation 1); `Mod` groups the
/// namespace then the item id (upstream compares the namespace and breaks a tie
/// on the hover name); `Amount+`/`Amount-` sort by the merged count and are
/// **stable**, so equal counts keep the order the walk first met them (upstream
/// calls `List.sort`, which is stable and has no secondary key). `Tag` is not
/// computed here — this pure rule has no tag answers; the glue routes it to
/// [`sort_found_by_tag`] and a bare `Tag` here falls back to `Name` (every
/// kind's own-id key, upstream's untagged branch).
#[must_use]
pub fn sort_found(mode: SortingMode, found: &[Found]) -> Vec<Found> {
    let mut sorted = found.to_vec();
    match mode {
        SortingMode::AmountAscending => sorted.sort_by_key(|entry| entry.count),
        SortingMode::AmountDescending => {
            sorted.sort_by_key(|entry| std::cmp::Reverse(entry.count));
        }
        SortingMode::Mod => sorted.sort_by(|a, b| {
            (search_namespace(&a.item), a.item.as_str())
                .cmp(&(search_namespace(&b.item), b.item.as_str()))
        }),
        SortingMode::Name | SortingMode::Tag => sorted.sort_by(|a, b| a.item.cmp(&b.item)),
    }
    sorted
}

/// `GuiStorageScanner.findLargestTag`'s pick: the tag with the most members
/// (`TagTools.getItemsForTag(tag)` counted), ties keeping the first maximum
/// in enumeration order (the pin enumerates an item's tags sorted by name).
/// `tags` is `(tag name, member count)` pairs in that order; an item in no
/// tag sorts by its own id (`Tools.getId(stack)` upstream).
#[must_use]
pub fn largest_tag<'a>(item_id: &'a str, tags: &[(&'a str, usize)]) -> &'a str {
    let mut best: Option<(&str, usize)> = None;
    for &(name, size) in tags {
        if best.is_none_or(|(_, best_size)| size > best_size) {
            best = Some((name, size));
        }
    }
    best.map_or(item_id, |(name, _)| name)
}

/// The `Tag` order (`GuiStorageScanner.compareByTag`): ascending by each
/// kind's largest tag — compared as a location, namespace then path — with
/// the item id breaking a tie (upstream breaks it on the hover name, which
/// is client-only; slice 11's deviation 2). `key` is the glue's largest-tag
/// answer for an item id. The sort is stable, as upstream's `List.sort`.
#[must_use]
pub fn sort_found_by_tag(found: &[Found], key: impl Fn(&str) -> String) -> Vec<Found> {
    fn location(tag: &str) -> (&str, &str) {
        // ResourceLocation.compareTo: namespace first, then path.
        tag.split_once(':').unwrap_or(("", tag))
    }
    let mut keyed: Vec<(String, &Found)> = found
        .iter()
        .map(|entry| (key(&entry.item), entry))
        .collect();
    keyed.sort_by(|a, b| {
        location(&a.0)
            .cmp(&location(&b.0))
            .then_with(|| a.1.item.cmp(&b.1.item))
    });
    keyed.into_iter().map(|(_, entry)| entry.clone()).collect()
}

// --- the scanner's item slots and its inject tick (slice 6) ----------------

/// `StorageScannerContainer.SLOT_IN`: the GUI's input slot, which a player fills
/// and the tick pushes into the scanned inventories.
pub const SCANNER_IN_SLOT: usize = 0;

/// `StorageScannerContainer.SLOT_OUT`: where a GUI request puts what it pulled.
/// The tick never writes it.
pub const SCANNER_OUT_SLOT: usize = 1;

/// `StorageScannerContainer.SLOT_IN_AUTO`: the automation input, which the GUI
/// does not show and a hopper reaches (the jar's capability is
/// `insertable(slot(SLOT_IN_AUTO))`).
pub const SCANNER_AUTO_SLOT: usize = 2;

/// `StorageScannerContainer.SLOTS`: the three slots above.
pub const SCANNER_SLOTS: usize = 3;

/// Which of the scanner's two input slots a tick's inject step drains.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InjectSlot {
    /// `SLOT_IN`: the GUI's input, which a player fills.
    In,
    /// `SLOT_IN_AUTO`: the automation slot, which a hopper reaches.
    Auto,
}

impl InjectSlot {
    /// The container slot this step takes its stack from.
    #[must_use]
    pub fn index(self) -> usize {
        match self {
            Self::In => SCANNER_IN_SLOT,
            Self::Auto => SCANNER_AUTO_SLOT,
        }
    }
}

/// The slots one tick tries, in upstream's order and with its early stop:
/// `StorageScannerTileEntity.tickServer` takes the GUI's input first and the
/// automation input second, each one `rfPerInsert` attempt, and a buffer that
/// cannot pay for a step `return`s from the whole tick — so a poor buffer holds
/// the automation slot back too rather than borrowing from the next tick's price.
/// `stored` is the buffer at the start of the tick.
#[must_use]
pub fn inject_plan(stored: u32, in_filled: bool, auto_filled: bool, price: u32) -> Vec<InjectSlot> {
    let mut plan = Vec::new();
    let mut budget = stored;
    for (slot, filled) in [(InjectSlot::In, in_filled), (InjectSlot::Auto, auto_filled)] {
        if !filled {
            continue;
        }
        if budget < price {
            break;
        }
        budget -= price;
        plan.push(slot);
    }
    plan
}

/// Whether the scanner's inject walk may push into a scanned cell: never its own
/// cell, and never another storage scanner — upstream's
/// `!p.equals(getBlockPos())` and `!(te instanceof StorageScannerTileEntity)`.
#[must_use]
pub fn injectable_at(centre: [i32; 3], at: [i32; 3], scanner_there: bool) -> bool {
    at != centre && !scanner_there
}

/// Whether `at` is in the scanner's saved routable set: upstream's
/// `isRoutable(p)`, the GUI's per-inventory star. A scanner that has never starred
/// anything has an **empty** set — `StorageScannerTileEntity` declares
/// `routable = new HashSet<>()` and nothing seeds it — so a fresh scanner routes
/// nothing until the player stars an inventory.
#[must_use]
pub fn is_routable(saved: &[[i32; 3]], at: [i32; 3]) -> bool {
    saved.contains(&at)
}

/// The routable set a star press leaves: `at` added (`on`) or removed, and
/// nothing else changed. Upstream's `toggleRoutable` is a set membership, so the
/// port's `on`/`off` are idempotent; the order of the other cells is kept.
#[must_use]
pub fn star(saved: &[[i32; 3]], at: [i32; 3], on: bool) -> Vec<[i32; 3]> {
    let mut next: Vec<[i32; 3]> = saved.iter().copied().filter(|cell| *cell != at).collect();
    if on {
        next.push(at);
    }
    next
}

/// Whether the inject/request/give/insert walk may use `at`: upstream's
/// `injectStackInternal` filter is `!p.equals(getBlockPos()) && isRoutable(p)`
/// (plus the access and matcher tests the glue applies), so an inventory the
/// player has not starred is skipped even when the scan found it.
#[must_use]
pub fn routing_target(centre: [i32; 3], at: [i32; 3], scanner_there: bool, starred: bool) -> bool {
    injectable_at(centre, at, scanner_there) && starred
}

/// The reply to `/rftoolsstorage routable <pos> <target> <on|off>`: the cell and
/// the state it now has, in the readout's voice.
#[must_use]
pub fn routable_line(at: [i32; 3], on: bool) -> String {
    let [x, y, z] = at;
    format!("routable {x} {y} {z} {}", if on { "on" } else { "off" })
}

// --- the scanner's export choice (slice 13) -------------------------------

/// The GUI's export choice: `GuiStorageScanner.exportToStarred`, the
/// `ImageChoiceLabel` whose two choices read "Export to current container" and
/// "Export to first routable container" and whose value is
/// `StorageScannerData.exportC` — the saved `exportc` flag, `false` by default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportMode {
    /// `exportC` true: a tick's GUI-slot stack goes to the inventory the player
    /// **selected** in the list (`getInventoryForBlock`'s `lastSelectedInventory`).
    Current,
    /// `exportC` false (`StorageScannerData.DEFAULT`): the stack goes to the
    /// first routable container — the starred walk every slice since 6 uses.
    First,
}

impl ExportMode {
    /// The command's word: `current` for `exportC` true, `first` for the walk.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Current => "current",
            Self::First => "first",
        }
    }

    /// The command's word back to the choice; anything else is refused.
    #[must_use]
    pub fn from_word(text: &str) -> Option<Self> {
        [Self::Current, Self::First]
            .into_iter()
            .find(|mode| mode.word() == text)
    }

    /// Upstream's saved flag (`StorageScannerData.exportC`, the `exportc` key).
    #[must_use]
    pub fn saved(self) -> bool {
        matches!(self, Self::Current)
    }

    /// The saved flag back to the choice: a block with no flag is the default.
    #[must_use]
    pub fn from_saved(flag: Option<bool>) -> Self {
        match flag {
            Some(true) => Self::Current,
            _ => Self::First,
        }
    }
}

/// Where one tick's GUI-slot attempt pushes its stack: upstream's
/// `injectStackInternal(stack, toSelected, …)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportRoute {
    /// The starred walk (`exportC` false, or no inventory selected).
    Walk,
    /// Only this inventory. Upstream **returns** from the selected attempt with
    /// whatever stayed, so a selected container that refuses leaves the stack in
    /// the slot: it never falls through to the walk.
    Only([i32; 3]),
}

/// The route one tick's GUI-slot stack takes: `Only(selected)` under the
/// current-container choice, `Walk` otherwise. Upstream's selected attempt does
/// not consult the star or the radius — the selection came from the list, which
/// shows every inventory in the box — so only the mode and the selection decide
/// here.
#[must_use]
pub fn export_route(mode: ExportMode, selected: Option<[i32; 3]>) -> ExportRoute {
    match (mode, selected) {
        (ExportMode::Current, Some(at)) => ExportRoute::Only(at),
        _ => ExportRoute::Walk,
    }
}

/// The reply to `/rftoolsstorage export <pos> <current|first>`.
#[must_use]
pub fn export_line(mode: ExportMode) -> String {
    format!("export {}", mode.word())
}

/// The reply to `/rftoolsstorage select <pos> <target>`: the cell the GUI's
/// list selected, which the current-container choice exports into.
#[must_use]
pub fn selection_line(at: [i32; 3]) -> String {
    let [x, y, z] = at;
    format!("select {x} {y} {z}")
}

// --- the list's row contents view (slice 14) ------------------------------

/// Whether `at` is inside the scanner's box on every axis (`pos - radius ..=
/// pos + radius`), upstream's `inRange` — the cube `findInventories` walks, not a
/// sphere.
#[must_use]
pub fn in_scan_box(centre: [i32; 3], radius: i32, at: [i32; 3]) -> bool {
    let radius = i64::from(radius.max(0));
    (0..3).all(|axis| (i64::from(at[axis]) - i64::from(centre[axis])).abs() <= radius)
}

/// Whether a cell can be one row of the scanner's list: inside the box, not the
/// scanner's own cell, not another storage scanner, and an inventory (its item
/// capability answers). Upstream's rows are the cells `findInventories` recorded,
/// which is exactly that test — a cell the scan did not find has no row, so
/// `getInventoryForBlock` cannot list it.
///
/// The star is deliberately absent: `getInventoryForBlock`'s single-row branch has
/// no `isRoutable` test, so an unstarred row still lists its own contents.
#[must_use]
pub fn contents_row(
    centre: [i32; 3],
    radius: i32,
    at: [i32; 3],
    scanner_there: bool,
    has_inventory: bool,
) -> bool {
    in_scan_box(centre, radius, at) && injectable_at(centre, at, scanner_there) && has_inventory
}

/// The reply to `/rftoolsstorage contents <pos> <target|all>`: the row's own kinds,
/// or the list's first "All routable" row (upstream's `(-1, -1, -1)` sentinel,
/// which lists every starred inventory), in the readout's voice. A row listing is
/// not a request: the line carries no buffer, because `getInventoryForBlock`
/// charges nothing.
#[must_use]
pub fn contents_line(row: Option<[i32; 3]>, found: &[Found]) -> String {
    let listed = found_list(found);
    match row {
        Some([x, y, z]) => format!("contents {x} {y} {z}: {listed}"),
        None => format!("contents all: {listed}"),
    }
}

/// The refusal a cell that is not a row gets: the GUI can only select an inventory
/// its list shows.
#[must_use]
pub fn contents_refused_line(at: [i32; 3]) -> String {
    let [x, y, z] = at;
    format!("{x} {y} {z} is not an inventory in the scan box")
}

// --- the scanner list's ordering controls (slice 23) ------------------------

/// One of the GUI list's five ordering buttons (`GuiStorageScanner`'s
/// U/T/D/B/R, `StorageScannerTileEntity.moveUp/moveTop/moveDown/moveBottom/
/// removeInventory`): the move a command asks of the saved `inventories` list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderMove {
    /// `moveUp`: swap with the row above.
    Up,
    /// `moveTop`: take out of the list and put it first.
    Top,
    /// `moveDown`: swap with the row below.
    Down,
    /// `moveBottom`: take out of the list and put it last.
    Bottom,
    /// `removeInventory`: take the row out of the saved list (the inventory
    /// itself, and its star, are untouched).
    Remove,
}

impl OrderMove {
    /// The command's word for the move.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Top => "top",
            Self::Down => "down",
            Self::Bottom => "bottom",
            Self::Remove => "remove",
        }
    }

    /// The command's word back to the move; anything else is refused.
    #[must_use]
    pub fn from_word(text: &str) -> Option<Self> {
        [Self::Up, Self::Top, Self::Down, Self::Bottom, Self::Remove]
            .into_iter()
            .find(|mv| mv.word() == text)
    }
}

/// Applies one ordering move to the saved list at `index`, upstream's guards
/// and all: `moveUp`/`moveTop` refuse `index <= 0`, `moveDown`/`moveBottom`
/// refuse `index < 0` and the last row, `removeInventory` refuses a negative
/// or out-of-range index — every refusal is a silent no-op (no wrap at either
/// end, which is also why the GUI disables those buttons at the ends). Answers
/// whether the list changed, which is upstream's `setChanged()` moments.
#[must_use]
pub fn apply_order_move(list: &mut Vec<[i32; 3]>, index: i32, mv: OrderMove) -> bool {
    let len = i32::try_from(list.len()).unwrap_or(i32::MAX);
    let refused = match mv {
        OrderMove::Up | OrderMove::Top => index <= 0 || index >= len,
        OrderMove::Down | OrderMove::Bottom => index < 0 || index >= len - 1,
        OrderMove::Remove => index < 0 || index >= len,
    };
    if refused {
        return false;
    }
    let Ok(index) = usize::try_from(index) else {
        return false;
    };
    match mv {
        OrderMove::Up => list.swap(index - 1, index),
        OrderMove::Top => {
            let at = list.remove(index);
            list.insert(0, at);
        }
        OrderMove::Down => list.swap(index, index + 1),
        OrderMove::Bottom => {
            let at = list.remove(index);
            list.push(at);
        }
        OrderMove::Remove => {
            list.remove(index);
        }
    }
    true
}

/// The order a refresh leaves: upstream's `findInventories` rule — the saved
/// cells that are still inventories keep their saved order, and the finds the
/// saved list does not name append in the walk's (box) order. A saved cell
/// that is gone drops out; a repeated cell is kept once, first occurrence
/// winning, as `seenPositions`/`oldAdded` do upstream.
#[must_use]
pub fn merge_saved_order(saved: &[[i32; 3]], current: &[[i32; 3]]) -> Vec<[i32; 3]> {
    let mut merged: Vec<[i32; 3]> = Vec::new();
    for at in saved.iter().chain(current.iter()) {
        if current.contains(at) && !merged.contains(at) {
            merged.push(*at);
        }
    }
    merged
}

/// The reply to `/rftoolsstorage order <pos> <target> <move>`: the cell and
/// the move, in the readout's voice (`routable_line`'s shape).
#[must_use]
pub fn order_line(at: [i32; 3], mv: OrderMove) -> String {
    let [x, y, z] = at;
    format!("order {x} {y} {z} {}", mv.word())
}

// --- the scanner's request path (slice 7) ---------------------------------

/// The price of a request (`StorageScannerTileEntity.requestStack`): an explicit
/// count is a tenth of `rfPerRequest` ("Less RF usage for requesting less
/// items"), while a request with no count (upstream's `amount == -1`, a whole
/// stack) is the full price.
pub fn request_price(explicit: bool, per_request: u32) -> u32 {
    if explicit {
        per_request / 10
    } else {
        per_request
    }
}

/// How many items a request wants: the item's own stack size when the command
/// gives no count (`amount == -1` becomes `getMaxStackSize()`), an explicit count
/// capped at that size (a request is at most one stack — the GUI offers only 1
/// and a whole stack), or none for a count of 0 (upstream pulls nothing and
/// charges nothing).
pub fn request_amount(explicit: Option<u32>, max_stack: u32) -> Option<u32> {
    let max = max_stack.clamp(1, SLOT_LIMIT);
    match explicit {
        Some(0) => None,
        Some(count) => Some(count.min(max)),
        None => Some(max),
    }
}

/// The out slot's answer to a request, before anything is pulled: upstream's
/// guard — an empty slot has a whole stack of room, a slot of the same kind has
/// its free room, and a slot of another kind or a full one refuses the request.
/// `None` is the refusal. `out` is `(same item and components, its count)`.
pub fn out_slot_room(out: Option<(bool, u32)>, max_stack: u32) -> Option<u32> {
    let max = max_stack.clamp(1, SLOT_LIMIT);
    match out {
        None => Some(max),
        Some((false, _)) => None,
        Some((true, count)) => (count < max).then(|| max - count),
    }
}

/// Whether what a walk pulled reached its destination. A refused delivery is
/// undone by the walk's own transaction — the inventories get the items back —
/// so it is never charged either: upstream spends the price after the give
/// (`consumeEnergy(rfPerRequest)`), never before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    /// The stack reached the player's inventory, or the out slot.
    Delivered,
    /// The destination refused it and the walk's transaction put it back.
    Refused,
}

/// What a request did with the buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestCharge {
    /// The buffer is below the price: nothing is pulled and nothing is spent.
    NoPower,
    /// Nothing was pulled or the delivery was refused: a request charges only
    /// for what it delivered.
    Nothing,
    /// The buffer after a paid request.
    Paid(u32),
}

/// The request's charge rule: the buffer must cover the price before the walk
/// (`if (getStoredPower() < rf) return;`), a walk that pulled nothing charges
/// nothing (`if (todo[0] == finalAmount) return;` before `consumeEnergy`), and a
/// delivery the destination refused leaves the items — and so the buffer —
/// where they were. This is the finding's second half: a failed delivery costs
/// nothing and takes nothing.
pub fn request_charge(stored: u32, price: u32, pulled: u32, delivery: Delivery) -> RequestCharge {
    if stored < price {
        return RequestCharge::NoPower;
    }
    if pulled == 0 || delivery == Delivery::Refused {
        return RequestCharge::Nothing;
    }
    RequestCharge::Paid(stored - price)
}

/// The two stack counts a delivered request builds: what the player is given
/// (exactly what was pulled) and what the out-slot fallback is written with
/// (the slot's own stack plus what was pulled). The player never receives the
/// out slot's own contents.
#[must_use]
pub fn delivery_counts(pulled: u32, out_count: u32) -> (u32, u32) {
    (pulled, out_count.saturating_add(pulled))
}

/// `pulled <n> <item> (<after>/<max> FE)`.
pub fn request_line(pulled: u32, item: &str, after: u32) -> String {
    format!("pulled {pulled} {item} ({after}/{SCANNER_MAX_ENERGY} FE)")
}

/// The refusal when the buffer cannot pay the request's price, with the price.
pub fn request_no_power_line(stored: u32, price: u32, amount: u32, item: &str) -> String {
    format!(
        "not enough power for {amount} {item}: costs {price}, have {stored}/{SCANNER_MAX_ENERGY} FE"
    )
}

/// The refusal when the scanned inventories hold none of the requested kind.
pub fn request_nothing_line(stored: u32, item: &str) -> String {
    format!("nothing to pull for {item} ({stored}/{SCANNER_MAX_ENERGY} FE)")
}

/// The refusal when the out slot holds another kind (or is full).
pub fn request_out_slot_line(stored: u32, held: &str) -> String {
    format!("the out slot holds {held}; request refused ({stored}/{SCANNER_MAX_ENERGY} FE)")
}

// --- the scanner's give-from-screen path (slice 8) ------------------------

/// What a give hands over: the storage control screen module's click gives one item
/// while the player sneaks and a whole stack otherwise
/// (`GuiStorageScanner`-style `player.isShiftKeyDown()`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GiveAmount {
    /// One item (`single`).
    Single,
    /// As many as the item stacks to.
    Stack,
}

/// What a give costs: `rfPerRequest`, the whole price, whether it hands over one item
/// or a stack. `giveToPlayerFromScreen` spends exactly one `rfPerRequest` after a give
/// that took something; the tenth-price mode belongs to `requestStack` alone.
pub fn give_price(per_request: u32) -> u32 {
    per_request
}

/// How many items a give asks for: `cnt = single ? 1 : stack.getMaxStackSize()`,
/// clamped the way every request is (one stack, never past [`SLOT_LIMIT`]).
pub fn give_amount(mode: GiveAmount, max_stack: u32) -> u32 {
    match mode {
        GiveAmount::Single => 1,
        GiveAmount::Stack => max_stack.clamp(1, SLOT_LIMIT),
    }
}

/// `gave <n> <item> (<after>/<max> FE)`.
pub fn gave_line(given: u32, item: &str, after: u32) -> String {
    format!("gave {given} {item} ({after}/{SCANNER_MAX_ENERGY} FE)")
}

/// The refusal when the scanned inventories hold none of the given kind: upstream's
/// give says nothing at all, and a command must answer.
pub fn give_nothing_line(stored: u32, item: &str) -> String {
    format!("nothing to give for {item} ({stored}/{SCANNER_MAX_ENERGY} FE)")
}

// --- the scanner's insert-from-screen path (slice 9) ----------------------

/// What a screen insert costs: one `rfPerInsert`, and **only when the stack the
/// player handed over went in whole**. `injectStackFromScreen` charges after
/// `stack.isEmpty()`; a partial insert is free, its remainder staying with the
/// player.
pub fn insert_price(per_insert: u32) -> u32 {
    per_insert
}

/// How many items the screen insert asks for: the stack the player hands over, or
/// the command's explicit count capped at that stack. A count of 0 inserts
/// nothing, as a request of 0 pulls nothing.
pub fn insert_amount(explicit: Option<u32>, held: u32) -> Option<u32> {
    match explicit {
        Some(0) => None,
        Some(count) => Some(count.min(held)),
        None => Some(held),
    }
}

/// What an insert did with the buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InsertCharge {
    /// The buffer is below `rfPerInsert`: nothing leaves the player and nothing is
    /// spent.
    NoPower,
    /// The stack did not empty: free.
    Free(u32),
    /// The whole stack emptied: one `rfPerInsert`, the buffer after it.
    Paid(u32),
}

/// The insert's charge rule: the buffer must cover `rfPerInsert` before the walk,
/// and only a walk that emptied the stack spends it.
pub fn insert_charge(stored: u32, price: u32, emptied: bool) -> InsertCharge {
    if stored < price {
        return InsertCharge::NoPower;
    }
    if emptied {
        return InsertCharge::Paid(stored - price);
    }
    InsertCharge::Free(stored)
}

/// `inserted <n> <item> (<after>/<max> FE)`.
pub fn insert_line(inserted: u32, item: &str, after: u32) -> String {
    format!("inserted {inserted} {item} ({after}/{SCANNER_MAX_ENERGY} FE)")
}

/// The answer for a partial insert: what went in, of what was handed over, and
/// that the remainder is still the player's (and free).
pub fn insert_partial_line(inserted: u32, wanted: u32, item: &str, stored: u32) -> String {
    format!(
        "inserted {inserted} of {wanted} {item}; the rest stays with you, no charge ({stored}/{SCANNER_MAX_ENERGY} FE)"
    )
}

/// The refusal when the player holds none of the item the command names.
pub fn insert_nothing_line(stored: u32, item: &str) -> String {
    format!("nothing to insert for {item} ({stored}/{SCANNER_MAX_ENERGY} FE)")
}

/// The refusal when the scanner's box holds no routable inventory: upstream's
/// `checkForRoutableInventories` ("There are no routable inventories!").
pub fn no_routable_line(stored: u32) -> String {
    format!("there are no routable inventories ({stored}/{SCANNER_MAX_ENERGY} FE)")
}

// --- the crafting grid's pattern and craft-from-storage (slice 15) --------

/// The pattern's cells: upstream's nine ghost inputs
/// (`CraftingGridInventory.SLOT_GHOSTINPUT + 0..9`), row by row, cell 1 the top
/// left. The ghost output (`SLOT_GHOSTOUTPUT`) is not stored: it is what the
/// engine makes of the cells, computed when the pattern is read, as
/// `GuiCraftingGrid.testRecipe` computes it on the client.
pub const PATTERN_CELLS: usize = 9;

/// One of the GUI's four craft buttons (`GuiCraftingGrid`: `1`, `4`, `8` and
/// `*`, the last upstream's `craftItems(player, -1, …)`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Batch {
    One,
    Four,
    Eight,
    /// The `*` button: a whole stack of results (upstream's `-1`).
    Stack,
}

impl Batch {
    /// The button the command's word names; `None` for anything else.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "1" => Some(Self::One),
            "4" => Some(Self::Four),
            "8" => Some(Self::Eight),
            "stack" => Some(Self::Stack),
            _ => None,
        }
    }

    /// The count the button asks for; `None` is upstream's `-1`, the result's own
    /// stack size.
    #[must_use]
    pub fn wanted(self) -> Option<u32> {
        match self {
            Self::One => Some(1),
            Self::Four => Some(4),
            Self::Eight => Some(8),
            Self::Stack => None,
        }
    }

    /// The button's face, as the command takes it.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::One => "1",
            Self::Four => "4",
            Self::Eight => "8",
            Self::Stack => "stack",
        }
    }
}

/// How many times one craft runs (`StorageCraftingTools.craftItems`): `wanted` is
/// the button's count (`None` the whole result stack), `result_count` what one set
/// makes and `max_stack` the result item's own stack size. Upstream rounds up to a
/// whole set and then drops one when the product would not fit one stack.
pub fn craft_sets(wanted: Option<u32>, result_count: u32, max_stack: u32) -> u32 {
    if result_count == 0 || max_stack == 0 {
        return 0;
    }
    let mut sets = wanted.unwrap_or(max_stack);
    let remainder = sets % result_count;
    sets /= result_count;
    if remainder != 0 {
        sets += 1;
    }
    if sets.saturating_mul(result_count) > max_stack {
        sets = sets.saturating_sub(1);
    }
    sets
}

/// What one pattern cell asks for: the cell (1..=9) and how many of its kind the
/// batch needs (one a set, because a crafting grid's cell is one item a craft).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Need {
    pub cell: usize,
    pub kind: Kind,
    pub count: u32,
}

/// One stack a craft may take from: a slot of a source. Upstream's
/// `InventoriesItemSource` walks the player's inventory first and the storage
/// second, and inside a source in slot order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub slot: usize,
    pub kind: Kind,
    pub count: u32,
}

/// One take: which source and slot, and how many.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draw {
    pub source: usize,
    pub slot: usize,
    pub count: u32,
}

/// A cell the sources cannot fill, and by how much (`tryRecipe`'s answer).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Short {
    pub cell: usize,
    pub kind: Kind,
    pub short: u32,
}

/// The plan a batch's needs make over the sources: either every take, or the
/// cells that are short — and then nothing is taken at all, as upstream undoes
/// the walk when an ingredient is missing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CraftPlan {
    Ready(Vec<Draw>),
    Missing(Vec<Short>),
}

/// The batch's asks: every filled cell asks for `sets` of its kind.
#[must_use]
pub fn pattern_needs(cells: &[Option<Kind>], sets: u32) -> Vec<Need> {
    cells
        .iter()
        .enumerate()
        .filter_map(|(index, cell)| {
            cell.as_ref().map(|kind| Need {
                cell: index + 1,
                kind: kind.clone(),
                count: sets,
            })
        })
        .collect()
}

/// Where the batch's items come from: the sources in upstream's order, each slot
/// giving what it has. A short cell fails the whole plan, so a craft never takes
/// half a set.
#[must_use]
pub fn craft_plan(needs: &[Need], sources: &[Vec<Held>]) -> CraftPlan {
    // What each slot still holds, so two cells of one kind cannot spend the same
    // stack twice (upstream's `findMatchingItems` extracts as it walks).
    let mut available: Vec<Vec<u32>> = sources
        .iter()
        .map(|source| source.iter().map(|held| held.count).collect())
        .collect();
    let mut draws: Vec<Draw> = Vec::new();
    let mut shorts = Vec::new();
    for need in needs {
        let mut remaining = need.count;
        for (index, source) in sources.iter().enumerate() {
            if remaining == 0 {
                break;
            }
            for (at, held) in source.iter().enumerate() {
                if remaining == 0 {
                    break;
                }
                if held.kind.key != need.kind.key {
                    continue;
                }
                let left = available[index][at];
                if left == 0 {
                    continue;
                }
                let take = remaining.min(left);
                available[index][at] = left - take;
                remaining -= take;
                match draws.last_mut() {
                    Some(last) if last.source == index && last.slot == held.slot => {
                        last.count += take;
                    }
                    _ => draws.push(Draw {
                        source: index,
                        slot: held.slot,
                        count: take,
                    }),
                }
            }
        }
        if remaining > 0 {
            shorts.push(Short {
                cell: need.cell,
                kind: need.kind.clone(),
                short: remaining,
            });
        }
    }
    if shorts.is_empty() {
        CraftPlan::Ready(draws)
    } else {
        CraftPlan::Missing(shorts)
    }
}

/// The `/rftoolsstorage grid <pos>` readback: the cells that hold something, then
/// what the engine makes of them (upstream's ghost output cell, computed instead
/// of stored).
#[must_use]
pub fn pattern_line(cells: &[Option<Kind>], result: Option<(&Kind, u32)>) -> String {
    let filled: Vec<String> = cells
        .iter()
        .enumerate()
        .filter_map(|(index, cell)| {
            cell.as_ref()
                .map(|kind| format!("{}={}", index + 1, kind.label))
        })
        .collect();
    if filled.is_empty() {
        return "pattern empty".to_owned();
    }
    let cells = filled.join(", ");
    match result {
        Some((kind, count)) => format!("pattern {cells} -> {} x{count}", kind.label),
        None => format!("pattern {cells} -> no recipe"),
    }
}

/// The `/rftoolsstorage craft` answer for a batch that was made.
#[must_use]
pub fn crafted_line(count: u32, kind: &Kind) -> String {
    format!("crafted {count} {}", kind.label)
}

/// What a batch could not find (`tryRecipe`'s per-cell answer), as one line.
#[must_use]
pub fn missing_line(shorts: &[Short]) -> String {
    let listed: Vec<String> = shorts
        .iter()
        .map(|short| format!("cell {}: {} {}", short.cell, short.short, short.kind.label))
        .collect();
    format!("missing {}", listed.join(", "))
}

/// A pattern no recipe matches (`getCachedRecipe` empty: the jar's GUI then shows
/// nothing, and nothing can be crafted).
#[must_use]
pub fn no_recipe_line() -> &'static str {
    "the pattern crafts nothing"
}

/// A pattern with no cell filled.
#[must_use]
pub fn empty_pattern_line() -> &'static str {
    "the pattern is empty"
}

/// A batch the game refused to complete (a write or a give the world turned down):
/// every take is rolled back, so nothing left the sources.
#[must_use]
pub fn craft_failed_line() -> &'static str {
    "the craft could not be completed; nothing was taken"
}

/// The cells are upstream's ghost ones: they are only editable on a locked storage
/// (`GhostSlot.mayPlace`/`mayPickup` refuse while unlocked).
#[must_use]
pub fn pattern_locked_line() -> &'static str {
    "lock the storage to change the pattern"
}

// --- the six saved recipes (slice 17) --------------------------------------

/// `CraftingGrid.recipes`: upstream's `new RFCraftingRecipe[6]`, the GUI side
/// panel's recipe list. Cell 1 is the top left of a recipe's nine cells.
pub const SAVED_RECIPES: usize = 6;

/// One saved recipe. Upstream's `RFCraftingRecipe` keeps nine ingredients, a
/// result stack, `keepOne` and a `CraftMode` (`Ext`/`Int`/`ExtC`, default `Ext`);
/// the last two belong to the tablet/crafting-manager automation this port does
/// not carry, so they are saved with their defaults and no rule reads them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedRecipe {
    pub cells: Vec<Option<Kind>>,
    pub result: Option<(Kind, u32)>,
    pub keep_one: bool,
    pub craft_mode: u8,
}

/// `CraftingGrid.storeRecipe(index)`: overwrite slot `index` with the live
/// pattern's nine ghost-input cells and its ghost-output stack. Upstream never
/// appends — the recipe at that index is replaced, empty cells included.
/// `false` means the slot is outside the six (the GUI's `-1` selection).
#[must_use]
pub fn store_recipe(
    slots: &mut [Option<SavedRecipe>],
    at: usize,
    cells: &[Option<Kind>],
    result: Option<(Kind, u32)>,
) -> bool {
    if at >= SAVED_RECIPES || at >= slots.len() {
        return false;
    }
    slots[at] = Some(SavedRecipe {
        cells: cells.to_vec(),
        result,
        keep_one: false,
        craft_mode: 0,
    });
    true
}

/// `CraftingGrid.selectRecipe(index)`: the nine cells the GUI writes back into
/// the live pattern. `None` when the slot is empty or outside the six — a
/// double-click on an empty row changes nothing upstream.
#[must_use]
pub fn select_recipe(slots: &[Option<SavedRecipe>], at: usize) -> Option<Vec<Option<Kind>>> {
    slots.get(at)?.as_ref().map(|recipe| recipe.cells.clone())
}

/// The GUI list's six result lines (`GuiCraftingGrid.populateList` calls
/// `addRecipeLine(recipe.getResult())` for each of the six slots).
#[must_use]
pub fn saved_recipes_line(slots: &[Option<SavedRecipe>]) -> String {
    let listed: Vec<String> = slots
        .iter()
        .take(SAVED_RECIPES)
        .enumerate()
        .map(
            |(index, slot)| match slot.as_ref().and_then(|recipe| recipe.result.as_ref()) {
                Some((kind, count)) => format!("{}={} x{count}", index + 1, kind.label),
                None => format!("{}=empty", index + 1),
            },
        )
        .collect();
    format!("saved recipes {}", listed.join(", "))
}

/// The parsed answer to `save <slot>`: the slot and the pattern stored in it.
#[must_use]
pub fn stored_recipe_line(
    at: usize,
    cells: &[Option<Kind>],
    result: Option<(&Kind, u32)>,
) -> String {
    format!("saved slot {at}: {}", pattern_line(cells, result))
}

/// The parsed answer to `load <slot>`: the slot and the pattern now live.
#[must_use]
pub fn loaded_recipe_line(
    at: usize,
    cells: &[Option<Kind>],
    result: Option<(&Kind, u32)>,
) -> String {
    format!("loaded slot {at}: {}", pattern_line(cells, result))
}

/// A double-click on a slot with no recipe: nothing is written.
#[must_use]
pub fn no_saved_recipe_line(at: usize) -> String {
    format!("slot {at} is empty")
}

// --- the handheld tablet (the scanner's remote variant) --------------------
//
// The jar's `tablet_scanner` is a remote screen for the storage scanner. The pin's
// blockless mod-menu surface (`PlayerRef::open_mod_menu`) hands the client a typed
// `extra` payload with the menu; these rules encode and decode that payload and lay
// the scan reply out in the menu's slots. They are pure so the shape is pinned by a
// test before any glue touches the game.

/// The first four bytes of a tablet menu payload: a version marker, so a foreign
/// menu's extra data or a payload from another build is refused rather than shown.
pub const TABLET_MAGIC: [u8; 4] = *b"RFT1";

/// The typed state the tablet hands its blockless menu: the scanner cell it read,
/// the FE left after the paid scan, and the exact reply the block's own command
/// printed (same price, same text).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabletState {
    pub pos: [i32; 3],
    pub energy: u32,
    pub reply: String,
}

/// Encode the tablet's menu state as `magic | pos (3 x i32 LE) | energy (u32 LE) |
/// reply (UTF-8)`. The game carries at most 32 KiB of menu extra data; a longer
/// reply is not this mod's and is refused by the caller before it is shown.
#[must_use]
pub fn tablet_state_bytes(state: &TabletState) -> Vec<u8> {
    // A bigger reply than a menu can carry is not a payload at all: the empty
    // vector is refused by `tablet_state`, so the caller shows no screen.
    let Ok(length) = u32::try_from(state.reply.len()) else {
        return Vec::new();
    };
    if state.reply.len() > TABLET_MAX_REPLY {
        return Vec::new();
    }
    let mut bytes = Vec::with_capacity(TABLET_HEADER + state.reply.len());
    bytes.extend_from_slice(&TABLET_MAGIC);
    for coordinate in state.pos {
        bytes.extend_from_slice(&coordinate.to_le_bytes());
    }
    bytes.extend_from_slice(&state.energy.to_le_bytes());
    bytes.extend_from_slice(&length.to_le_bytes());
    bytes.extend_from_slice(state.reply.as_bytes());
    bytes
}

/// The bytes before the reply: the magic, three cell coordinates, the FE count
/// and the reply's length. The length is what makes a truncated payload refuse.
const TABLET_HEADER: usize = TABLET_MAGIC.len() + 3 * 4 + 4 + 4;
/// The menu's `extra` holds at most 32 KiB; leave room for the typed header.
const TABLET_MAX_REPLY: usize = 32 * 1024 - TABLET_HEADER;

/// One little-endian i32 at `at`, or `None` when the payload stops there.
fn tablet_int(bytes: &[u8], at: usize) -> Option<i32> {
    Some(i32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// Read a tablet menu payload written by [`tablet_state_bytes`]. A short payload,
/// a foreign magic, an impossible reply length or a non-UTF-8 reply is refused as
/// `None` — the client shows an empty screen rather than a garbled one.
#[must_use]
pub fn tablet_state(bytes: &[u8]) -> Option<TabletState> {
    if bytes.len() < TABLET_HEADER || bytes.get(..TABLET_MAGIC.len())? != TABLET_MAGIC {
        return None;
    }
    let pos = [
        tablet_int(bytes, 4)?,
        tablet_int(bytes, 8)?,
        tablet_int(bytes, 12)?,
    ];
    let energy = u32::from_le_bytes(bytes.get(16..20)?.try_into().ok()?);
    let length = u32::from_le_bytes(bytes.get(20..24)?.try_into().ok()?);
    let length = usize::try_from(length).ok()?;
    if length > TABLET_MAX_REPLY || bytes.len() != TABLET_HEADER + length {
        return None;
    }
    let reply = String::from_utf8(bytes.get(TABLET_HEADER..)?.to_vec()).ok()?;
    Some(TabletState { pos, energy, reply })
}

/// The item rows of a scan reply, for the tablet menu's slots: the reply's
/// `id count` pairs before its ` (energy/max FE)` suffix, in reply order, up to
/// `limit`. A malformed pair is skipped; the count must parse as a positive whole
/// number. This is the same text `/rftoolsstorage scan` returns, so a row here is
/// exactly a row the block's own readout named.
#[must_use]
pub fn tablet_rows(reply: &str, limit: usize) -> Vec<(String, u32)> {
    let Some((_, list)) = reply.split_once(": ") else {
        return Vec::new();
    };
    let list = list.rsplit_once(" (").map_or(list, |(rows, _)| rows);
    let mut rows = Vec::new();
    for part in list.split(',') {
        let mut words = part.split_whitespace();
        let (Some(id), Some(count), None) = (words.next(), words.next(), words.next()) else {
            continue;
        };
        if let Ok(count) = count.parse::<u32>()
            && count > 0
            && rows.len() < limit
        {
            rows.push((id.to_owned(), count));
        }
    }
    rows
}

/// A scanner position linked into the tablet's `minecraft:custom_data` as three
/// ints (`[x, y, z]`). A missing, short or over-long array means "no stored link",
/// so the tablet falls back to the nearest scanner in reach.
#[must_use]
pub fn tablet_linked_pos(values: &[i32]) -> Option<[i32; 3]> {
    match values {
        [x, y, z] => Some([*x, *y, *z]),
        _ => None,
    }
}

/// Which scanner a tablet right click scans: the cell linked into the item, or
/// the nearest scanner in reach when the item carries no link. A stored link
/// whose cell no longer holds a storage scanner is **stale**: it resolves to
/// [`TabletTarget::Stale`], so the caller refuses it with no scan and no
/// fallback to the nearest scanner — falling back would silently read a
/// different machine than the one the tablet was linked to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabletTarget {
    /// The cell linked into the tablet; it holds a storage scanner. Distance
    /// from the caller does not refuse it here: [`scanner_open`] (owner or
    /// operator) gates the scanner, and [`target_open`] gates its cells.
    Linked([i32; 3]),
    /// No stored link: the nearest scanner in reach the caller may drive.
    Nearest([i32; 3]),
    /// The linked cell holds no storage scanner any more (broken, moved or
    /// never was one). Refused before any scan is priced or taken.
    Stale([i32; 3]),
}

/// Resolve a tablet right click's scanner from its stored link and the nearest
/// scanner in reach. `linked_is_scanner` is the glue's answer for the linked
/// cell; it is ignored when there is no link. A present link always wins over
/// the nearest scanner — live or stale — because the link is the player's
/// recorded choice; only an absent link falls back.
#[must_use]
pub fn tablet_target(
    linked: Option<[i32; 3]>,
    linked_is_scanner: bool,
    nearest: Option<[i32; 3]>,
) -> Option<TabletTarget> {
    match linked {
        Some(pos) if linked_is_scanner => Some(TabletTarget::Linked(pos)),
        Some(pos) => Some(TabletTarget::Stale(pos)),
        None => nearest.map(TabletTarget::Nearest),
    }
}

/// The refusal a stale tablet link answers: the same line
/// `/rftoolsstorage scan` gives a block that is not a scanner, so the linked
/// cell's own block id names what stands there now.
#[must_use]
pub fn tablet_stale_line(block: &str) -> String {
    format!("{block}: not a storage scanner")
}

/// The answer a successful `/rftoolsstorage tablet <pos>` link write gives.
#[must_use]
pub fn tablet_link_line(block: &str, at: [i32; 3]) -> String {
    format!("{block}: tablet linked to {} {} {}", at[0], at[1], at[2])
}

/// The ordered scanner cells saved as one flat int array
/// (`[x1, y1, z1, x2, y2, z2, ...]`). A trailing incomplete triple is dropped:
/// the list was written by the link command, so a remainder can only be a
/// hand-edited component, and the complete cells before it still name links.
#[must_use]
pub fn tablet_link_list(values: &[i32]) -> Vec<[i32; 3]> {
    values.as_chunks::<3>().0.to_vec()
}

/// Append a newly linked cell to the tablet's list, or make an already-listed
/// cell active again. Returns the list and the new active index: linking is
/// the player's recorded choice, so the newly linked cell is the active one
/// (slice 20's single-link behaviour), and it is never listed twice.
#[must_use]
pub fn tablet_list_append(cells: &[[i32; 3]], at: [i32; 3]) -> (Vec<[i32; 3]>, usize) {
    if let Some(index) = cells.iter().position(|cell| *cell == at) {
        return (cells.to_vec(), index);
    }
    let mut cells = cells.to_vec();
    cells.push(at);
    let index = cells.len() - 1;
    (cells, index)
}

/// The index a cycle over `len` linked cells lands on from `current`: one
/// step forward (or back), wrapping at both ends
/// (`TabletItem.cycle`, RFToolsBase). An out-of-range `current` is normalised
/// into the list first, an empty list has nowhere to land, and a one-cell
/// list cycles onto itself — upstream's loop lands back on the only
/// installed item the same way.
#[must_use]
pub fn tablet_cycle_index(len: usize, current: usize, next: bool) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let current = current % len;
    Some(if next {
        (current + 1) % len
    } else {
        (current + len - 1) % len
    })
}

/// The active linked cell: the list entry at `current` when the index is in
/// range, else the legacy single `scanner` cell of a pre-list tablet, else
/// no link. The list is the authority when present; the legacy cell is only
/// the fallback a 0.2.20 tablet (which saved no list) still reads through.
#[must_use]
pub fn tablet_active_link(
    cells: &[[i32; 3]],
    current: usize,
    legacy: Option<[i32; 3]>,
) -> Option<[i32; 3]> {
    cells.get(current).copied().or(legacy)
}

/// The answer a successful `/rftoolsstorage cycle` gives: the cell it
/// switched the tablet to, and its one-based place in the list.
#[must_use]
pub fn tablet_cycle_line(block: &str, at: [i32; 3], current: usize, total: usize) -> String {
    format!(
        "{block}: tablet cycled to {} {} {} ({}/{})",
        at[0],
        at[1],
        at[2],
        current + 1,
        total
    )
}

/// What a click on a tablet menu row asks the linked scanner for
/// (`GuiStorageScanner`'s item-row `select` → `PacketRequestItem` →
/// `requestStack`): a plain click asks for a whole stack
/// (`amount == -1`), a sneak-click for one item (`amount == 1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabletClick {
    /// A plain pickup click on the row: one whole stack (`amount == -1`,
    /// the full `rfPerRequest`), either button — upstream's widget fires
    /// its `select` on any button.
    Stack,
    /// A shift-click on the row: one item (`amount == 1`, a tenth of
    /// `rfPerRequest`). Upstream reads the sneak key at click time; the
    /// pin's menu click carries no sneak bit, so the shift-click packet
    /// (mode 1) is the distinct gesture it can hear.
    Single,
}

/// Classify a click in the tablet's menu (`menu_clicked`: the packet
/// `slot`, `button` and `mode`) as a row request, or `None` when the
/// click is not one — outside the `rows` display slots, or a mode the
/// GUI has no row action for (swap, clone, throw, drag, pickup-all).
/// `mode` is `ClickType`'s id: 0 pickup, 1 quick move (shift-click).
#[must_use]
pub fn tablet_click(slot: i32, button: i32, mode: i32, rows: usize) -> Option<TabletClick> {
    let slot = usize::try_from(slot).ok()?;
    if slot >= rows || !(0..=1).contains(&button) {
        return None;
    }
    match mode {
        0 => Some(TabletClick::Stack),
        1 => Some(TabletClick::Single),
        _ => None,
    }
}

/// The explicit count a tablet row click passes to the request path:
/// `None` for a whole stack (upstream's `amount == -1`, the full
/// price), `Some(1)` for one item (`amount == 1`, the tenth price).
#[must_use]
pub fn tablet_click_explicit(click: TabletClick) -> Option<u32> {
    match click {
        TabletClick::Stack => None,
        TabletClick::Single => Some(1),
    }
}

/// Classify a click on the tablet menu's storage-list section (the slots
/// from `first`, `shown` of them: the "All routable" sentinel first, then
/// one slot per shown inventory) as a list `select`, the way upstream's
/// `WidgetList` storage rows answer a click with the row's contents
/// (`getInventoryOnServer`). Returns the row index within the section —
/// 0 is the sentinel — or `None` when the click is not a list select:
/// outside the shown slots, a bad button, or a mode with no select
/// action (swap, clone, throw, drag, pickup-all). The double-click is
/// not a mode the pin can send for a display row (see `notes.md` slice
/// 29), so no highlight answer exists here.
#[must_use]
pub fn tablet_list_click(
    slot: i32,
    button: i32,
    mode: i32,
    first: usize,
    shown: usize,
) -> Option<usize> {
    let slot = usize::try_from(slot).ok()?;
    if !(0..=1).contains(&button) || !(0..=1).contains(&mode) {
        return None;
    }
    slot.checked_sub(first).filter(|row| *row < shown)
}

/// The inventory a storage-list row names: row 0 is the "All routable"
/// sentinel (`None` inside), row `i > 0` is `cells[i - 1]`, upstream's
/// `getSelectedContainerPos` mapping. A row past the shown inventories
/// is not a row at all (the outer `None`).
#[must_use]
pub fn tablet_list_row(row: usize, cells: &[[i32; 3]]) -> Option<Option<[i32; 3]>> {
    match row {
        0 => Some(None),
        _ => cells.get(row - 1).copied().map(Some),
    }
}

// --- the dump module (slice 26) -------------------------------------------
//
// `DumpModuleItem` is a Screen module for the storage scanner (not a modular
// storage card): its link is set by using the item on a scanner, its 28 ghost
// stacks choose which player stacks are "shown", and a click on its screen
// button injects every shown player stack into the linked scanner
// (`DumpScreenModule.mouseClick` → `injectStackFromScreen`). This port has no
// Screen block, so the ghost list and the click ride held-item commands (the
// crafting grid's and the tablet cycle's precedents); the rules below are the
// pure part of that behaviour.

/// The jar's dump screen module item (`DumpModuleItem`, registered in
/// `StorageScannerModule` as `dump_module`).
pub const DUMP_MODULE: &str = "rftoolsstorage:dump_module";

/// `DumpScreenModule.COLS * ROWS`: the module GUI's ghost stacks (7 by 4).
pub const DUMP_CELLS: usize = 28;

/// Whether `item` is the dump module.
#[must_use]
pub fn is_dump_module(item: &str) -> bool {
    item == DUMP_MODULE
}

/// Whether a player stack of `item` is shown by the dump module: upstream's
/// `isShown` without the tag branch — the item id matches one of the ghost
/// stacks (`ItemStack.isSameItem` compares items, not components or counts).
/// An empty ghost cell matches nothing, and an empty stack is never shown.
#[must_use]
pub fn dump_is_shown(shows: &[Option<String>], item: &str) -> bool {
    !item.is_empty() && shows.iter().flatten().any(|ghost| ghost == item)
}

/// Put `item` in the dump module's ghost cell `cell` (one-based, 1..=28;
/// `None` clears it), growing the list to [`DUMP_CELLS`] as upstream's fixed
/// 28 stacks do. Returns false — and changes nothing — outside that range.
pub fn dump_set_cell(shows: &mut Vec<Option<String>>, cell: usize, item: Option<String>) -> bool {
    if !(1..=DUMP_CELLS).contains(&cell) {
        return false;
    }
    shows.resize(DUMP_CELLS, None);
    shows[cell - 1] = item;
    true
}

/// Upstream's refusal when the module has no linked scanner position
/// (`DumpScreenModule.mouseClick`: `BlockPosTools.INVALID`).
#[must_use]
pub fn dump_not_linked_line() -> &'static str {
    "Module is not linked to storage scanner!"
}

/// The dumped summary: `dumped <item> x<count>, … (<after>/<max> FE)`.
#[must_use]
pub fn dump_dumped_line(dumped: &[(String, u32)], after: u32) -> String {
    let kinds: Vec<String> = dumped
        .iter()
        .map(|(item, count)| format!("{item} x{count}"))
        .collect();
    format!(
        "dumped {} ({after}/{SCANNER_MAX_ENERGY} FE)",
        kinds.join(", ")
    )
}

/// The refusal when no shown stack went in: `nothing to dump (<stored>/<max>
/// FE)`. Upstream is silent here (the stacks simply stay); the port's commands
/// always answer.
#[must_use]
pub fn dump_nothing_line(stored: u32) -> String {
    format!("nothing to dump ({stored}/{SCANNER_MAX_ENERGY} FE)")
}

/// The answer a ghost-cell write gives.
#[must_use]
pub fn dump_cell_line(cell: usize, item: Option<&str>) -> String {
    match item {
        Some(item) => format!("dump cell {cell} shows {item}"),
        None => format!("dump cell {cell} cleared"),
    }
}

/// The answer the matching-tag toggle gives.
#[must_use]
pub fn dump_tag_line(on: bool) -> String {
    if on {
        "matching tag on".to_owned()
    } else {
        "matching tag off".to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A kind whose identity and label are the same item id.
    fn plain(item: &str) -> Kind {
        Kind {
            key: item.to_owned(),
            label: item.to_owned(),
        }
    }

    fn stone() -> Kind {
        plain("minecraft:stone")
    }

    fn dirt() -> Kind {
        plain("minecraft:dirt")
    }

    fn locked(tier: u8) -> Storage {
        let mut storage = Storage::with_tier(tier);
        assert!(storage.toggle_lock(), "a module lets the storage lock");
        storage
    }

    #[test]
    fn the_tier_table_is_the_jars_maxsize() {
        // StorageModuleItem.MAXSIZE = {100, 200, 300, 500, 0, 0, -1}.
        assert_eq!(TIER_SLOTS, [100, 200, 300, 500]);
        assert_eq!(module_tier("rftoolsstorage:storage_module0"), Some(0));
        assert_eq!(module_tier("rftoolsstorage:storage_module3"), Some(3));
        assert_eq!(module_tier("rftoolsstorage:storage_module6"), None);
        assert_eq!(module_tier("minecraft:chest"), None);
    }

    #[test]
    fn a_tier_one_storage_holds_six_thousand_four_hundred_stone() {
        // 100 slots x min(64, the item's stack size).
        assert_eq!(capacity(100, 64), 6_400);
        assert_eq!(capacity(100, 16), 1_600);
        assert_eq!(capacity(100, 1), 100);
        assert_eq!(capacity(0, 64), 0);
    }

    #[test]
    fn a_fresh_storage_has_no_module_and_stores_nothing() {
        let mut storage = Storage::empty();
        assert!(!storage.accepts());
        assert_eq!(storage.slot_count(), 0);
        assert_eq!(storage.insert(&stone(), 64, 64), 0);
        assert_eq!(storage.total(), 0);
        assert_eq!(storage.state_word(), "no module");
    }

    #[test]
    fn a_module_goes_in_only_while_unlocked_and_only_once() {
        let mut storage = Storage::empty();
        assert!(!storage.toggle_lock(), "no module, no lock");
        assert!(storage.install(0));
        assert_eq!(storage.slot_count(), 100);
        assert_eq!(storage.state_word(), "unlocked");
        assert!(!storage.accepts(), "an unlocked storage is inert");
        assert!(!storage.install(1), "a module is already in place");
        assert!(storage.toggle_lock());
        assert_eq!(storage.state_word(), "locked");
        assert!(storage.accepts());
        assert!(!storage.install(1), "a locked storage takes no module");
        assert!(
            card_accepts(true, "rftoolsstorage:storage_module0"),
            "a card slot holding the module does not block a click elsewhere"
        );
    }

    #[test]
    fn an_unlocked_storage_refuses_insert_and_extract() {
        let mut storage = Storage::with_tier(0);
        assert_eq!(storage.insert(&stone(), 64, 64), 0);
        assert_eq!(storage.extract_first(64), None);
        assert!(storage.toggle_lock());
        assert_eq!(storage.insert(&stone(), 64, 64), 64);
        assert_eq!(storage.extract_first(64).map(|taken| taken.count), Some(64));
    }

    #[test]
    fn a_full_slot_opens_the_next_one_and_one_kind_stays_together() {
        let mut storage = locked(0);
        assert_eq!(storage.insert(&stone(), 64, 64), 64);
        assert_eq!(storage.insert(&stone(), 64, 64), 64);
        assert_eq!(storage.total(), 128);
        assert_eq!(storage.stacks_used(), 2, "two slots of one kind");
        assert_eq!(storage.slots[0].as_ref().map(|s| s.count), Some(64));
        assert_eq!(storage.slots[1].as_ref().map(|s| s.count), Some(64));
        assert_eq!(storage.insert(&dirt(), 64, 64), 64);
        assert_eq!(storage.stacks_used(), 3, "dirt takes the next slot");
        assert_eq!(storage.insert(&stone(), 64, 64), 64, "stone tops up");
        assert_eq!(
            storage.slots[3].as_ref().map(|s| s.kind.label.as_str()),
            Some("minecraft:stone")
        );
        assert_eq!(
            storage.slots[2].as_ref().map(|s| s.kind.label.as_str()),
            Some("minecraft:dirt")
        );
    }

    #[test]
    fn a_slot_never_holds_more_than_the_items_own_stack_size() {
        let mut storage = locked(0);
        assert_eq!(storage.insert(&stone(), 64, 16), 64);
        assert_eq!(storage.stacks_used(), 4, "64 of a 16-stack item: 4 slots");
        assert_eq!(storage.slots[3].as_ref().map(|s| s.count), Some(16));
        assert_eq!(storage.insert(&stone(), 1, 16), 1);
        assert_eq!(storage.stacks_used(), 5);
    }

    #[test]
    fn two_kinds_with_the_same_item_id_but_other_components_stay_apart() {
        let mut storage = locked(0);
        let plain = plain("minecraft:diamond_sword");
        let named = Kind {
            key: "minecraft:diamond_sword|0|Some(compound)".to_owned(),
            label: "minecraft:diamond_sword".to_owned(),
        };
        assert_eq!(storage.insert(&plain, 1, 1), 1);
        assert_eq!(storage.insert(&named, 1, 1), 1);
        assert_eq!(storage.stacks_used(), 2, "different components, two slots");
        assert_eq!(
            storage.insert(&plain, 1, 1),
            1,
            "the same kind opens another slot"
        );
        assert_eq!(storage.stacks_used(), 3);
    }

    #[test]
    fn the_store_is_full_at_the_tier_capacity_and_refuses_more() {
        let mut storage = locked(0);
        for _ in 0..100 {
            assert_eq!(storage.insert(&stone(), 64, 64), 64);
        }
        assert_eq!(storage.total(), 6_400);
        assert_eq!(storage.capacity(64), 6_400);
        assert!(storage.is_full_for(&stone(), 64));
        assert_eq!(
            storage.insert(&stone(), 64, 64),
            0,
            "a full block refuses more"
        );
        assert!(
            storage.is_full_for(&dirt(), 64),
            "no empty slot for a new kind"
        );
        assert_eq!(storage.stacks_used(), 100);
    }

    #[test]
    fn a_part_full_store_takes_the_remainder_and_reports_it() {
        let mut storage = locked(0);
        for _ in 0..99 {
            storage.insert(&stone(), 64, 64);
        }
        storage.insert(&stone(), 32, 64);
        assert_eq!(storage.total(), 6_368);
        assert!(!storage.is_full_for(&stone(), 64));
        assert_eq!(storage.insert(&stone(), 64, 64), 32, "only 32 fit");
        assert_eq!(storage.total(), 6_400);
        assert_eq!(storage.insert(&stone(), 64, 64), 0);
    }

    #[test]
    fn extract_takes_a_stack_from_the_first_slot_in_order() {
        let mut storage = locked(0);
        storage.insert(&stone(), 64, 64);
        storage.insert(&dirt(), 32, 64);
        assert_eq!(
            storage.extract_first(64),
            Some(Taken {
                slot: 0,
                kind: stone(),
                count: 64
            })
        );
        assert_eq!(storage.stacks_used(), 1, "the emptied slot is free again");
        assert_eq!(
            storage.extract_first(64),
            Some(Taken {
                slot: 1,
                kind: dirt(),
                count: 32
            })
        );
        assert_eq!(storage.extract_first(64), None);
        assert_eq!(storage.total(), 0);
    }

    #[test]
    fn the_readout_names_the_amount_the_capacity_and_the_item() {
        let mut storage = locked(0);
        assert_eq!(storage.summary(64), "0/6400 empty");
        storage.insert(&stone(), 64, 64);
        assert_eq!(storage.summary(64), "64/6400 minecraft:stone");
        assert_eq!(storage.summary(16), "64/1600 minecraft:stone");
    }

    #[test]
    fn a_bigger_module_keeps_the_contents_and_a_smaller_one_truncates() {
        let mut storage = locked(1);
        assert_eq!(storage.slot_count(), 200);
        for _ in 0..150 {
            storage.insert(&stone(), 64, 64);
        }
        assert_eq!(storage.stacks_used(), 150);
        assert!(storage.toggle_lock());
        assert_eq!(storage.detach_module(), Some(1));
        assert_eq!(storage.slot_count(), 0, "no module, no capacity");
        assert_eq!(storage.total(), 0);
        // The contents are the block's, so a smaller module finds what fits.
        assert!(storage.install(0));
        assert_eq!(storage.slot_count(), 100);
        assert!(storage.toggle_lock());
        for _ in 0..100 {
            storage.insert(&stone(), 64, 64);
        }
        assert_eq!(storage.total(), 6_400);
    }

    #[test]
    fn the_padlock_needs_a_module_and_then_flips_the_lock() {
        let mut empty = Storage::empty();
        assert_eq!(lock_press(&mut empty), LockPress::NoModule);
        assert!(!empty.locked, "a module-less press changes nothing");
        let mut storage = Storage::with_tier(0);
        assert_eq!(lock_press(&mut storage), LockPress::Locked);
        assert!(storage.locked);
        assert!(storage.accepts(), "a locked storage with a module stores");
        assert_eq!(lock_press(&mut storage), LockPress::Unlocked);
        assert!(!storage.locked);
        assert!(!storage.accepts());
    }

    #[test]
    fn a_readout_or_lock_needs_an_operator_reach_or_the_same_level() {
        assert!(may_inspect(true, false, f64::MAX), "an operator");
        assert!(may_inspect(false, true, 5.0), "a player in reach");
        assert!(!may_inspect(false, true, 8.5), "out of reach");
        assert!(!may_inspect(false, false, 1.0), "another level");
    }

    #[test]
    fn the_scanner_belongs_to_whoever_placed_it() {
        // The stored owner decides: an operator drives any scanner, the placer
        // drives theirs anywhere in the level, nobody else — and a scanner with no
        // recorded owner (setblock, a piston, a pre-0.2.16 block) denies every
        // non-operator, reach or not.
        assert!(
            scanner_open(true, Some(7), Some(8), true, 1.0),
            "an operator drives another player's scanner"
        );
        assert!(
            scanner_open(false, Some(7), Some(7), true, 40.0),
            "the placer drives theirs from across the level"
        );
        assert!(
            !scanner_open(false, Some(7), Some(8), true, 1.0),
            "another player standing beside it may not"
        );
        assert!(
            !scanner_open(false, Some(7), Some(7), false, 1.0),
            "not from another level either"
        );
        assert!(
            !scanner_open(false, None, Some(8), true, 5.0),
            "an ownerless (pre-0.2.16/setblock) scanner denies a non-operator even in reach"
        );
        assert!(
            scanner_open(true, None, Some(8), true, 40.0),
            "an operator still drives an ownerless scanner from anywhere"
        );
        assert!(
            !scanner_open(false, None, None, true, 5.0),
            "no caller identity never opens an ownerless scanner"
        );
    }

    #[test]
    fn a_carried_slot_comes_back_clamped_and_only_where_the_block_has_one() {
        // A break moves the container's stacks aside and the item carries them;
        // placing it back writes them into the block's own slots, the card slot
        // included, clamped the way the engine clamps any write (slice 4).
        assert!(carried_slot_in(100, 100, 0));
        assert!(carried_slot_in(100, 100, 99));
        assert!(
            carried_slot_in(100, 100, 100),
            "the card slot's module travels with the contents"
        );
        assert!(
            !carried_slot_in(100, 100, 101),
            "nothing past the container comes back"
        );
        assert_eq!(restored_count(64, 64), 64);
        assert_eq!(
            restored_count(200, 64),
            64,
            "a doctored count cannot overflow a slot"
        );
        assert_eq!(
            restored_count(64, 16),
            16,
            "a slot holds at most the item's own stack size"
        );
        assert_eq!(restored_count(200, 1), 1, "a module stays one");
        assert_eq!(
            restored_count(1, 0),
            1,
            "a nonsense stack size still keeps one"
        );
    }

    #[test]
    fn the_grid_takes_a_stack_only_when_locked_and_in_a_slot_of_its_own() {
        // Upstream's `Slot.mayPlace` on the storage grid: `!isLocked()` first,
        // then the handler's `isItemValid` (empty, or the same item and components).
        assert!(
            slot_accepts(true, None, "minecraft:stone"),
            "a locked, empty slot takes a stack"
        );
        assert!(
            !slot_accepts(false, None, "minecraft:stone"),
            "an unlocked storage stores nothing, whatever the slot holds"
        );
        assert!(
            !slot_accepts(true, Some("minecraft:dirt"), "minecraft:stone"),
            "one kind a slot: a slot holding dirt takes no stone"
        );
        assert!(
            slot_accepts(true, Some("minecraft:stone"), "minecraft:stone"),
            "a slot tops up its own kind"
        );
    }

    #[test]
    fn the_card_slot_takes_a_module_and_never_blocks_another_slot() {
        // Upstream's card-slot `mayPlace`: a StorageModuleItem, while unlocked. The
        // occupied case answers true so the engine's plan for another slot's click
        // is not blocked by it (`notes.md`).
        assert!(card_accepts(false, "rftoolsstorage:storage_module0"));
        assert!(
            !card_accepts(false, "minecraft:stone"),
            "no stack in the card slot"
        );
        assert!(
            !card_accepts(false, "rftoolsstorage:dump_module"),
            "a screen module is not a storage module"
        );
        assert!(
            card_accepts(true, "minecraft:stone"),
            "an occupied card slot answers yes to anything"
        );
    }

    #[test]
    fn a_module_id_round_trips_through_its_tier() {
        assert_eq!(module_id(0), "rftoolsstorage:storage_module0");
        for tier in 0..=3 {
            assert_eq!(module_tier(&module_id(tier)), Some(tier), "tier {tier}");
        }
    }

    #[test]
    fn a_removed_module_hides_the_contents_and_its_return_finds_them() {
        let mut storage = locked(0);
        assert_eq!(storage.insert(&stone(), 64, 64), 64);
        assert!(storage.toggle_lock());
        assert_eq!(storage.detach_module(), Some(0));
        assert!(storage.tier.is_none());
        assert!(!storage.locked, "a storage with no module is never locked");
        assert!(!storage.accepts());
        assert_eq!(storage.slot_count(), 0, "no module, no capacity");
        assert_eq!(storage.total(), 0, "the contents wait for a module");
        assert_eq!(storage.summary(64), "0/0 empty");
        assert_eq!(
            storage.insert(&dirt(), 64, 64),
            0,
            "no module stores nothing"
        );
        assert!(storage.install(0), "no lock stops the module coming back");
        assert_eq!(storage.slot_count(), 100);
        assert!(storage.toggle_lock());
        assert_eq!(storage.total(), 64, "the module finds the contents it left");
        assert_eq!(storage.summary(64), "64/6400 minecraft:stone");
    }

    #[test]
    fn a_moduleless_storage_reads_as_empty_whatever_the_block_holds() {
        let contents = vec![
            Some(Slot {
                kind: stone(),
                count: 64,
            }),
            None,
        ];
        let storage = Storage::from_block(None, false, contents);
        assert_eq!(storage.slots.len(), 2, "the block still holds them");
        assert_eq!(storage.slot_count(), 0);
        assert_eq!(storage.capacity(64), 0);
        assert_eq!(storage.total(), 0);
        assert_eq!(storage.stacks_used(), 0);
        assert_eq!(storage.summary(64), "0/0 empty");
        assert_eq!(storage.state_word(), "no module");
    }

    #[test]
    fn the_scanner_scans_a_cube_of_its_radius_and_nothing_outside_it() {
        // Upstream's `inRange`/`findInventories`: `pos - radius ..= pos + radius`
        // on every axis, a cube, not a sphere.
        let centre = [10, 64, -3];
        let near = scan_positions(centre, 1);
        assert_eq!(near.len(), 27, "a 3 x 3 x 3 box at the default radius");
        assert!(
            near.contains(&centre),
            "the scanner's own cell is in the walk"
        );
        assert!(near.contains(&[11, 65, -2]), "a corner of the box is in");
        assert!(
            !near.contains(&[12, 64, -3]),
            "two blocks away is outside radius 1"
        );
        let wider = scan_positions(centre, 2);
        assert_eq!(wider.len(), 125, "a 5 x 5 x 5 box");
        assert!(wider.contains(&[12, 66, -1]), "the box is a cube");
        assert!(
            !wider.contains(&[13, 64, -3]),
            "three away is outside radius 2"
        );
    }

    #[test]
    fn the_scanners_radius_is_the_gui_sliders_one_to_twenty() {
        // `StorageScannerData.DEFAULT.radius` = 1; the GUI's slider is 1..20
        // (0 only with XNet, which this pin does not have).
        assert_eq!(SCANNER_DEFAULT_RADIUS, 1);
        assert_eq!(SCANNER_MIN_RADIUS, 1);
        assert_eq!(SCANNER_MAX_RADIUS, 20);
        assert_eq!(clamp_radius(0), 1, "below the slider's minimum");
        assert_eq!(clamp_radius(-3), 1);
        assert_eq!(clamp_radius(1), 1);
        assert_eq!(clamp_radius(20), 20);
        assert_eq!(clamp_radius(21), 20, "past the slider's maximum");
        assert_eq!(
            scanner_radius(None),
            SCANNER_DEFAULT_RADIUS,
            "an unscanned block scans its neighbours"
        );
        assert_eq!(scanner_radius(Some(3)), 3);
        assert_eq!(scanner_radius(Some(99)), 20);
    }

    #[test]
    fn a_scan_costs_the_request_price_and_refuses_below_it() {
        // The jar's config defaults: scannerMaxRF 50,000, scannerRFPerTick 500,
        // rfPerRequest 100, rfPerInsert 20.
        assert_eq!(SCANNER_MAX_ENERGY, 50_000);
        assert_eq!(SCANNER_RECEIVE_PER_TICK, 500);
        assert_eq!(SCANNER_RF_PER_REQUEST, 100);
        assert_eq!(SCANNER_RF_PER_INSERT, 20);
        assert_eq!(
            spend_power(0, SCANNER_RF_PER_REQUEST),
            None,
            "an empty buffer scans nothing"
        );
        assert_eq!(
            spend_power(99, SCANNER_RF_PER_REQUEST),
            None,
            "one short is still no scan"
        );
        assert_eq!(
            spend_power(100, SCANNER_RF_PER_REQUEST),
            Some(0),
            "the last 100 buy one scan"
        );
        assert_eq!(
            spend_power(5_000, SCANNER_RF_PER_REQUEST),
            Some(4_900),
            "a scan takes its price"
        );
    }

    #[test]
    fn the_scanner_config_defaults_are_upstreams() {
        // StorageScannerConfiguration on NeoForge's SERVER spec.
        let config = ScannerConfig::default();
        assert_eq!(config.rf_per_request, 100);
        assert_eq!(config.rf_per_insert, 20);
        assert!(config.request_straight_to_inventory);
    }

    #[test]
    fn the_scanner_config_reads_its_section() {
        let text = "\
# a hand-edited file
[storagescanner]
rfPerRequest = 250   # more expensive
rfPerInsert = 30
requestStraightToInventory = false
";
        let config = parse_scanner_config(text);
        assert_eq!(config.rf_per_request, 250);
        assert_eq!(config.rf_per_insert, 30);
        assert!(!config.request_straight_to_inventory);
    }

    #[test]
    fn the_scanner_config_keeps_defaults_for_other_sections_unknown_keys_and_bad_values() {
        let text = "\
[storage]
rfPerRequest = 999
[storagescanner]
rfPerRequest = -5
rfPerInsert = not a number
requestStraightToInventory = maybe
unrelated = 1
this line has no assignment
";
        let config = parse_scanner_config(text);
        assert_eq!(
            config.rf_per_request, 0,
            "an out-of-range int clamps into upstream's 0..=MAX"
        );
        assert_eq!(
            config.rf_per_insert, 20,
            "a malformed int keeps the default"
        );
        assert!(
            config.request_straight_to_inventory,
            "a malformed bool keeps the default"
        );
        let huge = parse_scanner_config("[storagescanner]\nrfPerRequest = 99999999999\n");
        assert_eq!(huge.rf_per_request, i32::MAX as u32);
    }

    #[test]
    fn the_scanner_config_text_round_trips() {
        assert_eq!(
            parse_scanner_config(&scanner_config_text(ScannerConfig::DEFAULT)),
            ScannerConfig::DEFAULT
        );
        let edited = ScannerConfig {
            rf_per_request: 7,
            rf_per_insert: 0,
            request_straight_to_inventory: false,
        };
        assert_eq!(parse_scanner_config(&scanner_config_text(edited)), edited);
    }

    #[test]
    fn a_scan_costs_the_configured_request_price() {
        assert_eq!(spend_power(5_000, 250), Some(4_750));
        assert_eq!(
            spend_power(249, 250),
            None,
            "one short of the configured price"
        );
        assert_eq!(
            request_price(true, 250),
            25,
            "a tenth of the configured price"
        );
        assert_eq!(request_price(false, 250), 250);
        assert_eq!(give_price(250), 250);
        assert_eq!(insert_price(30), 30);
        assert_eq!(
            inject_plan(5_000, true, true, 30),
            vec![InjectSlot::In, InjectSlot::Auto]
        );
        assert_eq!(inject_plan(29, true, true, 30), Vec::new());
    }

    #[test]
    fn the_scan_counts_each_kind_once_across_the_inventories_it_found() {
        let merged = merge_counts(&[
            ("minecraft:stone".to_owned(), 64),
            ("minecraft:dirt".to_owned(), 3),
            ("minecraft:stone".to_owned(), 32),
        ]);
        assert_eq!(merged.len(), 2, "one entry a kind");
        assert_eq!(
            merged[0].item, "minecraft:stone",
            "the walk's first-seen order is the base the amount sort's stability keeps"
        );
        assert_eq!(merged[0].count, 96, "64 + 32, the whole count");
        assert_eq!(merged[1].item, "minecraft:dirt");
        let found = sort_found(SortingMode::Name, &merged);
        assert_eq!(
            found[0].item, "minecraft:dirt",
            "the default NAME order is the item id's"
        );
        assert_eq!(found[1].item, "minecraft:stone");
        assert!(
            merge_counts(&[]).is_empty(),
            "nothing found, nothing listed"
        );
    }

    #[test]
    fn the_scan_reply_names_the_items_and_the_energy_left_or_the_missing_power() {
        let found = merge_counts(&[("minecraft:stone".to_owned(), 64)]);
        assert_eq!(
            scan_line(4_900, &found),
            "minecraft:stone 64 (4900/50000 FE)"
        );
        assert_eq!(
            scan_line(4_900, &[]),
            "empty (4900/50000 FE)",
            "an empty scan still says what it cost"
        );
        assert_eq!(no_power_line(99), "no power (99/50000 FE)");
    }

    #[test]
    fn a_tick_drains_the_gui_slot_first_and_the_automation_slot_second_at_a_price_each() {
        // `StorageScannerTileEntity.tickServer`: the GUI input first, then the auto
        // input; each non-empty slot is one `rfPerInsert` attempt, and a buffer that
        // cannot pay for a step returns from the whole tick.
        assert_eq!(SCANNER_SLOTS, 3);
        assert_eq!(
            (SCANNER_IN_SLOT, SCANNER_OUT_SLOT, SCANNER_AUTO_SLOT),
            (0, 1, 2),
            "the jar's SLOT_IN, SLOT_OUT and SLOT_IN_AUTO"
        );
        assert_eq!(InjectSlot::In.index(), SCANNER_IN_SLOT);
        assert_eq!(InjectSlot::Auto.index(), SCANNER_AUTO_SLOT);
        assert_eq!(SCANNER_RF_PER_INSERT, 20, "one attempt costs rfPerInsert");
        assert_eq!(
            inject_plan(5_000, false, false, SCANNER_RF_PER_INSERT),
            Vec::new(),
            "nothing to route costs nothing"
        );
        assert_eq!(
            inject_plan(5_000, true, false, SCANNER_RF_PER_INSERT),
            vec![InjectSlot::In],
            "the GUI slot is the tick's first step"
        );
        assert_eq!(
            inject_plan(5_000, false, true, SCANNER_RF_PER_INSERT),
            vec![InjectSlot::Auto],
            "with the GUI slot empty the auto slot gets the first price"
        );
        assert_eq!(
            inject_plan(40, true, true, SCANNER_RF_PER_INSERT),
            vec![InjectSlot::In, InjectSlot::Auto],
            "two filled slots are two attempts in one tick"
        );
        assert_eq!(
            inject_plan(20, true, true, SCANNER_RF_PER_INSERT),
            vec![InjectSlot::In],
            "one price buys one attempt: the auto slot waits for the next tick"
        );
        assert_eq!(
            inject_plan(19, true, true, SCANNER_RF_PER_INSERT),
            Vec::new(),
            "one short is no attempt at all"
        );
        assert_eq!(
            inject_plan(0, true, false, SCANNER_RF_PER_INSERT),
            Vec::new(),
            "an empty buffer routes nothing"
        );
        assert_eq!(
            inject_plan(19, false, true, SCANNER_RF_PER_INSERT),
            Vec::new(),
            "a buffer that cannot pay stops the tick before the auto slot"
        );
    }

    #[test]
    fn the_inject_walk_skips_its_own_cell_and_another_scanner() {
        // Upstream's `injectStackInternal` filters `!p.equals(getBlockPos())`, and its
        // `inventories` list holds no `StorageScannerTileEntity`.
        let centre = [10, 64, -3];
        assert!(
            !injectable_at(centre, centre, false),
            "the scanner never pushes into its own container"
        );
        assert!(
            injectable_at(centre, [12, 64, -3], false),
            "a chest two away is a target"
        );
        assert!(
            !injectable_at(centre, [11, 64, -3], true),
            "another storage scanner is skipped"
        );
        assert!(
            injectable_at(centre, [11, 64, -3], false),
            "the same cell is a target once no scanner stands there"
        );
    }

    #[test]
    fn a_request_with_a_count_costs_a_tenth_and_the_default_asks_a_whole_stack() {
        // `requestStack`: `rf = rfPerRequest; if (amount >= 0) rf /= 10; if (amount
        // == -1) amount = requested.getMaxStackSize();`
        assert_eq!(
            request_price(true, SCANNER_RF_PER_REQUEST),
            10,
            "an explicit count is cheaper"
        );
        assert_eq!(
            request_price(false, SCANNER_RF_PER_REQUEST),
            100,
            "a whole-stack request is the full price"
        );
        assert_eq!(
            request_amount(None, 64),
            Some(64),
            "no count asks a whole stack"
        );
        assert_eq!(request_amount(Some(32), 64), Some(32));
        assert_eq!(
            request_amount(Some(0), 64),
            None,
            "a count of 0 pulls nothing"
        );
        assert_eq!(
            request_amount(Some(99), 64),
            Some(64),
            "a request is at most one stack"
        );
        assert_eq!(
            request_amount(None, 16),
            Some(16),
            "an item's own stack size caps it"
        );
    }

    #[test]
    fn a_request_refuses_an_out_slot_of_another_kind_or_a_full_one() {
        // Upstream's out-slot guard runs before the walk: `!isSameItemSameComponents`
        // and `getCount() >= getMaxStackSize()` both `return`.
        assert_eq!(
            out_slot_room(None, 64),
            Some(64),
            "an empty out slot has a stack of room"
        );
        assert_eq!(
            out_slot_room(Some((true, 32)), 64),
            Some(32),
            "the same kind leaves its free room"
        );
        assert_eq!(
            out_slot_room(Some((true, 64)), 64),
            None,
            "a full out slot refuses"
        );
        assert_eq!(
            out_slot_room(Some((false, 1)), 64),
            None,
            "another kind refuses the request"
        );
    }

    #[test]
    fn a_request_charges_only_what_it_pulled_and_only_with_the_power_to_pay() {
        assert_eq!(
            request_charge(5_000, 10, 32, Delivery::Delivered),
            RequestCharge::Paid(4_990)
        );
        assert_eq!(
            request_charge(9, 10, 32, Delivery::Delivered),
            RequestCharge::NoPower,
            "one short of the price is no request"
        );
        assert_eq!(
            request_charge(5_000, 10, 0, Delivery::Delivered),
            RequestCharge::Nothing,
            "nothing pulled, nothing charged"
        );
        assert_eq!(
            request_charge(10, 10, 1, Delivery::Delivered),
            RequestCharge::Paid(0),
            "the last ten buy a request"
        );
        assert_eq!(
            request_line(32, "minecraft:stone", 4_990),
            "pulled 32 minecraft:stone (4990/50000 FE)"
        );
        assert_eq!(
            request_no_power_line(9, 10, 32, "minecraft:stone"),
            "not enough power for 32 minecraft:stone: costs 10, have 9/50000 FE"
        );
        assert_eq!(
            request_nothing_line(5_000, "minecraft:dirt"),
            "nothing to pull for minecraft:dirt (5000/50000 FE)"
        );
        assert_eq!(
            request_out_slot_line(5_000, "minecraft:dirt"),
            "the out slot holds minecraft:dirt; request refused (5000/50000 FE)"
        );
    }

    #[test]
    fn a_delivery_that_failed_costs_nothing_and_takes_nothing() {
        // The find: a failed delivery left the items pulled out of the chest and
        // the price paid. The walk's transaction puts the items back, and the price
        // is computed from what was delivered, so a refused give or a refused
        // out-slot write costs nothing.
        assert_eq!(
            request_charge(5_000, 10, 32, Delivery::Refused),
            RequestCharge::Nothing,
            "a refused delivery is never paid for"
        );
        assert_eq!(
            request_charge(5_000, 10, 32, Delivery::Delivered),
            RequestCharge::Paid(4_990),
            "what reached the player is paid for"
        );
        assert_eq!(
            request_charge(9, 10, 32, Delivery::Refused),
            RequestCharge::NoPower,
            "the buffer is still checked before the walk"
        );
    }

    #[test]
    fn a_scanned_cell_must_be_one_the_caller_may_act_at_and_must_be_unlocked() {
        // Two separate refusals: a caller the engine's own `mayUseItemAt` refuses
        // at that cell (a spectator, an adventure player without a matching
        // `can_place_on`), and a container carrying the vanilla `Lock`, which
        // opens only for a matching item in hand and can present no key to a
        // scanner. Everything else is a cell the walk may use.
        assert!(
            target_open(true, false, true),
            "an allowed, unlocked, authorized inventory is a target"
        );
        assert!(
            !target_open(true, true, true),
            "a locked container is closed to the scanner"
        );
        assert!(
            !target_open(false, false, true),
            "a caller who may not act at the cell is refused"
        );
        assert!(
            !target_open(false, true, true),
            "both refusals at once are no target"
        );
        assert!(
            !target_open(true, false, false),
            "an out-of-reach non-operator target is refused even when mayUseItemAt passes"
        );
        assert!(
            !target_open(true, true, false),
            "unauthorized and locked together are no target"
        );
    }

    #[test]
    fn a_request_never_gives_the_out_slots_own_stack_to_the_player() {
        // The out slot holds 5 stone of the requested kind; the walk pulls 10
        // more. The player receives exactly the 10 pulled; only the out-slot
        // fallback carries the slot's own 5 plus the 10.
        assert_eq!(
            delivery_counts(10, 5),
            (10, 15),
            "player gets pulled only; out slot gets its own plus pulled"
        );
        assert_eq!(delivery_counts(10, 0), (10, 10), "an empty out slot");
        assert_eq!(
            delivery_counts(0, 5),
            (0, 5),
            "nothing pulled, nothing given"
        );
    }

    #[test]
    fn a_give_is_the_full_price_whether_it_hands_over_one_item_or_a_stack() {
        // `giveToPlayerFromScreen`: one `consumeEnergy(rfPerRequest)` after a give that
        // took something, whatever `single` is; `cnt = {single ? 1 : the stack size}`.
        assert_eq!(
            give_price(SCANNER_RF_PER_REQUEST),
            100,
            "a give is rfPerRequest"
        );
        assert_eq!(
            give_price(SCANNER_RF_PER_REQUEST),
            request_price(false, SCANNER_RF_PER_REQUEST),
            "a give costs what a whole-stack request costs"
        );
        assert_ne!(
            give_price(SCANNER_RF_PER_REQUEST),
            request_price(true, SCANNER_RF_PER_REQUEST),
            "a give has no tenth-price mode"
        );
        assert_eq!(give_amount(GiveAmount::Single, 64), 1, "single is one item");
        assert_eq!(give_amount(GiveAmount::Stack, 64), 64, "a whole stack");
        assert_eq!(
            give_amount(GiveAmount::Stack, 16),
            16,
            "the item's own stack size"
        );
        assert_eq!(
            give_amount(GiveAmount::Stack, 999),
            64,
            "never past SLOT_LIMIT"
        );
        assert_eq!(
            request_charge(
                5_000,
                give_price(SCANNER_RF_PER_REQUEST),
                64,
                Delivery::Delivered
            ),
            RequestCharge::Paid(4_900),
            "a give of 64 off 5,000 leaves 4,900"
        );
        assert_eq!(
            request_charge(
                99,
                give_price(SCANNER_RF_PER_REQUEST),
                64,
                Delivery::Delivered
            ),
            RequestCharge::NoPower,
            "the price is checked before anything is pulled"
        );
    }

    #[test]
    fn the_give_reply_names_what_was_given_or_refuses_an_empty_walk() {
        assert_eq!(
            gave_line(64, "minecraft:stone", 4_900),
            "gave 64 minecraft:stone (4900/50000 FE)"
        );
        assert_eq!(
            give_nothing_line(4_800, "minecraft:dirt"),
            "nothing to give for minecraft:dirt (4800/50000 FE)"
        );
    }

    #[test]
    fn a_screen_insert_costs_one_rf_per_insert_and_only_when_the_stack_emptied() {
        // `injectStackFromScreen`: `if (getStoredPower() < rfPerInsert) return stack;`
        // then `stack = injectStackInternal(...); if (stack.isEmpty())
        // consumeEnergy(rfPerInsert);` — a partial insert spends nothing.
        assert_eq!(
            insert_price(SCANNER_RF_PER_INSERT),
            20,
            "an insert is rfPerInsert"
        );
        assert_eq!(
            insert_charge(5_000, insert_price(SCANNER_RF_PER_INSERT), true),
            InsertCharge::Paid(4_980),
            "the whole stack emptied -> one rfPerInsert"
        );
        assert_eq!(
            insert_charge(5_000, insert_price(SCANNER_RF_PER_INSERT), false),
            InsertCharge::Free(5_000),
            "a partial insert is free"
        );
        assert_eq!(
            insert_charge(19, insert_price(SCANNER_RF_PER_INSERT), true),
            InsertCharge::NoPower,
            "19 FE cannot pay one insert, and the check is before the walk"
        );
        assert_eq!(
            insert_charge(20, insert_price(SCANNER_RF_PER_INSERT), true),
            InsertCharge::Paid(0),
            "20 FE pays exactly one insert"
        );
        assert_eq!(
            insert_amount(None, 64),
            Some(64),
            "no count inserts the stack the player hands over"
        );
        assert_eq!(
            insert_amount(Some(10), 64),
            Some(10),
            "an explicit count inserts that many"
        );
        assert_eq!(
            insert_amount(Some(200), 64),
            Some(64),
            "never more than the stack the player holds"
        );
        assert_eq!(
            insert_amount(Some(0), 64),
            None,
            "a count of 0 inserts nothing"
        );
    }

    #[test]
    fn the_insert_reply_names_what_went_in_and_what_did_not() {
        assert_eq!(
            insert_line(64, "minecraft:stone", 4_980),
            "inserted 64 minecraft:stone (4980/50000 FE)"
        );
        assert_eq!(
            insert_partial_line(0, 64, "minecraft:stone", 5_000),
            "inserted 0 of 64 minecraft:stone; the rest stays with you, no charge (5000/50000 FE)"
        );
        assert_eq!(
            insert_nothing_line(5_000, "minecraft:stone"),
            "nothing to insert for minecraft:stone (5000/50000 FE)"
        );
        assert_eq!(
            no_routable_line(5_000),
            "there are no routable inventories (5000/50000 FE)"
        );
    }

    #[test]
    fn a_search_word_matches_the_name_case_insensitively() {
        assert!(
            matches_search("dirt", "minecraft", "Dirt"),
            "the hover name is compared lower-cased"
        );
        assert!(
            matches_search("STONE", "minecraft", "Stone"),
            "the search is lower-cased too"
        );
        assert!(
            matches_search("ak lo", "minecraft", "Oak Log"),
            "a word is a contains, not a whole-name match"
        );
        assert!(
            !matches_search("dirt", "minecraft", "Stone"),
            "a word no name holds matches nothing"
        );
    }

    #[test]
    fn a_search_that_starts_with_at_matches_the_namespace_by_prefix() {
        assert!(
            matches_search("@minecraft", "minecraft", "Stone"),
            "@modid tests the namespace"
        );
        assert!(
            matches_search("@mine", "minecraft", "Stone"),
            "upstream uses startsWith, so a namespace prefix matches"
        );
        assert!(
            !matches_search("@craft", "minecraft", "Stone"),
            "a namespace substring that is not a prefix does not match"
        );
        assert!(
            !matches_search("@nomatch", "minecraft", "Stone"),
            "an unknown namespace matches nothing"
        );
    }

    #[test]
    fn every_search_word_must_match_and_an_empty_search_matches_everything() {
        assert!(
            matches_search("", "minecraft", "Stone"),
            "an empty search is getMatcher's s -> true"
        );
        assert!(
            matches_search("   ", "minecraft", "Stone"),
            "whitespace only is an empty search"
        );
        assert!(
            matches_search("@minecraft stone", "minecraft", "Stone"),
            "two words that both match pass"
        );
        assert!(
            !matches_search("@minecraft dirt", "minecraft", "Stone"),
            "one word that does not match fails the whole search"
        );
        assert!(
            !matches_search("stone dirt", "minecraft", "Stone"),
            "every word is ANDed, not ORed"
        );
    }

    #[test]
    fn the_search_name_comes_from_the_item_ids_path() {
        assert_eq!(
            search_name("minecraft:oak_log"),
            "oak log",
            "the path's underscores are spaces"
        );
        assert_eq!(search_name("minecraft:stone"), "stone");
        assert_eq!(
            search_namespace("rftoolsstorage:storage_scanner"),
            "rftoolsstorage"
        );
        assert_eq!(
            search_namespace("minecraft:stone"),
            "minecraft",
            "@minecraft is the namespace of every vanilla item"
        );
        assert_eq!(
            search_namespace("stone"),
            "minecraft",
            "an id without a namespace is the default one"
        );
        assert_eq!(search_name("stone"), "stone");
    }

    #[test]
    fn the_list_modes_are_the_gui_s_five_choices_and_default_to_name() {
        // SortingMode, verbatim: the labels are the GUI's choice text and the
        // saved value is the enum's serialized name (StorageScannerData.CODEC).
        assert_eq!(SortingMode::AmountAscending.description(), "Amount+");
        assert_eq!(SortingMode::AmountDescending.description(), "Amount-");
        assert_eq!(SortingMode::Mod.description(), "Mod");
        assert_eq!(SortingMode::Tag.description(), "Tag");
        assert_eq!(SortingMode::Name.description(), "Name");
        assert_eq!(
            SortingMode::AmountDescending.serialized_name(),
            "AMOUNT_DESCENDING"
        );
        assert_eq!(SortingMode::Mod.serialized_name(), "MOD");
        assert_eq!(
            SortingMode::from_description("Amount-"),
            Some(SortingMode::AmountDescending),
            "the command takes the GUI's label"
        );
        assert_eq!(
            SortingMode::from_description("Name"),
            Some(SortingMode::Name)
        );
        assert_eq!(
            SortingMode::from_description("name"),
            None,
            "byDescription is exact, not case-insensitive"
        );
        assert_eq!(SortingMode::from_description("Bogus"), None);
        assert_eq!(
            SortingMode::from_saved(None),
            SortingMode::Name,
            "StorageScannerData.DEFAULT.sortingMode is NAME"
        );
        assert_eq!(SortingMode::from_saved(Some("MOD")), SortingMode::Mod);
        assert_eq!(
            SortingMode::from_saved(Some("NOPE")),
            SortingMode::Name,
            "an unknown saved value is the default"
        );
        assert_eq!(
            SortingMode::from_saved(Some("TAG")),
            SortingMode::Tag,
            "a saved TAG reads back as Tag at this pin (slice 27)"
        );
    }

    #[test]
    fn the_scan_list_sorts_by_the_chosen_mode() {
        let walk = merge_counts(&[
            ("minecraft:stone".to_owned(), 32),
            ("minecraft:dirt".to_owned(), 64),
            ("rftoolsstorage:storage_module0".to_owned(), 1),
        ]);
        assert_eq!(
            walk.iter()
                .map(|entry| entry.item.as_str())
                .collect::<Vec<_>>(),
            [
                "minecraft:stone",
                "minecraft:dirt",
                "rftoolsstorage:storage_module0"
            ],
            "merge_counts keeps the walk's first-seen order"
        );
        let items = |mode: SortingMode| {
            sort_found(mode, &walk)
                .into_iter()
                .map(|entry| (entry.item, entry.count))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            items(SortingMode::AmountAscending),
            vec![
                ("rftoolsstorage:storage_module0".to_owned(), 1),
                ("minecraft:stone".to_owned(), 32),
                ("minecraft:dirt".to_owned(), 64),
            ],
            "Amount+ is the count ascending"
        );
        assert_eq!(
            items(SortingMode::AmountDescending),
            vec![
                ("minecraft:dirt".to_owned(), 64),
                ("minecraft:stone".to_owned(), 32),
                ("rftoolsstorage:storage_module0".to_owned(), 1),
            ],
            "Amount- is the count descending"
        );
        assert_eq!(
            items(SortingMode::Name),
            vec![
                ("minecraft:dirt".to_owned(), 64),
                ("minecraft:stone".to_owned(), 32),
                ("rftoolsstorage:storage_module0".to_owned(), 1),
            ],
            "Name is the item id's order"
        );
        assert_eq!(
            items(SortingMode::Mod),
            vec![
                ("minecraft:dirt".to_owned(), 64),
                ("minecraft:stone".to_owned(), 32),
                ("rftoolsstorage:storage_module0".to_owned(), 1),
            ],
            "Mod groups minecraft before rftoolsstorage"
        );
    }

    #[test]
    fn find_largest_tag_picks_the_tag_with_the_most_members() {
        // minecraft:iron_pickaxe's tags at 26.3, in the pin's name order with
        // their expanded member counts (pre-play derivation, slice 27 log):
        // the largest is enchantable/vanishing (92), not the first tag.
        let pickaxe: [(&str, usize); 7] = [
            ("minecraft:breaks_decorated_pots", 37),
            ("minecraft:cluster_max_harvestables", 7),
            ("minecraft:enchantable/durability", 83),
            ("minecraft:enchantable/mining", 29),
            ("minecraft:enchantable/mining_loot", 28),
            ("minecraft:enchantable/vanishing", 92),
            ("minecraft:pickaxes", 7),
        ];
        assert_eq!(
            largest_tag("minecraft:iron_pickaxe", &pickaxe),
            "minecraft:enchantable/vanishing",
            "most members wins, wherever it sits in the enumeration"
        );
        assert_eq!(
            largest_tag(
                "minecraft:coal",
                &[
                    ("minecraft:coals", 2),
                    ("minecraft:furnace_minecart_fuel", 2),
                ]
            ),
            "minecraft:coals",
            "a tie keeps the first maximum (strict >, as upstream's loop)"
        );
        assert_eq!(
            largest_tag("minecraft:egg", &[("minecraft:eggs", 3)]),
            "minecraft:eggs",
            "a single tag is the largest"
        );
        assert_eq!(
            largest_tag("rftoolsstorage:storage_module0", &[]),
            "rftoolsstorage:storage_module0",
            "no tags sorts by the item's own id (Tools.getId)"
        );
    }

    #[test]
    fn the_tag_sort_orders_by_each_kinds_largest_tag() {
        // The slice-27 rig's derived largest tags (prepared 26.3 tag data):
        // candle->candles, coal->coals, egg->eggs, iron_pickaxe->
        // enchantable/vanishing, apple->horse_food, lantern->lanterns,
        // oak_slab->slabs, storage_module0->its own id (untagged).
        let key = |item: &str| match item {
            "minecraft:candle" => "minecraft:candles".to_owned(),
            "minecraft:coal" => "minecraft:coals".to_owned(),
            "minecraft:egg" => "minecraft:eggs".to_owned(),
            "minecraft:iron_pickaxe" => "minecraft:enchantable/vanishing".to_owned(),
            "minecraft:apple" => "minecraft:horse_food".to_owned(),
            "minecraft:lantern" => "minecraft:lanterns".to_owned(),
            "minecraft:oak_slab" => "minecraft:slabs".to_owned(),
            other => other.to_owned(),
        };
        let found = merge_counts(&[
            ("minecraft:oak_slab".to_owned(), 1),
            ("rftoolsstorage:storage_module0".to_owned(), 1),
            ("minecraft:apple".to_owned(), 1),
            ("minecraft:iron_pickaxe".to_owned(), 1),
            ("minecraft:coal".to_owned(), 1),
            ("minecraft:lantern".to_owned(), 1),
            ("minecraft:egg".to_owned(), 1),
            ("minecraft:candle".to_owned(), 1),
        ]);
        let tagged_sorted = sort_found_by_tag(&found, key);
        let tagged: Vec<&str> = tagged_sorted
            .iter()
            .map(|entry| entry.item.as_str())
            .collect();
        assert_eq!(
            tagged,
            [
                "minecraft:candle",
                "minecraft:coal",
                "minecraft:egg",
                "minecraft:iron_pickaxe",
                "minecraft:apple",
                "minecraft:lantern",
                "minecraft:oak_slab",
                "rftoolsstorage:storage_module0",
            ],
            "candles < coals < eggs < enchantable/vanishing < horse_food < lanterns < slabs < own id"
        );
        let named_sorted = sort_found(SortingMode::Name, &found);
        let named: Vec<&str> = named_sorted
            .iter()
            .map(|entry| entry.item.as_str())
            .collect();
        assert_ne!(
            tagged, named,
            "the Tag order is the mode, not the rig: Name starts at apple"
        );
        // Two kinds sharing a largest tag fall back to the item id.
        let pair = merge_counts(&[
            ("minecraft:oak_planks".to_owned(), 1),
            ("minecraft:birch_planks".to_owned(), 1),
        ]);
        let shared_sorted = sort_found_by_tag(&pair, |_| "minecraft:planks".to_owned());
        let shared: Vec<&str> = shared_sorted
            .iter()
            .map(|entry| entry.item.as_str())
            .collect();
        assert_eq!(
            shared,
            ["minecraft:birch_planks", "minecraft:oak_planks"],
            "a shared largest tag ties on the item id"
        );
    }

    #[test]
    fn a_fresh_scanners_star_list_is_empty_and_a_star_switches_one_cell() {
        let fresh: [[i32; 3]; 0] = [];
        assert!(
            !is_routable(&fresh, [8, 102, 3]),
            "StorageScannerTileEntity's routable set is a fresh HashSet: nothing is starred"
        );
        let starred = star(&fresh, [8, 102, 3], true);
        assert_eq!(starred, vec![[8, 102, 3]], "a press adds the cell");
        assert!(is_routable(&starred, [8, 102, 3]));
        assert!(!is_routable(&starred, [1, 2, 3]), "only the pressed cell");
        assert_eq!(
            star(&starred, [8, 102, 3], true),
            starred,
            "starring a starred cell changes nothing"
        );
        let other = star(&starred, [1, 2, 3], true);
        assert_eq!(
            other,
            vec![[8, 102, 3], [1, 2, 3]],
            "a second star keeps the first"
        );
        let unstarred = star(&other, [8, 102, 3], false);
        assert_eq!(unstarred, vec![[1, 2, 3]], "an off removes just that cell");
        assert_eq!(
            star(&fresh, [8, 102, 3], false),
            fresh,
            "un-starring an unstarred cell changes nothing"
        );
    }

    #[test]
    fn the_walk_skips_a_cell_that_is_not_starred() {
        let centre = [8, 102, 3];
        assert!(
            routing_target(centre, [10, 102, 3], false, true),
            "a starred inventory in the box is routable"
        );
        assert!(
            !routing_target(centre, [10, 102, 3], false, false),
            "an unstarred inventory is not routable even though the scan lists it"
        );
        assert!(
            !routing_target(centre, centre, false, true),
            "the scanner's own cell is never routable"
        );
        assert!(
            !routing_target(centre, [9, 102, 3], true, true),
            "another storage scanner is never routable"
        );
    }

    #[test]
    fn the_star_reply_names_the_cell_and_its_state() {
        assert_eq!(routable_line([8, 102, 3], true), "routable 8 102 3 on");
        assert_eq!(routable_line([8, 102, 3], false), "routable 8 102 3 off");
    }

    #[test]
    fn the_export_choice_is_upstreams_exportc_flag_and_defaults_to_the_walk() {
        assert_eq!(ExportMode::from_word("current"), Some(ExportMode::Current));
        assert_eq!(ExportMode::from_word("first"), Some(ExportMode::First));
        assert_eq!(
            ExportMode::from_word("Current"),
            None,
            "the command's words are exact"
        );
        assert_eq!(ExportMode::from_word(""), None, "no word is no choice");
        assert_eq!(ExportMode::Current.word(), "current");
        assert_eq!(ExportMode::First.word(), "first");
        assert!(
            ExportMode::Current.saved(),
            "exportC true is the current-container choice"
        );
        assert!(
            !ExportMode::First.saved(),
            "StorageScannerData.DEFAULT is exportC false, the first routable container"
        );
        assert_eq!(ExportMode::from_saved(Some(true)), ExportMode::Current);
        assert_eq!(ExportMode::from_saved(Some(false)), ExportMode::First);
        assert_eq!(
            ExportMode::from_saved(None),
            ExportMode::First,
            "a block that was never given the flag is the default"
        );
    }

    #[test]
    fn the_current_choice_sends_the_stack_only_to_the_selected_inventory() {
        let selected = [12, 102, 3];
        assert_eq!(
            export_route(ExportMode::Current, Some(selected)),
            ExportRoute::Only(selected),
            "the current-container choice exports into the selected inventory"
        );
        assert_eq!(
            export_route(ExportMode::Current, None),
            ExportRoute::Walk,
            "with nothing selected the current-container choice has nothing to export into"
        );
        assert_eq!(
            export_route(ExportMode::First, Some(selected)),
            ExportRoute::Walk,
            "the first-routable choice ignores the selection"
        );
        assert_eq!(
            export_route(ExportMode::First, None),
            ExportRoute::Walk,
            "the default is the starred walk"
        );
    }

    #[test]
    fn the_export_and_selection_replies_name_the_choice_and_the_cell() {
        assert_eq!(export_line(ExportMode::Current), "export current");
        assert_eq!(export_line(ExportMode::First), "export first");
        assert_eq!(selection_line([12, 102, 3]), "select 12 102 3");
    }

    #[test]
    fn amount_sorting_is_stable_so_equal_counts_keep_the_walk_order() {
        let walk = merge_counts(&[
            ("minecraft:dirt".to_owned(), 64),
            ("minecraft:stone".to_owned(), 32),
            ("minecraft:sand".to_owned(), 64),
        ]);
        assert_eq!(
            sort_found(SortingMode::AmountDescending, &walk)
                .into_iter()
                .map(|entry| entry.item)
                .collect::<Vec<_>>(),
            ["minecraft:dirt", "minecraft:sand", "minecraft:stone"],
            "equal counts keep the order the walk first met them (a stable sort)"
        );
        assert_eq!(
            sort_found(SortingMode::AmountAscending, &walk)
                .into_iter()
                .map(|entry| entry.item)
                .collect::<Vec<_>>(),
            ["minecraft:stone", "minecraft:dirt", "minecraft:sand"],
            "the ascending direction is stable too"
        );
    }

    #[test]
    fn a_contents_row_is_an_inventory_the_scan_lists() {
        // getInventoryForBlock(cpos) can only name a cell findInventories recorded:
        // in the box, not the scanner itself, not another scanner, and an inventory.
        let centre = [16, 102, 10];
        assert!(
            contents_row(centre, 2, [18, 102, 12], false, true),
            "a chest in the box is a row"
        );
        assert!(
            contents_row(centre, 2, [14, 102, 10], false, true),
            "the box reaches its lower corner"
        );
        assert!(
            !contents_row(centre, 2, [19, 102, 10], false, true),
            "three blocks away is outside a radius-2 box"
        );
        assert!(
            !contents_row(centre, 2, [18, 105, 10], false, true),
            "the box is a cube: y is bounded too"
        );
        assert!(
            !contents_row(centre, 2, centre, false, true),
            "the scanner's own cell is never a row"
        );
        assert!(
            !contents_row(centre, 2, [17, 102, 10], true, true),
            "another storage scanner is never a row"
        );
        assert!(
            !contents_row(centre, 2, [17, 102, 10], false, false),
            "a cell with no item capability is not an inventory"
        );
        assert!(in_scan_box(centre, 2, [18, 102, 12]));
        assert!(!in_scan_box(centre, 2, [19, 102, 10]));
    }

    #[test]
    fn the_contents_reply_names_the_row_or_the_all_row_and_its_kinds() {
        let stone = Found {
            item: "minecraft:stone".to_owned(),
            count: 128,
        };
        assert_eq!(
            contents_line(Some([16, 102, 12]), std::slice::from_ref(&stone)),
            "contents 16 102 12: minecraft:stone 128"
        );
        assert_eq!(
            contents_line(
                None,
                &[Found {
                    item: "minecraft:stone".to_owned(),
                    count: 64,
                }],
            ),
            "contents all: minecraft:stone 64"
        );
        assert_eq!(
            contents_line(Some([18, 102, 10]), &[]),
            "contents 18 102 10: empty",
            "a row with nothing in it still names the row"
        );
        assert_eq!(
            contents_line(
                None,
                &[
                    stone,
                    Found {
                        item: "minecraft:dirt".to_owned(),
                        count: 32,
                    },
                ],
            ),
            "contents all: minecraft:stone 128, minecraft:dirt 32",
            "several kinds keep the scan's one-entry-a-kind voice"
        );
    }

    #[test]
    fn a_cell_the_scan_did_not_list_is_refused_with_the_box_reason() {
        assert_eq!(
            contents_refused_line([19, 102, 10]),
            "19 102 10 is not an inventory in the scan box"
        );
    }

    #[test]
    fn the_ordering_moves_are_the_guis_five_buttons_and_clamp_at_the_ends() {
        // GuiStorageScanner's U/T/D/B/R buttons, as moveUp/moveTop/moveDown/
        // moveBottom/removeInventory's guards read them: no wrap at either
        // end, an out-of-range index changes nothing.
        assert_eq!(OrderMove::from_word("up"), Some(OrderMove::Up));
        assert_eq!(OrderMove::from_word("top"), Some(OrderMove::Top));
        assert_eq!(OrderMove::from_word("down"), Some(OrderMove::Down));
        assert_eq!(OrderMove::from_word("bottom"), Some(OrderMove::Bottom));
        assert_eq!(OrderMove::from_word("remove"), Some(OrderMove::Remove));
        assert_eq!(
            OrderMove::from_word("cycle"),
            None,
            "there is no cycle button"
        );
        assert_eq!(OrderMove::Up.word(), "up");
        assert_eq!(OrderMove::Remove.word(), "remove");

        let (a, b, c) = ([10, 102, 12], [12, 102, 10], [10, 102, 14]);
        let mut list = vec![a, b, c];
        assert!(
            !apply_order_move(&mut list, 0, OrderMove::Up),
            "up at the top clamps"
        );
        assert!(
            !apply_order_move(&mut list, 0, OrderMove::Top),
            "top at the top clamps"
        );
        assert_eq!(list, [a, b, c], "a clamped move changes nothing");
        assert!(apply_order_move(&mut list, 1, OrderMove::Up));
        assert_eq!(list, [b, a, c], "up swaps with the row above");
        assert!(apply_order_move(&mut list, 2, OrderMove::Top));
        assert_eq!(list, [c, b, a], "top takes the row out and puts it first");
        assert!(apply_order_move(&mut list, 0, OrderMove::Down));
        assert_eq!(list, [b, c, a], "down swaps with the row below");
        assert!(
            !apply_order_move(&mut list, 2, OrderMove::Down),
            "down at the bottom clamps"
        );
        assert!(
            !apply_order_move(&mut list, 2, OrderMove::Bottom),
            "bottom at the bottom clamps"
        );
        assert!(apply_order_move(&mut list, 0, OrderMove::Bottom));
        assert_eq!(list, [c, a, b], "bottom takes the row out and puts it last");
        for mv in [
            OrderMove::Up,
            OrderMove::Top,
            OrderMove::Down,
            OrderMove::Bottom,
            OrderMove::Remove,
        ] {
            assert!(
                !apply_order_move(&mut list, -1, mv),
                "a negative index ({mv:?}) changes nothing"
            );
            assert!(
                !apply_order_move(&mut list, 3, mv),
                "an index past the end ({mv:?}) changes nothing"
            );
        }
        assert_eq!(list, [c, a, b]);
        let mut empty: Vec<[i32; 3]> = Vec::new();
        for mv in [
            OrderMove::Up,
            OrderMove::Top,
            OrderMove::Down,
            OrderMove::Bottom,
            OrderMove::Remove,
        ] {
            assert!(
                !apply_order_move(&mut empty, 0, mv),
                "an empty list ({mv:?}) has no row to move"
            );
        }
        assert!(empty.is_empty());
    }

    #[test]
    fn removing_a_row_takes_only_that_cell_out_of_the_saved_order() {
        // removeInventory: the cell leaves the saved list, the rows around it
        // keep their order, and (the glue's half) its star is untouched —
        // the walk skips it because the list no longer names it.
        let (a, b, c) = ([10, 102, 12], [12, 102, 10], [10, 102, 14]);
        let mut list = vec![a, b, c];
        assert!(apply_order_move(&mut list, 1, OrderMove::Remove));
        assert_eq!(list, [a, c], "only the removed row leaves");
        assert!(apply_order_move(&mut list, 0, OrderMove::Remove));
        assert_eq!(list, [c]);
        assert!(apply_order_move(&mut list, 0, OrderMove::Remove));
        assert!(list.is_empty(), "the last row removes too");
    }

    #[test]
    fn a_refresh_keeps_the_saved_order_and_appends_new_finds_in_box_order() {
        // findInventories: still-valid saved cells keep their order, gone
        // cells drop out, and new finds append in the walk's order.
        let (a, b, c, gone) = ([10, 102, 12], [12, 102, 10], [10, 102, 14], [9, 102, 9]);
        assert_eq!(
            merge_saved_order(&[b, a, gone], &[a, b, c]),
            [b, a, c],
            "the saved order wins where it still applies; the new find appends"
        );
        assert_eq!(
            merge_saved_order(&[], &[a, b, c]),
            [a, b, c],
            "a fresh scanner's list is the box order"
        );
        assert_eq!(
            merge_saved_order(&[a, b], &[]),
            Vec::<[i32; 3]>::new(),
            "nothing structural left, nothing saved"
        );
        assert_eq!(
            merge_saved_order(&[a, a, b, b], &[b, a]),
            [a, b],
            "a repeated cell is kept once, at its first saved place"
        );
        assert_eq!(
            merge_saved_order(&[c], &[a, a, b]),
            [a, b],
            "a saved cell that is no longer an inventory drops out, box dupes once"
        );
    }

    #[test]
    fn the_order_reply_names_the_cell_and_the_move() {
        assert_eq!(
            order_line([12, 102, 3], OrderMove::Top),
            "order 12 102 3 top"
        );
        assert_eq!(
            order_line([12, 102, 3], OrderMove::Remove),
            "order 12 102 3 remove"
        );
    }

    #[test]
    fn the_four_craft_buttons_are_the_guis_and_the_count_is_upstreams_maths() {
        // GuiCraftingGrid: craft1Button/craft4Button/craft8Button/craftSButton.
        assert_eq!(Batch::from_word("1"), Some(Batch::One));
        assert_eq!(Batch::from_word("4"), Some(Batch::Four));
        assert_eq!(Batch::from_word("8"), Some(Batch::Eight));
        assert_eq!(Batch::from_word("stack"), Some(Batch::Stack));
        assert_eq!(
            Batch::from_word("16"),
            None,
            "the GUI has four buttons, not a free count"
        );
        assert_eq!(
            Batch::from_word("Stack"),
            None,
            "the command's words are exact"
        );
        assert_eq!(Batch::from_word(""), None);
        assert_eq!(Batch::One.word(), "1");
        assert_eq!(Batch::Four.word(), "4");
        assert_eq!(Batch::Eight.word(), "8");
        assert_eq!(Batch::Stack.word(), "stack");
        assert_eq!(Batch::One.wanted(), Some(1));
        assert_eq!(
            Batch::Stack.wanted(),
            None,
            "the * button is craftItems' amount -1"
        );

        // craftItems: n = -1 → the result's max stack size; sets = ceil(n /
        // resultCount); one set fewer when sets * resultCount would not fit a stack.
        assert_eq!(
            craft_sets(Some(1), 4, 64),
            1,
            "one craft of a 4-stick recipe is one set"
        );
        assert_eq!(craft_sets(Some(4), 4, 64), 1, "four sticks are one set");
        assert_eq!(craft_sets(Some(8), 4, 64), 2, "eight sticks are two sets");
        assert_eq!(
            craft_sets(None, 4, 64),
            16,
            "the * button asks for a whole stack: 64 sticks, 16 sets"
        );
        assert_eq!(
            craft_sets(Some(64), 1, 64),
            64,
            "a 1-result recipe: 64 sets"
        );
        assert_eq!(
            craft_sets(Some(65), 1, 64),
            64,
            "past a stack the product is dropped back to one stack"
        );
        assert_eq!(
            craft_sets(None, 3, 8),
            2,
            "a 3-result recipe in an 8 stack: 2"
        );
        assert_eq!(
            craft_sets(None, 1, 16),
            16,
            "a 16-stack item's * button is 16 sets"
        );
        assert_eq!(craft_sets(Some(0), 4, 64), 0, "no count, nothing to craft");
        assert_eq!(craft_sets(Some(8), 0, 64), 0, "a recipe with no result");
        assert_eq!(craft_sets(Some(8), 4, 0), 0, "an item no game stack holds");
    }

    #[test]
    fn the_pattern_asks_one_of_each_filled_cell_a_set() {
        let planks = plain("minecraft:oak_planks");
        let mut cells: Vec<Option<Kind>> = vec![None; PATTERN_CELLS];
        cells[0] = Some(planks.clone());
        cells[3] = Some(planks.clone());
        let needs = pattern_needs(&cells, 1);
        assert_eq!(
            needs,
            vec![
                Need {
                    cell: 1,
                    kind: planks.clone(),
                    count: 1
                },
                Need {
                    cell: 4,
                    kind: planks,
                    count: 1
                },
            ],
            "the cells are upstream's ghost inputs: cell 1 is the top left"
        );
        assert_eq!(
            pattern_needs(&cells, 16)
                .iter()
                .map(|need| need.count)
                .collect::<Vec<_>>(),
            [16, 16],
            "a batch of sixteen sets asks sixteen of every filled cell"
        );
        assert!(
            pattern_needs(&vec![None; PATTERN_CELLS], 1).is_empty(),
            "an empty pattern asks nothing"
        );
    }

    #[test]
    fn the_sources_are_walked_in_order_and_a_short_cell_fails_the_whole_plan() {
        let planks = plain("minecraft:oak_planks");
        let sticks = plain("minecraft:stick");
        let needs = vec![
            Need {
                cell: 1,
                kind: planks.clone(),
                count: 2,
            },
            Need {
                cell: 4,
                kind: planks.clone(),
                count: 2,
            },
        ];
        // The player's inventory first (upstream's `InvWrapper(player)`), then the
        // storage: one plank in the player's slot 5, three in the storage's slot 0.
        let player = vec![Held {
            slot: 5,
            kind: planks.clone(),
            count: 1,
        }];
        let storage = vec![
            Held {
                slot: 0,
                kind: sticks,
                count: 64,
            },
            Held {
                slot: 1,
                kind: planks.clone(),
                count: 3,
            },
        ];
        assert_eq!(
            craft_plan(&needs, &[player.clone(), storage.clone()]),
            CraftPlan::Ready(vec![
                Draw {
                    source: 0,
                    slot: 5,
                    count: 1
                },
                Draw {
                    source: 1,
                    slot: 1,
                    count: 3
                },
            ]),
            "the player's plank goes first, the storage's three fill the rest"
        );
        // A cell short by one fails everything: nothing is taken at all.
        assert_eq!(
            craft_plan(
                &needs,
                &[
                    vec![Held {
                        slot: 5,
                        kind: planks.clone(),
                        count: 1
                    }],
                    vec![Held {
                        slot: 1,
                        kind: planks.clone(),
                        count: 2
                    }],
                ],
            ),
            CraftPlan::Missing(vec![Short {
                cell: 4,
                kind: planks.clone(),
                short: 1
            }]),
            "a cell one short fails the whole plan, as upstream undoes its walk"
        );
        assert_eq!(
            craft_plan(&needs, &[Vec::new(), Vec::new()]),
            CraftPlan::Missing(vec![
                Short {
                    cell: 1,
                    kind: planks.clone(),
                    short: 2
                },
                Short {
                    cell: 4,
                    kind: planks,
                    short: 2
                },
            ]),
            "every short cell is named, in cell order"
        );
        // Two cells of the same kind take from one slot without doubling it.
        assert_eq!(
            craft_plan(
                &needs,
                &[vec![Held {
                    slot: 0,
                    kind: plain("minecraft:oak_planks"),
                    count: 3
                }]],
            ),
            CraftPlan::Missing(vec![Short {
                cell: 4,
                kind: plain("minecraft:oak_planks"),
                short: 1
            }]),
            "a slot's four planks are not counted twice for two cells"
        );
        assert_eq!(
            craft_plan(
                &[Need {
                    cell: 1,
                    kind: plain("minecraft:oak_planks"),
                    count: 1
                }],
                &[vec![Held {
                    slot: 0,
                    kind: plain("minecraft:oak_planks"),
                    count: 3
                }]],
            ),
            CraftPlan::Ready(vec![Draw {
                source: 0,
                slot: 0,
                count: 1
            }]),
            "a slot gives only what the cell asks for"
        );
    }

    #[test]
    fn the_pattern_craft_and_missing_replies_name_what_happened() {
        let planks = plain("minecraft:oak_planks");
        let sticks = plain("minecraft:stick");
        let mut cells: Vec<Option<Kind>> = vec![None; PATTERN_CELLS];
        cells[0] = Some(planks.clone());
        cells[3] = Some(planks.clone());
        assert_eq!(
            pattern_line(&cells, Some((&sticks, 4))),
            "pattern 1=minecraft:oak_planks, 4=minecraft:oak_planks -> minecraft:stick x4"
        );
        assert_eq!(
            pattern_line(&cells, None),
            "pattern 1=minecraft:oak_planks, 4=minecraft:oak_planks -> no recipe"
        );
        assert_eq!(
            pattern_line(&vec![None; PATTERN_CELLS], None),
            "pattern empty"
        );
        assert_eq!(
            crafted_line(4, &sticks),
            "crafted 4 minecraft:stick",
            "the result reaches the player's inventory"
        );
        assert_eq!(
            missing_line(&[
                Short {
                    cell: 1,
                    kind: planks.clone(),
                    short: 2
                },
                Short {
                    cell: 4,
                    kind: sticks.clone(),
                    short: 1
                },
            ]),
            "missing cell 1: 2 minecraft:oak_planks, cell 4: 1 minecraft:stick"
        );
        assert_eq!(no_recipe_line(), "the pattern crafts nothing");
        assert_eq!(empty_pattern_line(), "the pattern is empty");
        assert_eq!(
            craft_failed_line(),
            "the craft could not be completed; nothing was taken",
            "a refused batch is rolled back, so nothing left the sources"
        );
        assert_eq!(
            pattern_locked_line(),
            "lock the storage to change the pattern",
            "upstream's ghost cells refuse a place while the storage is unlocked"
        );
    }

    #[test]
    fn storing_a_recipe_overwrites_the_slot_and_keeps_all_nine_cells_in_order() {
        let planks = plain("minecraft:oak_planks");
        let sticks = plain("minecraft:stick");
        let mut cells = vec![None; PATTERN_CELLS];
        cells[0] = Some(planks.clone());
        cells[3] = Some(planks.clone());
        let mut slots: Vec<Option<SavedRecipe>> = vec![None; SAVED_RECIPES];
        assert!(store_recipe(
            &mut slots,
            0,
            &cells,
            Some((sticks.clone(), 4))
        ));
        let saved = slots[0].as_ref().expect("slot 1 holds the stored recipe");
        assert_eq!(saved.cells, cells, "the nine cells are copied in order");
        assert_eq!(saved.result, Some((sticks.clone(), 4)));
        assert!(
            slots[1..].iter().all(Option::is_none),
            "only the named slot changed"
        );

        let mut other = vec![None; PATTERN_CELLS];
        other[1] = Some(plain("minecraft:cobblestone"));
        assert!(store_recipe(
            &mut slots,
            0,
            &other,
            Some((sticks.clone(), 1))
        ));
        let saved = slots[0].as_ref().expect("slot 1 still holds a recipe");
        assert_eq!(
            saved.cells, other,
            "a second store overwrites the same slot"
        );
        assert_eq!(saved.result, Some((sticks.clone(), 1)));
        assert!(!saved.keep_one, "RFCraftingRecipe.keepOne defaults false");
        assert_eq!(
            saved.craft_mode, 0,
            "CraftMode.EXT is the default ordinal 0"
        );

        assert!(
            !store_recipe(&mut slots, SAVED_RECIPES, &cells, None),
            "there are six slots, not more"
        );
        assert!(!store_recipe(&mut slots, usize::MAX, &cells, None));
    }

    #[test]
    fn selecting_a_saved_recipe_copies_its_cells_and_an_empty_slot_refuses() {
        let planks = plain("minecraft:oak_planks");
        let sticks = plain("minecraft:stick");
        let mut cells = vec![None; PATTERN_CELLS];
        cells[0] = Some(planks.clone());
        cells[3] = Some(planks.clone());
        let mut slots: Vec<Option<SavedRecipe>> = vec![None; SAVED_RECIPES];
        assert!(store_recipe(&mut slots, 5, &cells, Some((sticks, 4))));
        let selected = select_recipe(&slots, 5).expect("slot 6 has a saved recipe");
        assert_eq!(selected, cells, "empty cells are copied too, not truncated");
        assert_eq!(selected.len(), PATTERN_CELLS);
        assert_eq!(
            select_recipe(&slots, 0),
            None,
            "an empty slot refuses, leaving the live pattern alone"
        );
        assert_eq!(select_recipe(&slots, SAVED_RECIPES), None, "six slots only");
        assert_eq!(select_recipe(&slots, usize::MAX), None);
    }

    #[test]
    fn the_recipes_readout_names_all_six_slots_and_their_results() {
        let planks = plain("minecraft:oak_planks");
        let sticks = plain("minecraft:stick");
        let button = plain("minecraft:oak_button");
        let mut cells = vec![None; PATTERN_CELLS];
        cells[0] = Some(planks.clone());
        cells[3] = Some(planks);
        let mut other = vec![None; PATTERN_CELLS];
        other[4] = Some(plain("minecraft:oak_planks"));
        let mut slots: Vec<Option<SavedRecipe>> = vec![None; SAVED_RECIPES];
        assert!(store_recipe(
            &mut slots,
            0,
            &cells,
            Some((sticks.clone(), 4))
        ));
        assert!(store_recipe(
            &mut slots,
            3,
            &other,
            Some((button.clone(), 1))
        ));
        assert_eq!(
            saved_recipes_line(&slots),
            "saved recipes 1=minecraft:stick x4, 2=empty, 3=empty, 4=minecraft:oak_button x1, 5=empty, 6=empty"
        );
        assert_eq!(
            stored_recipe_line(1, &cells, Some((&sticks, 4))),
            "saved slot 1: pattern 1=minecraft:oak_planks, 4=minecraft:oak_planks -> minecraft:stick x4"
        );
        assert_eq!(
            loaded_recipe_line(1, &cells, Some((&sticks, 4))),
            "loaded slot 1: pattern 1=minecraft:oak_planks, 4=minecraft:oak_planks -> minecraft:stick x4"
        );
        assert_eq!(no_saved_recipe_line(2), "slot 2 is empty");
    }

    #[test]
    fn a_selected_recipe_feeds_the_craft_plan_and_consumes_the_saved_cells() {
        let planks = plain("minecraft:oak_planks");
        let sticks = plain("minecraft:stick");
        let mut cells = vec![None; PATTERN_CELLS];
        cells[0] = Some(planks.clone());
        cells[3] = Some(planks.clone());
        let mut slots: Vec<Option<SavedRecipe>> = vec![None; SAVED_RECIPES];
        assert!(store_recipe(&mut slots, 1, &cells, Some((sticks, 4))));
        let selected = select_recipe(&slots, 1).expect("slot 2 has a saved recipe");
        assert_eq!(selected, cells);
        let needs = pattern_needs(&selected, 2);
        assert_eq!(
            needs,
            vec![
                Need {
                    cell: 1,
                    kind: planks.clone(),
                    count: 2
                },
                Need {
                    cell: 4,
                    kind: planks.clone(),
                    count: 2
                },
            ],
            "a selected recipe asks one of each saved cell per set"
        );
        let player = vec![Held {
            slot: 5,
            kind: planks.clone(),
            count: 1,
        }];
        let storage = vec![Held {
            slot: 0,
            kind: planks,
            count: 3,
        }];
        assert_eq!(
            craft_plan(&needs, &[player, storage]),
            CraftPlan::Ready(vec![
                Draw {
                    source: 0,
                    slot: 5,
                    count: 1
                },
                Draw {
                    source: 1,
                    slot: 0,
                    count: 3
                },
            ]),
            "the saved cells consume the player's plank first, then the storage's three"
        );
    }

    #[test]
    fn a_tablet_round_trips_its_typed_menu_state() {
        let state = TabletState {
            pos: [13, 102, -9],
            energy: 4_900,
            reply: "rftoolsstorage:storage_scanner: minecraft:stone 64 (4900/50000 FE)".to_owned(),
        };
        let bytes = tablet_state_bytes(&state);
        assert_eq!(&bytes[..4], &TABLET_MAGIC, "the payload is versioned");
        assert_eq!(tablet_state(&bytes), Some(state));
    }

    #[test]
    fn a_truncated_or_foreign_tablet_payload_is_refused() {
        let state = TabletState {
            pos: [1, 2, 3],
            energy: 100,
            reply: "rftoolsstorage:storage_scanner: minecraft:dirt 32 (100/50000 FE)".to_owned(),
        };
        let bytes = tablet_state_bytes(&state);
        assert_eq!(tablet_state(&[]), None, "an empty payload is not ours");
        assert_eq!(
            tablet_state(&bytes[..bytes.len() - 1]),
            None,
            "a cut reply is refused"
        );
        let mut foreign = bytes.clone();
        foreign[0] = b'X';
        assert_eq!(tablet_state(&foreign), None, "a foreign magic is refused");
    }

    #[test]
    fn the_tablet_lists_the_scan_replys_kinds_in_menu_slots() {
        let reply =
            "rftoolsstorage:storage_scanner: minecraft:stone 64, minecraft:dirt 32 (4900/50000 FE)";
        assert_eq!(
            tablet_rows(reply, 9),
            vec![
                ("minecraft:stone".to_owned(), 64),
                ("minecraft:dirt".to_owned(), 32),
            ]
        );
        assert_eq!(
            tablet_rows(reply, 1).len(),
            1,
            "the menu's slot count caps the rows"
        );
        assert!(
            tablet_rows("empty", 9).is_empty(),
            "an empty scan has no rows"
        );
    }

    #[test]
    fn a_tablet_link_reads_the_three_cell_coordinates() {
        assert_eq!(tablet_linked_pos(&[13, 102, -9]), Some([13, 102, -9]));
        assert_eq!(tablet_linked_pos(&[1, 2]), None, "a short link is no link");
        assert_eq!(
            tablet_linked_pos(&[1, 2, 3, 4]),
            None,
            "a long link is no link"
        );
    }

    #[test]
    fn a_linked_tablet_scan_reaches_the_linked_cell_from_far() {
        // The tablet is a remote screen: a live link wins over the nearest
        // scanner in reach, and with no scanner in reach at all (the caller
        // standing far from the linked scanner) the linked cell is still the
        // target. Distance to the *scanner* refuses nothing here;
        // `scanner_open` gates who may drive it and `target_open` its cells.
        let linked = [13, 102, -9];
        let nearest = [1, 101, 1];
        assert_eq!(
            tablet_target(Some(linked), true, Some(nearest)),
            Some(TabletTarget::Linked(linked)),
            "a live link beats the nearest scanner in reach"
        );
        assert_eq!(
            tablet_target(Some(linked), true, None),
            Some(TabletTarget::Linked(linked)),
            "a live link scans from far, with nothing in reach"
        );
    }

    #[test]
    fn a_stale_tablet_link_refuses_with_no_scan_and_no_fallback() {
        // The linked cell no longer holds a scanner (it was broken or moved):
        // the resolution is Stale, never the nearest scanner — reading a
        // different machine than the linked one would be a silent wrong
        // answer, and the refusal happens before any scan is priced.
        let stale = [13, 102, -9];
        let nearest = [1, 101, 1];
        assert_eq!(
            tablet_target(Some(stale), false, Some(nearest)),
            Some(TabletTarget::Stale(stale)),
            "a stale link refuses instead of falling back to the nearest scanner"
        );
        assert_eq!(
            tablet_stale_line("minecraft:stone"),
            "minecraft:stone: not a storage scanner",
            "the stale refusal names the block that stands there now"
        );
    }

    #[test]
    fn an_unlinked_tablet_uses_the_nearest_scanner_in_reach() {
        let nearest = [1, 101, 1];
        assert_eq!(
            tablet_target(None, false, Some(nearest)),
            Some(TabletTarget::Nearest(nearest)),
            "no link falls back to the nearest scanner in reach"
        );
        assert_eq!(
            tablet_target(None, false, None),
            None,
            "no link and nothing in reach refuses"
        );
    }

    #[test]
    fn a_plain_tablet_row_click_asks_for_a_whole_stack() {
        // Upstream's item-row select: a plain click sends amount -1
        // (a whole stack, the full rfPerRequest), on either button —
        // the widget ignores the button. A shift-click is the
        // sneak-click: amount 1, one item at the tenth price.
        assert_eq!(
            tablet_click(0, 0, 0, 9),
            Some(TabletClick::Stack),
            "a left pickup on row 0 asks for a stack"
        );
        assert_eq!(
            tablet_click(8, 1, 0, 9),
            Some(TabletClick::Stack),
            "a right pickup on the last row asks for a stack"
        );
        assert_eq!(
            tablet_click_explicit(TabletClick::Stack),
            None,
            "a stack click carries no explicit count (amount -1)"
        );
        assert_eq!(
            request_price(
                tablet_click_explicit(TabletClick::Stack).is_some(),
                SCANNER_RF_PER_REQUEST,
            ),
            SCANNER_RF_PER_REQUEST,
            "a stack click pays the full rfPerRequest"
        );
        assert_eq!(
            tablet_click(0, 0, 1, 9),
            Some(TabletClick::Single),
            "a shift-click on a row asks for one item"
        );
        assert_eq!(
            tablet_click_explicit(TabletClick::Single),
            Some(1),
            "a single click's explicit count is one (amount 1)"
        );
        assert_eq!(
            request_price(
                tablet_click_explicit(TabletClick::Single).is_some(),
                SCANNER_RF_PER_REQUEST,
            ),
            SCANNER_RF_PER_REQUEST / 10,
            "a single click pays the tenth price"
        );
    }

    #[test]
    fn a_click_outside_the_tablet_rows_is_no_row_request() {
        // The player's own inventory slots below the menu, outside the
        // window, and the modes the GUI has no row action for (swap 2,
        // clone 3, throw 4, drag 5, pickup-all 6) ask for nothing.
        assert_eq!(tablet_click(-999, 0, 0, 9), None, "outside the window");
        assert_eq!(tablet_click(9, 0, 0, 9), None, "past the last display row");
        assert_eq!(tablet_click(18, 0, 0, 9), None, "a player inventory slot");
        assert_eq!(tablet_click(0, 0, 2, 9), None, "a swap is no row request");
        assert_eq!(tablet_click(0, 0, 5, 9), None, "a drag is no row request");
        assert_eq!(
            tablet_click(0, 0, 6, 9),
            None,
            "pickup-all is no row request"
        );
        assert_eq!(tablet_click(0, 0, 0, 0), None, "no rows, no request");
    }

    #[test]
    fn a_click_on_a_tablet_list_row_selects_that_row() {
        // The storage list's slots start after the nine item rows: a
        // pickup (mode 0, either button — the widget ignores the button)
        // or a shift-click (mode 1) on a shown list slot selects it, and
        // the row index is 0 for the "All routable" sentinel.
        assert_eq!(
            tablet_list_click(9, 0, 0, 9, 3),
            Some(0),
            "the sentinel slot selects the all-routable row"
        );
        assert_eq!(
            tablet_list_click(10, 1, 0, 9, 3),
            Some(1),
            "a right pickup on the first inventory selects it"
        );
        assert_eq!(
            tablet_list_click(11, 0, 1, 9, 3),
            Some(2),
            "a shift-click on the second inventory selects it"
        );
    }

    #[test]
    fn a_click_off_the_tablet_list_rows_selects_nothing() {
        // Item-row slots, slots past the shown list, the player's own
        // inventory, a bad button and the modes with no select action
        // (swap 2, throw 4, drag 5, pickup-all 6) select nothing.
        assert_eq!(tablet_list_click(8, 0, 0, 9, 3), None, "an item row slot");
        assert_eq!(
            tablet_list_click(12, 0, 0, 9, 3),
            None,
            "past the shown list"
        );
        assert_eq!(
            tablet_list_click(27, 0, 0, 9, 3),
            None,
            "a player inventory slot"
        );
        assert_eq!(
            tablet_list_click(-999, 0, 0, 9, 3),
            None,
            "outside the window"
        );
        assert_eq!(tablet_list_click(9, 2, 0, 9, 3), None, "a bad button");
        assert_eq!(
            tablet_list_click(9, 0, 2, 9, 3),
            None,
            "a swap is no select"
        );
        assert_eq!(
            tablet_list_click(9, 0, 4, 9, 3),
            None,
            "a throw is no select"
        );
        assert_eq!(
            tablet_list_click(9, 0, 5, 9, 3),
            None,
            "a drag is no select"
        );
        assert_eq!(
            tablet_list_click(9, 0, 6, 9, 3),
            None,
            "pickup-all is no select"
        );
        assert_eq!(
            tablet_list_click(9, 0, 0, 9, 0),
            None,
            "no list shown, no select"
        );
    }

    #[test]
    fn the_tablet_list_rows_name_the_sentinel_then_each_inventory() {
        // Upstream's getSelectedContainerPos: row 0 is the (-1, -1, -1)
        // "All routable" sentinel, row i>0 is inventories[i-1], and a row
        // past the list is not a row.
        let cells = [[13, 102, -9], [20, 102, 30]];
        assert_eq!(
            tablet_list_row(0, &cells),
            Some(None),
            "row 0 is the all-routable sentinel"
        );
        assert_eq!(
            tablet_list_row(1, &cells),
            Some(Some([13, 102, -9])),
            "row 1 is the first inventory"
        );
        assert_eq!(
            tablet_list_row(2, &cells),
            Some(Some([20, 102, 30])),
            "row 2 is the second inventory"
        );
        assert_eq!(tablet_list_row(3, &cells), None, "past the list is no row");
        assert_eq!(
            tablet_list_row(1, &[]),
            None,
            "with no inventories only the sentinel row exists"
        );
        assert_eq!(
            tablet_list_row(0, &[]),
            Some(None),
            "the sentinel exists even with no inventories"
        );
    }

    #[test]
    fn a_locked_cell_in_the_linked_box_stays_refused() {
        // The linked path composes with slice 19, it does not bypass it: the
        // linked scan still runs `scan_found`'s per-cell `target_open`, so a
        // locked cell in the linked scanner's box is refused even when the
        // caller may act there and is authorized.
        assert_eq!(
            tablet_target(Some([13, 102, -9]), true, None),
            Some(TabletTarget::Linked([13, 102, -9])),
            "the linked cell resolves"
        );
        assert!(
            !target_open(true, true, true),
            "a locked cell in the linked scanner's box stays refused"
        );
        assert!(
            target_open(true, false, true),
            "an unlocked, authorized cell is still scanned"
        );
    }

    #[test]
    fn a_tablet_link_write_names_the_cell_it_linked() {
        assert_eq!(
            tablet_link_line(STORAGE_SCANNER, [13, 102, -9]),
            "rftoolsstorage:storage_scanner: tablet linked to 13 102 -9",
            "the write answer names the linked cell's coordinates"
        );
    }

    #[test]
    fn a_tablet_link_list_reads_triples_in_link_order() {
        assert_eq!(
            tablet_link_list(&[13, 102, -9, 20, 102, 30]),
            vec![[13, 102, -9], [20, 102, 30]],
            "the flat array reads back as the linked cells in append order"
        );
        assert_eq!(
            tablet_link_list(&[13, 102, -9, 20]),
            vec![[13, 102, -9]],
            "a trailing incomplete triple is dropped, the complete cells stay"
        );
        assert!(
            tablet_link_list(&[]).is_empty(),
            "no saved list is no cells"
        );
    }

    #[test]
    fn linking_a_second_scanner_appends_and_makes_it_active() {
        let first = [13, 102, -9];
        let second = [20, 102, 30];
        assert_eq!(
            tablet_list_append(&[first], second),
            (vec![first, second], 1),
            "a newly linked scanner is appended and becomes the active cell"
        );
        assert_eq!(
            tablet_list_append(&[first, second], first),
            (vec![first, second], 0),
            "re-linking a listed scanner makes it active without a duplicate entry"
        );
        assert_eq!(
            tablet_list_append(&[], first),
            (vec![first], 0),
            "the first link starts the list at that cell"
        );
    }

    #[test]
    fn cycling_wraps_both_ways_over_the_link_list() {
        // TabletItem.cycle steps +/-1 modulo the slot count and wraps.
        assert_eq!(tablet_cycle_index(2, 0, true), Some(1));
        assert_eq!(
            tablet_cycle_index(2, 1, true),
            Some(0),
            "cycling past the last link wraps to the first"
        );
        assert_eq!(
            tablet_cycle_index(2, 0, false),
            Some(1),
            "cycling back from the first link wraps to the last"
        );
        assert_eq!(tablet_cycle_index(2, 1, false), Some(0));
        assert_eq!(
            tablet_cycle_index(1, 0, true),
            Some(0),
            "a one-link tablet cycles onto itself, as upstream lands back on its only item"
        );
        assert_eq!(
            tablet_cycle_index(0, 0, true),
            None,
            "no linked scanner has nowhere to cycle to"
        );
        assert_eq!(
            tablet_cycle_index(2, 7, true),
            Some(0),
            "an out-of-range current index is normalised into the list before stepping"
        );
    }

    #[test]
    fn the_active_link_is_the_current_list_entry_with_a_legacy_fallback() {
        let first = [13, 102, -9];
        let second = [20, 102, 30];
        assert_eq!(
            tablet_active_link(&[first, second], 1, Some(first)),
            Some(second),
            "the list entry at the current index is the active link"
        );
        assert_eq!(
            tablet_active_link(&[first, second], 5, Some(first)),
            Some(first),
            "an out-of-range current index falls back to the legacy single cell"
        );
        assert_eq!(
            tablet_active_link(&[], 0, Some(first)),
            Some(first),
            "a pre-list tablet's single saved cell is still its active link"
        );
        assert_eq!(tablet_active_link(&[], 0, None), None);
    }

    #[test]
    fn a_stale_active_list_entry_refuses_instead_of_falling_to_the_next_link() {
        let stale = [13, 102, -9];
        let other = [20, 102, 30];
        let active = tablet_active_link(&[stale, other], 0, None);
        assert_eq!(
            tablet_target(active, false, Some(other)),
            Some(TabletTarget::Stale(stale)),
            "a stale active entry refuses; the live next link is reached by cycling, not by fallback"
        );
        assert_eq!(
            tablet_target(tablet_active_link(&[stale, other], 1, None), true, None),
            Some(TabletTarget::Linked(other)),
            "after cycling to the live entry the same tablet scans it from far"
        );
    }

    #[test]
    fn a_tablet_cycle_names_the_cell_it_switched_to() {
        assert_eq!(
            tablet_cycle_line("rftoolsstorage:tablet_scanner", [20, 102, 30], 1, 2),
            "rftoolsstorage:tablet_scanner: tablet cycled to 20 102 30 (2/2)",
            "the cycle answer names the new active cell and its place in the list"
        );
    }

    /// Puts `count` of `kind` straight into the storage's slot `at` (the
    /// compact tests seed slot contents the way `/data merge … Items` does).
    fn put(storage: &mut Storage, at: usize, kind: Kind, count: u32) {
        storage.slots[at] = Some(Slot { kind, count });
    }

    fn counts(storage: &Storage, at: usize) -> Option<u32> {
        storage.slots[at].as_ref().map(|slot| slot.count)
    }

    #[test]
    fn compact_lifts_in_slot_order_and_reinserts_first_fit_with_partial_top_up() {
        // Upstream: lift [10, 64, 20], clear, then ItemHandlerHelper's walk.
        // The 64 tops slot 0 up by 64-10=54 (the wrapper's partial fill,
        // GlobalStorageItemWrapper:141-159), its remainder 10 opens slot 1,
        // and the 20 tops slot 1 up: [64, 30], total unchanged at 94.
        let mut storage = locked(0);
        put(&mut storage, 0, stone(), 10);
        put(&mut storage, 1, stone(), 64);
        put(&mut storage, 2, stone(), 20);
        assert_eq!(storage.compact(&[64; 100]), CompactPress::Compacted);
        assert_eq!(
            counts(&storage, 0),
            Some(64),
            "slot 0 takes the 64's first 54"
        );
        assert_eq!(
            counts(&storage, 1),
            Some(30),
            "remainder 10 plus the lifted 20"
        );
        assert_eq!(storage.slots[2], None, "slot 2 is cleared");
        assert_eq!(storage.total(), 94, "no item is lost or invented");
        assert_eq!(storage.stacks_used(), 2);

        // Mixed kinds keep their own slots; only equal kinds merge.
        let mut mixed = locked(0);
        put(&mut mixed, 0, stone(), 10);
        put(&mut mixed, 1, dirt(), 64);
        put(&mut mixed, 2, stone(), 20);
        assert_eq!(mixed.compact(&[64; 100]), CompactPress::Compacted);
        assert_eq!(
            counts(&mixed, 0),
            Some(30),
            "the two stone stacks merge in slot 0"
        );
        assert_eq!(counts(&mixed, 1), Some(64), "dirt keeps its full slot");
        assert_eq!(mixed.slots[2], None, "the merged stone's slot is cleared");

        // Same item, different components: apart (isSameItemSameComponents).
        let named = Kind {
            key: "minecraft:stone#0#Some(compound)".to_owned(),
            label: "minecraft:stone".to_owned(),
        };
        let mut split = locked(0);
        put(&mut split, 0, stone(), 10);
        put(&mut split, 1, named.clone(), 10);
        put(&mut split, 2, stone(), 20);
        assert_eq!(split.compact(&[64; 100]), CompactPress::Compacted);
        assert_eq!(counts(&split, 0), Some(30), "the plain stone stacks merge");
        assert_eq!(
            split.slots[1].as_ref().map(|slot| slot.kind.key.as_str()),
            Some(named.key.as_str()),
            "the component-carrying stack keeps its own slot"
        );
        assert_eq!(counts(&split, 1), Some(10));
        assert_eq!(split.slots[2], None);
    }

    #[test]
    fn compact_refuses_unlocked_and_moduleless_without_changing_a_slot() {
        // compact(): `if (!isLocked()) return;` — nothing is lifted.
        let mut unlocked = Storage::with_tier(0);
        put(&mut unlocked, 0, stone(), 10);
        put(&mut unlocked, 1, stone(), 20);
        let before = unlocked.clone();
        assert_eq!(unlocked.compact(&[64; 100]), CompactPress::Unlocked);
        assert_eq!(unlocked, before, "an unlocked storage changes nothing");

        // No module: the wrapper's empty handler lifts nothing upstream, and
        // this port reads a module-less storage as unlocked (deviation 9),
        // lock byte or not.
        let mut bare = Storage::from_block(
            None,
            true,
            vec![
                Some(Slot {
                    kind: stone(),
                    count: 10,
                }),
                None,
            ],
        );
        let before = bare.clone();
        assert_eq!(bare.compact(&[64; 100]), CompactPress::NoModule);
        assert_eq!(bare, before, "a module-less storage changes nothing");
    }

    #[test]
    fn compact_respects_each_kinds_own_stack_limit() {
        // A 16-stack item: [10, 10, 10] compacts to [16, 14] at its own cap.
        let pearls = plain("minecraft:ender_pearl");
        let mut storage = locked(0);
        put(&mut storage, 0, pearls.clone(), 10);
        put(&mut storage, 1, pearls.clone(), 10);
        put(&mut storage, 2, pearls, 10);
        assert_eq!(storage.compact(&[16; 100]), CompactPress::Compacted);
        assert_eq!(
            counts(&storage, 0),
            Some(16),
            "slot 0 fills to the item's cap"
        );
        assert_eq!(
            counts(&storage, 1),
            Some(14),
            "the remainder plus the last 10"
        );
        assert_eq!(storage.slots[2], None);
        assert_eq!(storage.total(), 30);

        // Unstackable: nothing merges, every slot keeps its one item.
        let sword = plain("minecraft:diamond_sword");
        let mut tools = locked(0);
        put(&mut tools, 0, sword.clone(), 1);
        put(&mut tools, 1, sword.clone(), 1);
        put(&mut tools, 2, sword, 1);
        assert_eq!(tools.compact(&[1; 100]), CompactPress::Compacted);
        assert_eq!(tools.stacks_used(), 3, "a cap of one merges nothing");

        // An empty locked storage compacts to itself (upstream still sets changed).
        let mut empty = locked(0);
        assert_eq!(empty.compact(&[64; 100]), CompactPress::Compacted);
        assert_eq!(empty.total(), 0);
        assert_eq!(empty.stacks_used(), 0);
    }

    #[test]
    fn the_compact_lines_name_the_outcome() {
        assert_eq!(compact_line(CompactPress::Compacted), "compacted");
        assert_eq!(
            compact_line(CompactPress::Unlocked),
            "lock the storage to compact"
        );
        assert_eq!(compact_line(CompactPress::NoModule), "no module to compact");
    }

    #[test]
    fn the_dump_module_is_its_own_item_not_a_storage_module() {
        assert!(is_dump_module("rftoolsstorage:dump_module"));
        assert!(!is_dump_module("rftoolsstorage:storage_module0"));
        assert!(!is_dump_module("rftoolsstorage:tablet_scanner"));
        assert!(!is_dump_module("minecraft:stone"));
    }

    #[test]
    fn a_dump_ghost_shows_only_its_own_item_id() {
        // DumpScreenModule.isShown/isItemEqual: ItemStack.isSameItem — the item
        // id alone; components and counts of the ghost stack do not matter,
        // and an empty ghost (upstream's DEFAULT: 28 EMPTY) shows nothing.
        assert!(!dump_is_shown(&[], "minecraft:stone"));
        assert!(!dump_is_shown(&[None, None], "minecraft:stone"));
        let shows = vec![
            None,
            Some("minecraft:stone".to_owned()),
            Some("minecraft:dirt".to_owned()),
        ];
        assert!(dump_is_shown(&shows, "minecraft:stone"));
        assert!(dump_is_shown(&shows, "minecraft:dirt"));
        assert!(!dump_is_shown(&shows, "minecraft:cobblestone"));
        assert!(!dump_is_shown(&shows, ""));
    }

    #[test]
    fn dump_cells_are_the_guis_twenty_eight_and_clamp() {
        // createGui builds COLS x ROWS ghost stacks; cells are one-based.
        let mut shows: Vec<Option<String>> = Vec::new();
        assert!(dump_set_cell(
            &mut shows,
            1,
            Some("minecraft:stone".to_owned())
        ));
        assert_eq!(shows.len(), DUMP_CELLS);
        assert_eq!(shows[0].as_deref(), Some("minecraft:stone"));
        assert!(dump_set_cell(
            &mut shows,
            28,
            Some("minecraft:dirt".to_owned())
        ));
        assert_eq!(shows[27].as_deref(), Some("minecraft:dirt"));
        let before = shows.clone();
        assert!(!dump_set_cell(
            &mut shows,
            0,
            Some("minecraft:stone".to_owned())
        ));
        assert!(!dump_set_cell(
            &mut shows,
            29,
            Some("minecraft:stone".to_owned())
        ));
        assert_eq!(shows, before, "an out-of-range cell changes nothing");
        assert!(dump_set_cell(&mut shows, 1, None));
        assert_eq!(shows[0], None, "clearing a cell empties it");
    }

    #[test]
    fn the_dump_lines_name_the_outcome() {
        assert_eq!(
            dump_not_linked_line(),
            "Module is not linked to storage scanner!"
        );
        assert_eq!(
            dump_dumped_line(
                &[
                    ("minecraft:stone".to_owned(), 64),
                    ("minecraft:dirt".to_owned(), 32),
                ],
                4960
            ),
            "dumped minecraft:stone x64, minecraft:dirt x32 (4960/50000 FE)"
        );
        assert_eq!(dump_nothing_line(5000), "nothing to dump (5000/50000 FE)");
        assert_eq!(
            dump_cell_line(3, Some("minecraft:stone")),
            "dump cell 3 shows minecraft:stone"
        );
        assert_eq!(dump_cell_line(3, None), "dump cell 3 cleared");
        assert_eq!(dump_tag_line(true), "matching tag on");
        assert_eq!(dump_tag_line(false), "matching tag off");
    }
}
