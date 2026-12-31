use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// Show today's sessions and work totals for the current day, week and month
    #[clap(long, action, conflicts_with_all = ["overtime", "daysums", "test_idle_popup"])]
    pub summary: bool,
    /// Show accumulated overtime
    #[clap(long, short, action)]
    pub overtime: bool,
    #[clap(long, short, action)]
    pub daysums: Option<u64>,
    /// Inject a fake idle-gap popup after 2 seconds (for testing)
    #[clap(long, action)]
    pub test_idle_popup: bool,
}