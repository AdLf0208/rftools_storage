//! RFTools Storage for Horizon: the modular storage block (slice 2) and the
//! storage scanner (slice 5).
//!
//! One block, `rftoolsstorage:modular_storage`, with a block entity and its own
//! menu: a storage module in its slot sets the capacity (tier 1 holds 100 slots,
//! one item kind a slot, up to 64 a slot), the block stores nothing until it is
//! **locked**, and a right click opens the storage's grid — upstream's GUI —
//! with the padlock on its panel. While sneaking, a click is the quick path
//! instead: a module in hand installs, a held stack inserts, an empty hand seals
//! an unlocked block or takes a stack out of a locked one. `/rftoolsstorage
//! info|lock` remain the readout and the operator's lock.
//!
//! A broken storage's **contents travel on its own item** (slice 4): the break
//! moves them aside into the block entity's saved data before the removal, the
//! block's drop carries them as vanilla's `minecraft:block_entity_data`, and
//! placing the item puts them back — the lock and the card slot's module with them.
//!
//! The **storage scanner** (slice 5) is the mod's second block: a machine with a
//! 50,000 FE buffer that reads what the inventories around it hold,
//! `/rftoolsstorage scan <pos> [query]` (the GUI's list and its search box, as far
//! as this slice goes), `/rftoolsstorage radius <pos> <n>` being its radius slider.
//! Its **tick** (slice 6) pushes the stack in its in slot — and the one automation
//! puts in the auto slot — into those inventories, one `rfPerInsert` attempt a
//! stack.
//!
//! [`runtime`] is the pure engine (the module's slot count, one kind a slot, the
//! lock, the menu's slot and padlock rules, the carried payload's clamp, the
//! scanner's box, price, readout, search filter and inject plan) and [`support`]
//! is the game glue. See `notes.md` for the slice boundary, the deliberate
//! deviations and the gaps.
pub mod runtime;
mod support;

use mod_api::{
    self, BlockDropsEvent, ConfigKind, ConfigLoadingEvent, ConfigReloadingEvent,
    ConfigUnloadingEvent, Flow, Hooks, HostSide, LevelHost, MenuClickedEvent, MenuClosedEvent,
    PlayerContainerOpenEvent, RegisterCommandsEvent, RegisterConfigsEvent, Registrar,
    RegistrationContext, RightClickBlockEvent, RunModCommandEvent, ServerHost,
};

/// The mod holds no world state of its own: the storage is the block entity's
/// saved compound and its container slots, and everything else is derived per
/// click. The one transient exception is the tablet menu's window registry in
/// `support` (one window id a player, cleared on close), which tells the
/// tablet's row clicks from clicks in any other native menu.
#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Declare the block-entity type, its Part, the block's container and its
    /// menu, and the menu's own slot rules.
    fn register(&self, registrar: &mut dyn Registrar, cx: &RegistrationContext) {
        support::register(registrar, cx);
    }

    /// A plain click opens the menu; a sneaking one is the quick gesture.
    fn right_click_block(&self, host: HostSide<'_>, event: &mut RightClickBlockEvent<'_>) -> Flow {
        support::on_right_click_block(host, event)
    }

    /// Register `rftoolsstorage-server.toml` as this mod's **Server** config:
    /// the pin reads it before a world opens, from the world's
    /// `serverconfig/` copy when there is one, else `config/`, writing the
    /// default text there when it is missing. It carries only the scanner
    /// keys this port acts on (`runtime::scanner_config_text`).
    fn register_configs(&self, _host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        event.configs.push(
            mod_api::Config::new(
                support::MOD_ID,
                ConfigKind::Server,
                &support::config_default_text(),
            )
            .file(support::CONFIG_FILE),
        );
    }

    /// The game read a config: ours it is `rftoolsstorage`'s, so parse the
    /// scanner settings. Every mod hears every config, so id and kind are
    /// checked.
    fn config_loading(&self, _host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        if event.config.mod_id == support::MOD_ID && event.config.kind == ConfigKind::Server {
            support::load_config(&event.config.text);
        }
    }

    /// Our config file changed on disk (the game polls it once a second):
    /// re-parse it, so an edited price reaches the next command.
    fn config_reloading(&self, _host: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        if event.config.mod_id == support::MOD_ID && event.config.kind == ConfigKind::Server {
            support::load_config(&event.config.text);
        }
    }

    /// Our server config unloaded with its world: back to the defaults until
    /// the next world's config loads.
    fn config_unloading(&self, _host: &mut dyn ServerHost, event: &mut ConfigUnloadingEvent<'_>) {
        if event.config.mod_id == support::MOD_ID && event.config.kind == ConfigKind::Server {
            support::unload_config();
        }
    }

    /// A broken storage's own item carries its contents (`BlockDropsEvent`): the
    /// break moved them aside before the removal, so the engine's container spill
    /// found an empty container and they are not on the ground twice.
    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        support::on_block_drops(level, event)
    }

    /// `/rftoolsstorage info` and `/rftoolsstorage lock`.
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        support::on_register_commands(event);
    }

    /// The bodies of `/rftoolsstorage info|lock`.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        support::on_run_mod_command(host, event)
    }

    /// The menu's padlock reads a data slot, which is not saved: fill it with
    /// the block's real state when the menu opens.
    fn player_container_open(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerContainerOpenEvent<'_>,
    ) {
        support::on_player_container_open(host, event);
    }

    /// A click in the tablet's menu: a row slot runs the scanner GUI's
    /// item-row request (slice 28). Native-menu clicks move nothing by
    /// themselves; this hook is the whole of the click.
    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        support::on_menu_clicked(host, event);
    }

    /// The tablet menu closed: forget its window id.
    fn menu_closed(&self, host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        support::on_menu_closed(host, event);
    }
}
