//! Pictures of the shell for a review, with the theme of the app and without a window or GPU. On
//! none of them a text covers another, and in the usual window none is cut off.
//!
//! `cargo test -p app capture_screens -- --ignored --nocapture` writes all screens on Earth after two
//! weeks to `target/captures/`. To choose, set
//! - `CAPTURE_SCREENS` to some of `M F1 ... F11 Concert` and the names in `GROUPS`, with spaces
//!   between them
//! - `CAPTURE_SAVE` to a file that `cli --measure --save-on` wrote, for a crisis or a later year

mod files;
mod paint;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::{env, fs, thread};

use defs::{BuildingTypeId, GoodId, LinkModeId, NodeId, ProfessionId, TickSpeed};
use eframe::icon_data::IconDataExt as _;
use egui::{Color32, ColorImage, IconData, Pos2, RawInput, Rect, Vec2};
use runner::Projector;
use sim::World;

use super::click_at;
use super::drawn::Drawn;
use super::earth_map::EARTH_1836;
use super::layout::{assert_nothing_covered, assert_nothing_cut_off, USUAL};
use crate::facts::Facts;
use crate::shell::{
    BuildingsBy, Groups, MarketsBy, OpenBuildings, OpenCompanies, OpenLinks, OpenMarkets, OpenPops,
    OpenProblem, PopsBy, Scope, Screen, ShellState,
};
use crate::talks::DiplomacyPage;
use crate::ui::{show, use_theme, MIN_WINDOW_SIZE};

/// The window that the app opens, and the smallest that it allows.
const SIZES: [Vec2; 2] = [USUAL, MIN_WINDOW_SIZE];
const CONCERT: &str = "Concert";
const MAP: &str = "M";
/// Ledgers with a group opened, with what else they can group by, and without groups. F2 has
/// them on World.
const GROUPS: [&str; 15] = [
    "F1-open",
    "F2-groups",
    "F2-open",
    "F3-open",
    "F3-places",
    "F3-flat",
    "F4-open",
    "F4-places",
    "F4-place",
    "F4-flat",
    "F5-open",
    "F5-flat",
    "F6-open",
    "F6-places",
    "F6-flat",
];

fn all_screens() -> Vec<String> {
    let keys = Screen::ALL.map(|screen| screen.key().name());
    let names = [MAP].into_iter().chain(keys).chain([CONCERT]).chain(GROUPS);
    names.map(str::to_owned).collect()
}

fn opened(name: &str) -> ShellState {
    let mut shell = ShellState::default();
    shell.docked = match name {
        MAP => None,
        CONCERT => {
            shell.diplomacy_page = DiplomacyPage::Concert;
            Some(Screen::Diplomacy)
        }
        "F1-open" => {
            shell.groups.open_problem = Some(OpenProblem {
                kind: "Shortage",
                part: None,
            });
            Some(Screen::Cabinet)
        }
        grouped if grouped.contains('-') => {
            shell.groups = groups(grouped);
            if grouped.starts_with("F2") {
                shell.scope = Scope::World;
            }
            screen_of(&grouped[..2])
        }
        key => screen_of(key),
    };
    shell
}

fn screen_of(key: &str) -> Option<Screen> {
    let screen = Screen::ALL.into_iter().find(|it| it.key().name() == key);
    Some(screen.unwrap_or_else(|| panic!("no screen {key}, only {:?}", all_screens())))
}

fn groups(name: &str) -> Groups {
    let mut groups = Groups::default();
    let laborers = OpenPops::Of(ProfessionId(0), false);
    match name {
        "F2-groups" => {}
        "F2-open" => groups.open_companies = Some(OpenCompanies(None)),
        "F3-open" => groups.open_markets = Some(OpenMarkets::Of(GoodId(0))),
        "F3-places" => groups.markets_by = MarketsBy::Place,
        "F4-open" => groups.open_buildings = Some(OpenBuildings::Of(BuildingTypeId(0))),
        "F4-places" => groups.buildings_by = BuildingsBy::Place,
        "F4-place" => {
            groups.buildings_by = BuildingsBy::Place;
            groups.open_buildings = Some(OpenBuildings::At(NodeId(0)));
        }
        "F5-open" => groups.open_links = Some(OpenLinks(LinkModeId(3))),
        "F6-open" => groups.open_pops = Some(laborers),
        "F6-places" => groups.pops_by = PopsBy::Place,
        "F3-flat" | "F4-flat" | "F5-flat" | "F6-flat" => groups = Groups::flat(),
        _ => panic!("no list {name}, only {GROUPS:?}"),
    }
    groups
}

fn world() -> World {
    if let Some(path) = env::var_os("CAPTURE_SAVE") {
        let bytes = fs::read(&path).unwrap_or_else(|error| panic!("{path:?}: {error}"));
        return World::load(&bytes).expect("it is a save");
    }
    World::new(Arc::clone(&EARTH_1836), 42)
}

/// The window once nothing moves any more, after a click on the text `click` if there is one.
fn picture(
    size: Vec2,
    click: Option<&str>,
    mut draw: impl FnMut(&egui::Context),
) -> (Drawn, ColorImage) {
    let ctx = egui::Context::default();
    use_theme(&ctx);
    let mut atlas = ColorImage::default();
    let mut frame = |events: Vec<egui::Event>| {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            ..Default::default()
        };
        let output = ctx.run(input, &mut draw);
        paint::update(&mut atlas, output.textures_delta);
        let mut drawn = Drawn::default();
        drawn.read(&output.shapes);
        (drawn, output.shapes)
    };
    let mut settled = || (0..12).map(|_| frame(Vec::new())).last();
    let (mut drawn, mut shapes) = settled().expect("twelve frames");
    if let Some(label) = click {
        let position = drawn.position(label);
        for event in click_at(position) {
            frame(vec![event]);
        }
        let mut settled = || (0..12).map(|_| frame(Vec::new())).last();
        (drawn, shapes) = settled().expect("twelve frames");
    }
    let shapes = ctx.tessellate(shapes, 1.0);
    let picture = paint::paint([size.x as usize, size.y as usize], &atlas, &shapes);
    (drawn, picture)
}

fn screen(name: &str, mut shell: ShellState, size: Vec2, facts: Facts<'_>) -> ColorImage {
    let (drawn, picture) = picture(size, None, |ctx| {
        show(ctx, &mut shell, facts);
    });
    let name = format!("{name} at {size}");
    assert_nothing_covered(&drawn, shell.docked, &name);
    // Long tables are scrolled sideways in a smaller one.
    if size == USUAL {
        assert_nothing_cut_off(&drawn, shell.docked, &name);
    }
    // Background of the panels, so the theme is there, and enough drawn on it.
    let panel = Color32::from_rgb(20, 25, 34);
    let empty = picture.pixels.iter().filter(|pixel| **pixel == panel);
    let empty = empty.count() as f32 / picture.pixels.len() as f32;
    assert!((0.05..0.95).contains(&empty), "{empty} of it is empty");
    picture
}

/// The app icon is the only picture that eframe can write as a PNG, so this passes for one.
fn png(picture: &ColorImage) -> Vec<u8> {
    let [width, height] = picture.size.map(|side| side as u32);
    let rgba = picture.as_raw().to_vec();
    let icon = IconData {
        rgba,
        width,
        height,
    };
    icon.to_png_bytes().expect("the picture has its size")
}

fn captures() -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/captures");
    fs::create_dir_all(&folder).expect("the target folder is writable");
    folder.canonicalize().expect("it was just created")
}

fn write(folder: &Path, name: &str, size: Vec2, picture: &ColorImage) {
    let path = folder.join(format!("{name}-{}x{}.png", size.x, size.y));
    println!("{}", path.display());
    fs::write(&path, png(picture)).expect("the target folder is writable");
}

#[test]
#[ignore = "writes files: the stage `app-ignored` of the full gate runs it, and whoever needs them"]
fn capture_screens_at_both_review_sizes() {
    let names = env::var("CAPTURE_SCREENS").map_or_else(
        |_| all_screens(),
        |names| names.split_whitespace().map(str::to_owned).collect(),
    );
    let shells: Vec<ShellState> = names.iter().map(|name| opened(name)).collect();
    let mut world = world();
    let mut projector = Projector::default();
    if env::var_os("CAPTURE_SAVE").is_none() {
        for _ in 0..14 {
            world.tick_day();
            projector.day_passed(&world);
        }
    }
    let folder = captures();
    let snapshot = projector.snapshot(&world, TickSpeed::Pause, None);
    let facts = Facts {
        defs: world.defs(),
        snapshot: &snapshot,
    };
    let draw_all = |size: Vec2| {
        for (name, shell) in names.iter().zip(&shells) {
            write(
                &folder,
                name,
                size,
                &screen(name, shell.clone(), size, facts),
            );
        }
    };
    thread::scope(|scope| {
        for size in SIZES {
            scope.spawn(move || draw_all(size));
        }
    });
}

/// Half white over black is gray everywhere, also where the two triangles of the rectangle meet.
#[test]
fn a_captured_rectangle_covers_its_pixels_once_and_stays_within_its_clip() {
    let gray = Color32::from_white_alpha(128);
    let mut mesh = egui::Mesh::default();
    mesh.add_colored_rect(
        Rect::from_min_max(egui::pos2(1.0, 1.0), egui::pos2(7.0, 5.0)),
        gray,
    );
    let shapes = [egui::ClippedPrimitive {
        clip_rect: Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(5.0, 9.0)),
        primitive: egui::epaint::Primitive::Mesh(mesh),
    }];
    let white = ColorImage::filled([1, 1], Color32::WHITE);
    let picture = paint::paint([8, 6], &white, &shapes);
    for (index, pixel) in picture.pixels.iter().enumerate() {
        let (x, y) = (index % 8, index / 8);
        let inside = (1..5).contains(&x) && (1..5).contains(&y);
        let expected = if inside {
            Color32::from_gray(128)
        } else {
            Color32::BLACK
        };
        assert_eq!(*pixel, expected, "at {x}, {y}");
    }
}
