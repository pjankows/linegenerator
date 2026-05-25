# Linegenarator

Linegenerator is a simple cli utility to simulate generating lines in a log file or stdout

## Usage:

```
Usage: linegenerator [-n <number>] [-f <filename>] [-d <delay>] [--nonbuffered]

Command line utility to simulate a growing log file

Options:
  -n, --number      number of lines to generate
  -f, --filename    the file to generate the output to, stdout if not specified
  -d, --delay       the delay between log messages in miliseconds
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

time target/debug/linegenerator -n 1000000 -f a.txt
target/debug/linegenerator -n 1000000 -f a.txt  0.06s user 0.05s system 97% cpu 0.114 total

### Delay

time target/debug/linegenerator -n 100 -f a.txt -d 10
target/debug/linegenerator -n 100 -f a.txt -d 10  0.00s user 0.00s system 0% cpu 1.230 total
