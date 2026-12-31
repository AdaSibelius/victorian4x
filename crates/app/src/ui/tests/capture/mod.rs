//! Pictures of the shell for a review, with the theme of the app and without a window or GPU.
//!
//! `cargo test -p app capture_screens -- --ignored --nocapture` writes all screens on Earth after two
//! weeks to `target/captures/`. To choose, set
//! - `CAPTURE_SCREENS` to some of `M F1 ... F11 Concert F1-open F3-open F3-places F3-flat`, with
//!   spaces between them
//! - `CAPTURE_SAVE` to a file that `cli --measure --save-on` wrote, for a crisis or a later year

mod paint;

use std::path::Path;
use std::sync::Arc;
use std::{env, fs, thread};

use defs::{GoodId, TickSpeed};
use eframe::icon_data::IconDataExt as _;
use egui::{Color32, ColorImage, IconData, Pos2, RawInput, Rect, Vec2};
use runner::Projector;
use sim::World;

use super::earth_map::EARTH_1836;
use crate::facts::Facts;
use crate::shell::{MarketsBy, OpenMarkets, OpenProblem, Screen, ShellState};
use crate::talks::DiplomacyPage;
use crate::ui::{show, use_theme, MIN_WINDOW_SIZE};

/// The window that the app opens, and the smallest that it allows.
const SIZES: [Vec2; 2] = [egui::vec2(1440.0, 900.0), MIN_WINDOW_SIZE];
const CONCERT: &str = "Concert";
const MAP: &str = "M";
/// F1 and F3 with a group opened, and F3 with what else it can group by.
const GROUPS: [&str; 4] = ["F1-open", "F3-open", "F3-places", "F3-flat"];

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
            shell.open_problem = Some(OpenProblem {
                kind: "Shortage",
                part: None,
            });
            Some(Screen::Cabinet)
        }
        "F3-open" => {
            shell.open_markets = Some(OpenMarkets::Of(GoodId(0)));
            Some(Screen::Markets)
        }
        "F3-places" => {
            shell.markets_by = MarketsBy::Place;
            Some(Screen::Markets)
        }
        "F3-flat" => {
            shell.markets_by = MarketsBy::Nothing;
            Some(Screen::Markets)
        }
        key => {
            let screen = Screen::ALL.into_iter().find(|it| it.key().name() == key);
            Some(screen.unwrap_or_else(|| panic!("no screen {key}, only {:?}", all_screens())))
        }
    };
    shell
}

fn world() -> World {
    if let Some(path) = env::var_os("CAPTURE_SAVE") {
        let bytes = fs::read(&path).unwrap_or_else(|error| panic!("{path:?}: {error}"));
        return World::load(&bytes).expect("it is a save");
    }
    World::new(Arc::clone(&EARTH_1836), 42)
}

/// The window once nothing moves any more.
fn picture(mut shell: ShellState, size: Vec2, facts: Facts<'_>) -> ColorImage {
    let ctx = egui::Context::default();
    use_theme(&ctx);
    let mut atlas = ColorImage::default();
    let mut shapes = Vec::new();
    for _ in 0..12 {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| {
            show(ctx, &mut shell, facts);
        });
        paint::update(&mut atlas, output.textures_delta);
        shapes = output.shapes;
    }
    let shapes = ctx.tessellate(shapes, 1.0);
    let picture = paint::paint([size.x as usize, size.y as usize], &atlas, &shapes);
    // Background of the panels, so the theme is there, and enough drawn on it.
    let panel = ctx.style().visuals.panel_fill;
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
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/captures");
    fs::create_dir_all(&folder).expect("the target folder is writable");
    let folder = folder.canonicalize().expect("it was just created");
    let snapshot = projector.snapshot(&world, TickSpeed::Pause, None);
    let facts = Facts {
        defs: world.defs(),
        snapshot: &snapshot,
    };
    let draw_all = |size: Vec2| {
        for (name, shell) in names.iter().zip(&shells) {
            let path = folder.join(format!("{name}-{}x{}.png", size.x, size.y));
            println!("{}", path.display());
            let picture = picture(shell.clone(), size, facts);
            fs::write(&path, png(&picture)).expect("the target folder is writable");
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
