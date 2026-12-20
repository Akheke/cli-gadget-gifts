# square_avoider

A lightweight terminal game. Move `@` out of the flashing squares before they turn solid.

It's a lightweight dodging game you can quickly play in the terminal. Move the `@` in the center of the screen and dodge the squares that keep appearing.

## First, one play

From the root of the repository, start it in a terminal where you can use the keyboard. The game starts right away when you launch it.

```sh
cargo run -p square_avoider
```

| Key | Action |
| --- | --- |
| `w` / `↑` | Up |
| `a` / `←` | Left |
| `s` / `↓` | Down |
| `d` / `→` | Right |
| `q` / `Ctrl+C` | Quit the game |

## How to tell squares apart

```text
   ++++++             ######
   ++++@+             ###### @
   ++++++             ######
```

The left is an example during the warning phase, and the right is an example after escaping from the right edge.

- While the `+` is blinking, you won't take damage from that square. Look for a nearby edge and move outside.
- When it turns into `#`, your health keeps decreasing as long as you're inside the square. Your position is always shown as `@`, so make sure to check the surrounding symbols too.

Your starting health is 30. When you run out of health or end it yourself, you'll return to the original screen where your score and difficulty are displayed.

## Changing the Difficulty

If you leave out the argument, the difficulty is `0`. Once you get used to it, try specifying `1` like this.

```sh
cargo run -p square_avoider -- 1
```

If it's already installed, `square_avoider 1` will set it up the same way. Increasing the difficulty shortens the warnings and also increases how much health you lose per hit. At difficulty `0` you lose 1 health, at `1` you lose 2, and at `4` you lose 5.

## install

If you have Rust and Cargo, you can install it from GitHub and next time you can just start it with `square_avoider`.

```sh
cargo install --git https://github.com/Akheke/cli-gadget-gifts.git square_avoider
```

If you're installing from crates.io, you can also use `cargo install square_avoider`.

## License

[MIT](https://github.com/Akheke/cli-gadget-gifts/blob/HEAD/LICENSE.txt)
