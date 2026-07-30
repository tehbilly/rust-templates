use clap::{CommandFactory, Parser, Subcommand};
use tracing::{debug, info, metadata::LevelFilter, trace};
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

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
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::fmt::layer()
                .with_ansi(true)
                .with_level(true)
                .with_file(true)
                .with_line_number(true)
                .with_target(true),
        )
        .with(EnvFilter::new(std::env::var("RUST_LOG").unwrap_or_else(|_| {
            let verbosity = match app.verbose {
                2.. => "trace",
                1 => "debug",
                _ => "info",
            };
            format!("warn,{{ crate_name }}={verbosity}")
        })))
        .init();

    // How to reference things from workspace lib
    let my_type = MyType::new();
    info!("Created MyType: value={:?}", my_type.value());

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
