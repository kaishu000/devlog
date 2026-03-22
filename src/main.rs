use clap::{Parser, Subcommand};
use chrono::{Local, Duration, NaiveDate};
use std::fs;
use std::io::Write;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name="devlog", about="devlog cli for developer")]
struct Cli{
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands{
    Add{message: String},
    Today,
    Yesterday,
    Log{
        #[arg(long, short)]
        day: u32
    },
}

fn main() -> Result<(), Box<dyn std::error::Error>>{
    let cli = Cli::parse();
    let log_dir=get_log_dir()?;
    fs::create_dir_all(&log_dir)?;

    match cli.command{
        Some(Commands::Add {message}) => add_log(&log_dir, &message)?,
        Some(Commands::Today) => {
            let today = Local::now().date_naive();
            show_log(&log_dir, today, "today")?;
        }
        Some(Commands::Yesterday)=>{
            let yesterday=Local::now().date_naive() - Duration::days(1);
            show_log(&log_dir, yesterday, "yesterday")?;
        }
        Some(Commands::Log {day}) => {
            let today = Local::now().date_naive();
            for i in 0..day{
                let current_day=today-Duration::days(i.into());
                let label = format!("{}", current_day.format("%Y-%m-%d"));
                show_log(&log_dir, current_day, &label)?;
            }
        }
        None => println!("how to use: devlog --help"),
    }

    Ok(())
}

fn get_log_dir()->Result<PathBuf, Box<dyn std::error::Error>>{
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .map_err(|_| "home dir is not found.")?;
    let mut path=PathBuf::from(home);
    path.push(".devlog");
    Ok(path)
}

fn get_log_file_path(log_dir: &PathBuf, date: NaiveDate) -> PathBuf{
    let filename = format!("{}.md", date.format("%Y-%m-%d"));
    let mut path = log_dir.clone();
    path.push(filename);
    path
}

fn add_log(log_dir: &PathBuf, message: &str) -> Result<(), Box<dyn std::error::Error>>{
    let today = Local::now().date_naive();
    let file_path = get_log_file_path(log_dir, today);

    if file_path.exists(){
        let mut file = fs::OpenOptions::new().append(true).open(&file_path)?;
        writeln!(file, "- {}", message)?;
        println!("Add: {}", file_path.display());
    }else{
        let content=format!("# {}\n\n- {}\n", today.format("%Y/%m/%d"), message);
        fs::write(&file_path, content)?;
        println!("create: {}", file_path.display());
    }
    Ok(())
}

fn show_log(log_dir: &PathBuf, date: NaiveDate, label: &str)->Result<(), Box<dyn std::error::Error>>{
    let file_path=get_log_file_path(log_dir, date);
    if file_path.exists(){
        let content = fs::read_to_string(&file_path)?;
        println!("{} log:({})", label, date.format("%Y-%m-%d"));
        println!("{}", "-".repeat(40));
        print!("{}", content);
        println!("{}", "-".repeat(40));
    }else{
        println!("{} log is not exists.", label);
    }
    Ok(())
}
