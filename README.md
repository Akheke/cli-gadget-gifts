# CLI Gadget Gifts

This is a collection of system info tools you can use in the terminal, made with Rust, along with some lightweight games you can easily play.

| Command | What it can do |
| --- | --- |
| [cheluck](gadget/cheluck/README.md) | Flip virtual coins and see how rare your longest streak was. |
| [hrcom](gadget/hrcom/README.md) | You can check CPU and memory usage. If a warning comes up, the ghost will let you know with its expression and a short message. |
| [matrix_picker](gadget/matrix_picker/README.md) | This is a puzzle where you read a 6×6 character grid vertically and horizontally to collect three strings. |
| [square_avoider](gadget/square_avoider/README.md) | Move `@` with WASD or arrow keys in this avoidance game and dodge the blinking squares. |

## How to Run

Prepare Rust and Cargo that support the Rust 2024 Edition, and run the commands for the game you want to play or the tool you want to use from the root of the repository.

```sh
cargo run -p cheluck -- 100
cargo run -p hrcom -- --show cpu,memory --format table
cargo run -p matrix_picker
cargo run -p square_avoider
```

The [hrcom Usage](gadget/hrcom/README.md) page also includes examples of JSON output and the criteria for warnings.

## License

[MIT](LICENSE.txt)