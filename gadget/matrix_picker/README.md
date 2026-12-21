# matrix_picker

A lightweight terminal puzzle. Pick a scan order and collect three sequences on a 6×6 grid.

This is a simple puzzle where you select a specified string of characters in order from a 6×6 grid. The input is limited to a maximum of 5 characters. You can play one round per session.

## Let's start with one round

Run the following command in the repository root directory.

```sh
cargo run -p matrix_picker
```

Below the game board, you'll see one 5-character `key` and two 3-character `sub_keys`. First, complete the `key`. Once all three are complete, the message `good pick :)` will appear.

## How to Play

1. Choose whether to read the board horizontally or vertically.
2. In the `>>` field, enter a row or column label using up to 5 single-byte English characters (no spaces), then press Enter. The characters you enter will be processed from left to right.
3. Check the success or failure of each operation in the `main_key`, `sub_key[0]`, and `sub_key[1]` fields in the results section.

| Input | Order of reading the board |
| --- | --- |
| Uppercase letters `A`–`F` | Read each row from left to right, starting with the top row |
| Lowercase letters `a`–`f` | Read each column from top to bottom, starting with the leftmost column |

**Read the entire board once, one character at a time.** The reading order is determined by whether the first character is uppercase or lowercase. For each key, move forward one character each time you find the next required character. It’s okay if there are other characters in between. Multiple keys may advance from the same square.

## Example of playing

```text
    a b c d e f
---------------
 A| 3 9 T 3 J J
 B| T J 3 J 7 9
 C| 9 T 3 3 C 9
 D| T 9 3 C 9 T
 E| J T 9 C C J
 F| J 3 7 J 9 C
    key: C T 9 3 J
sub_key: C J 3
sub_key: 9 T 9
buf size: 5
>> A
```

You can clear this board with just the single character `A`. If you read it horizontally, you can find the five characters of the main key in the following order.

| Selected Characters | C | T | 9 | 3 | J |
| --- | --- | --- | --- | --- | --- |
| Cells (Rows/Columns) | Ce | Da | Db | Dc | Ea |

Both subkeys are generated during the same scan. The board layout is randomly generated each time the game starts.

## When using two or more characters

For the second character and beyond, specify a row or column that contains a cell where a character was found during the previous scan. For example, for `Ad`, the condition is that at least one character must be found in column `d` when reading horizontally. Next, read vertically, skipping the cell where the previous character was found, and search for the continuation of each key.

If there are no cells matching the specified row or column, the message `could'nt find pointer` will be displayed, and all keys will be treated as failures. If a single character matches, simply press Enter.

## install

If you have Rust and Cargo, you can install it from GitHub and next time you can just run it with `matrix_picker`.

```sh
cargo install --git https://github.com/Akheke/cli-gadget-gifts.git matrix_picker
```

If you're installing from crates.io, you can also use `cargo install matrix_picker`.

## License

[MIT](https://github.com/Akheke/cli-gadget-gifts/blob/HEAD/LICENSE.txt)
