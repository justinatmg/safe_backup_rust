use std::io::{self, Write};

use safe_backup::{backup_file, delete_file, restore_file, sanitize_basename};

fn prompt(s: &str) -> io::Result<String> {
    print!("{s}");
    io::stdout().flush()?;
    let mut buf = String::new();
    io::stdin().read_line(&mut buf)?;
    Ok(buf.trim().to_string())
}

fn main() {
    println!("SafeBackup (Rust) — Part B");
    println!("Commands: backup | restore | delete");
    println!("All actions are logged to logfile.txt\n");

    let filename = match prompt("Please enter your file name: ") {
        Ok(v) => v,
        Err(e) => {
            eprintln!("Input error: {e}");
            return;
        }
    };

    if let Err(e) = sanitize_basename(&filename) {
        eprintln!("Invalid filename: {e}");
        return;
    }

    let command = match prompt("Please enter your command (backup, restore, delete): ") {
        Ok(v) => v.to_lowercase(),
        Err(e) => {
            eprintln!("Input error: {e}");
            return;
        }
    };

    let res = match command.as_str() {
        "backup" => backup_file(&filename).map(|p| format!("Your backup created: {}", p.display())),
        "restore" => restore_file(&filename).map(|p| format!("Restored to: {}", p.display())),
        "delete" => delete_file(&filename).map(|p| format!("Moved to trash: {}", p.display())),
        _ => Err("unknown command (use backup | restore | delete)".into()),
    };

    match res {
        Ok(msg) => println!("{msg}"),
        Err(err) => eprintln!("Error: {err}"),
    }
}
