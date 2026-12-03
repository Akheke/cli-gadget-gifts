use std::io;
use rand::{SeedableRng};
use rand::rngs::SmallRng;

mod render;
mod game;
mod utils;

fn main() -> io::Result<()> {
    let mut rng = SmallRng::from_entropy();
    let pools = game::generate_pool(&mut rng);
    let stdout = std::io::stdout();
    let (mut matrix, key, sub_key) = game::set_matrix(&mut rng, pools);
    render::render_matrix(&stdout, matrix)?;
    render::render_key(&stdout, &key)?;
    render::render_sub_key(&stdout, sub_key)?;
    
    let code = utils::ask(&stdout)?;
    let result: [bool;3] = game::eval_code(&stdout, code, &mut matrix, key, sub_key)?;
    render::render_result(&stdout, result)?;
    Ok(())
}
