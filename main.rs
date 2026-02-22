// main.rs
// Person 1 — Input/Output + Validation + Driver
// Team members: (put names here)

use std::env;
use std::fs;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Algorithm {
    Fcfs,
    Sjf,
    Rr,
}

#[derive(Debug, Clone)]
pub struct ProcessSpec {
    pub name: String,
    pub arrival: i32,
    pub burst: i32,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub processcount: i32,
    pub runfor: i32,
    pub algorithm: Algorithm,
    pub quantum: Option<i32>,
    pub processes: Vec<ProcessSpec>,
}

pub mod io_layer {
    use super::*;

    // ---------------- CLI ----------------

    pub fn usage_and_exit() -> ! {
        // Match spec wording exactly (even though it's Rust)
        println!("Usage: scheduler-get.py <input file>");
        std::process::exit(0);
    }

    pub fn parse_cli_args_or_exit() -> String {
        let args: Vec<String> = env::args().collect();

        // If no filename
        if args.len() == 1 {
            usage_and_exit();
        }

        // Ensure exactly 1 argument after program name
        if args.len() != 2 {
            usage_and_exit();
        }

        let input_path = args[1].clone();

        // Require filename ends with .in
        if !input_path.ends_with(".in") {
            usage_and_exit();
        }

        input_path
    }

    pub fn output_path_from_input(input_path: &str) -> String {
        if let Some(base) = input_path.strip_suffix(".in") {
            format!("{}.out", base)
        } else {
            format!("{}.out", input_path)
        }
    }

    // ---------------- Errors ----------------

    fn error_missing(param: &str) -> ! {
        println!("Error: Missing parameter {}", param);
        std::process::exit(0);
    }

    fn error_missing_quantum_rr() -> ! {
        println!("Error: Missing quantum parameter when use is 'rr'");
        std::process::exit(0);
    }

    // ---------------- Reading / Parsing ----------------

    pub fn read_input(path: &str) -> Config {
        let data = match fs::read_to_string(path) {
            Ok(s) => s,
            Err(_) => {
                // Spec doesn't define file-not-found message; safest is usage.
                usage_and_exit();
            }
        };

        let mut processcount: Option<i32> = None;
        let mut runfor: Option<i32> = None;
        let mut algorithm: Option<Algorithm> = None;
        let mut quantum: Option<i32> = None;
        let mut processes: Vec<ProcessSpec> = Vec::new();

        for raw_line in data.lines() {
            let line = strip_comment(raw_line).trim().to_string();
            if line.is_empty() {
                continue;
            }

            if line == "end" {
                break;
            }

            let tokens: Vec<&str> = line.split_whitespace().collect();
            if tokens.is_empty() {
                continue;
            }

            match tokens[0] {
                "processcount" => {
                    if tokens.len() >= 2 {
                        processcount = tokens[1].parse::<i32>().ok();
                    }
                }
                "runfor" => {
                    if tokens.len() >= 2 {
                        runfor = tokens[1].parse::<i32>().ok();
                    }
                }
                "use" => {
                    if tokens.len() >= 2 {
                        algorithm = match tokens[1] {
                            "fcfs" => Some(Algorithm::Fcfs),
                            "sjf" => Some(Algorithm::Sjf),
                            "rr" => Some(Algorithm::Rr),
                            _ => None,
                        };
                    }
                }
                "quantum" => {
                    if tokens.len() >= 2 {
                        quantum = tokens[1].parse::<i32>().ok();
                    }
                }
                "process" => {
                    // process name X arrival A burst B
                    let p = parse_process_line(&tokens);
                    if let Some(proc_spec) = p {
                        processes.push(proc_spec);
                    }
                }
                _ => {
                    // unknown line, ignore
                }
            }
        }

        let pc = match processcount {
            Some(v) => v,
            None => error_missing("processcount"),
        };

        let rf = match runfor {
            Some(v) => v,
            None => error_missing("runfor"),
        };

        let alg = match algorithm {
            Some(v) => v,
            None => error_missing("use"),
        };

        if alg == Algorithm::Rr && quantum.is_none() {
            error_missing_quantum_rr();
        }

        Config {
            processcount: pc,
            runfor: rf,
            algorithm: alg,
            quantum,
            processes,
        }
    }

    fn strip_comment(s: &str) -> &str {
        match s.find('#') {
            Some(i) => &s[..i],
            None => s,
        }
    }

    fn parse_process_line(tokens: &[&str]) -> Option<ProcessSpec> {
        let mut name: Option<String> = None;
        let mut arrival: Option<i32> = None;
        let mut burst: Option<i32> = None;

        let mut i = 1;
        while i + 1 < tokens.len() {
            match tokens[i] {
                "name" => {
                    name = Some(tokens[i + 1].to_string());
                    i += 2;
                }
                "arrival" => {
                    arrival = tokens[i + 1].parse::<i32>().ok();
                    i += 2;
                }
                "burst" => {
                    burst = tokens[i + 1].parse::<i32>().ok();
                    i += 2;
                }
                _ => i += 1,
            }
        }

        // Treat missing process fields as missing parameters (matches spec pattern)
        if name.is_none() {
            error_missing("name");
        }
        if arrival.is_none() {
            error_missing("arrival");
        }
        if burst.is_none() {
            error_missing("burst");
        }

        Some(ProcessSpec {
            name: name.unwrap(),
            arrival: arrival.unwrap(),
            burst: burst.unwrap(),
        })
    }

    // ---------------- Output Writing ----------------

    pub fn write_output(path: &str, lines: &[String]) {
        // Always end with newline (avoids "\ No newline at end of file")
        let mut out = String::new();
        for line in lines {
            out.push_str(line);
            out.push('\n');
        }
        let _ = fs::write(path, out);
    }

    // ---------------- Output Formatting Helpers ----------------

    pub fn header_lines(cfg: &Config) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();

        // Expected outputs show padded process counts like "  2 processes"
        v.push(format!("{:>3} processes", cfg.processcount));

        match cfg.algorithm {
            Algorithm::Fcfs => v.push("Using First-Come First-Served".to_string()),
            Algorithm::Sjf => v.push("Using preemptive Shortest Job First".to_string()),
            Algorithm::Rr => {
                v.push("Using Round-Robin".to_string());
                if let Some(q) = cfg.quantum {
                    // Expected style: "Quantum   3" (3 spaces before 3)
                    v.push(format!("Quantum{:>4}", q));
                }
            }
        }

        // Most expected outputs have a blank line after headers (especially RR).
        v.push(String::new());

        v
    }

    pub fn line_arrived(time: i32, name: &str) -> String {
        format!("Time {:>3} : {} arrived", time, name)
    }

    pub fn line_selected(time: i32, name: &str, burst_remaining: i32) -> String {
        format!(
            "Time {:>3} : {} selected (burst {:>3})",
            time, name, burst_remaining
        )
    }

    pub fn line_finished(time: i32, name: &str) -> String {
        format!("Time {:>3} : {} finished", time, name)
    }

    pub fn line_idle(time: i32) -> String {
        format!("Time {:>3} : Idle", time)
    }

    pub fn line_finished_at(runfor: i32) -> String {
        // Expected output has padded time: "Finished at time  55"
        format!("Finished at time {:>3}", runfor)
    }

    pub fn line_did_not_finish(name: &str) -> String {
        format!("{} did not finish", name)
    }

    pub fn line_metrics(name: &str, wait: i32, turnaround: i32, response: i32) -> String {
        // Example expected:
        // P1 wait   0 turnaround   5 response   0
        format!(
            "{} wait {:>3} turnaround {:>3} response {:>3}",
            name, wait, turnaround, response
        )
    }
}

fn main() {
    let input_path = io_layer::parse_cli_args_or_exit();
    let output_path = io_layer::output_path_from_input(&input_path);

    let cfg = io_layer::read_input(&input_path);

    let mut lines: Vec<String> = Vec::new();

    // Person 1 responsibility: header + file output, plus helpers.
    lines.extend(io_layer::header_lines(&cfg));

    // Scheduling team will append event lines + final summary + metrics.
    // For now, we at least output the header so parsing/validation can be tested.

    io_layer::write_output(&output_path, &lines);
}