use std::io::{Stdout, Write};
use rand::Rng;
use rand::rngs::SmallRng;

pub fn generate_pool(rng: &mut SmallRng) -> [u8; 6] {
    let pool_num = 6;
    let mut pools: [u8; 6] = [0; 6];
    for i in 0..pool_num {
        let pool: u8;
        if rng.gen_range(0..=1) == 0 {
            //generate alphabet
            if rng.gen_range(0..=1) == 0 {
                //UPPER
                pool = 65 + rng.gen_range(0..26);
            } else {
                //lower
                pool = 97 + rng.gen_range(0..26);
            }
        } else {
            //generate 0 to 9
            pool = 48 + rng.gen_range(0..=9)
        }
        pools[i] = pool;
    }
    pools
}

fn update_pos(rng: &mut SmallRng, x: &mut usize, y: &mut usize) -> (usize, usize) {
    if rng.gen_range(0..=1) == 0 {
        //change x
        if *x == 0 {
            *x = rng.gen_range(1..6);
        } else if *x == 5 {
            *x = rng.gen_range(0..5);
        } else {
            if rng.gen_range(0..=1) == 0 {
                //left
                *x = rng.gen_range(0..*x);
            } else {
                //right
                *x = rng.gen_range(*x + 1..6);
            }
        }
    } else {
        //change y
        if *y == 0 {
            *y = rng.gen_range(1..6);
        } else if *y == 5 {
            *y = rng.gen_range(0..5);
        } else {
            if rng.gen_range(0..=1) == 0 {
                //left
                *y = rng.gen_range(0..*y);
            } else {
                //right
                *y = rng.gen_range(*y + 1..6);
            }
        }
    }
    (*x, *y)
}

pub fn set_matrix(
    rng: &mut SmallRng,
    pools: [u8; 6],
) -> ([[(u8, bool); 6]; 6], [u8; 5], [[u8; 3]; 2]) {
    let mut output = [[(0, false); 6]; 6];
    let key_len = 5;
    let mut key: [u8; 5] = [0; 5];
    let (mut x, mut y) = (rng.gen_range(0..6), rng.gen_range(0..6));
    let mut pos: [(usize, usize); 5] = [(1, 1); 5];

    for i in 0..key_len {
        let cell = &mut output[y][x].0;
        if *cell == 0 {
            *cell = pools[rng.gen_range(0..6)];
        }
        key[i] = *cell;
        pos[i] = (x, y);
        (x, y) = update_pos(rng, &mut x, &mut y);
    }

    for i in 0..output.len() {
        for k in 0..output[0].len() {
            if output[i][k].0 == 0 {
                output[i][k].0 = pools[rng.gen_range(0..6)];
            }
        }
    }

    //set sub key
    let mut sub_key: [[u8; 3]; 2] = [[0; 3]; 2];
    let avoid_index = rng.gen_range(0..3);
    let starts = pos[..3].iter().enumerate().filter(|&(i, _)| i != avoid_index);
    for (key, (_, &(mut x, mut y))) in sub_key.iter_mut().zip(starts) {
        for value in key {
            *value = output[y][x].0;
            (x, y) = update_pos(rng, &mut x, &mut y);
        }
    }

    (output, key, sub_key)
}

pub fn eval_code(
    stdout: &Stdout,
    input: String,
    matrix: &mut [[(u8, bool); 6]; 6],
    main_key: [u8; 5],
    sub_key: [[u8; 3]; 2],
) -> Result<[bool; 3], std::io::Error> {
    let mut writer = stdout.lock();
    if input.len() > 5 {
        writer.write_all(b"the input length is exceeding buf_size")?;
        writer.flush()?;
        return Ok([false;3])
    }
    let mut key_idx: [usize;3] = [0;3];
    for (c, i) in input.chars().zip(0..input.len()) {
        writer.write_all(b"scan line ")?;
        writer.write_all(&[c as u8])?;
        writer.flush()?;

        let c_u8 = c as u8;
        //A-F
        if c_u8 >= 65 && c_u8 <= 70 {
            if i != 0 {
            let mut has_ptr = false;
            for index in matrix[(c_u8-65) as usize].iter_mut() {
                if index.1 {
                    has_ptr = true;
                }
            }
            if !has_ptr {
                    writer.write_all(b" :failed\nreason: could'nt find pointer")?;
                    writer.flush()?;
                    return Ok([false;3])
                }
                }

            
            for rows in matrix.iter_mut() {
                for index in rows {
                    update_key(&mut *index, main_key, sub_key, &mut key_idx);
                }
            }
        } else
        //a-f
        if c_u8 >= 97 && c_u8 <= 102 {
            if i != 0 {
            let mut has_ptr = false;
            let target_colummn = (c_u8 - 97) as usize;
            for rows in 0..matrix.len() {
                if matrix[rows][target_colummn].1 {
                    has_ptr = true;
                }
            }
            if !has_ptr {
                writer.write_all(b" :failed\nreason: could'nt find pointer")?;
                writer.flush()?;
                return Ok([false;3])
            }
            }

            for column in 0..matrix.len() {
                for row in 0..matrix[0].len() {
                    update_key(&mut matrix[row][column], main_key, sub_key, &mut key_idx);
                }
            }
        } else {
            writer.write_all(b" :failed\nreason: could'nt interpret input")?;
            writer.flush()?;
            return  Ok([false;3])
        }
        writer.write_all(b"\n")?;
    }

    let mut output: [bool;3] = [false;3];
    if key_idx[0] == main_key.len() {
        output[0] = true;
    }
    if key_idx[1] == sub_key[0].len() {
        output[1] = true;
    }
    if key_idx[2] == sub_key[1].len() {
        output[2] = true;
    }
    writer.write_all(b"complete\n")?;
    writer.flush()?;
    Ok(output)
}

fn update_key(
    index: &mut (u8, bool),
    main_key: [u8; 5],
    sub_key: [[u8; 3]; 2],
    key_idx: &mut [usize;3] //main_key, sub_key[0], sub_key[1]
) {
    if index.1 {
        index.1 = false;
    } else {
        let mut is_found = false;
        if Some(&index.0) == main_key.get(key_idx[0]) {
            key_idx[0] += 1;
            is_found = true;
        }
        if Some(&index.0) == sub_key[0].get(key_idx[1]) {
            key_idx[1] += 1;
            is_found = true;
        }
        if Some(&index.0) == sub_key[1].get(key_idx[2]) {
            key_idx[2] += 1;
            is_found = true;
        }

        if is_found {
            index.1 = true;
        }
    }
}