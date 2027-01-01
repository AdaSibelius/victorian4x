//! Starts, saves, and loads campaigns as the window does, with real files and threads.

use std::path::Path;
use std::sync::Arc;
use std::{env, fs};

use crossbeam_channel::{Receiver, Sender};
use defs::{Command, Date};
use sim::World;

use super::*;
use crate::app::launch;
use crate::args::Mode;
use crate::files::{LoadDialog, SaveDialog};
use crate::maps::Map;
use crate::saves::tests::{first_day, TestFolder, SMALL};
use crate::saves::{Content, Unreadable};
use crate::start::StartScreen;

mod autosave;

const PATIENCE: Duration = Duration::from_secs(20);

/// The app without its window.
struct Game {
    session: Session,
    desk: FileDesk,
    woken: Receiver<()>,
    now: Instant,
}

fn waker() -> (Wake, Receiver<()>) {
    let (notify, woken): (Sender<()>, _) = crossbeam_channel::unbounded();
    let wake = move || {
        // Nobody listens any more once a test ends.
        let _ = notify.send(());
    };
    (Arc::new(wake), woken)
}

impl Game {
    fn open(folder: &TestFolder) -> Self {
        let (wake, woken) = waker();
        let session = Session::new(folder.saves(), None, wake).expect("a thread can be started");
        Self {
            session,
            desk: FileDesk::default(),
            woken,
            now: Instant::now(),
        }
    }

    /// Draw frames without a picture, each after something new, until `done`.
    fn until(&mut self, done: impl Fn(&mut Self) -> bool) {
        let deadline = Instant::now() + PATIENCE;
        loop {
            self.session.update(&mut self.desk, self.now);
            if done(self) {
                return;
            }
            let woken = self.woken.recv_deadline(deadline);
            woken.expect("what the test waits for happens in time");
        }
    }

    fn ask(&mut self, request: Request) {
        self.desk.request(request);
    }

    fn start(&mut self, start: &StartScreen) {
        let player = start.chosen().country;
        let setup = start.setup(player).expect("the seed is a number");
        self.ask(Request::Start(setup));
        self.until(|game| game.session.campaign.is_some());
    }

    fn day(&mut self) -> u64 {
        let campaign = self.session.campaign.as_mut();
        campaign.expect("a campaign runs").snapshot().days_elapsed
    }

    fn pass(&mut self, days: u64) {
        let end = self.day() + days;
        let campaign = self.session.campaign.as_mut().expect("as above");
        for _ in 0..days {
            campaign.send(Command::StepDay).expect("the thread listens");
        }
        self.until(|game| game.day() == end);
    }

    fn save_as(&mut self, name: &str, replace: bool) {
        self.desk.dialog = Some(Dialog::Save(SaveDialog {
            name: Some(name.to_owned()),
            state: SaveState::Saving,
        }));
        let name = name.to_owned();
        self.ask(Request::Save { name, replace });
        self.until(|game| {
            !matches!(&game.desk.dialog, Some(Dialog::Save(it)) if it.state == SaveState::Saving)
        });
    }

    fn load(&mut self, name: &str) {
        self.desk.dialog = Some(Dialog::Load(LoadDialog::default()));
        self.ask(Request::Load(name.to_owned()));
        self.session.update(&mut self.desk, self.now);
        self.until(|game| game.desk.opening.is_none());
    }

    fn files(&self) -> Vec<&str> {
        let mut names: Vec<_> = self.desk.saves.iter().map(|it| it.name.as_str()).collect();
        names.sort_unstable();
        names
    }

    fn content(&self, name: &str) -> Option<&Content> {
        self.desk.find(name).map(|save| &save.content)
    }
}

/// The start screen after the player has chosen a country and typed a seed.
fn chosen(map: Map, defs: &defs::Defs, country: &str, seed: u64) -> StartScreen {
    let mut start = StartScreen::new(vec![(map, defs.clone())]);
    let countries = &defs.scenario.countries;
    let country = countries.ids().find(|id| countries[*id].key == country);
    assert!(country.is_some() && country != defs.scenario.player);
    start.maps[0].country = country;
    start.seed = seed.to_string();
    start
}

fn saved_world(folder: &TestFolder, name: &str) -> World {
    let bytes = fs::read(folder.file(name)).expect("the file is there");
    World::load(&bytes).expect("it is a save")
}

/// Plays 9 days, saves, closes the game, and plays 9 more from the file in another one.
fn a_loaded_campaign_goes_on_as_if_never_interrupted(test: &str, start: &StartScreen) {
    let folder = TestFolder::new(test);
    let mut first = Game::open(&folder);
    first.start(start);
    first.pass(9);
    first.save_as("Half way", false);
    assert!(matches!(first.desk.notice, Some(Notice::Saved { .. })));
    drop(first);

    let mut second = Game::open(&folder);
    second.load("Half way");
    assert_eq!(second.day(), 9);
    second.pass(9);
    second.save_as("The end", false);

    let setup = start.setup(start.chosen().country);
    let mut straight = setup.expect("the seed is a number").world();
    for _ in 0..18 {
        straight.tick_day();
    }
    let loaded = saved_world(&folder, "The end");
    assert_eq!(loaded.state_hash(), straight.state_hash());
    assert_eq!(loaded.defs().scenario.player, start.chosen().country);

    // Another seed is another campaign, so the hash above depends on the one that was typed.
    let mut other = start.setup(start.chosen().country).expect("as above");
    other.seed += 1;
    let mut other = other.world();
    for _ in 0..18 {
        other.tick_day();
    }
    assert_ne!(loaded.state_hash(), other.state_hash());
}

#[test]
fn a_campaign_saved_and_loaded_on_the_small_map_ends_like_one_played_straight_on() {
    let start = chosen(Map::NorthAtlantic, &SMALL, "france", 7);
    a_loaded_campaign_goes_on_as_if_never_interrupted("small", &start);
}

#[test]
#[ignore = "takes seconds: the stage `app-ignored` of the full gate runs it"]
fn a_campaign_saved_and_loaded_on_earth_ends_like_one_played_straight_on() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let earth = defs::load_defs(&data).expect("the shipped data is valid");
    let start = chosen(Map::Earth, &earth, "persia", 7);
    a_loaded_campaign_goes_on_as_if_never_interrupted("earth", &start);
}

#[test]
fn spoiled_files_stay_as_they_are_and_the_campaign_goes_on() {
    let folder = TestFolder::new("spoiled");
    let good = first_day();
    let mut newer = good.clone();
    newer[4] += 1;
    let spoiled = [
        ("Damaged", good[..good.len() / 2].to_vec()),
        ("Newer", newer),
        ("Photo", b"a photo".to_vec()),
    ];
    fs::create_dir_all(folder.saves().0).expect("the folder is writable");
    for (name, bytes) in &spoiled {
        fs::write(folder.file(name), bytes).expect("the folder is writable");
    }
    let mut game = Game::open(&folder);
    game.start(&chosen(Map::NorthAtlantic, &SMALL, "france", 7));
    game.pass(2);
    for (name, bytes) in &spoiled {
        game.load(name);
        let Some(Dialog::Load(dialog)) = &game.desk.dialog else {
            panic!("the dialog stays open");
        };
        let problem = dialog.problem.as_ref().expect("the player hears why");
        let reason = World::load(bytes).expect_err("it is spoiled");
        let reason = Unreadable::from(reason);
        assert!(problem.contains(&reason.in_a_sentence()), "{problem}");
        game.until(|game| game.content(name) == Some(&Content::Unreadable(reason.clone())));
        assert_eq!(&fs::read(folder.file(name)).expect("it is there"), bytes);
    }
    game.pass(1);
    assert_eq!(game.day(), 3);
}

#[test]
fn a_file_from_elsewhere_is_listed_once_a_dialog_opens() {
    let folder = TestFolder::new("elsewhere");
    let mut game = Game::open(&folder);
    game.start(&chosen(Map::NorthAtlantic, &SMALL, "france", 7));
    game.save_as("Mine", false);
    game.until(|game| game.files() == ["Mine"]);
    fs::copy(folder.file("Mine"), folder.file("Copied")).expect("the folder is writable");
    let dialog = Dialog::Load(LoadDialog::default());
    game.desk.open(dialog, &mut Vec::new());
    game.until(|game| game.files() == ["Copied", "Mine"]);
}

#[test]
fn the_player_is_asked_before_a_save_is_replaced() {
    let folder = TestFolder::new("asked");
    let mut game = Game::open(&folder);
    game.start(&chosen(Map::NorthAtlantic, &SMALL, "france", 7));
    game.save_as("Mine", false);
    let first = saved_world(&folder, "Mine");
    game.pass(1);
    game.save_as("Mine", false);
    let Some(Dialog::Save(dialog)) = &game.desk.dialog else {
        panic!("the dialog stays open");
    };
    assert_eq!(dialog.state, SaveState::Confirming("Mine".to_owned()));
    let unchanged = saved_world(&folder, "Mine");
    assert_eq!(unchanged.state_hash(), first.state_hash());
    game.save_as("Mine", true);
    assert_eq!(game.desk.dialog, None);
    assert_eq!(saved_world(&folder, "Mine").state().days_elapsed, 1);
}

#[test]
fn arguments_start_a_campaign_with_their_country_and_seed() {
    let start = StartScreen::new(vec![(Map::NorthAtlantic, (**SMALL).clone())]);
    let launched = |mode| launch(mode, &start, &waker().0).map(|(campaign, _)| campaign);
    let world = |campaign: Option<Campaign>| {
        let saved = campaign.expect("no start screen").save();
        let bytes = saved.expect("the thread listens").recv_timeout(PATIENCE);
        World::load(&bytes.expect("it answers")).expect("it is a save")
    };
    let none = launched(Mode::StartScreen).expect("nothing can go wrong");
    assert!(none.is_none());

    let country = Some("france".to_owned());
    let mode = Mode::Campaign { country, seed: 7 };
    let played = world(launched(mode).expect("there is a France"));
    let expected = chosen(Map::NorthAtlantic, &SMALL, "france", 7);
    let expected = expected.setup(expected.chosen().country);
    let expected = expected.expect("the seed is a number").world();
    assert_eq!(played.state_hash(), expected.state_hash());
    assert_eq!(played.defs(), expected.defs());

    let stress = launched(Mode::Stress { seed: 42 }).expect("nothing can go wrong");
    assert!(stress.as_ref().is_some_and(|campaign| !campaign.is_kept));
    let stress = world(stress);
    let scenario = &stress.defs().scenario;
    assert!(scenario.nodes.len() > SMALL.scenario.nodes.len());
    assert_eq!(scenario.start, Date::CAMPAIGN_START);

    let country = Some("atlantis".to_owned());
    assert!(launched(Mode::Campaign { country, seed: 7 }).is_err());
}
