//! `parameter`: create, check, and build courses.
//!
//! Every command finds `parameter.toml` by walking up from the folder it is
//! given, the way Cargo finds `Cargo.toml`. Inside a course it works on that
//! course. At the root of a workspace it works on every member. `--course`
//! picks members by name, and `--workspace` takes every member from anywhere
//! inside the workspace.
//!
//! Exit status: 0 when everything is fine, 1 when a course has an error, and
//! 2 when the command could not do its work.

mod build;
mod check;
mod list;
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
    long_about = "Create, check, and build Parameter courses.\n\nA course is a folder with a parameter.toml and a src/ folder of topics. A workspace is a parameter.toml with a [workspace] table, whose members are courses."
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
        /// A folder in the course or the workspace.
        #[arg(default_value = ".")]
        path: PathBuf,
        #[command(flatten)]
        select: Select,
        /// Check only the folder and the headers. This needs no Node.
        #[arg(long)]
        quick: bool,
        /// How to print what was found.
        #[arg(long, value_enum, default_value_t = Format::Human)]
        format: Format,
    },
    /// Build courses into folders a player can load: modules, media, and
    /// course.json.
    Build {
        /// A folder in the course or the workspace.
        #[arg(default_value = ".")]
        path: PathBuf,
        #[command(flatten)]
        select: Select,
        /// Where to write the build. The default is dist/ in each course. With
        /// several courses, each is written to a folder of its short name in here.
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
    /// List the courses in a workspace, or the course you are in.
    List {
        /// A folder in the course or the workspace.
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
    /// A course in the workspace, by its name or its short name. Give it more
    /// than once for several.
    #[arg(short = 'c', long = "course", value_name = "NAME")]
    pub courses: Vec<String>,
    /// Every course in the workspace, from anywhere inside it.
    #[arg(long, conflicts_with = "courses")]
    pub workspace: bool,
}

/// What a new course is called.
#[derive(Args, Clone, Default)]
pub struct About {
    /// The course's name: `course` or `owner/course`. The default is the
    /// folder's name.
    #[arg(long)]
    pub name: Option<String>,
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
            format,
        } => check::run(&out, &path, &select, quick, format),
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
