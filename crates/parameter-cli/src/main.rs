//! `parameter`: create, check, and keep the history of courses.
//!
//! Every command finds `parameter.toml` by walking up from the folder it is
//! given, the way Cargo finds `Cargo.toml`. Inside a course it works on that
//! course. In a folder that is not in a course, it works on every course
//! below it. `--course` keeps the courses with that name.
//!
//! Exit status: 0 when everything is fine, 1 when a course has an error, and
//! 2 when the command could not do its work.

mod check;
mod init;
mod list;
mod lock;
mod report;
mod select;
mod template;
mod types;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(
    name = "parameter",
    version,
    about = "Create and check Parameter courses",
    long_about = "Create and check Parameter courses.\n\nA course is a folder with a parameter.toml and a src/ folder of topics. A command in a folder that is not a course works on every course below it."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    /// When to use colour in what is printed.
    #[arg(long, value_enum, global = true, default_value_t = Color::Auto)]
    color: Color,
}

#[derive(Subcommand)]
enum Command {
    /// Make a folder a course, creating it when it does not exist. Nothing
    /// already there is replaced.
    Init {
        /// The folder.
        #[arg(default_value = ".")]
        path: PathBuf,
        #[command(flatten)]
        about: About,
    },
    /// Check courses: the folder and the headers, then build every lesson,
    /// question, and component, and check the components' types.
    Check {
        /// A course, or a folder of courses.
        #[arg(default_value = ".")]
        path: PathBuf,
        #[command(flatten)]
        select: Select,
        /// How to print what was found.
        #[arg(long, value_enum, default_value_t = Format::Human)]
        format: Format,
    },
    /// Record what became of every topic that left the course, so learners keep
    /// their progress, in parameter.lock.
    Lock {
        /// A course, or a folder of courses.
        #[arg(default_value = ".")]
        path: PathBuf,
        #[command(flatten)]
        select: Select,
        /// A topic that left the course, and the topic it became: OLD=NEW.
        /// Give it more than once, or NEW,NEW, for a topic split into several.
        #[arg(long, value_name = "OLD=NEW")]
        moved: Vec<String>,
        /// A topic that was removed. Learners lose their progress on it.
        #[arg(long, value_name = "OLD")]
        removed: Vec<String>,
    },
    /// List the courses below a folder, or the course you are in.
    List {
        /// A course, or a folder of courses.
        #[arg(default_value = ".")]
        path: PathBuf,
        /// How to print the list.
        #[arg(long, value_enum, default_value_t = Format::Human)]
        format: Format,
    },
}

/// Which courses a command works on.
#[derive(Args, Clone, Default)]
pub struct Select {
    /// A course among the ones found, by its folder's name or its whole source.
    /// Give it more than once for several.
    #[arg(short = 'c', long = "course", value_name = "NAME")]
    pub courses: Vec<String>,
}

/// What a new course is called.
#[derive(Args, Clone, Default)]
pub struct About {
    /// The course's title. The default comes from the folder's name.
    #[arg(long)]
    pub title: Option<String>,
    /// Where the course comes from, which identifies it: the address it is
    /// fetched from, without a scheme, such as `github.com/you/music`. The
    /// default is the address the Git repository's remote gives.
    #[arg(long)]
    pub source: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Format {
    /// For a person.
    Human,
    /// One JSON value on stdout, for an editor or a script.
    Json,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Color {
    Auto,
    Always,
    Never,
}

/// A command that could not do its work, as opposed to a course with errors.
#[derive(Debug)]
pub struct Failure(pub String);

impl<T: std::fmt::Display> From<T> for Failure {
    fn from(message: T) -> Self {
        Failure(message.to_string())
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let out = report::Out::new(match cli.color {
        Color::Auto => anstream::ColorChoice::Auto,
        Color::Always => anstream::ColorChoice::Always,
        Color::Never => anstream::ColorChoice::Never,
    });
    let result = match cli.command {
        Command::Init { path, about } => init::init(&out, &path, &about),
        Command::Check { path, select, format } => check::run(&out, &path, &select, format),
        Command::Lock {
            path,
            select,
            moved,
            removed,
        } => lock::run(&out, &path, &select, &lock::Answers { moved, removed }),
        Command::List { path, format } => list::run(&out, &path, format),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(Failure(message)) => {
            out.error(&message);
            ExitCode::from(2)
        }
    }
}
