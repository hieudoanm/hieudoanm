use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};

use crate::tools::better;
use crate::tools::chess;
use crate::tools::crypto;
use crate::tools::data;
use crate::tools::docsify;
use crate::tools::doi;
use crate::tools::english;
use crate::tools::file;
use crate::tools::gh;
use crate::tools::history_cmd;
use crate::tools::image;
use crate::tools::pdf;
use crate::tools::search;
use crate::tools::semver;
use crate::tools::version;
use crate::tools::video;
use crate::tools::web;

#[derive(Parser)]
#[command(
    name = "tools",
    about = "Toolbox commands exposed as agent tools",
    long_about = "Search, file, data, docsify, GitHub, crypto, PDF, image, video, web, better, history and lookup commands.",
    after_long_help = "Examples:\n  tools search text --query foo\n  tools crypto uuid\n  tools file read main.rs\n  tools version"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Command execution history
    History(history_cmd::HistoryArgs),
    /// English dictionary tools
    English(english::EnglishArgs),
    /// Parse, compare, sort, and bump semver strings
    Semver(semver::SemverArgs),
    /// Print the application version
    Version(version::Args),
    /// DOI productivity tools
    Doi(doi::DoiArgs),
    /// Better replacements for common Unix commands
    Better(better::BetterArgs),
    /// Chess tools: Elo, Chess960, FEN/PGN, Lichess and Chess.com
    Chess(chess::ChessArgs),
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
        Command::History(args) => history_cmd::run(&args),
        Command::English(args) => english::run(&args),
        Command::Semver(args) => semver::run(&args),
        Command::Version(args) => version::run(&args),
        Command::Doi(args) => doi::run(&args),
        Command::Better(args) => better::run(&args),
        Command::Chess(args) => chess::run(&args),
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
