//! The start screen.

use egui::{pos2, Context, Event, Modifiers, Pos2, RawInput, Rect};

use super::drawn::Drawn;
use super::files::desk;
use super::{click_at, CHANNEL_1836};
use crate::files::{Dialog, FileDesk, Request};
use crate::maps::Map;
use crate::saves::{Content, Unreadable};
use crate::start::StartScreen;
use crate::ui::{show_start, use_theme};

struct Screen {
    ctx: Context,
    start: StartScreen,
    desk: FileDesk,
}

impl Screen {
    fn new(desk: FileDesk) -> Self {
        let ctx = Context::default();
        use_theme(&ctx);
        let maps = vec![
            (Map::NorthAtlantic, (**CHANNEL_1836).clone()),
            (Map::Earth, (**CHANNEL_1836).clone()),
        ];
        let start = StartScreen::new(maps);
        Self { ctx, start, desk }
    }

    fn frame(&mut self, events: Vec<Event>) -> Drawn {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1440.0, 900.0))),
            events,
            ..Default::default()
        };
        let (start, desk) = (&mut self.start, &mut self.desk);
        let output = self.ctx.run(input, |ctx| show_start(ctx, start, desk));
        let mut drawn = Drawn::default();
        drawn.read(&output.shapes);
        drawn
    }

    fn settled(&mut self) -> Drawn {
        (0..6).for_each(|_| drop(self.frame(Vec::new())));
        self.frame(Vec::new())
    }

    fn click(&mut self, label: &str) {
        let position = self.settled().position(label);
        self.click_at(position);
    }

    fn click_at(&mut self, position: Pos2) {
        for event in click_at(position) {
            self.frame(vec![event]);
        }
    }

    fn type_over(&mut self, old: &str, new: &str) {
        self.click(old);
        let all = Event::Key {
            key: egui::Key::A,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        };
        self.frame(vec![all]);
        self.frame(vec![Event::Text(new.to_owned())]);
    }
}

#[test]
fn a_campaign_starts_as_the_chosen_country_with_the_typed_seed() {
    let mut screen = Screen::new(FileDesk::default());
    let seed = screen.start.seed.clone();
    screen.click("France");
    screen.type_over(&seed, "1848");
    screen.click("Start as France");
    let [Request::Start(setup)] = &screen.desk.requests[..] else {
        panic!("{:?}", screen.desk.requests);
    };
    let countries = &CHANNEL_1836.scenario.countries;
    let player = setup.player.expect("somebody plays");
    assert_eq!(countries[player].key, "france");
    assert_eq!(setup.seed, 1848);

    screen.desk.requests.clear();
    screen.click("Watch with nobody playing");
    let [Request::Start(setup)] = &screen.desk.requests[..] else {
        panic!("{:?}", screen.desk.requests);
    };
    assert_eq!((setup.player, setup.seed), (None, 1848));
}

#[test]
fn a_seed_that_is_no_number_starts_nothing() {
    let mut screen = Screen::new(FileDesk::default());
    screen.start.seed = "x".to_owned();
    screen.click("Start as Britain");
    screen.click("Watch with nobody playing");
    assert_eq!(screen.desk.requests, []);
    screen.click("Random");
    assert!(screen.start.setup(None).is_some());
}

#[test]
fn the_list_finds_countries_by_their_capital_and_each_map_keeps_its_choice() {
    let mut screen = Screen::new(FileDesk::default());
    screen.start.find = "paris".to_owned();
    let drawn = screen.settled();
    assert!(drawn.shows("France") && !drawn.shows("Prussia"));
    screen.click("France");
    screen.click("Earth");
    assert!(screen.settled().shows("Start as Britain"));
    screen.click("North Atlantic");
    assert!(screen.settled().shows("Start as France"));
}

#[test]
fn continue_loads_the_newest_save_that_is_whole() {
    let newest = |desk| {
        let mut screen = Screen::new(desk);
        // The title reads the same and comes first.
        let drawn = screen.settled();
        let mut buttons = drawn.texts.iter().filter(|it| it.text == "Continue");
        let button = buttons
            .next_back()
            .expect("there is something to load")
            .center;
        screen.click_at(button);
        screen.desk.requests
    };
    let load = |name: &str| vec![Request::Load(name.to_owned())];
    assert_eq!(newest(desk()), load("Autosave Britain 1"));
    let mut damaged = desk();
    damaged.saves[0].content = Content::Unreadable(Unreadable::Damaged);
    assert_eq!(newest(damaged), load("Autosave Britain 3"));
}

#[test]
fn recent_saves_load_with_a_click_unless_they_are_damaged() {
    let mut screen = Screen::new(desk());
    screen.click("Britain 1 Jan 1837, damaged");
    assert_eq!(screen.desk.requests, []);
    screen.click("Before the Oregon crisis");
    let name = "Before the Oregon crisis".to_owned();
    assert_eq!(screen.desk.requests, [Request::Load(name)]);
    screen.click("All saves… ⌘O");
    assert!(matches!(screen.desk.dialog, Some(Dialog::Load(_))));
    // Away from the dialog.
    screen.click_at(pos2(5.0, 5.0));
    assert_eq!(screen.desk.dialog, None);
}
