//! The glue art Warcraft Survivors draws with, loaded off the player's own patch chain, plus the
//! texcoord tables of `CharacterCreate.lua` and the glue palette. Every piece is optional: with no
//! client data the screens fall back to plain text buttons.

use bevy::prelude::*;

use benilla_assets::WorldAssets;

use super::add_material::AddUiMaterial;
use super::backdrop::BackdropEdges;

// ── The authored glue palette ────────────────────────────────────────────────────────────────────

/// `GlueFontNormal*`'s gold (GlueFonts.xml: 1.0, 0.78, 0).
pub(crate) const GOLD: Color = Color::srgb(1.0, 0.78, 0.0);
/// `GlueFontDisable*`'s gray.
pub(crate) const DIM: Color = Color::srgb(0.5, 0.5, 0.5);
/// Fallbacks with no client art.
pub(crate) const BTN_BG: Color = Color::srgba(1.0, 1.0, 1.0, 0.05);
pub(crate) const BTN_HOVER: Color = Color::srgba(1.0, 1.0, 1.0, 0.14);

/// The name box's backdrop: `Glue-Tooltip-Border`, edge/tile 16.
pub(crate) const NAME_EDGE: f32 = 16.0;

// ── The art set ──────────────────────────────────────────────────────────────────────────────────

/// One spinner arrow's states, `Glue-{Left,Right}Arrow-Button-{Up,Down,Highlight}`.
pub(crate) struct ArrowArt {
    pub(crate) up: Handle<Image>,
    pub(crate) down: Option<Handle<Image>>,
    pub(crate) hi: Option<Handle<AddUiMaterial>>,
}

/// The create screen's reference art, loaded from the player's client data on first entry.
#[derive(Resource, Default)]
pub(crate) struct GlueArt {
    tried: bool,
    pub(crate) races: Option<(Handle<Image>, Vec2)>,
    pub(crate) classes: Option<(Handle<Image>, Vec2)>,
    pub(crate) gender: Option<(Handle<Image>, Vec2)>,
    pub(crate) factions: Option<(Handle<Image>, Vec2)>,
    pub(crate) banners: Option<Handle<Image>>,
    pub(crate) hilight: Option<Handle<AddUiMaterial>>,
    pub(crate) logo: Option<Handle<Image>>,
    pub(crate) arrow_left: Option<ArrowArt>,
    pub(crate) arrow_right: Option<ArrowArt>,
    pub(crate) button_up: Option<(Handle<Image>, Vec2)>,
    pub(crate) button_down: Option<(Handle<Image>, Vec2)>,
    pub(crate) button_dis: Option<(Handle<Image>, Vec2)>,
    pub(crate) button_hi: Option<Handle<AddUiMaterial>>,
    /// The tower frame: `UI-CharacterCreate-Background` (stretched) under three stacked
    /// `UI-CharacterCreate-OuterBorder` pieces.
    pub(crate) tower_bg: Option<Handle<Image>>,
    pub(crate) tower_border: Option<(Handle<Image>, Vec2)>,
    /// The 64² shadow behind every race/class/gender icon.
    pub(crate) icon_shadow: Option<Handle<Image>>,
    /// The dial rows' `CharacterCreate-LabelFrame`: 128×64, a 25|stretch|25 horizontal 3-slice.
    pub(crate) label_frame: Option<(Handle<Image>, Vec2)>,
    pub(crate) name_border: Option<BackdropEdges>,
    pub(crate) tooltip_bg: Option<Handle<Image>>,
    /// `Glue-CharacterSelect-Highlight` (ADD), on hover and on the locked selected row.
    pub(crate) select_highlight: Option<Handle<AddUiMaterial>>,
    /// The delete/rename dialog: `UI-DialogBox-Border` (edge 32) over `-Background`.
    pub(crate) dialog_border: Option<BackdropEdges>,
    pub(crate) dialog_bg: Option<Handle<Image>>,
    pub(crate) dialog_header: Option<(Handle<Image>, Vec2)>,
}

impl GlueArt {
    /// Load the art set once; a piece that fails stays `None`.
    pub(crate) fn ensure_loaded(
        &mut self,
        assets: &mut WorldAssets,
        images: &mut Assets<Image>,
        add_mats: &mut Assets<AddUiMaterial>,
    ) {
        if self.tried {
            return;
        }
        self.tried = true;
        fn sized(
            assets: &mut WorldAssets,
            path: &str,
            images: &mut Assets<Image>,
        ) -> Option<(Handle<Image>, Vec2)> {
            let h = assets.sprite_texture(path, images)?;
            let size = images.get(&h)?.size_f32();
            Some((h, size))
        }
        fn arrow(
            assets: &mut WorldAssets,
            side: &str,
            images: &mut Assets<Image>,
            add_mats: &mut Assets<AddUiMaterial>,
        ) -> Option<ArrowArt> {
            let base = format!("Interface\\Glues\\Common\\Glue-{side}Arrow-Button-");
            Some(ArrowArt {
                up: assets.sprite_texture(&format!("{base}Up"), images)?,
                down: assets.sprite_texture(&format!("{base}Down"), images),
                hi: add_overlay(
                    assets,
                    &format!("{base}Highlight"),
                    FULL_TC,
                    images,
                    add_mats,
                ),
            })
        }
        const CC: &str = "Interface\\Glues\\CharacterCreate\\UI-CharacterCreate-";
        const GB: &str = "Interface\\Glues\\Common\\Glue-Panel-Button-";
        self.races = sized(assets, &format!("{CC}Races"), images);
        self.classes = sized(assets, &format!("{CC}Classes"), images);
        self.gender = sized(assets, &format!("{CC}Gender"), images);
        self.factions = sized(assets, &format!("{CC}Factions"), images);
        self.banners = assets.sprite_texture(&format!("{CC}Banners"), images);
        // No `CheckButtonHilight`: the template's `CheckedTexture` is commented out in 1.12
        // GlueXML, so the selected look is the locked highlight alone.
        self.hilight = add_overlay(
            assets,
            "Interface\\Buttons\\ButtonHilight-Square",
            FULL_TC,
            images,
            add_mats,
        );
        self.logo = assets.sprite_texture("Interface\\Glues\\Common\\Glues-WoW-Logo", images);
        self.arrow_left = arrow(assets, "Left", images, add_mats);
        self.arrow_right = arrow(assets, "Right", images, add_mats);
        self.button_up = sized(assets, &format!("{GB}Up"), images);
        self.button_down = sized(assets, &format!("{GB}Down"), images);
        self.button_dis = sized(assets, &format!("{GB}Disabled"), images);
        self.button_hi = add_overlay(
            assets,
            &format!("{GB}Highlight"),
            BUTTON_HI_TC,
            images,
            add_mats,
        );
        self.tower_bg = assets.sprite_texture(&format!("{CC}Background"), images);
        self.tower_border = sized(assets, &format!("{CC}OuterBorder"), images);
        self.icon_shadow = assets.sprite_texture(&format!("{CC}IconShadow"), images);
        self.label_frame = sized(
            assets,
            "Interface\\Glues\\CharacterCreate\\CharacterCreate-LabelFrame",
            images,
        );
        self.name_border = super::backdrop::backdrop_edges(
            assets,
            "Interface\\Glues\\Common\\Glue-Tooltip-Border",
            images,
        );
        self.tooltip_bg =
            assets.sprite_texture("Interface\\Tooltips\\UI-Tooltip-Background", images);
        self.select_highlight = add_overlay(
            assets,
            "Interface\\Glues\\CharacterSelect\\Glue-CharacterSelect-Highlight",
            FULL_TC,
            images,
            add_mats,
        );
        self.dialog_border = super::backdrop::backdrop_edges(
            assets,
            "Interface\\DialogFrame\\UI-DialogBox-Border",
            images,
        );
        self.dialog_bg =
            assets.sprite_texture("Interface\\DialogFrame\\UI-DialogBox-Background", images);
        self.dialog_header = sized(
            assets,
            "Interface\\DialogFrame\\UI-DialogBox-Header",
            images,
        );
        debug!(
            "glue art: races {} classes {} gender {} factions {} banners {} hilight {} logo {} \
             arrows {}/{} button {}/{}/{}/{} tower {}/{} shadow {} label {} border {} bg {} \
             sel-hi {} dialog {}/{}/{}",
            self.races.is_some(),
            self.classes.is_some(),
            self.gender.is_some(),
            self.factions.is_some(),
            self.banners.is_some(),
            self.hilight.is_some(),
            self.logo.is_some(),
            self.arrow_left.is_some(),
            self.arrow_right.is_some(),
            self.button_up.is_some(),
            self.button_down.is_some(),
            self.button_dis.is_some(),
            self.button_hi.is_some(),
            self.tower_bg.is_some(),
            self.tower_border.is_some(),
            self.icon_shadow.is_some(),
            self.label_frame.is_some(),
            self.name_border.is_some(),
            self.tooltip_bg.is_some(),
            self.select_highlight.is_some(),
            self.dialog_border.is_some(),
            self.dialog_bg.is_some(),
            self.dialog_header.is_some(),
        );
    }
}

// ── WoW `alphaMode="ADD"` overlays ───────────────────────────────────────────────────────────────

/// The whole-texture uv rect for [`add_overlay`].
const FULL_TC: [f32; 4] = [0.0, 1.0, 0.0, 1.0];

/// One `alphaMode="ADD"` highlight (a glow authored on opaque black) as an [`AddUiMaterial`];
/// `tc` is the `[left, right, top, bottom]` texcoord region.
fn add_overlay(
    assets: &mut WorldAssets,
    path: &str,
    tc: [f32; 4],
    images: &mut Assets<Image>,
    add_mats: &mut Assets<AddUiMaterial>,
) -> Option<Handle<AddUiMaterial>> {
    let texture = assets.sprite_texture(path, images)?;
    Some(add_mats.add(AddUiMaterial {
        texture,
        rect: Vec4::new(tc[0], tc[2], tc[1], tc[3]),
    }))
}

// ── The icon-cell tables (CharacterCreate.lua's *_ICON_TCOORDS, verbatim) ────────────────────────

/// A race's cell in `UI-CharacterCreate-Races` (col, row; female is row + 2), `RACE_ICON_TCOORDS`.
fn race_cell(race: u8) -> Option<(f32, f32)> {
    Some(match race {
        1 => (0.0, 0.0), // Human
        3 => (1.0, 0.0), // Dwarf
        7 => (2.0, 0.0), // Gnome
        4 => (3.0, 0.0), // Night Elf
        6 => (0.0, 1.0), // Tauren
        5 => (1.0, 1.0), // Scourge
        8 => (2.0, 1.0), // Troll
        2 => (3.0, 1.0), // Orc
        _ => return None,
    })
}

pub(crate) fn race_tc(race: u8, sex: u8) -> Option<[f32; 4]> {
    let (c, r) = race_cell(race)?;
    let r = r + if sex == 1 { 2.0 } else { 0.0 };
    Some([c * 0.25, (c + 1.0) * 0.25, r * 0.25, (r + 1.0) * 0.25])
}

/// A class icon's texcoords in `UI-CharacterCreate-Classes`, `CLASS_ICON_TCOORDS` verbatim.
pub(crate) fn class_tc(class: u8) -> Option<[f32; 4]> {
    Some(match class {
        1 => [0.0, 0.25, 0.0, 0.25],              // Warrior
        8 => [0.25, 0.49609375, 0.0, 0.25],       // Mage
        4 => [0.49609375, 0.7421875, 0.0, 0.25],  // Rogue
        11 => [0.7421875, 0.98828125, 0.0, 0.25], // Druid
        3 => [0.0, 0.25, 0.25, 0.5],              // Hunter
        7 => [0.25, 0.49609375, 0.25, 0.5],       // Shaman
        5 => [0.49609375, 0.7421875, 0.25, 0.5],  // Priest
        9 => [0.7421875, 0.98828125, 0.25, 0.5],  // Warlock
        2 => [0.0, 0.25, 0.5, 0.75],              // Paladin
        _ => return None,
    })
}

/// `GlueButtons.xml` texcoords: Up/Down/Disabled share one region, the Highlight has its own.
pub(crate) const BUTTON_TC: [f32; 4] = [0.0, 0.578125, 0.0, 0.75];
pub(crate) const BUTTON_HI_TC: [f32; 4] = [0.0, 0.625, 0.0, 0.6875];

/// Texcoords to an `ImageNode` pixel rect on a texture of `size`.
pub(crate) fn tc_rect(size: Vec2, tc: [f32; 4]) -> Rect {
    Rect::new(
        tc[0] * size.x,
        tc[2] * size.y,
        tc[1] * size.x,
        tc[3] * size.y,
    )
}
