use crate::signatures::Mode;
use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "signature",
    version,
    about = "Embed signatures in files and handle encrypted messages",
    disable_help_subcommand = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    #[command(about = "Generate an Ed25519 key pair")]
    Keygen(KeygenArgs),
    #[command(about = "Sign a file (embedded by default)")]
    Sign(SignArgs),
    #[command(about = "Verify an embedded or detached signature")]
    Verify(VerifyArgs),
    #[command(about = "Encrypted message tools (secondary)")]
    Message(MessageArgs),
}

#[derive(Args)]
pub struct MessageArgs {
    #[command(subcommand)]
    pub command: MessageCommand,
}

#[derive(Subcommand)]
pub enum MessageCommand {
    #[command(about = "Embed an encrypted message in a file")]
    Embed(EmbedArgs),
    #[command(about = "Extract an encrypted message from a file")]
    Extract(ExtractArgs),
    #[command(about = "PNG inspection and message tools")]
    Png(PngArgs),
}

#[derive(Args)]
pub struct KeygenArgs {
    #[arg(long, default_value = "signature", help = "Key file base name")]
    pub name: String,
    #[arg(long, default_value = ".", help = "Directory for the key files")]
    pub output_dir: PathBuf,
}

#[derive(Args)]
pub struct SignArgs {
    #[arg(help = "File to sign")]
    pub file: PathBuf,
    #[arg(long, default_value = "signature.key", help = "Private key file")]
    pub key: PathBuf,
    #[arg(
        long,
        value_enum,
        default_value = "internal",
        help = "internal embeds in a new copy; detached writes FILE.sig"
    )]
    pub mode: SignMode,
    #[arg(
        long,
        help = "Output path (defaults to FILE.signed for internal, FILE.sig for detached)"
    )]
    pub output: Option<PathBuf>,
}

#[derive(Args)]
pub struct VerifyArgs {
    #[arg(help = "File whose signature to verify")]
    pub file: PathBuf,
    #[arg(
        long,
        help = "Detached signature file (defaults to auto-detect embedded, then FILE.sig)"
    )]
    pub signature: Option<PathBuf>,
    #[arg(long, help = "Public key to pin the signer")]
    pub key: Option<PathBuf>,
}

#[derive(Args)]
pub struct EmbedArgs {
    #[arg(help = "File to embed the message into")]
    pub file: PathBuf,
    #[arg(
        long,
        conflicts_with = "message_file",
        required_unless_present = "message_file",
        help = "Message text"
    )]
    pub message: Option<String>,
    #[arg(
        long,
        conflicts_with = "message",
        required_unless_present = "message",
        help = "File containing the message"
    )]
    pub message_file: Option<PathBuf>,
    #[arg(long, help = "Output file")]
    pub output: PathBuf,
}

#[derive(Args)]
pub struct ExtractArgs {
    #[arg(help = "File with an embedded message")]
    pub file: PathBuf,
}

#[derive(Args)]
pub struct PngArgs {
    #[command(subcommand)]
    pub command: PngCommand,
}

#[derive(Subcommand)]
pub enum PngCommand {
    #[command(about = "Inspect PNG structure")]
    Inspect {
        #[arg(help = "PNG file to inspect")]
        path: PathBuf,
    },
    #[command(about = "Encrypt a message into a PNG")]
    Embed {
        #[arg(help = "Input PNG file")]
        image: PathBuf,
        #[arg(help = "Message file")]
        message: PathBuf,
        #[arg(help = "Output PNG file")]
        output: PathBuf,
    },
    #[command(about = "Extract an encrypted message from a PNG")]
    Extract {
        #[arg(help = "PNG file with a message block")]
        image: PathBuf,
    },
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum SignMode {
    Detached,
    Internal,
}

impl From<SignMode> for Mode {
    fn from(mode: SignMode) -> Self {
        match mode {
            SignMode::Detached => Mode::Detached,
            SignMode::Internal => Mode::Internal,
        }
    }
}
