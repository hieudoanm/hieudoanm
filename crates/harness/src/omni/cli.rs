use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};

use crate::omni::crypto;
use crate::omni::data;
use crate::omni::docsify;
use crate::omni::doi;
use crate::omni::english;
use crate::omni::file;
use crate::omni::gh;
use crate::omni::image;
use crate::omni::mcp;
use crate::omni::pdf;
use crate::omni::search;
use crate::omni::semver;
use crate::omni::version;
use crate::omni::video;
use crate::omni::web;

#[derive(Parser)]
#[command(
    name = "omni",
    about = "Omni toolbox migrated into the agent harness",
    long_about = "Search, file, data, docsify, GitHub, crypto, PDF, image, video, web and lookup tools exposed as an MCP server.",
    after_long_help = "Examples:\n  omni search text --query foo\n  omni crypto uuid\n  omni file read main.rs\n  omni version"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// English dictionary tools
    English(english::EnglishArgs),
    /// Parse, compare, sort, and bump semver strings
    Semver(semver::SemverArgs),
    /// Print the application version
    Version(version::Args),
    /// MCP server exposing CLI tools to AI agents
    Mcp(mcp::McpArgs),
    /// DOI productivity tools
    Doi(doi::DoiArgs),
    /// Format, convert, split, archive, and process data files
    Data(data::DataArgs),
    /// Codebase documentation and analysis tools
    Docsify(docsify::DocsifyArgs),
    /// Universal search for files, text, code, and the web
    Search(search::SearchArgs),
    /// File operations
    File(file::FileArgs),
    /// Video processing with ffmpeg
    Video(video::VideoArgs),
    /// GitHub CLI tools
    Gh(gh::GhArgs),
    /// Cryptographic and security tools
    Crypto(crypto::CryptoArgs),
    /// Image processing tools
    Image(image::ImageArgs),
    /// Web service tools
    Web(web::WebArgs),
    /// PDF manipulation tools
    Pdf(pdf::PdfArgs),
}

pub fn dispatch(matches: &clap::ArgMatches) -> anyhow::Result<()> {
    let cli = Cli::from_arg_matches(matches)?;
    match cli.command {
        Command::English(args) => english::run(&args),
        Command::Semver(args) => semver::run(&args),
        Command::Version(args) => version::run(&args),
        Command::Mcp(args) => mcp::run(&args),
        Command::Doi(args) => doi::run(&args),
        Command::Data(args) => data::run(&args),
        Command::Docsify(args) => docsify::run(&args),
        Command::Search(args) => search::run(&args),
        Command::File(args) => file::run(&args),
        Command::Video(args) => video::run(&args),
        Command::Gh(args) => gh::run(&args),
        Command::Crypto(args) => crypto::run(&args),
        Command::Image(args) => image::run(&args),
        Command::Web(args) => web::run(&args),
        Command::Pdf(args) => pdf::run(&args),
    }
}

pub fn command() -> clap::Command {
    Cli::command()
}
