mod args;
mod dispatch;

pub use args::{
    Cli, Command, EmbedArgs, ExtractArgs, KeygenArgs, MessageArgs, MessageCommand, PngArgs,
    PngCommand, SignArgs, SignMode, VerifyArgs,
};
pub use dispatch::run;
