use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "path")]
pub struct Arguments {
    #[arg(short, long)]
    pub path: String
}



