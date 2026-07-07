/*
 * Copyright (c) 2026 Seungjin Kim
 *
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the "Software"), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included in all
 * copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
 * OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
 * SOFTWARE.
 */

use chrono::{Duration, Local};
use crossterm::{
    cursor::{Hide, Show},
    event::{self, Event, KeyCode},
    execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
};
use std::env;
use std::io::{self, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration as StdDuration;
use zbus::blocking::Connection;
use zbus::zvariant::OwnedFd;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let initial_input = if args.len() > 1 { &args[1] } else { "2h" };

    if initial_input == "-h" || initial_input == "--help" {
        println!("Usage: do-not-sleep [duration]");
        println!("Default is 2h if no duration is provided.");
        println!("Examples: do-not-sleep, do-not-sleep 1h, do-not-sleep 45m");
        return Ok(());
    }

    if initial_input == "-v" || initial_input == "-V" || initial_input == "--version" {
        println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    // Connect natively to the Linux System D-Bus once
    let system_bus = Connection::system()
        .expect("Failed to connect to the Linux System D-Bus. Ensure dbus daemon is active.");

    loop {
        let seconds_total = match parse_duration(initial_input) {
            Some(secs) if secs > 0 => secs,
            _ => {
                eprintln!(
                    "\x1b[31mError: Unknown or invalid time unit. Use s, m, h, or d.\x1b[0m"
                );
                std::process::exit(1);
            }
        };

        let now = Local::now();
        let end_time =
            now + Duration::try_seconds(seconds_total as i64).unwrap();

        // Print header info
        execute!(
            io::stdout(),
            SetForegroundColor(Color::Cyan),
            Print(format!(
                "Keeping system awake for {} ({} seconds)...\n",
                initial_input, seconds_total
            )),
            ResetColor,
            Print("This program will end at: "),
            SetForegroundColor(Color::Green),
            Print(format!("{}\n", end_time.format("%Y-%m-%d %H:%M:%S"))),
            ResetColor,
            SetForegroundColor(Color::Yellow),
            Print("Press Ctrl+C to cancel early.\n"),
            ResetColor,
            Print(
                "----------------------------------------------------------------\n"
            )
        )?;
        io::stdout().flush()?;

        // Call the native org.freedesktop.login1.Manager.Inhibit D-Bus API directly
        // Signature requires matching parameters: (What, Who, Why, Mode)
        let lock_fd: OwnedFd = system_bus.call_method(
            Some("org.freedesktop.login1"),
            "/org/freedesktop/login1",
            Some("org.freedesktop.login1.Manager"),
            "Inhibit",
            &(
                "idle:sleep",                                      // What to block
                "do-not-sleep-rust",                               // Who is blocking it
                format!("DO NOT SLEEP FOR {} SEC", seconds_total), // Why description
                "block"                                            // Mode
            ),
        ).expect("Failed to acquire sleep inhibitor lock via native D-Bus interface.")
         .body()
         .deserialize()
         .expect("Invalid response payload signature received from systemd-logind.");

        // Drive the graphical countdown layout while holding the open file descriptor
        run_countdown(seconds_total)?;

        // Explicitly drop/close the descriptor to release systemd inhibition immediately
        std::mem::drop(lock_fd);

        // --- Prompt for Extension ---
        print!(
            "\n\x1b[35m[?] Time is up! Would you like to extend for another {}? (y/N):\x1b[0m ",
            initial_input
        );
        io::stdout().flush()?;

        // Wait up to 10 seconds for user keystroke input via crossterm poll
        if let Some(extended) =
            wait_for_extension_timeout(StdDuration::from_secs(10))
        {
            if extended {
                println!("\x1b[32mExtending script runtime...\x1b[0m\n");
                continue;
            }
        }

        println!(
            "\x1b[31mNo confirmation or timeout reached. Exiting safely...\x1b[0m"
        );
        println!("Finished! System is no longer inhibited.");
        break;
    }

    Ok(())
}

fn parse_duration(input: &str) -> Option<u64> {
    if input.chars().all(|c| c.is_ascii_digit()) {
        return input.parse::<u64>().ok();
    }

    let (val_str, unit) = input.split_at(input.len() - 1);
    let value = val_str.parse::<u64>().ok()?;

    match unit {
        "s" => Some(value),
        "m" => Some(value * 60),
        "h" => Some(value * 3600),
        "d" => Some(value * 86400),
        _ => None,
    }
}

fn run_countdown(total: u64) -> io::Result<()> {
    let mut remaining = total;
    let spinner = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
    let mut spin_idx = 0;
    let bar_width = 20usize;

    let mut stdout = io::stdout();
    execute!(stdout, Hide)?;

    // Handle Graceful Ctrl+C Cleanup
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();
    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    })
    .ok();

    while remaining > 0 && running.load(Ordering::SeqCst) {
        let pct = (remaining * 100) / total;

        let color_code = if pct <= 20 {
            "\x1b[1;31m" // Bold Red
        } else if pct <= 50 {
            "\x1b[33m" // Yellow
        } else {
            "\x1b[32m" // Green
        };

        let filled = ((remaining * bar_width as u64) / total) as usize;
        let empty = bar_width - filled;
        let bar_str = format!("{}{}", "█".repeat(filled), "░".repeat(empty));

        let hours = remaining / 3600;
        let minutes = (remaining % 3600) / 60;
        let seconds = remaining % 60;

        print!(
            "\r{}{}\x1b[0m Time remaining: \x1b[1m{:02}:{:02}:{:02}\x1b[0m {}[{}]\x1b[0m",
            color_code,
            spinner[spin_idx],
            hours,
            minutes,
            seconds,
            color_code,
            bar_str
        );
        stdout.flush()?;

        spin_idx = (spin_idx + 1) % spinner.len();
        thread::sleep(StdDuration::from_secs(1));
        remaining -= 1;
    }

    execute!(stdout, Show)?;

    if !running.load(Ordering::SeqCst) {
        println!("\n\x1b[31mCancelled early.\x1b[0m");
        std::process::exit(0);
    }

    print!("\r\x1b[32m✔ Initial time window expired.\x1b[0m\n");
    stdout.flush()?;
    Ok(())
}

fn wait_for_extension_timeout(timeout: StdDuration) -> Option<bool> {
    if event::poll(timeout).ok()? {
        if let Event::Key(key_event) = event::read().ok()? {
            if let KeyCode::Char(c) = key_event.code {
                return Some(c == 'y' || c == 'Y');
            }
        }
    }
    None
}
