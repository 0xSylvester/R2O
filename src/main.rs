use clap::{Parser, Subcommand};
use rand::{
    seq::{IndexedRandom, SliceRandom},
    RngExt,
};

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Command,

    /// Copy output to the clipboard
    #[arg(short, long, global = true)]
    copy: bool,
}

#[derive(Subcommand)]
enum Command {
    /// Generate a random number
    Number {
        /// Start
        start: i64,

        /// End
        end: i64,
    },

    /// Choose a random item from list
    Choose {
        /// List
        list: Vec<String>,

        /// Number of items choosen from the list without repeating
        #[arg(short, long, default_value_t = 1)]
        amount: usize,
    },

    /// Shuffle a list of items
    Shuffle {
        /// List
        list: Vec<String>,
    },

    /// Generate a password
    Password {
        /// Set the length of the password
        #[arg(short, long, default_value_t = 8)]
        length: usize,
    },

    /// Generate a random hex color
    Color,
}

fn generate_password(length: usize) -> String {
    let charset: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ\
                           abcdefghijklmnopqrstuvwxyz\
                           0123456789)(*&^%$#@!~";
    let mut rng = rand::rng();

    (0..length)
        .map(|_| *charset.choose(&mut rng).unwrap() as char)
        .collect()
}

impl Command {
    fn execute(self, copy: bool) -> Result<(), String> {
        let mut rng = rand::rng();

        let result: String = match self {
            Command::Number { start, end } => {
                if start >= end {
                    eprintln!("Error: start must be less than end");
                    std::process::exit(1);
                }
                rng.random_range(start..end).to_string()
            }

            Command::Choose { list, amount } => {
                let items = list
                    .sample(&mut rng, amount)
                    .cloned()
                    .collect::<Vec<String>>();

                items.join(" ")
            }

            Command::Shuffle { mut list } => {
                list.shuffle(&mut rng);
                list.join(" ")
            }

            Command::Password { length } => {
                let passwd = generate_password(length);
                passwd
            }

            Command::Color => {
                let red: u8 = rng.random_range(0..=255);
                let green: u8 = rng.random_range(0..=255);
                let blue: u8 = rng.random_range(0..=255);

                format!("#{:02X}{:02X}{:02X}", red, green, blue)
            }
        };

        if copy {
            use r2o::get_clipboard_backend;
            use r2o::{DesktopNotifier, Notifier};
            let notifier = DesktopNotifier;
            let backend = get_clipboard_backend();

            backend.copy(&result)?;
            eprintln!("Copied to clipboard!");
            notifier.send("R2O - Random Oxide", "📋 The value Copied to clipboard!")?
        } else {
            println!("{result}");
        }

        Ok(())
    }
}

fn main() -> Result<(), String> {
    let cli = Cli::parse();
    cli.command.execute(cli.copy)?;
    Ok(())
}
