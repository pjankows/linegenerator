use std::fs::File;
use std::io::{BufWriter, Stdout, Write, stdout};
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

enum Output {
    File(File),
    Stdout(Stdout),
    BufWriterFile(BufWriter<File>),
    BufWriterStdout(BufWriter<Stdout>),
}

fn open_file(path: &Path) -> File {
    let display_name = path.display();
    match File::create(&path) {
        Err(err) => panic!("Could not open {}: {}", display_name, err),
        Ok(file) => file,
    }
}

fn get_output(filename: Option<String>) -> Output {
    match filename {
        Some(filename) => Output::File(open_file(Path::new(&filename))),
        None => Output::Stdout(stdout()),
    }
}

fn main() {
    let cli: Cli = argh::from_env();
    let max_lines = cli.number;
    let delay = std::time::Duration::from_micros(cli.delay);
    let mut output: Output = get_output(cli.filename);
    if !cli.nonbuffered {
        output = match output {
            Output::File(file) => Output::BufWriterFile(BufWriter::new(file)),
            Output::Stdout(stdout) => Output::BufWriterStdout(BufWriter::new(stdout)),
            _ => panic!("Should not have buffered output here"),
        };
    }
    for n in 1..=max_lines {
        let line = format!(
            "{n}. Hello, world! This is a simulation of log messages. A quick brown fox jumps over the lazy dog.\n",
            n = n
        );
        match &mut output {
            Output::File(out) => out.write_all(line.as_bytes()).unwrap(),
            Output::Stdout(out) => out.write_all(line.as_bytes()).unwrap(),
            Output::BufWriterFile(out) => out.write_all(line.as_bytes()).unwrap(),
            Output::BufWriterStdout(out) => out.write_all(line.as_bytes()).unwrap(),
        };
        if cli.delay > 0 {
            // calling it even with 0 delay has performance overhead
            std::thread::sleep(delay);
        }
    }
    if !cli.nonbuffered {
        match &mut output {
            Output::File(out) => out.flush().unwrap(),
            Output::Stdout(out) => out.flush().unwrap(),
            Output::BufWriterFile(out) => out.flush().unwrap(),
            Output::BufWriterStdout(out) => out.flush().unwrap(),
        };
    }
}
