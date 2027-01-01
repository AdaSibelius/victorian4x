//! Saves and files that the player asks for.

use super::*;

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
fn a_save_that_the_disk_refuses_is_reported_and_can_be_tried_again() {
    let folder = TestFolder::new("refused");
    fs::create_dir_all(&folder.0).expect("the disk is writable");
    // In the way of the folder of saves.
    fs::write(folder.saves().0, "a file").expect("the disk is writable");
    let mut game = Game::open(&folder);
    game.start(&chosen(Map::NorthAtlantic, &SMALL, "france", 7));
    game.save_as("Mine", false);
    let Some(Dialog::Save(dialog)) = &game.desk.dialog else {
        panic!("the dialog stays open");
    };
    assert!(matches!(&dialog.state, SaveState::Failed(why) if why.starts_with("Not saved: ")));
    assert_eq!(game.desk.notice, None);

    fs::remove_file(folder.saves().0).expect("it was just written");
    game.save_as("Mine", false);
    assert_eq!(game.desk.dialog, None);
    assert!(matches!(game.desk.notice, Some(Notice::Saved { .. })));
}
