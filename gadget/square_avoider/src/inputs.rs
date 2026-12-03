use crossterm::event::{Event, KeyCode, KeyModifiers};

use crate::game::Player;

pub fn handle_event (
    event: Event,
    player: &mut Player,
    width: &mut i16,
    height: &mut i16,
) -> Result<bool, Box<dyn std::error::Error>> {
    match event {
        Event::Resize(new_w, new_h) => {
            let casted_new_w = new_w as i16;
            let casted_new_h = new_h as i16;
            *width = casted_new_w;
            *height = casted_new_h;
        }
        Event::Key(key) => {
            //game stop
            if key.code == KeyCode::Char('q') {
                return Ok(true)
            }

            if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                return Ok(true)
            }

            //move
            if key.code == KeyCode::Char('w') || key.code == KeyCode::Up {
                player.move_player(width, height, 0, -1);
            }

            if key.code == KeyCode::Char('a') || key.code == KeyCode::Left {
                player.move_player(width, height, -1, 0);
            }

            if key.code == KeyCode::Char('s') || key.code == KeyCode::Down {
                player.move_player(width, height, 0, 1);
            }

            if key.code == KeyCode::Char('d') || key.code == KeyCode::Right {
                player.move_player(width, height, 1, 0);
            }
        }
        _ => {}
    }

    return Ok(false)
}