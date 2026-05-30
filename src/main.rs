use std::fs::File;
use std::io::{BufWriter, Write, stdout};
use std::path::Path;

#[derive(argh::FromArgs)]
/// Command line utility to simulate a growing log file
struct Cli {
    /// number of lines to generate
    #[argh(option, short = 'n', default = "50")]
    number: u64,

    /// the file to generate the output to, stdout if not specified
    #[argh(option, short = 'f')]
    filename: Option<String>,

    /// the delay between log messages in miliseconds
    #[argh(option, short = 'd', default = "0")]
    delay: u64,

    /// if non-buffered output should be used
    #[argh(switch)]
    nonbuffered: bool,
}

fn open_file(path: &Path) -> File {
    let display_name = path.display();
    match File::create(&path) {
        Err(err) => panic!("Could not open {}: {}", display_name, err),
        Ok(file) => file,
    }
}

fn main() {
    let cli: Cli = argh::from_env();
    let max_lines = cli.number;
    let delay = std::time::Duration::from_micros(cli.delay);
    let mut output: Box<dyn Write> = match cli.filename {
        Some(filename) => Box::new(open_file(Path::new(&filename))),
        None => Box::new(stdout()),
    };
    if !cli.nonbuffered {
        output = Box::new(BufWriter::new(output));
    }
    for n in 1..=max_lines {
        let line = format!(
            "{n}. Hello, world! This is a simulation of log messages. A quick brown fox jumps over the lazy dog.\n",
            n = n
        );
        output.write_all(line.as_bytes()).unwrap();
        if cli.delay > 0 {
            // calling it even with 0 delay has performance overhead
            std::thread::sleep(delay);
        }
    }
    if !cli.nonbuffered {
        output.flush().unwrap();
    }
}
