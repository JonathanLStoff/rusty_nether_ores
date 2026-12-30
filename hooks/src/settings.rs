use mod_api::{Registrar, RegistrationContext};
use std::{collections::BTreeSet, sync::OnceLock};

pub const EXPLOSION_POWER: f32 = 2.0;

pub const EXPLOSION_CHANCE: u32 = 75;
pub const EXPLOSION_CHANCE_OF: u32 = 1000;

pub const PIGLIN_RANGE: f64 = 32.0;

pub const HELLFISH_VEINS: u32 = 9;

pub const HELLFISH_VEIN_SIZE: u32 = 12;

pub const VEIN_MIN_Y: i32 = 1;
pub const VEIN_MAX_Y: i32 = 126;

static INSTALLED: OnceLock<BTreeSet<String>> = OnceLock::new();

pub fn register(_r: &mut dyn Registrar, ctx: &RegistrationContext) {
    INSTALLED.get_or_init(|| ctx.mods().ids().map(str::to_owned).collect());
}

pub fn installed(id: &str) -> bool {
    INSTALLED.get().is_some_and(|ids| ids.contains(id))
}
