# Linegenarator

Linegenerator is a simple cli utility to simulate generating lines in a log file or stdout

## Usage:

```
Usage: linegenerator [-n <number>] [-f <filename>] [-d <delay>] [--nonbuffered]

Command line utility to simulate a growing log file

Options:
  -n, --number      number of lines to generate
  -f, --filename    the file to generate the output to, stdout if not specified
  -d, --delay       the delay between log messages in microseconds
  --nonbuffered     if non-buffered output should be used
  --help, help      display usage information
```

## Example:

./linegenerator -n 8
1. Hello, world! This is a simulation of log messages. A quick brown fox jumps over the lazy dog.
2. Hello, world! This is a simulation of log messages. A quick brown fox jumps over the lazy dog.
3. Hello, world! This is a simulation of log messages. A quick brown fox jumps over the lazy dog.
4. Hello, world! This is a simulation of log messages. A quick brown fox jumps over the lazy dog.
5. Hello, world! This is a simulation of log messages. A quick brown fox jumps over the lazy dog.
6. Hello, world! This is a simulation of log messages. A quick brown fox jumps over the lazy dog.
7. Hello, world! This is a simulation of log messages. A quick brown fox jumps over the lazy dog.
8. Hello, world! This is a simulation of log messages. A quick brown fox jumps over the lazy dog.

## Why?

I'm learning Rust and I plan to use it for testing a project I'm developing

## Performance

### Non-bufferd output:

time target/debug/linegenerator -n 1000000 -f a.txt --nonbuffered
target/debug/linegenerator -n 1000000 -f a.txt --nonbuffered  0.14s user 0.95s system 98% cpu 1.106 total

### Buffered output:

time target/release/linegenerator -n 1000000 -f a.txt
target/release/linegenerator -n 1000000 -f a.txt  0.05s user 0.04s system 96% cpu 0.087 total

### Delay

time target/release/linegenerator -n 1000000 -f a.txt -d 1
target/release/linegenerator -n 1000000 -f a.txt -d 1  0.20s user 0.83s system 36% cpu 2.868 total

time target/release/linegenerator -n 1000000 -f a.txt -d 10
target/release/linegenerator -n 1000000 -f a.txt -d 10  0.20s user 0.86s system 7% cpu 14.796 total

### Dyn Box vtable call instead of enum?

Yes, enum it is more efficient but here it is dwarfed by IO, so kept the simpler version

### Why not just a shell script?

Because it is slow and I want to learn Rust

time ./simulate_logs.sh 1000000 > a.txt
./simulate_logs.sh 1000000 > a.txt  6.09s user 1.09s system 99% cpu 7.190 total
