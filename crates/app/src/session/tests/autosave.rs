//! Saves that the player has not asked for.

use defs::WorldCommand;

use super::*;

#[test]
fn the_game_saves_every_five_minutes_but_only_what_has_changed() {
    let folder = TestFolder::new("five-minutes");
    let mut game = Game::open(&folder);
    game.start(&chosen(Map::NorthAtlantic, &SMALL, "france", 7));
    let name = "Autosave France, North Atlantic 1";
    game.now += 2 * AUTOSAVE_EVERY;
    game.session.update(&mut game.desk, game.now);
    assert_eq!(game.session.next_autosave(), None, "nothing happened yet");

    let began = game.now - 2 * AUTOSAVE_EVERY;
    game.now = began;
    game.pass(1);
    let due = game.session.next_autosave().expect("a day has passed");
    assert!(due >= began + AUTOSAVE_EVERY);
    game.now = due - Duration::from_secs(1);
    game.session.update(&mut game.desk, game.now);
    assert_eq!(game.desk.last_autosave, None);
    game.now = due;
    game.until(|game| game.files() == [name]);
    assert_eq!(game.desk.last_autosave, Some(due));
    assert_eq!(saved_world(&folder, name).state().days_elapsed, 1);
    assert_eq!(game.session.next_autosave(), None);
}

#[test]
fn leaving_and_quitting_save_what_would_be_lost() {
    let folder = TestFolder::new("leaving");
    let mut game = Game::open(&folder);
    let start = chosen(Map::NorthAtlantic, &SMALL, "france", 7);
    game.start(&start);
    game.pass(1);
    game.ask(Request::ToStartScreen);
    game.until(|game| game.session.campaign.is_none());
    let names = [1, 2].map(|it| format!("Autosave France, North Atlantic {it}"));
    assert_eq!(saved_world(&folder, &names[0]).state().days_elapsed, 1);

    game.start(&start);
    game.pass(2);
    game.session.close().expect("the folder is writable");
    assert_eq!(saved_world(&folder, &names[1]).state().days_elapsed, 2);
}

/// Something is in the way of the folder, so nothing can be written.
#[test]
fn a_failed_autosave_keeps_the_campaign_until_the_player_says_otherwise() {
    let folder = TestFolder::new("no-folder");
    fs::create_dir_all(&folder.0).expect("the disk is writable");
    let mut game = Game::open(&folder);
    game.start(&chosen(Map::NorthAtlantic, &SMALL, "france", 7));
    game.pass(1);
    fs::write(folder.saves().0, "a file").expect("the disk is writable");
    game.ask(Request::ToStartScreen);
    game.until(|game| game.desk.notice.is_some());
    let was_leaving = match &game.desk.notice {
        Some(Notice::AutosaveFailed { was_leaving, .. }) => *was_leaving,
        other => panic!("{other:?}"),
    };
    assert!(was_leaving && game.desk.opening.is_none());
    // It goes on, and the next autosave is still due.
    game.pass(1);
    assert!(game.session.next_autosave().is_some());

    game.ask(Request::LeaveUnsaved);
    game.until(|game| game.session.campaign.is_none());
    assert_eq!(game.desk.notice, None);
}

#[test]
fn quitting_waits_for_a_save_that_is_on_its_way() {
    let folder = TestFolder::new("on-its-way");
    let mut game = Game::open(&folder);
    game.start(&chosen(Map::NorthAtlantic, &SMALL, "france", 7));
    game.pass(1);
    let save = |game: &mut Game| {
        let name = "Mine".to_owned();
        let replace = false;
        game.ask(Request::Save { name, replace });
        game.session.update(&mut game.desk, game.now);
        game.session.close().expect("the folder is writable");
    };
    save(&mut game);
    assert_eq!(saved_world(&folder, "Mine").state().days_elapsed, 1);
    let autosave = "Autosave France, North Atlantic 1";
    assert!(!folder.file(autosave).exists(), "nothing was lost");

    // This time nobody is left to answer whether the file may be replaced.
    game.pass(1);
    save(&mut game);
    assert_eq!(saved_world(&folder, "Mine").state().days_elapsed, 1);
    assert_eq!(saved_world(&folder, autosave).state().days_elapsed, 2);
}

#[test]
fn an_order_given_while_the_game_is_paused_is_worth_saving() {
    let folder = TestFolder::new("order");
    let mut game = Game::open(&folder);
    let start = chosen(Map::NorthAtlantic, &SMALL, "france", 7);
    game.start(&start);
    assert_eq!(game.session.next_autosave(), None);
    let country = start.chosen().country.expect("France was chosen");
    let permille = 200;
    let tax = WorldCommand::SetIncomeTax { country, permille };
    let campaign = game.session.campaign.as_mut().expect("a campaign runs");
    let sent = campaign.send(Command::World(tax));
    sent.expect("the thread listens");
    game.session.close().expect("the folder is writable");

    // The order waits for the next day, so both are worlds of the first.
    let mut saved = saved_world(&folder, "Autosave France, North Atlantic 1");
    let mut idle = start.setup(Some(country)).expect("as above").world();
    assert_eq!(saved.state().days_elapsed, 0);
    for world in [&mut saved, &mut idle] {
        world.tick_day();
    }
    assert_ne!(saved.state_hash(), idle.state_hash());
}

#[test]
fn leaving_right_after_a_save_still_notices_that_it_failed() {
    let folder = TestFolder::new("right-after");
    fs::create_dir_all(&folder.0).expect("the disk is writable");
    let mut game = Game::open(&folder);
    game.start(&chosen(Map::NorthAtlantic, &SMALL, "france", 7));
    game.pass(1);
    fs::write(folder.saves().0, "a file").expect("the disk is writable");
    // The autosave goes out first, and its answer is not there yet.
    game.session.autosave(game.now);
    game.ask(Request::ToStartScreen);
    game.until(|game| game.desk.notice.is_some() || game.session.campaign.is_none());
    assert!(game.session.campaign.is_some());
}
