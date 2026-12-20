# cheluck

How lucky was your longest streak? **cheluck** flips virtual coins, finds the longest run of heads or tails, and gives you a Luck Coefficient. Each run takes one command.

## Quick start

With Rust and Cargo installed, run this from the repository root for 100 flips.

```sh
cargo run -p cheluck
```

To install the command from a local checkout, run `cargo install --path gadget/cheluck`. Once published on crates.io, you can also use `cargo install cheluck`.

| Command | What happens |
| --- | --- |
| `cheluck` | Flip 100 coins. |
| `cheluck 25` | Flip 25 coins. |
| `cheluck 1000` | Try a longer game with 1,000 flips. |
| `cheluck -h` or `cheluck --help` | Show usage. |
| `cheluck -V` or `cheluck --version` | Show the version. |

The optional argument is a positive whole number of flips. Very large counts can take a long time. Zero, negative numbers, and invalid counts produce an error on standard error and exit with code 2.

## Reading your score

Try `cheluck 3`. If all three flips match, you will see:

```text
Luck Coefficient(accuracy 17.320508075688775%): 1
```

Three heads and three tails are two of the eight equally likely outcomes. The chance of a streak that long is 1 in 4. A rarer streak earns a higher score, and common streaks can score 0 or −1.

- **Luck Coefficient** uses the probability `p` of seeing a streak at least as long as yours anywhere in the same number of fair flips. The score is `round(-log2(2 × p))`. The program counts streaks of either outcome, including a streak that reaches the final flip.
- **Accuracy** is a game indicator based only on the number of flips. It follows `min(100, 100 × sqrt(flips / 100))`. At 25 flips it reads 50%, and at 100 or more it stays at 100%. It does not measure statistical confidence or predict future luck.

## License

[MIT](https://github.com/Akheke/cli-gadget-gifts/blob/HEAD/LICENSE.txt)
