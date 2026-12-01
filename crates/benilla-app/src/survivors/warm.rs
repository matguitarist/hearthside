//! The HUD's two UI material lanes drawn once, in a transparent pixel, from the first frames, so
//! their pipelines are built behind the menu and not on a run's first frame, where the HUD first
//! shows. Upstream's warm pass (`pipe_warm`) covers its own lanes only: these are the mode's.

use bevy::prelude::*;

use super::fill::FillMaterial;
use super::hud::SweepUiMaterial;

/// A warming node and the frames it has been up.
#[derive(Component)]
pub(super) struct WarmNode(u32);

/// Frames a node stays: pipelines compile in the background, and a couple of seconds covers them.
const FRAMES: u32 = 120;

pub(super) fn spawn(
    mut commands: Commands,
    mut sweeps: ResMut<Assets<SweepUiMaterial>>,
    mut fills: ResMut<Assets<FillMaterial>>,
) {
    let pixel = || Node {
        position_type: PositionType::Absolute,
        left: Val::Px(0.0),
        top: Val::Px(0.0),
        width: Val::Px(1.0),
        height: Val::Px(1.0),
        ..default()
    };
    commands.spawn((
        pixel(),
        MaterialNode(sweeps.add(SweepUiMaterial { sweep: 0.0 })),
        Pickable::IGNORE,
        WarmNode(0),
    ));
    commands.spawn((
        pixel(),
        MaterialNode(fills.add(FillMaterial::radial(Color::NONE, Color::NONE))),
        Pickable::IGNORE,
        WarmNode(0),
    ));
}

pub(super) fn retire(mut commands: Commands, mut nodes: Query<(Entity, &mut WarmNode)>) {
    for (entity, mut warm) in &mut nodes {
        warm.0 += 1;
        if warm.0 > FRAMES {
            commands.entity(entity).despawn();
        }
    }
}
