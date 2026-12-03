use crossterm::terminal::{self, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{self, ExecutableCommand, event};
//use rand::distr::weighted::Weight;
use std::{io, env};
use std::time::{SystemTime, UNIX_EPOCH, Duration};

mod game;
mod inputs;

fn generate_seed() -> u32 {
    let start = SystemTime::now();
    let since_epoch = start.duration_since(UNIX_EPOCH).unwrap();
    let seed = (since_epoch.as_secs() % u32::MAX as u64) as u32;
    if seed == 0 {
        1
    } else {
        seed
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    //get args
    let mut arg = env::args().skip(1);
    let mut difficulty: i16 = 0;
    if let Some(val) = arg.next() {
        if let Ok(df) = val.parse::<i16>() {
            if df >= i16::MAX {
                difficulty = i16::MAX;
            } else {
                difficulty = df;
            }
        }
    }

    let mut stdout = io::stdout();
    stdout.execute(EnterAlternateScreen)?;
    terminal::enable_raw_mode()?;
    stdout.execute(crossterm::cursor::Hide)?;

    let max_age: i16 = 300;
    let min_age: i16 = 180;
    let max_flash_age: i16 = std::cmp::max(2, 100 - difficulty);
    let min_flash_age: i16 = if 60 < difficulty{
        0
    } else {
        let age = 60 - difficulty;
        if age > max_flash_age {
            max_flash_age -1
        } else {
            age
        }
    }; //60;

    //first output
    let original_size = terminal::size()?;
    let (mut width, mut height) = (original_size.0 as i16, original_size.1 as i16);

    //create rng instance
    let mut rng = game::Rng::new(generate_seed());
    //make instance
    let player_char = '@';
    let mut player = game::Player::new(width / 2, height / 2, player_char, 30);
    let player_damage: i16 = if difficulty >= i16::MAX {
        i16::MAX
    } else if difficulty < 0 {
        0
    } else {
        1 + difficulty
    };

    let square_char: char = '#';
    let flashing_char = '+';
    let square_arr: [game::Square; 15] = std::array::from_fn(|_|
    game::Square::new(
            0,
            0,
            (0, 0),
            rng.random_range(min_age, max_age),
            &square_char,
            60,
            &flashing_char,
        ) );
    let mut items = game::Items::new(square_arr);

    let mut safezone = game::SafeZone::new(0, 0, 0, 0);

    let blank = ' ';

    let mut f_level: f32 = 0.0;
    let level_delta: f32 = 0.120;

    loop {
        if f_level >= i16::MAX as f32 {
            f_level += level_delta;
        } else {
            f_level = i16::MAX as f32;
        }
        let clamped_f_level = f_level.clamp(i16::MIN as f32, i16::MAX as f32);
        let level: i16 = clamped_f_level as i16;

        game::update_square(
            &mut items,
            &mut safezone,
            level,
            width,
            height,
            &mut rng,
            max_age,
            min_age,
            max_flash_age,
            min_flash_age
        );

        game::render(&mut stdout, width, height, &items, &player, &blank);
        game::check_player_damaged(&mut player, &items, &player_damage);

        if event::poll(Duration::from_millis(0))? {
            let event = event::read()?;
            if inputs::handle_event(event, &mut player, &mut width, &mut height)? {
                break;
            }
        }

        if player.health <= 0 {
            break;
        }

        std::thread::sleep(Duration::from_millis(16));
    }

    stdout.execute(crossterm::cursor::Show)?;
    terminal::disable_raw_mode()?;
    stdout.execute(LeaveAlternateScreen)?;

    println!("your score is {}", (f_level / 60.0).floor());
    println!("difficulty: {}", difficulty);
    if arg.len() == 2 {
        println!("note:\nIf you feel too easy, try passing a number to this game");
    }

    Ok(())
}

//next time, I have to make input handle and update Player and Square's state
//later, it is neccesary to make game rogics for make this square avoider more fun
//do ur best, Akheke
