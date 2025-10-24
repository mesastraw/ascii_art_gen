mod ascii_matrix;

use ascii_matrix::AsciiMatrix;
use clap::Parser;
use colored::Colorize;

pub type Error = Box<dyn std::error::Error>;
pub type Result<T> = std::result::Result<T, Error>;

/// Enum for brightness calculation options
#[derive(clap::ValueEnum, Clone, Debug, Default)]
enum BrightnessOptions {
    #[default]
    Average,

    Lightness,

    Luminosty,
}

#[derive(Parser)]
struct Cli {
    /// The file to be turned to ascii art
    #[arg(value_name = "FILE", required = true)]
    input: String,

    /// Sets the colour of the art to green
    #[clap(long, short)]
    green_text: bool,

    /// Invert the colors of the ascii image
    #[clap(long, short)]
    invert: bool,

    /// Chose the method to calculate the brightness of the image
    #[clap(long, short, value_enum, default_value_t)]
    bright_options: BrightnessOptions,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let input = cli.input;

    let ascii_art = match cli.bright_options {
        BrightnessOptions::Average => AsciiMatrix::new(input, cli.bright_options, cli.invert)?,

        BrightnessOptions::Lightness => AsciiMatrix::new(input, cli.bright_options, cli.invert)?,

        BrightnessOptions::Luminosty => AsciiMatrix::new(input, cli.bright_options, cli.invert)?,
    };

    if cli.green_text {
        print!("{}", ascii_art.to_string().green());
    } else {
        print!("{}", ascii_art);
    }

    Ok(())
}
