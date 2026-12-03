use std::io::{self, Write};


pub struct SafeZone{
    x: i16,
    y: i16,
    w: i16,
    h: i16,
}

impl SafeZone {
    pub fn new(
        x: i16,
        y: i16,
        w: i16,
        h: i16,
    ) -> Self {
        SafeZone { x, y, w, h }
    }
}

pub struct Square<'a> {
    x: i16,
    y: i16,
    point: (i16, i16),
    span: i16,
    content: &'a char,
    pub max_flash_age: i16,
    flashing_char: &'a char
}

impl<'a> Square<'a> {
    pub fn new(x: i16,
        y: i16,
        point: (i16, i16),
        span: i16,
        content: &'a char,
        max_flash_age: i16,
        flashing_char: &'a char) -> Self {
        Square {
            x,
            y,
            point,
            span,
            content,
            max_flash_age,
            flashing_char
        }
    }
}

pub struct Items<'a> {
    items: [Square<'a>; 15],
}

impl<'a> Items<'a> {
    pub fn new(items: [Square<'a>; 15]) -> Self {
        Items { items }
    }
}

pub struct Player {
    x: i16,
    y: i16,
    content: char,
    pub health: i16,
}

impl Player {
    pub fn new(x: i16, y: i16, content: char, health: i16) -> Self {
        Player { x, y, content, health }
    }

    pub fn move_player(&mut self, width: &i16, height: &i16, x: i16, y: i16) {
        if width - 1 < self.x + x {
            self.x = width - 1;
        } else if self.x + x < 0 {
            self.x = 0;
        } else {
            self.x += x;
        }

        if height - 1 < self.y + y {
            self.y = height - 1;
        } else if self.y + y < 0 {
            self.y = 0;
        } else {
            self.y += y;
        }
    }
}

pub fn render(
    stdout: &mut io::Stdout,
    width: i16,
    height: i16,
    items: &Items,
    player: &Player,
    blank: &char,
) {
    let mut buffer = String::new();

    buffer.push_str("\x1B[1;1H");

    for h in 0..height {
        for w in 0..width {
            if is_player_drawable(player, w, h) {
                buffer.push(player.content);
            } else {
                let index: Option<usize> = match items
                    .items
                    .iter()
                    .position(|x| is_square_drawable(&x, w, h))
                {
                    Some(index) => Some(index),
                    None => None,
                };
                if let Some(found) = index {
                    let render_square = &items.items[found];
                    if render_square.max_flash_age == 0 {
                    buffer.push(*render_square.content);
                    } else if render_square.max_flash_age % 10 == 0 {
                        buffer.push(*render_square.flashing_char);
                    } else {
                        buffer.push(*blank);
                    }
                    
                } else {
                    buffer.push(*blank);
                }
            }
        }
        if h != height -1 {
            buffer.push_str("\n");
        }
    }
    let _ = stdout.write_all(buffer.as_bytes());
    let _ = stdout.flush();
}

fn is_square_drawable(square: &Square, x: i16, y: i16) -> bool {
    let x_true = (x >= square.point.0) && (x < (square.point.0 + square.x));
    let y_true = (y >= square.point.1) && (y < (square.point.1 + square.y));

    x_true && y_true
}

fn is_player_drawable(player: &Player, w: i16, h: i16) -> bool {
    if w == player.x && h == player.y {
        true
    } else {
        false
    }
}


pub fn update_square(
    danger: &mut Items,
    safe_zone: &mut SafeZone,
    level: i16,
    width: i16,
    height: i16,
    rng: &mut Rng,
    max_age: i16,
    min_age: i16,
    max_flash_age: i16,
    min_flash_age: i16
) {
    safe_zone.x = rng.random_range(0, width-1);
    safe_zone.y = rng.random_range(0, height-1);
    if safe_zone.x + safe_zone.w > width -1 {
        safe_zone.w = width-1 - safe_zone.x;
    } else if safe_zone.x + 5 <= width -1 {
        safe_zone.w = 5;
    }

    if safe_zone.w <= 0 {
        safe_zone.w = 1;
    }

    if safe_zone.y + safe_zone.h > height -1 {
        safe_zone.h = height-1 - safe_zone.y;
    } else if safe_zone.y + 5 <= height -1 {
        safe_zone.h = 5;
    }

    if safe_zone.h <= 0 {
        safe_zone.h =1;
    }


    for _ in 0..=level {
        let index: Option<usize> = match danger.items
        .iter()
        .position(|x| x.span == 0) {
            Some(index) => Some(index),
            None => None
        };

        if let Some(idx) = index {
        let x: i16 = rng.random_range(0, width-1);
        let y: i16 = rng.random_range(0, height-1);
        let mut w: i16 = 0;
        let mut h: i16 = 0;

        if x < safe_zone.x {
            let range = safe_zone.x-x;
            if range > 1 {
                w = rng.random_range(1, range);
            }
            if range <= 1 {
                w = 1;
            }
        }
        if safe_zone.x <= x && x < safe_zone.x + safe_zone.w {
            let range = safe_zone.x + safe_zone.w - x;
            if range > 1 {
                w = rng.random_range(1, range);
            }
            if range <= 1 {
                w = 1;
            }

        }
        if safe_zone.x + safe_zone.w <= x {
            let range = width-1;
            if range > 1 {
                w = rng.random_range(1, range);
            }
            if range <= 1 {
                w = 1;
            }
        }

        if y < safe_zone.y {
            let range = safe_zone.y-y;
            if range > 1 {
                h = rng.random_range(1, range);
            }
            if range <= 1 {
                h = 1;
            }
        }
        if safe_zone.y <= y && y < safe_zone.y + safe_zone.h {
            let range = safe_zone.y + safe_zone.h -y;
            if range > 1 {
                h = rng.random_range(1, range);
            }
            if range <= 1 {
                h = 1;
            }
        }
        if safe_zone.y + safe_zone.h <= y {
            let range = height-1;
            if range > 1 {
                h = rng.random_range(1, range);
            }
            if range <= 1 {
                h = 1;
            }
        }

        danger.items[idx].point = (x, y);
        danger.items[idx].x = w;
        danger.items[idx].y = h;

        danger.items[idx].span = std::cmp::max(min_age, max_age-level);
        danger.items[idx].max_flash_age = std::cmp::max(min_flash_age, max_flash_age - level);
        }
        
    }

    for i in &mut danger.items {
        i.span -= 1;
        if i.max_flash_age > 0 {
            i.max_flash_age -= 1;
        }
    }
}

pub fn check_player_damaged(player: &mut Player, danger: &Items, damage: &i16) {
    for square in danger.items.iter() {
        if player.health <= 0 {
            return;
        }
        if is_square_drawable(square, player.x, player.y) && (square.max_flash_age == 0) {
            player.health -= damage;
            return;
        }
    }
}

pub struct Rng {
    state: u32
}

impl Rng {
    pub fn new(seed: u32) -> Self {
        let state = if seed == 0 {1} else {seed};
        Self { state }
    }

    pub fn next_i32(&mut self) -> u32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.state = x;
        x
    }

    pub fn random_range(&mut self, min: i16, max: i16) -> i16 {
    if min > max {return min}
    let range = (max as i32 - min as i32 + 1) as u32;
    min + (self.next_i32() % range) as i16
}
}