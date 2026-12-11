# mounts-cli

Reads a mount table and prints the entries that match your filters. The default
source is `/proc/self/mounts`, but any file with the same `device mountpoint
fstype options` columns works, which makes saved snapshots easy to inspect.

## Quick start

```
cargo build --release
./target/release/mounts-cli --type ext4
```

## Flags

| Flag | Value | Behaviour |
| --- | --- | --- |
| `-t`, `--type` | filesystem type | keep rows whose type column matches exactly |
| `-o`, `--option` | mount option | keep rows whose option list contains the value |
| `-u`, `--under` | path prefix | keep rows mounted at or below the prefix |
| `-f`, `--table` | file path | read this table instead of `/proc/self/mounts` |
| `-c`, `--count` | none | print the number of matching rows only |
| `-h`, `--help` | none | print the usage block |

Filters combine with AND, so `--type ext4 --option ro` keeps read-only ext4
mounts. Without filters every parsed row is printed.

## Output

Columns are tab separated and keep the input order: device, mount point,
filesystem type, then the option list joined with commas.

```
$ mounts --type ext4 --table fstab.sample
/dev/sda1	/	ext4	rw,relatime
/dev/sda2	/home	ext4	ro,relatime
```

`--count` prints a single integer instead:

```
$ mounts --option nosuid --count --table fstab.sample
1
```

## Reading a saved table

```
mounts --table ./fstab.sample --type tmpfs
```

Tables captured on other hosts work as long as they keep the four leading
columns; trailing dump and pass numbers are ignored.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | run finished, even when nothing matched |
| 1 | i/o failure while reading the table |
| 2 | table file does not exist |
| 3 | a row had fewer than four columns |
| 4 | unknown flag or a flag without a value |

## Tests

```
cargo test
```

Parsing and filtering live in `src/table.rs` with unit tests beside the code,
so the suite runs without reading the real `/proc` table.
