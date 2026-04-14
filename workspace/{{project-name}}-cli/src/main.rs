use clap::{CommandFactory, Parser, Subcommand};
use tracing::metadata::LevelFilter;
use tracing::{debug, info, trace};

// Import from sibling crate
use {{crate_name}}::MyType;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct App {
    /// Increase output verbosity (use -vv for more)
    #[arg(short, long, action = clap::ArgAction::Count)]
    verbose: u8,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Says hello to someone (or something)
    Hello {
        /// Who to greet
        #[arg(short, long, default_value = "World")]
        target: String,
    },
}

fn main() -> eyre::Result<()> {
    let app = App::parse();

    // Set up tracing subscriber based on requested verbosity
    tracing_subscriber::fmt::fmt()
        .with_level(true)
        .with_max_level(match app.verbose {
            2 => LevelFilter::TRACE,
            1 => LevelFilter::DEBUG,
            _ => LevelFilter::INFO,
        })
        .init();

    // How to reference things from workspace lib
    let my_type = MyType::new();
    info!("Created MyType {{ value: {:?} }}", my_type.value());

    match &app.command {
        Some(Commands::Hello { target }) => {
            info!("Hello, {}!", target);
            debug!("Arguments: {:?}", app.verbose);
            trace!("Arguments: {:#?}", app.verbose);
        },
        None => {
            App::command().print_help()?;
            std::process::exit(1);
        },
    }

    Ok(())
}
