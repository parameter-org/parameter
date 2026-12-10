//! `parameter`: create, check, and build courses.
//!
//! Every command finds `parameter.toml` by walking up from the folder it is
//! given, the way Cargo finds `Cargo.toml`. Inside a course it works on that
//! course. In a folder that is not in a course, it works on every course
//! below it. `--course` keeps the courses with that name.
//!
//! Exit status: 0 when everything is fine, 1 when a course has an error, and
//! 2 when the command could not do its work.

mod build;
mod check;
mod list;
mod lock;
mod new;
mod report;
mod select;
mod template;
mod toolkit;
mod types;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(
    name = "parameter",
    version,
    about = "Create, check, and build Parameter courses",
    long_about = "Create, check, and build Parameter courses.\n\nA course is a folder with a parameter.toml and a src/ folder of topics. A command in a folder that is not a course works on every course below it."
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
    /// Create a course in a new folder.
    New {
        /// The folder to create.
        path: PathBuf,
        #[command(flatten)]
        about: About,
    },
    /// Make an existing folder a course, adding only the files it does not have.
    Init {
        /// The folder.
        #[arg(default_value = ".")]
        path: PathBuf,
        #[command(flatten)]
        about: About,
    },
    /// Check courses: the folder and the headers, then build and render every
    /// lesson and question, and check the components' types.
    Check {
        /// A course, or a folder of courses.
        #[arg(default_value = ".")]
        path: PathBuf,
        #[command(flatten)]
        select: Select,
        /// Check only the folder and the headers. This needs no Node.
        #[arg(long)]
        quick: bool,
        /// Fail when parameter.lock is missing or the course has changed since
        /// it was written, as a release or CI should.
        #[arg(long)]
        locked: bool,
        /// How to print what was found.
        #[arg(long, value_enum, default_value_t = Format::Human)]
        format: Format,
    },
    /// Build courses into folders a player can load: modules, media, and
    /// course.json.
    Build {
        /// A course, or a folder of courses.
        #[arg(default_value = ".")]
        path: PathBuf,
        #[command(flatten)]
        select: Select,
        /// Where to write the build. The default is dist/ in each course. With
        /// several courses, each is written to a folder of its short name in here.
        #[arg(short, long)]
        out: Option<PathBuf>,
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
pub struct Failure(pub String);

impl<T: std::fmt::Display> From<T> for Failure {
    fn from(message: T) -> Self {
        Failure(message.to_string())
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let out = report::Out::new(match cli.color {
        Color::Auto => None,
        Color::Always => Some(true),
        Color::Never => Some(false),
    });
    let result = match cli.command {
        Command::New { path, about } => new::new(&out, &path, &about),
        Command::Init { path, about } => new::init(&out, &path, &about),
        Command::Check {
            path,
            select,
            quick,
            locked,
            format,
        } => check::run(&out, &path, &select, quick, locked, format),
        Command::Lock {
            path,
            select,
            moved,
            removed,
        } => lock::run(&out, &path, &select, &lock::Answers { moved, removed }),
        Command::Build { path, select, out: dir } => build::run(&out, &path, &select, dir.as_deref()),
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
