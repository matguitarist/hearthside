//! Warcraft Survivors' interface clicks. The mode runs no FrameXML, so no Lua `PlaySound` reaches
//! the kit player; its menus and panels write a [`GlueSound`] instead, played as the 1.12 GlueXML
//! played the same click. Ours, not upstream's: benilla's native glue screens, which had this
//! message, gave way to the stock GlueXML screens.

use bevy::prelude::*;

use benilla_assets::WorldAssets;

use super::kit::{self, KitRef, SoundKits};
use super::{SoundConfig, SoundOutput};

/// An interface click: the `SoundEntries` kit name the 1.12 interface plays for it.
#[derive(Message)]
pub(crate) struct GlueSound(pub(crate) &'static str);

/// Drain the clicks into the kit player as 2D SFX, by kit name.
fn play_glue_sounds(
    mut msgs: MessageReader<GlueSound>,
    kits: Option<ResMut<SoundKits>>,
    assets: Option<Res<WorldAssets>>,
    mut out: NonSendMut<SoundOutput>,
    config: Res<SoundConfig>,
) {
    let (Some(mut kits), Some(assets)) = (kits, assets) else {
        msgs.clear();
        return;
    };
    for msg in msgs.read() {
        if let Err(e) = kit::play_kit(
            &mut kits,
            &assets,
            &mut out,
            &config,
            Vec3::ZERO,
            KitRef::Name(msg.0),
            None,
            kit::SoundCategory::Sfx,
        ) {
            debug!("sound(click): {} — {e:#}", msg.0);
        }
    }
}

/// Registered by the survivors plugin, after the sound plugin.
pub(crate) fn plugin(app: &mut App) {
    app.add_message::<GlueSound>()
        .add_systems(Update, play_glue_sounds);
}
