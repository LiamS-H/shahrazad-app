// rust analyzer gets angry no matter what
#![allow(unused)]
use crate::types::card::{ShahrazadCard, ShahrazadCardName, ShahrazadCardState, ShahrazadCardStateTransform, ShahrazadCounter};
use crate::types::game::{CardImport, ShahrazadGameSettings};
use crate::types::playmat::ShahrazadPlaymat;
use crate::types::{action::ShahrazadAction, game::ShahrazadGame, playmat::ShahrazadPlayer};

#[test]
fn mulligan_resets_state() {
    let mut game = ShahrazadGame::new(ShahrazadGameSettings {
        commander: true,
        free_mulligans: 1,
        scry_rule: true,
        starting_life: 1,
    });

    let action = ShahrazadAction::AddPlayer {
        player_id: 0.into(),
        player: ShahrazadPlayer {
            display_name: "Test".into(),
            ..Default::default()
        },
    };
    ShahrazadGame::apply_action(action, &mut game);

    let playmat = game.playmats.get(0).unwrap();
    let command_zone_id = playmat.command.clone();
    let library_id = playmat.library.clone();
    let hand_id = playmat.hand.clone();
    let battlefield_id = playmat.battlefield.clone();

    let action = ShahrazadAction::ZoneImport {
        zone: command_zone_id.clone(),
        cards: vec![CardImport {
            str: "Commander".into(),
            amount: Some(1),
        }]
        .into(),
        player_id: 0.into(),
        token: false,
        state: Default::default(),
    };
    ShahrazadGame::apply_action(action, &mut game);

    let action = ShahrazadAction::ZoneImport {
        zone: library_id.clone(),
        cards: vec![CardImport {
            str: "Card".into(),
            amount: Some(7),
        }]
        .into(),
        player_id: 0.into(),
        token: false,
        state: Default::default(),
    };
    ShahrazadGame::apply_action(action, &mut game);

    let action = ShahrazadAction::CardZone {
        cards: vec![2.into(), 3.into()].into(),
        destination: battlefield_id.clone(),
        index: 0,
        state: ShahrazadCardStateTransform {
            tapped: Some(true),
            counters: Some(vec![ShahrazadCounter { amount: 1 }].into()),
            ..Default::default()
        },
    };
    ShahrazadGame::apply_action(action, &mut game);

    let card2_before = game.cards.get(2).unwrap();
    assert_eq!(card2_before.location, battlefield_id);
    assert_eq!(card2_before.state.tapped, true);
    assert!(card2_before.state.counters[0] == ShahrazadCounter { amount: 1 });

    let card3_before = game.cards.get(3).unwrap();
    assert_eq!(card3_before.location, battlefield_id);

    let action = ShahrazadAction::Mulligan {
        player_id: 0.into(),
        seed: 1007 as u64,
    };
    ShahrazadGame::apply_action(action, &mut game);

    let playmat_after= game.playmats.get(0).unwrap();
    assert_eq!(playmat_after.mulligans, 0);

    let card1_after = game.cards.get(0).unwrap();
    assert_eq!(card1_after.location, command_zone_id); // Commander stays

    let expected_state = ShahrazadCardState {
        flipped: false,
        inverted: false,
        tapped: false,
        face_down: true,
        counters: [].into(),
        revealed: [0.into()].into(),
        x: None,
        y: None,
        annotation: "".into(),
    };
    let card2_after = game.cards.get(2).unwrap();
    assert_eq!(card2_after.location, hand_id);
    assert_eq!(card2_after.state, expected_state);

    let card3_after = game.cards.get(3).unwrap();
    assert_eq!(card3_after.location, hand_id);
    assert_eq!(card3_after.state, expected_state);

    for i in 4..=7 {
        let card = game.cards.get(i).unwrap();
        assert_eq!(card.location, hand_id);
    }
}

#[test]
fn delete_token_and_create_token() {
    let mut game = ShahrazadGame::new(ShahrazadGameSettings {
        commander: false,
        free_mulligans: 0,
        scry_rule: false,
        starting_life: 20,
    });

    ShahrazadGame::apply_action(
        ShahrazadAction::AddPlayer {
            player_id: 0.into(),
            player: ShahrazadPlayer {
                display_name: "Test".into(),
                ..Default::default()
            },
        },
        &mut game,
    )
    .unwrap();

    let battlefield_id = game.playmats.get(0).unwrap().battlefield.clone();

    // Create a non-token card (id 0)
    ShahrazadGame::apply_action(
        ShahrazadAction::ZoneImport {
            zone: battlefield_id.clone(),
            cards: vec![CardImport {
                str: "Sol Ring".into(),
                amount: Some(1),
            }],
            player_id: 0.into(),
            token: false,
            state: Default::default(),
        },
        &mut game,
    )
    .unwrap();

    // Create two tokens (ids 1, 2)
    ShahrazadGame::apply_action(
        ShahrazadAction::ZoneImport {
            zone: battlefield_id.clone(),
            cards: vec![CardImport {
                str: "Treasure".into(),
                amount: Some(2),
            }],
            player_id: 0.into(),
            token: true,
            state: Default::default(),
        },
        &mut game,
    )
    .unwrap();

    // Create another non-token card (id 3)
    ShahrazadGame::apply_action(
        ShahrazadAction::ZoneImport {
            zone: battlefield_id.clone(),
            cards: vec![CardImport {
                str: "Island".into(),
                amount: Some(1),
            }],
            player_id: 0.into(),
            token: false,
            state: Default::default(),
        },
        &mut game,
    )
    .unwrap();

    assert_eq!(game.card_count, 4);
    assert_eq!(game.cards.len(), 4);

    // Delete the first token (id 1)
    ShahrazadGame::apply_action(
        ShahrazadAction::DeleteToken {
            cards: vec![1.into()],
        },
        &mut game,
    )
    .unwrap();

    assert_eq!(game.card_count, 3);
    assert_eq!(game.cards.len(), 3);

    // Create another token after deletion (previously panicked due to stale card_count)
    ShahrazadGame::apply_action(
        ShahrazadAction::ZoneImport {
            zone: battlefield_id.clone(),
            cards: vec![CardImport {
                str: "Goblin".into(),
                amount: Some(1),
            }],
            player_id: 0.into(),
            token: true,
            state: Default::default(),
        },
        &mut game,
    )
    .unwrap();

    assert_eq!(game.card_count, 4);
    assert_eq!(game.cards.len(), 4);

    let zone_cards = &game.zones.get(battlefield_id.0 as usize).unwrap().cards;
    let names: Vec<ShahrazadCardName> = zone_cards
        .iter()
        .map(|id| game.cards.get(id.0 as usize).unwrap().card_name.clone())
        .collect();
    assert_eq!(
        names,
        vec![
            ShahrazadCardName::new("Sol Ring".into()),
            ShahrazadCardName::new("Treasure".into()),
            ShahrazadCardName::new("Island".into()),
            ShahrazadCardName::new("Goblin".into()),
        ]
    );

    // Delete both remaining tokens at once (ids 1 and 3) and create another token
    ShahrazadGame::apply_action(
        ShahrazadAction::DeleteToken {
            cards: vec![3.into(), 1.into()],
        },
        &mut game,
    )
    .unwrap();

    assert_eq!(game.card_count, 2);
    assert_eq!(game.cards.len(), 2);

    ShahrazadGame::apply_action(
        ShahrazadAction::ZoneImport {
            zone: battlefield_id.clone(),
            cards: vec![CardImport {
                str: "Food".into(),
                amount: Some(1),
            }],
            player_id: 0.into(),
            token: true,
            state: Default::default(),
        },
        &mut game,
    )
    .unwrap();

    assert_eq!(game.card_count, 3);
    assert_eq!(game.cards.len(), 3);
    let zone_cards = &game.zones.get(battlefield_id.0 as usize).unwrap().cards;
    let names: Vec<ShahrazadCardName> = zone_cards
        .iter()
        .map(|id| game.cards.get(id.0 as usize).unwrap().card_name.clone())
        .collect();
    assert_eq!(
        names,
        vec![
            ShahrazadCardName::new("Sol Ring".into()),
            ShahrazadCardName::new("Island".into()),
            ShahrazadCardName::new("Food".into()),
        ]
    );
}
