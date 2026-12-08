//! The picked zone's story and boss timeline, beside the zone list on the pick screen: a line on
//! what the fight there is about, then each boss with the minute it comes, and the bell. Built as
//! a child of [`ZoneFrame`], so it goes when the list is rebuilt, and built again when the pick
//! moves to another zone.

use bevy::prelude::*;

use super::data;
use super::hud::HudFont;
use super::menu::ZoneFrame;
use super::Selection;
use crate::survivors::glue::art::{GlueArt, DIM, GOLD, NAME_EDGE};
use crate::survivors::glue::backdrop::{backdrop_border, tiled_bg_node};
use crate::survivors::glue::widgets::{outlined_text, overlay, GlueText};

/// The panel's width, and the gap between it and the zone list.
const WIDTH: f32 = 236.0;
const GAP: f32 = 6.0;
const FILL: Color = Color::srgba(0.09, 0.09, 0.09, 0.85);
const BORDER: Color = Color::srgb(0.8, 0.8, 0.8);

#[derive(Component)]
pub(super) struct ZoneInfo;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        zone_info
            .after(super::menu::rebuild_lists)
            .before(crate::survivors::glue::GlueVisuals),
    );
}

/// What the zone is about, in a line or two. Every zone of [`data::MAPS`] has one.
pub(super) fn story(zone: &str) -> &'static str {
    match zone {
        "The Barrens" => "The plains south of the Crossroads teem with quilboar and great beasts. Hold the grass until their lords come out.",
        "The Dark Portal" => "Demons pour from the Portal into the Blasted Lands, and their lords follow, Kazzak last of all.",
        "Gates of Ahn'Qiraj" => "The Scarab Wall is open. The Qiraji swarm the sands of Silithus, and their champions come after.",
        "Fire Plume Ridge" => "Un'Goro's beasts gather around the burning ridge, and the oldest of them, King Mosh, walks last.",
        "Gurubashi Arena" => "The Stranglethorn arena wants blood. Its fighters come in waves; its champions come for you.",
        "Elwynn Forest" => "Kobolds and wolves crowd the woods around Goldshire. Their leaders won't stay hidden for long.",
        "Durotar" => "Scorpids, raptors and the Burning Blade trouble the red land of the orcs.",
        "Teldrassil" => "Something sours the World Tree's glades. Its beasts and furbolgs turn on the night elves.",
        "Dun Morogh" => "Troggs and frostmane trolls swarm the snowy valleys below Ironforge.",
        "Mulgore" => "Gnolls and quilboar raid the tauren's plains. Hold them off until their chiefs show themselves.",
        "Tirisfal Glades" => "The Scarlet Crusade and the restless dead fight over the Forsaken's glades.",
        "Westfall" => "The Defias and their harvest golems have taken the farms. Their bosses come to finish the job.",
        "Duskwood" => "The dead and the worgen stalk the dark forest. Darkshire will not hold without you.",
        "Redridge Mountains" => "Blackrock orcs and gnolls pour into Lakeshire's hills, their warlords close behind.",
        "Mount Hyjal" => "Demons and the corrupted dragons of the Emerald Dream converge on Nordrassil. Hold the mountain until the last of them falls.",
        "Naxxramas" => "The necropolis looms over the Plaguelands. Kel'Thuzad's servants rise, and so does he.",
        _ => "",
    }
}

/// `m:ss`, as the run's clock reads.
fn clock(secs: f32) -> String {
    let s = secs.round() as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

/// Each boss with the time it comes: one every [`data::BOSS_EVERY_SECS`], in order.
pub(super) fn timeline(map: usize) -> Vec<(String, &'static str, u32)> {
    data::roster(map)
        .bosses
        .iter()
        .enumerate()
        .map(|(i, b)| {
            (
                clock((i + 1) as f32 * data::BOSS_EVERY_SECS),
                b.name,
                b.level,
            )
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn zone_info(
    mut commands: Commands,
    frames: Query<Entity, With<ZoneFrame>>,
    panels: Query<Entity, With<ZoneInfo>>,
    sel: Res<Selection>,
    art: Res<GlueArt>,
    font: Res<HudFont>,
    mut built: Local<Option<(Entity, usize)>>,
) {
    let Some(frame) = frames.iter().next() else {
        *built = None;
        return;
    };
    if *built == Some((frame, sel.map)) {
        return;
    }
    for e in &panels {
        commands.entity(e).despawn();
    }
    *built = Some((frame, sel.map));
    let map = &data::MAPS[sel.map.min(data::MAPS.len() - 1)];
    let f = &font.0;
    let px = Val::Px;
    commands.entity(frame).with_children(|ui| {
        ui.spawn((
            ZoneInfo,
            Node {
                position_type: PositionType::Absolute,
                right: px(260.0 + GAP),
                top: px(0.0),
                width: px(WIDTH),
                flex_direction: FlexDirection::Column,
                row_gap: px(4.0),
                padding: UiRect::new(px(16.0), px(12.0), px(14.0), px(16.0)),
                ..default()
            },
        ))
        .with_children(|p| {
            if let (Some(bg), Some(border)) = (&art.tooltip_bg, &art.name_border) {
                p.spawn((
                    tiled_bg_node(bg.clone(), NAME_EDGE, 1.0, FILL),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(4.0),
                        right: px(4.0),
                        top: px(4.0),
                        bottom: px(4.0),
                        ..default()
                    },
                ));
                backdrop_border(p, border, NAME_EDGE, BORDER);
            } else {
                p.spawn((BackgroundColor(FILL), overlay()));
            }
            let text = |p: &mut ChildSpawnerCommands,
                        node: Node,
                        s: &str,
                        size: f32,
                        color: Color,
                        wrap: bool| {
                outlined_text(
                    p,
                    node,
                    (),
                    (),
                    GlueText {
                        text: s,
                        size,
                        color,
                        wrap,
                    },
                    f,
                    1.0,
                );
            };
            text(p, Node::default(), map.name, 16.0, GOLD, false);
            text(
                p,
                Node {
                    width: px(WIDTH - 28.0),
                    margin: UiRect::bottom(px(6.0)),
                    ..default()
                },
                story(map.name),
                12.0,
                Color::WHITE,
                true,
            );
            text(p, Node::default(), "Bosses", 13.0, DIM, false);
            for (time, name, level) in timeline(sel.map) {
                p.spawn(Node {
                    column_gap: px(8.0),
                    ..default()
                })
                .with_children(|row| {
                    text(
                        row,
                        Node {
                            width: px(34.0),
                            ..default()
                        },
                        &time,
                        12.0,
                        GOLD,
                        false,
                    );
                    text(
                        row,
                        Node::default(),
                        &format!("{name}  {level}"),
                        12.0,
                        Color::WHITE,
                        false,
                    );
                });
            }
            p.spawn(Node {
                column_gap: px(8.0),
                margin: UiRect::top(px(2.0)),
                ..default()
            })
            .with_children(|row| {
                text(
                    row,
                    Node {
                        width: px(34.0),
                        ..default()
                    },
                    &clock(data::VICTORY_SECS),
                    12.0,
                    GOLD,
                    false,
                );
                text(row, Node::default(), "Victory", 12.0, DIM, false);
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_zone_has_a_story() {
        for m in data::MAPS {
            assert!(!story(m.name).is_empty(), "{} has no story", m.name);
        }
    }

    #[test]
    fn every_boss_comes_before_the_bell() {
        for (i, m) in data::MAPS.iter().enumerate() {
            let line = timeline(i);
            assert!(!line.is_empty(), "{} has no bosses", m.name);
            assert!(
                line.len() as f32 * data::BOSS_EVERY_SECS < data::VICTORY_SECS,
                "{}",
                m.name
            );
        }
        assert_eq!(timeline(0)[0].0, "2:15");
    }
}
