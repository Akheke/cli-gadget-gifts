# hrcom

A command-line system snapshot with an ASCII ghost that reacts to resource warnings.

Have you thought about the rights of your pc?
They don't talk back to you, but it dosen't mean they don't have any rights.
This tool can speak for your pc.
take care of your pc.

```sh
hrcom --show cpu,memory --format table
```

For example, if the CPU usage is 95% and the memory usage is below 85%, it will lecture you like this.

```text
         _______
       /       # |
      |  [`][']  | < CPU at 95.0%! You're letting PC handle too much work!
      /     ^    ]]
     /_________/
```

## install

Please prepare Rust and Cargo that support the Rust 2024 Edition.
You can install them from Github using the following commands.

```sh
cargo install --git https://github.com/Akheke/cli-gadget-gifts.git hrcom
```

you can also install from crates.io with using command `cargo install hrcom`
If you want to try the source you have on hand, run the following command at the root of the repository.

```sh
cargo run -p hrcom --show cpu,memory --format table
```

## Frequently Used Commands

| Purpose | Command |
| --- | --- |
| Check all items | `hrcom` |
| View detailed CPU and memory information | `hrcom -s cpu,mem -v` |
| View capacity and mount points for each disk | `hrcom -s disk -v` |
| View processes sorted by memory usage | `hrcom -s proc -f plain` |
| View temperatures by sensor | `hrcom -s temp -v` |
| Save CPU and memory results to a file | `hrcom -s cpu,mem -f json > report.json` |
| Check options | `hrcom --help` |

## Output items

You can specify multiple items, separated by commas, with `-s` / `--show`. If omitted, all items are included. Use `-v` / `--verbose` to switch to verbose mode.

| Item | Alias | Normal View | Changes in Detailed View |
| --- | --- | --- | --- |
| `os` | — | Seconds since boot | Add OS name, kernel version, and hostname |
| `memory` | `mem` | Memory usage (%) | Add total capacity and used space (bytes) |
| `cpu` | — | Total CPU usage (%) | Adds the number of logical CPUs |
| `disk` | — | Free space and usage per disk | Adds mount point, total capacity, and used space |
| `process` | `proc` | Up to 10 entries sorted by memory usage (bytes), displaying name and PID | Up to 30 entries |
| `network` | `net` | Up to 10 interfaces sorted by total bytes sent and received | Up to 30 entries |
| `temperature` | `temp`, `component`, `comp` | Average of available temperatures (°C) | Temperature by sensor (°C) |

When the CPU is included, the system waits approximately 500 milliseconds to measure utilization. The network values are cumulative and do not represent communication speeds.
And this is a tool to check load on the PC, so if you want to check all process or networks, you should use other tools.

## Output Formats and Script Integration

Specify the format using `-f` / `--format`. If omitted, the format defaults to `table` when the standard output is a terminal, and `json` when the output is piped to another process or written to a file.

Byte-valued fields are converted to an appropriate binary unit (for example, KiB or GiB) in `plain`, `json`, and `table` output. The unit is appended to the value, while internal unit suffixes are not included in item names.

Percentages, temperatures, uptime, CPU core counts, and other labeled quantities use the same rule: item names do not include parentheses or unit suffixes, and the appropriate unit is appended to the value (for example, `95 %`, `54 °C`, or `3600 s`).

Here is an example of the output from `hrcom -s cpu -f json`.

```json
[
  {
    "label": "cpu info",
    "data": [["cpu_usage", "95", "Warning"]]
  }
]
```

The JSON status can be one of the following: `SUCCESS`, `Warning`, or `Error`. Details about retrieval errors are output to standard error. Since the exit code may be 0 even if some items cannot be retrieved, please check the status of each line in your script.

### When the temperature is N/A

Depending on the OS or device, temperature data may not be available. If no sensors were detected, `N/A` and `Error` will be displayed. If data retrieval fails for only some sensors, a warning will be attached to the average of the values that were successfully retrieved. Retrieval failures themselves are not included in the Ghost score.

Even if the average is below 80°C, a warning will be triggered if any individual sensor reads 80°C or higher. You can check which sensors are affected by running `hrcom -s temp -v`.

## License

[MIT](https://github.com/Akheke/cli-gadget-gifts/blob/HEAD/LICENSE.txt)



## Bonus
```
         _______
       /         |
      |  [`][']  | < All right, time to get to work!
      /     v    ]]
     /_________/
```