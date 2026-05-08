use clap::{Parser, Subcommand};
use gitg::commands;
use gitg::repo::Repository;
use std::env;

#[derive(Parser)]
#[command(name = "gitg")]
#[command(about = "A Rust-based Version Control System", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new gitg repository
    Init,
    /// Add file contents to the staging area
    Add {
        /// Files to add
        paths: Vec<String>,
    },
    /// Record changes to the repository
    Commit {
        /// The commit message
        #[arg(short, long)]
        message: String,
    },
    /// View the commit history
    History {
        /// Limit the number of commits shown
        #[arg(short = 'n', long)]
        limit: Option<usize>,
    },
    /// Show the working tree status
    Status,
    /// Revert the working directory to a previous state
    Revert {
        /// The commit ID to revert to (defaults to HEAD)
        commit_id: Option<String>,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init => {
            let current_dir = env::current_dir().expect("Failed to get current directory");
            if let Err(e) = commands::init(&current_dir) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
        Commands::Add { paths } => {
            let repo = Repository::find().expect("Not in a gitg repository");
            if let Err(e) = commands::add(&repo, paths) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
        Commands::Commit { message } => {
            let repo = Repository::find().expect("Not in a gitg repository");
            if let Err(e) = commands::commit(&repo, message) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
        Commands::History { limit } => {
            let repo = Repository::find().expect("Not in a gitg repository");
            if let Err(e) = commands::history(&repo, limit) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
        Commands::Status => {
            let repo = Repository::find().expect("Not in a gitg repository");
            if let Err(e) = commands::status(&repo) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
        Commands::Revert { commit_id } => {
            let repo = Repository::find().expect("Not in a gitg repository");
            if let Err(e) = commands::revert(&repo, commit_id) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
    }
}
